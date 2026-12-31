//! What lies on a device: the buffers that its passes use again, and texels that stay there until the
//! CPU needs them.

use std::any::Any;
use std::collections::hash_map::Entry;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt;
use std::hash::Hash;
use std::ops::Range;
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError, Weak};
use std::time::{Duration, Instant};

use fugator::Texels;
use fugator::kernel::{Beyond, Channel, Meter, Parts, Slice, There, Timed, narrowed, widened_in};
use wgpu::BufferUsages;

use crate::beside::Beside;
use crate::bound::{Bound, For, Wish};
use crate::doubts::Doubts;
use crate::gpu::{Error, wait};
use crate::lanes::{Kind, Lanes};
use crate::lately::Lately;
use crate::light::{self, Light};
use crate::own::{self, Put};
use crate::pass::OF_EACH;
use crate::standing::Standing;
use crate::unpacked::Curves;
use crate::wgsl::Shader;

/// Who asks the device for work, and every raster that lies there, share this.
pub(crate) struct Card {
    pub(crate) device: wgpu::Device,
    pub(crate) queue: wgpu::Queue,
    /// Why the device is gone, once it is.
    lost: Arc<OnceLock<String>>,
    counts: Mutex<Counts>,
    /// How the buffers of a shader lie that has none of its own for rasters, then of one with one, and so on.
    pub(crate) layouts: Vec<wgpu::BindGroupLayout>,
    made: Mutex<Made>,
    waiting: Mutex<Waiting>,
    standing: Mutex<Standing>,
    bound: Mutex<Bound>,
    /// The drawings of which nobody has asked yet whether they are right.
    doubts: Mutex<Doubts>,
    stamps: Mutex<Stamps>,
    /// Shaders that would save a pass, had someone compiled them ([`Card::is_ready`]).
    asked: Mutex<Vec<Shader>>,
    /// What the pictures of films share.
    pub(crate) curves: Curves,
    /// The light passes that may wait.
    light: Mutex<Later>,
    /// Whether it waits for such a one in place of asking.
    pub(crate) waits: AtomicBool,
}

/// The light passes that may wait.
#[derive(Default)]
struct Later {
    /// What each gives, and in which tick it came, the first one first.
    words: Vec<(u64, Weak<Words>)>,
    /// How many ticks have ended.
    ticks: u64,
    /// How many bytes of what they read only they have at most: all since someone has looked who else has it.
    keeps: u64,
    /// How many that may be, if not [`MOST_KEPT`].
    #[cfg(test)]
    most: Option<u64>,
}

/// How many bytes of rasters that nobody else has any more may wait with the light passes that read them.
const MOST_KEPT: u64 = 1 << 28;

/// When passes began and ended on the device, for whoever asks how long they took. Without a number for them it takes no
/// time and no memory.
#[derive(Default)]
struct Stamps {
    /// The number for which the passes count that come now ([`fugator::kernel::Device::times`]).
    number: Option<u64>,
    /// Those that share them, where these are more than one.
    shares: Option<Shares>,
    /// Where the device writes them, once there was one, and who shares each pass of the work that waits.
    set: Option<wgpu::QuerySet>,
    of: Vec<Shares>,
    /// Those of work that went already, each with who shares its passes.
    gone: Vec<(Lent, Vec<Shares>)>,
    /// What is known.
    known: Vec<Timed>,
}

/// The numbers for which a pass counts, each with how much of it does.
pub(crate) type Shares = Vec<(u64, usize)>;

/// How many passes of the work that waits have stamps at most: each has two of them, as eight bytes each.
const MOST_STAMPED: usize = 1 << 11;

/// What the device was asked for and has not been given yet: all passes of a tick go there together, as the CPU loses time with
/// each handing over, and still more with each waiting.
#[derive(Default)]
struct Waiting {
    /// The passes and copies, in their order.
    work: Option<wgpu::CommandEncoder>,
    /// How many passes these are, and how many bytes the buffers have that the queue fills before any of them begins.
    passes: usize,
    filled: u64,
    /// What other threads write for them: it goes before them. Until then nobody else gets these buffers to fill, also where
    /// nobody has them any more ([`Card::lend_to_fill`]).
    written: Vec<Beside<wgpu::QueueWriteBufferView>>,
    /// What passes say, also those of work that went already, for the next time that the CPU waits.
    said: Vec<Told>,
}

/// Where a pass says something for all lanes together, and who is told.
struct Told {
    there: Lent,
    said: Arc<Said>,
}

/// What a pass says for all lanes together: so many words, once the device has done it.
#[derive(Debug)]
pub(crate) struct Said {
    count: usize,
    pub(crate) words: OnceLock<Vec<u32>>,
    /// Whether nobody tells it any more, as the work went with the device or found no memory.
    is_gone: AtomicBool,
}

#[cfg(test)]
impl Said {
    /// What the device has said already.
    pub(crate) fn already(words: Vec<u32>) -> Said {
        Said {
            count: words.len(),
            words: OnceLock::from(words),
            is_gone: AtomicBool::new(false),
        }
    }
}

impl Drop for Told {
    fn drop(&mut self) {
        if self.said.words.get().is_none() {
            self.said.is_gone.store(true, Relaxed);
        }
    }
}

/// What a device needs so that it can say when a pass begins and ends.
pub(crate) const TELLS_TIME: wgpu::Features = wgpu::Features::TIMESTAMP_QUERY;

/// Where more passes wait than these, or the buffers that the queue fills for them have more bytes, they go, and nobody waits
/// for them. Each holds some buffers until then.
const MOST_PASSES: usize = 1 << 8;
const MOST_FILLED: u64 = 1 << 26;

/// How much memory is left for wgpu itself where buffers stay only so that less is copied.
pub(crate) const ROOM: u64 = 2 * MOST_FILLED;

/// Where more passes have said something that nobody has heard yet, the CPU waits, as each holds a buffer until then.
const MOST_SAID: usize = 1 << 12;

/// So many bytes of several rasters come back together at most.
const MOST_AT_ONCE: u64 = 1 << 28;

/// The shaders that are compiled.
#[derive(Default)]
struct Made {
    /// Those that lie as `layouts` says; none where the compiler broke down with one that would only have saved a pass.
    pipelines: Lately<Shader, Option<wgpu::ComputePipeline>>,
}

/// What it knows of its work so far.
#[derive(Default)]
struct Counts {
    /// How many times something came back from there, so that each can tell it from what came before.
    answers: u32,
    /// How many times work went there, and how many passes it had with those that still wait.
    handed_over: u64,
    passes: u64,
    travelled: Travelled,
    /// How many bytes the device copied so that a pass can read them beside others.
    copied: u64,
    /// How long the CPU has waited for it.
    waited: Duration,
    free: Free,
    /// How many bytes its buffers had when enough memory was left beside them the last time.
    had_room: Option<u64>,
}

/// How many bytes went to a device and came back from it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Travelled {
    pub up: u64,
    pub down: u64,
}

/// The buffers that nobody has now, the one that is free the longest first.
#[derive(Default)]
struct Free {
    /// Each with how many became free before it, and these numbers of those of one form and of those that one user had.
    buffers: BTreeMap<u64, Idle>,
    forms: HashMap<Form, BTreeSet<u64>>,
    users: HashMap<(For, Form), BTreeSet<u64>>,
    /// Where one stands, by how many of its card were made before it.
    places: HashMap<u64, u64>,
    /// How many became free so far, and how many had when work went to the device the last time.
    before: u64,
    handed_over: u64,
    /// How many were made so far.
    made: u64,
    /// How many bytes these have, and how many those that someone has.
    bytes: u64,
    lent: u64,
}

/// What a buffer may be used for, and how many bytes it has.
type Form = (BufferUsages, u64);

/// A buffer that nobody has now.
struct Idle {
    buffer: wgpu::Buffer,
    number: u64,
    /// Who had it.
    user: For,
}

/// A buffer that is free again once nobody has this any more.
#[derive(Debug)]
pub(crate) struct Lent {
    /// The card has some itself, for work that waits.
    card: Weak<Card>,
    buffer: wgpu::Buffer,
    /// How many of its card were made before it.
    pub(crate) number: u64,
    /// Who has it.
    user: For,
}

impl Drop for Lent {
    fn drop(&mut self) {
        let Some(card) = self.card.upgrade() else {
            return;
        };
        let free = &mut card.counts().free;
        free.lent -= self.buffer.size();
        free.puts(Idle {
            buffer: self.buffer.clone(),
            number: self.number,
            user: self.user,
        });
    }
}

impl Lent {
    /// Whether it lies on this device.
    pub(crate) fn is_on(&self, card: &Arc<Card>) -> bool {
        Weak::as_ptr(&self.card) == Arc::as_ptr(card)
    }
}

impl std::ops::Deref for Lent {
    type Target = wgpu::Buffer;

    fn deref(&self) -> &wgpu::Buffer {
        &self.buffer
    }
}

impl fmt::Debug for Card {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Card").finish_non_exhaustive()
    }
}

impl Card {
    pub(crate) fn new(device: wgpu::Device, queue: wgpu::Queue) -> Arc<Card> {
        let lost = Arc::new(OnceLock::new());
        let told = Arc::clone(&lost);
        device.set_device_lost_callback(move |reason, message| {
            // The first reason is the one that counts.
            let _ = told.set(format!("{reason:?} {message}").trim().to_string());
        });
        let buffer = |binding, read_only| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::COMPUTE,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Storage { read_only },
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        };
        let first: [_; OF_EACH] = [buffer(0, true), buffer(1, false), buffer(2, false)];
        let most = device.limits().max_storage_buffers_per_shader_stage as usize;
        let most = most.saturating_sub(first.len()).min(own::MOST);
        let layouts = (0..=most).map(|own| {
            let own = (first.len()..first.len() + own).map(|binding| buffer(binding as u32, true));
            let entries: Vec<_> = first.into_iter().chain(own).collect();
            device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("kernel"),
                entries: &entries,
            })
        });
        let layouts = layouts.collect();
        Arc::new(Card {
            device,
            queue,
            lost,
            counts: Mutex::default(),
            layouts,
            made: Mutex::default(),
            waiting: Mutex::default(),
            standing: Mutex::default(),
            stamps: Mutex::default(),
            asked: Mutex::default(),
            curves: Curves::default(),
            bound: Mutex::default(),
            doubts: Mutex::default(),
            light: Mutex::default(),
            waits: AtomicBool::new(false),
        })
    }

    /// How many buffers of its own a shader can have for rasters.
    pub(crate) fn most_own(&self) -> usize {
        self.layouts.len() - 1
    }

    fn made(&self) -> MutexGuard<'_, Made> {
        self.made.lock().expect("nothing breaks down with it")
    }

    /// The pipeline of this shader, which is compiled where it is not yet.
    pub(crate) fn pipeline(&self, shader: &Shader) -> wgpu::ComputePipeline {
        let known = self.made().pipelines.get(shader).cloned().flatten();
        known.unwrap_or_else(|| {
            let pipeline = self.compiled(shader);
            self.has_compiled(shader.clone(), pipeline.clone());
            pipeline
        })
    }

    pub(crate) fn knows(&self, shader: &Shader) -> bool {
        self.made()
            .pipelines
            .get(shader)
            .is_some_and(Option::is_some)
    }

    pub(crate) fn has_compiled(&self, shader: Shader, pipeline: wgpu::ComputePipeline) {
        self.made().pipelines.put(shader, Some(pipeline));
    }

    /// Nobody lets it be compiled again as long as it is asked for.
    pub(crate) fn has_not_compiled(&self, shader: Shader) {
        self.made().pipelines.put(shader, None);
    }

    /// How many shaders are compiled.
    #[cfg(test)]
    pub(crate) fn shaders(&self) -> usize {
        self.made().pipelines.len()
    }

    /// Computes with other shaders in the place of those that it has compiled.
    #[cfg(test)]
    pub(crate) fn takes_instead(&self, other: impl Fn(&str) -> String) {
        for (shader, pipeline) in self.made().pipelines.iter_mut() {
            *pipeline = Some(self.compiled(&Shader::new(other(&shader.text), shader.own)));
        }
    }

    /// The pipeline of a shader.
    pub(crate) fn compiled(&self, shader: &Shader) -> wgpu::ComputePipeline {
        let Card {
            device, layouts, ..
        } = self;
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("kernel"),
            source: wgpu::ShaderSource::Wgsl((&*shader.text).into()),
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("kernel"),
            bind_group_layouts: &[Some(&layouts[shader.own])],
            immediate_size: 0,
        });
        device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some("kernel"),
            layout: Some(&layout),
            module: &module,
            entry_point: Some("compute"),
            compilation_options: Default::default(),
            cache: None,
        })
    }

    /// Whether this shader can compute without waiting for the compiler. If not, someone may ask for it: then it is there some
    /// ticks later, unless the compiler has broken down with it.
    pub(crate) fn is_ready(&self, shader: &Shader, asks: bool) -> bool {
        if self.waits.load(Relaxed) {
            return true;
        }
        let compiled = self.made().pipelines.get(shader).cloned();
        if let Some(compiled) = compiled {
            return compiled.is_some();
        }
        if asks {
            let mut asked = self.asked.lock().unwrap_or_else(PoisonError::into_inner);
            if !asked.contains(shader) {
                asked.push(shader.clone());
            }
        }
        false
    }

    /// How many ticks have ended.
    pub(crate) fn ticks(&self) -> u64 {
        self.light().ticks
    }

    fn light(&self) -> MutexGuard<'_, Later> {
        self.light.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// A light pass may wait that gives these, and it reads rasters of so many bytes. What only waiting ones still have of all
    /// that they read must not become much: those that have some of it are computed then, as each gives less than it reads.
    pub(crate) fn may_wait(&self, words: &Arc<Words>, reads: u64) {
        let waiting: Vec<Arc<Light>> = {
            let later = &mut *self.light();
            later.words.push((later.ticks, Arc::downgrade(words)));
            later.keeps += reads;
            if later.keeps <= later.most() {
                return;
            }
            let all = later.words.iter();
            all.filter_map(|(_, words)| words.upgrade()?.light())
                .collect()
        };
        let (bytes, keep) = light::kept(&waiting);
        drop(waiting);
        let is_much = bytes > self.light().most();
        if is_much {
            self.begins_with(|_, words| {
                let light = words.light();
                light.is_some_and(|light| keep.contains(&Arc::as_ptr(&light)))
            });
        }
        self.light().keeps = if is_much { 0 } else { bytes };
    }

    /// Lets the device compute those light passes that wait of which this says so, given in which tick each came and what it
    /// gives. The last one comes first: with it go others that only it had.
    fn begins_with(&self, is_one: impl Fn(u64, &Words) -> bool) {
        let mut all = std::mem::take(&mut self.light().words);
        for (tick, words) in all.iter().rev() {
            if let Some(words) = words.upgrade()
                && is_one(*tick, &words)
            {
                // Whoever reads them hears why there are none.
                let _ = words.are_computed(true);
            }
        }
        all.retain(|(_, words)| words.upgrade().is_some_and(|of| of.light().is_some()));
        self.light().words.splice(..0, all);
    }

    /// Sets how many bytes of rasters that nobody else has may wait with the light passes that read them.
    #[cfg(test)]
    pub(crate) fn may_keep(&self, most: u64) {
        self.light().most = Some(most);
    }

    /// The CPU waits now. So the device computes all light passes that nobody has taken in, too, and the CPU need not wait for
    /// each of them by itself.
    pub(crate) fn begins_with_all(&self) {
        self.begins_with(|_, words| words.are_for_none());
    }

    /// The tick ends. Who has what a light pass of the tick before gives, such as a cell, may have it for long: with it stayed
    /// all that the pass reads. So the device computes it now, also where another pass has taken it in. What one tick gives
    /// often stays only until the next one has seen that it is another raster now.
    fn begins_with_what_stays(&self) {
        let ticks = self.light().ticks;
        self.begins_with(|tick, _| tick < ticks);
        self.light().ticks += 1;
    }

    /// The shaders that someone has asked for since the last time.
    pub(crate) fn asked(&self) -> Vec<Shader> {
        let mut asked = self.asked.lock().unwrap_or_else(PoisonError::into_inner);
        std::mem::take(&mut *asked)
    }

    /// Waits until all work is done, or says why the device is gone.
    pub(crate) fn catch_up(self: &Arc<Card>) -> Result<(), String> {
        let is_done = {
            let waiting = self.waiting();
            waiting.work.is_none() && waiting.said.is_empty()
        };
        let done = self.ask(|| match is_done {
            true => Ok(()),
            false => self.answer(&[], |_| ()),
        });
        done.map_err(why)
    }

    /// A tick ends, and all its work is done. What stood for the passes of others before it goes, and with it as much of what
    /// is free as too much is.
    pub(crate) fn end_a_tick(self: &Arc<Card>) -> Result<(), String> {
        self.begins_with_what_stays();
        self.made().pipelines.end_a_tick();
        self.bound().end_a_tick();
        self.catch_up()?;
        let old = {
            let mut standing = self.standing();
            let others = self.lent_beside(&standing);
            standing.end_a_tick(others)
        };
        let is_less = old.iter().any(|of| of.there.is_some());
        drop(old);
        let kept = self.standing().kept();
        if is_less {
            self.lets_go(|free| free.too_many(0, kept));
        }
        if kept == 0 || !self.has_grown(0) {
            return Ok(());
        }
        self.ask(|| self.leave_room(0)).map_err(why)
    }

    /// How many bytes those of its buffers have that someone has, without those that only stand.
    fn lent_beside(&self, standing: &Standing) -> u64 {
        self.counts().free.lent - standing.kept()
    }

    /// Whether its buffers have more bytes by more than these than they had when there was room beside them the last time.
    fn has_grown(&self, by: u64) -> bool {
        let counts = self.counts();
        let holds = counts.free.bytes + counts.free.lent;
        counts.had_room.is_none_or(|had| holds > had + by)
    }

    pub(crate) fn travelled(&self) -> Travelled {
        self.counts().travelled
    }

    pub(crate) fn copied(&self) -> u64 {
        self.counts().copied
    }

    pub(crate) fn has_copied(&self, bytes: u64) {
        self.counts().copied += bytes;
    }

    /// The buffers of passes that stand. Who has this may ask for the counts, but not the other way round.
    pub(crate) fn standing(&self) -> MutexGuard<'_, Standing> {
        // Where a panic comes in between, all of it is forgotten.
        self.standing.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// How long the CPU has waited for the device, and what went to and fro.
    pub(crate) fn meter(&self) -> Meter {
        let counts = self.counts();
        let Travelled { up, down } = counts.travelled;
        Meter {
            waited: counts.waited,
            up,
            down,
        }
    }

    /// Whether the device can say when a pass begins and ends.
    pub(crate) fn tells_time(&self) -> bool {
        self.device.features().contains(TELLS_TIME)
    }

    /// The passes from now on count for this number, or for none.
    pub(crate) fn times(&self, number: Option<u64>) {
        if !self.tells_time() {
            return;
        }
        let mut stamps = self.stamps();
        stamps.number = number;
        // Also one without a pass has an answer.
        let took = Duration::ZERO;
        stamps.known.extend(number.map(|number| Timed {
            number,
            took,
            is_a_part: false,
        }));
    }

    /// The number for which the passes count that come now.
    pub(crate) fn number(&self) -> Option<u64> {
        self.stamps().number
    }

    /// Lets those share the passes of this work, if there are some.
    pub(crate) fn counts_for<T>(&self, shares: &[(u64, usize)], work: impl FnOnce() -> T) -> T {
        if shares.is_empty() {
            return work();
        }
        let before = self.stamps().shares.replace(shares.to_vec());
        let done = work();
        self.stamps().shares = before;
        done
    }

    /// Of all numbers how long their passes took, unless some of them are still to come.
    pub(crate) fn timed(&self) -> Vec<Timed> {
        let mut stamps = self.stamps();
        if stamps.number.is_some() || !stamps.of.is_empty() || !stamps.gone.is_empty() {
            return Vec::new();
        }
        let mut known = std::mem::take(&mut stamps.known);
        known.sort_by_key(|of| of.number);
        known.dedup_by(|more, of| {
            let is_the_same = more.number == of.number;
            if is_the_same {
                of.took += more.took;
                of.is_a_part |= more.is_a_part;
            }
            is_the_same
        });
        known
    }

    fn stamps(&self) -> MutexGuard<'_, Stamps> {
        self.stamps.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Where the next pass is to write when it begins and ends, if that is asked for.
    fn stamp(&self) -> Option<(wgpu::QuerySet, u32)> {
        let mut stamps = self.stamps();
        let alone = || stamps.number.map(|number| vec![(number, 1)]);
        let shares = stamps.shares.clone().or_else(alone)?;
        let place = stamps.of.len();
        if place >= MOST_STAMPED {
            return None;
        }
        stamps.of.push(shares);
        let new = || {
            self.device.create_query_set(&wgpu::QuerySetDescriptor {
                label: Some("stamps"),
                ty: wgpu::QueryType::Timestamp,
                count: 2 * MOST_STAMPED as u32,
            })
        };
        let set = stamps.set.get_or_insert_with(new).clone();
        Some((set, 2 * place as u32))
    }

    /// Puts what the passes of this work have written there where the CPU can read it.
    fn takes_the_stamps(self: &Arc<Card>, work: &mut wgpu::CommandEncoder) {
        let numbers = std::mem::take(&mut self.stamps().of);
        if numbers.is_empty() {
            return;
        }
        let set = self.stamps().set.clone().expect("they were written there");
        let bytes = 16 * numbers.len() as u64;
        let resolved = BufferUsages::QUERY_RESOLVE | BufferUsages::COPY_SRC;
        let to_read = BufferUsages::COPY_DST | BufferUsages::MAP_READ;
        let (Ok(resolved), Ok(there)) = (self.lend(resolved, bytes), self.lend(to_read, bytes))
        else {
            // They say nothing of the values, so that nothing stops for them. Of these numbers nobody hears anything.
            let known = &mut self.stamps().known;
            let is_lost = |of: &Timed| {
                numbers
                    .iter()
                    .flatten()
                    .any(|&(number, _)| number == of.number)
            };
            known.retain(|of| !is_lost(of));
            return;
        };
        work.resolve_query_set(&set, 0..2 * numbers.len() as u32, &resolved, 0);
        work.copy_buffer_to_buffer(&resolved, 0, &there, 0, bytes);
        self.stamps().gone.push((there, numbers));
    }

    /// How many times work went to the device.
    pub(crate) fn handed_over(&self) -> u64 {
        self.counts().handed_over
    }

    /// How many passes it has been asked for.
    pub(crate) fn passes(&self) -> u64 {
        self.counts().passes
    }

    fn counts(&self) -> MutexGuard<'_, Counts> {
        self.counts.lock().expect("nothing breaks down with it")
    }

    /// A buffer of at least so many bytes, with whatever its last user left there; or why there is none. Only work of the
    /// device may write into it: that comes behind all that waits, which may still use it.
    pub(crate) fn lend(self: &Arc<Card>, usage: BufferUsages, bytes: u64) -> Result<Lent, Error> {
        self.lend_for(Wish::default(), usage, bytes)
    }

    /// The same for this user, which gets one again that it had.
    pub(crate) fn lend_for(
        self: &Arc<Card>,
        wish: Wish,
        usage: BufferUsages,
        bytes: u64,
    ) -> Result<Lent, Error> {
        self.lend_one(wish, usage, bytes, false)
    }

    /// The same for one that the queue fills. It does so before the work that waits begins, so that must not use it.
    pub(crate) fn lend_to_fill(
        self: &Arc<Card>,
        wish: Wish,
        usage: BufferUsages,
        bytes: u64,
    ) -> Result<Lent, Error> {
        let work_waits = {
            let waiting = self.waiting();
            waiting.work.is_some() || !waiting.written.is_empty()
        };
        self.lend_one(wish, usage, bytes, work_waits)
    }

    /// The same for one that no work that waits uses, or for any.
    fn lend_one(
        self: &Arc<Card>,
        wish: Wish,
        usage: BufferUsages,
        bytes: u64,
        must_rest: bool,
    ) -> Result<Lent, Error> {
        // Sizes that are near each other share their buffers.
        let part = (bytes.next_power_of_two() / 8).max(256);
        let size = bytes.next_multiple_of(part);
        let size = size.min(self.device.limits().max_buffer_size).max(bytes);
        let kept = self.standing().kept();
        let known = self.counts().free.takes(wish, (usage, size), must_rest);
        if known.is_none() {
            self.lets_go(|free| free.too_many(size, kept));
        }
        let (buffer, number) = match known {
            Some(known) => (known.buffer, Some(known.number)),
            None => (self.new_buffer(usage, size)?, None),
        };
        let free = &mut self.counts().free;
        free.lent += size;
        let number = number.unwrap_or(free.made);
        free.made = free.made.max(number + 1);
        Ok(Lent {
            card: Arc::downgrade(self),
            buffer,
            number,
            user: wish.user,
        })
    }

    /// Lets go of these of the buffers that nobody has.
    fn lets_go(&self, which: impl FnOnce(&mut Free) -> Vec<Idle>) {
        let gone = which(&mut self.counts().free);
        self.bound().forgets(gone.into_iter().map(|of| of.buffer));
    }

    pub(crate) fn doubts(&self) -> MutexGuard<'_, Doubts> {
        self.doubts.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// What passes were bound to lately. Who has this asks for nothing else.
    pub(crate) fn bound(&self) -> MutexGuard<'_, Bound> {
        self.bound.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// A new buffer. Where memory runs out, all that nobody uses goes first.
    fn new_buffer(self: &Arc<Card>, usage: BufferUsages, size: u64) -> Result<wgpu::Buffer, Error> {
        let make = || {
            let scope = self.device.push_error_scope(wgpu::ErrorFilter::OutOfMemory);
            let buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
                label: None,
                size,
                usage,
                mapped_at_creation: false,
            });
            match wait(scope.pop()) {
                None => Ok(buffer),
                Some(error) => Err(Error::Lost(error.to_string())),
            }
        };
        let made = make().or_else(|_| {
            self.let_go()?;
            make()
        })?;
        if self.standing().kept() > 0 {
            self.leave_room(ROOM / 2)?;
        }
        Ok(made)
    }

    /// Lets go of every buffer that nobody has where these leave too little memory for wgpu itself: where that finds none for
    /// what the queue writes, it gives the device up. It takes a while to look, so it does only where the buffers have grown by
    /// more bytes than these since the last time.
    pub(crate) fn leave_room(self: &Arc<Card>, more: u64) -> Result<(), Error> {
        if !self.has_grown(more) {
            return Ok(());
        }
        let scope = self.device.push_error_scope(wgpu::ErrorFilter::OutOfMemory);
        drop(self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("room"),
            size: ROOM,
            usage: BufferUsages::MAP_WRITE | BufferUsages::COPY_SRC,
            mapped_at_creation: false,
        }));
        if wait(scope.pop()).is_some() {
            return self.let_go();
        }
        let counts = &mut *self.counts();
        counts.had_room = Some(counts.free.bytes + counts.free.lent);
        Ok(())
    }

    /// Lets go of every buffer that nobody has.
    pub(crate) fn let_go(self: &Arc<Card>) -> Result<(), Error> {
        self.hand_over();
        let gone = {
            let mut standing = self.standing();
            let others = self.lent_beside(&standing);
            standing.give_up(others)
        };
        drop(gone);
        self.counts().had_room = None;
        self.lets_go(Free::all);
        // Their memory is free once wgpu has seen that no work uses them.
        let seen = self.device.poll(wgpu::PollType::wait_indefinitely());
        seen.map(|_| ()).map_err(|e| Error::Lost(e.to_string()))
    }

    /// Writes these words there, from its beginning on, before the next work begins.
    pub(crate) fn write_words(&self, to: &wgpu::Buffer, words: &[u32]) {
        self.write_there(to, 0, words.len(), |there| copy(words, |word| word, there));
    }

    /// Writes these words there, from this one on, before the next work begins.
    pub(crate) fn write(&self, to: &wgpu::Buffer, first: usize, words: Put<'_>) {
        let texels = match words {
            Put::One(texels) => texels,
            Put::Two(two) => {
                let words = two[0].len().max(two[1].len());
                let writes = |there: wgpu::WriteOnly<'_, [u8]>| copy_two(two, narrowed, there);
                return self.write_there(to, first, words, writes);
            }
        };
        self.write_there(to, first, texels.len(), |there| match texels {
            Slice::Int(of) => copy(of, i32::cast_unsigned, there),
            Slice::Float(of) => copy(of, f32::to_bits, there),
            Slice::Bool(of) => copy(of, u32::from, there),
            Slice::There(_) => unreachable!("what lies there needs no way"),
        });
    }

    /// Lets this write so many words there, from this one on.
    fn write_there(
        &self,
        to: &wgpu::Buffer,
        first: usize,
        words: usize,
        write: impl FnOnce(wgpu::WriteOnly<'_, [u8]>),
    ) {
        let bytes = 4 * words as u64;
        let Some(size) = wgpu::BufferSize::new(bytes) else {
            return;
        };
        let there = self.queue.write_buffer_with(to, 4 * first as u64, size);
        write(there.expect("the buffer takes them").slice(..));
        self.has_travelled(bytes, 0);
    }

    /// Writes two channels of a picture there, two numbers of binary16 to a word, from this one on.
    pub(crate) fn write_channels(
        &self,
        to: &wgpu::Buffer,
        first: usize,
        picture: &Channel,
        numbers: [usize; 2],
    ) {
        let words = picture.len();
        // Without what the card has made of the picture, as that holds the card.
        let picture = Arc::clone(picture.placed());
        self.write_large(to, first, words, move |there| {
            let two = numbers.map(|number| picture.halves(number));
            copy_two(two, |half| half, there);
        });
    }

    /// The same as [`Card::write_there`]. Where the words are many, another thread writes them.
    pub(crate) fn write_large(
        &self,
        to: &wgpu::Buffer,
        first: usize,
        words: usize,
        writes: impl FnOnce(wgpu::WriteOnly<'_, [u8]>) + Send + 'static,
    ) {
        match words < WORTH_A_THREAD {
            true => self.write_there(to, first, words, writes),
            false => self.write_beside(to, first, words, writes),
        }
    }

    /// Another thread writes so many words there, and the work that waits goes to the device only once that has ended.
    fn write_beside(
        &self,
        to: &wgpu::Buffer,
        first: usize,
        words: usize,
        writes: impl FnOnce(wgpu::WriteOnly<'_, [u8]>) + Send + 'static,
    ) {
        let bytes = 4 * words as u64;
        let size = wgpu::BufferSize::new(bytes).expect("these are many");
        let there = self.queue.write_buffer_with(to, 4 * first as u64, size);
        let mut there = there.expect("the buffer takes them");
        self.has_travelled(bytes, 0);
        let written = Beside::new(move || {
            writes(there.slice(..));
            there
        });
        self.waiting().written.push(written);
    }

    fn has_travelled(&self, up: u64, down: u64) {
        let so_far = &mut self.counts().travelled;
        so_far.up += up;
        so_far.down += down;
    }

    fn waiting(&self) -> MutexGuard<'_, Waiting> {
        // Where a panic comes in between, all of it is forgotten.
        self.waiting.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Puts more behind the work that waits.
    fn add(&self, work: impl FnOnce(&mut wgpu::CommandEncoder)) {
        let new = || self.device.create_command_encoder(&Default::default());
        work(self.waiting().work.get_or_insert_with(new));
    }

    /// The same for a pass that says something, so many words that begin with 0: they lie in the buffer that the work gets,
    /// with how the pass is to begin. Work that says nothing computes nothing either, such as a copy, and nobody measures it.
    pub(crate) fn add_a_pass(
        self: &Arc<Card>,
        count: usize,
        wish: Wish,
        work: impl FnOnce(&mut wgpu::CommandEncoder, &Lent, &wgpu::ComputePassDescriptor<'_>),
    ) -> Result<Arc<Said>, Error> {
        let usage = BufferUsages::STORAGE | BufferUsages::COPY_SRC | BufferUsages::COPY_DST;
        let there = self.lend_for(wish, usage, 4 * count as u64)?;
        let stamp = if count > 0 { self.stamp() } else { None };
        let stamp = stamp
            .as_ref()
            .map(|(set, place)| wgpu::ComputePassTimestampWrites {
                query_set: set,
                beginning_of_pass_write_index: Some(*place),
                end_of_pass_write_index: Some(place + 1),
            });
        let pass = wgpu::ComputePassDescriptor {
            label: None,
            timestamp_writes: stamp,
        };
        self.add(|encoder| {
            encoder.clear_buffer(&there, 0, None);
            work(encoder, &there, &pass);
        });
        let said = Arc::new(Said {
            count,
            words: OnceLock::new(),
            is_gone: AtomicBool::new(false),
        });
        self.counts().passes += 1;
        let mut waiting = self.waiting();
        waiting.passes += 1;
        waiting.said.push(Told {
            there,
            said: Arc::clone(&said),
        });
        Ok(said)
    }

    /// The queue fills buffers of so many bytes for the work that waits. Where that is much by now, it goes, so that what comes
    /// next can have the same buffers again.
    pub(crate) fn is_filled(self: &Arc<Card>, bytes: u64) -> Result<(), Error> {
        let (is_much, is_unheard) = {
            let waiting = &mut *self.waiting();
            waiting.filled += bytes;
            let is_much = waiting.passes > MOST_PASSES || waiting.filled > MOST_FILLED;
            (is_much, waiting.said.len() > MOST_SAID)
        };
        if is_unheard {
            return self.answer(&[], |_| ());
        }
        if is_much {
            self.hand_over();
        }
        Ok(())
    }

    /// Gives the device the work that waits, if there is any, and does not wait for it.
    pub(crate) fn hand_over(self: &Arc<Card>) {
        let mut waiting = self.waiting();
        let Some(mut work) = waiting.work.take() else {
            return;
        };
        (waiting.passes, waiting.filled) = (0, 0);
        let written = std::mem::take(&mut waiting.written);
        drop(waiting);
        // From the last one on, as the other threads begin with the first.
        written.iter().rev().for_each(Beside::helps);
        for of in written {
            // The queue takes them once they are let go.
            drop(of.ends());
        }
        self.takes_the_stamps(&mut work);
        self.queue.submit([work.finish()]);
        let counts = &mut *self.counts();
        counts.handed_over += 1;
        counts.free.handed_over = counts.free.before;
    }

    /// Lets the device do all work that waits and then gives what lies in these buffers from these words on, so many of
    /// each, one after the other. Each pass has then said what it says.
    ///
    /// Not every driver that breaks down says so by itself, and where it drops the work, the memory that is
    /// read can still hold what came before. So a number that only this work brings there comes back with
    /// the words.
    pub(crate) fn answer<T>(
        self: &Arc<Card>,
        from: &[(&wgpu::Buffer, usize, usize)],
        take: impl FnOnce(&[[u8; 4]]) -> T,
    ) -> Result<T, Error> {
        let number = {
            let answers = &mut self.counts().answers;
            *answers = answers.wrapping_add(1);
            *answers
        };
        let own = self.lend_to_fill(
            Wish::default(),
            BufferUsages::COPY_SRC | BufferUsages::COPY_DST,
            4,
        )?;
        self.queue.write_buffer(&own, 0, &number.to_le_bytes());
        let told = std::mem::take(&mut self.waiting().said);
        // What passes say comes back beside the words, so that these may be as many as a buffer holds.
        let beside = told.iter().map(|told| (&*told.there, 0, told.said.count));
        let beside: Vec<_> = beside.chain([(&*own, 0, 1)]).collect();
        let to_read = BufferUsages::COPY_DST | BufferUsages::MAP_READ;
        let mut back = Vec::new();
        for of in [&beside, from] {
            let words: usize = of.iter().map(|&(_, _, words)| words).sum();
            let bytes = 4 * words as u64;
            back.push((of, bytes, self.lend(to_read, bytes)?));
        }
        self.add(|work| {
            for (of, _, there) in &back {
                let mut at = 0;
                for &(buffer, first, words) in *of {
                    let size = 4 * words as u64;
                    work.copy_buffer_to_buffer(buffer, 4 * first as u64, there, at, size);
                    at += size;
                }
            }
        });
        self.hand_over();
        // Whether it can be read shows below. A panic in here would keep wgpu from telling that the
        // device is gone.
        for (_, bytes, there) in back.iter().filter(|(_, bytes, _)| *bytes > 0) {
            there.map_async(wgpu::MapMode::Read, ..*bytes, |_| {});
        }
        let stamped = std::mem::take(&mut self.stamps().gone);
        for (there, numbers) in &stamped {
            there.map_async(wgpu::MapMode::Read, ..16 * numbers.len() as u64, |_| {});
        }
        let since = Instant::now();
        self.device
            .poll(wgpu::PollType::wait_indefinitely())
            .expect("the device answers");
        self.counts().waited += since.elapsed();
        let [beside, back] = [0, 1].map(|k| {
            let (_, bytes, there) = &back[k];
            (*bytes, &**there)
        });
        read(beside, |words| {
            let (own, mut words) = words.split_last().expect("the number is one");
            if *own != number.to_le_bytes() {
                return Err(Error::Lost(self.is_lost("the driver gave nothing back")));
            }
            for Told { said, .. } in &told {
                let (these, others) = words.split_at(said.count);
                let these = these.iter().map(|&word| u32::from_le_bytes(word));
                let _ = said.words.set(these.collect());
                words = others;
            }
            Ok(())
        })?;
        self.reads_the_stamps(&stamped);
        let taken = read(back, take);
        self.has_travelled(0, beside.0 - 4 + back.0);
        self.doubts().hear();
        Ok(taken)
    }

    /// How many bytes all of its buffers have.
    #[cfg(test)]
    pub(crate) fn holds(&self) -> u64 {
        let free = &self.counts().free;
        free.bytes + free.lent
    }

    /// How long the passes of work that is done took.
    fn reads_the_stamps(&self, stamped: &[(Lent, Vec<Shares>)]) {
        let one = f64::from(self.queue.get_timestamp_period());
        for (there, numbers) in stamped {
            let known = read((16 * numbers.len() as u64, there), |words| {
                let words = words
                    .iter()
                    .map(|&word| u64::from(u32::from_le_bytes(word)));
                let words: Vec<u64> = words.collect();
                let passes = words.as_chunks().0.iter().zip(numbers);
                let passes = passes.flat_map(|(&[a, b, c, d], shares)| {
                    let (begins, ends) = (a | b << 32, c | d << 32);
                    let took = ends.saturating_sub(begins) as f64 * one;
                    let all: usize = shares.iter().map(|(_, share)| share).sum();
                    shares.iter().map(move |&(number, share)| {
                        let took = took * share as f64 / all as f64;
                        let took = Duration::from_nanos(took as u64);
                        Timed {
                            number,
                            took,
                            is_a_part: shares.len() > 1,
                        }
                    })
                });
                passes.collect::<Vec<_>>()
            });
            self.stamps().known.extend(known);
        }
    }

    /// How many passes have said something that nobody has heard yet.
    #[cfg(test)]
    pub(crate) fn unheard(&self) -> usize {
        self.waiting().said.len()
    }

    /// Forgets the work that waits. Whoever asks what one of its passes says hears that it is gone.
    fn forget(&self) {
        // Some of it was to fill these.
        let gone = self.standing().all();
        self.standing.clear_poison();
        drop(gone);
        let gone = std::mem::take(&mut *self.waiting());
        self.waiting.clear_poison();
        drop(gone);
        let gone = std::mem::take(&mut *self.stamps());
        self.stamps.clear_poison();
        drop(gone);
    }

    /// Why the device is gone, for this reason where wgpu has none.
    fn is_lost(&self, why: &str) -> String {
        self.lost.get_or_init(|| why.to_string()).clone()
    }

    /// Asks the device for something, unless it is gone or goes meanwhile. Where memory runs out, what was
    /// asked for cannot be had, nor what waits, but the device is still there for one that asks for less.
    pub(crate) fn ask<T>(&self, work: impl FnOnce() -> Result<T, Error>) -> Result<T, Error> {
        let asked = catch_unwind(AssertUnwindSafe(|| self.ask_beside(work)));
        if matches!(asked, Err(_) | Ok(Err(Error::Lost(_)))) {
            self.forget();
        }
        asked.unwrap_or_else(|fault| resume_unwind(fault))
    }

    /// The same from another thread, for something that has nothing to do with the work that waits.
    pub(crate) fn ask_beside<T>(
        &self,
        work: impl FnOnce() -> Result<T, Error>,
    ) -> Result<T, Error> {
        // Of a device that went meanwhile wgpu tells only when it is asked.
        let asked = AssertUnwindSafe(|| self.device.poll(wgpu::PollType::Poll));
        let _ = catch_unwind(asked);
        if let Some(why) = self.lost.get() {
            return Err(Error::Lost(why.clone()));
        }
        // Where the device goes meanwhile, wgpu panics itself or has nothing to read. So it does after some
        // memory was not there, and a copy that finds none only leaves out what it was to bring.
        let scope = self.device.push_error_scope(wgpu::ErrorFilter::OutOfMemory);
        let done = catch_unwind(AssertUnwindSafe(work));
        let no_memory = wait(scope.pop());
        if done.is_err() {
            // Not every panic says that the device is gone. Of one that let go wgpu tells only when it
            // is asked, once nothing runs there.
            let all_done = wgpu::PollType::wait_indefinitely();
            let asked = AssertUnwindSafe(|| self.device.poll(all_done));
            let _ = catch_unwind(asked);
            // Direct3D 12 takes the work of a device that is gone for done, but makes no buffer there.
            let made = AssertUnwindSafe(|| {
                self.device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("asked"),
                    size: 4,
                    usage: BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                })
            });
            let _ = catch_unwind(made);
        }
        if !matches!(done, Ok(Ok(_))) || no_memory.is_some() {
            // One that is not whole, or that is still mapped, is used no more, and nothing that was bound without memory.
            self.lets_go(Free::all);
            self.bound().forgets_all();
        }
        match (self.lost.get(), no_memory, done) {
            (Some(why), ..) => Err(Error::Lost(why.clone())),
            (None, Some(error), _) => Err(Error::Lost(error.to_string())),
            (None, None, Ok(done)) => done,
            (None, None, Err(fault)) => resume_unwind(fault),
        }
    }
}

/// What passes were bound to lately keeps no buffer of which the card has let go, also where each tick needs others. And where
/// memory runs out, nothing of it stays.
#[test]
fn what_passes_are_bound_to_keeps_no_memory() {
    use std::sync::atomic::AtomicUsize;

    use fugator::kernel::Kept;

    use crate::gpu::{Gpu, Then, finds_no_memory, ticks};
    let body = "(let [t (+ (prev t 0) 1) h (float t) size (pixels (+ 60 (* 40 (mod t 7))) (+ 60 t))
                      r (generate size (fn [p] (fold h (range 2) (fn [s i] (* 0.5 (+ s p.uv.x))))))
                      s (generate size (fn [p] (fold (texel r p.px) (range 2) (fn [s i] (* 0.5 (+ s p.uv.y))))))]
                  (size-of s))";
    // After each pass of the program, which has two in a tick; and whether what it gives is there then.
    let looks: [fn(&Gpu, usize) -> bool; 3] = [
        |gpu, _| {
            let bound = gpu.card.bound().buffers();
            let bytes: u64 = bound.iter().map(wgpu::Buffer::size).sum();
            assert!(bytes > 0 && bytes <= gpu.card.holds());
            true
        },
        |gpu, _| {
            assert!(!gpu.card.bound().buffers().is_empty());
            // What each pass is given is free by now.
            gpu.card.let_go().unwrap();
            assert!(gpu.card.bound().buffers().is_empty());
            true
        },
        |gpu, passes| {
            // The second one reads what the first one gives.
            let is_second = passes % 2 == 1;
            if !is_second {
                finds_no_memory(gpu);
                assert!(gpu.card.bound().buffers().is_empty());
            }
            is_second
        },
    ];
    for (k, look) in (0..Gpu::all().len()).flat_map(|k| looks.map(|look| (k, look))) {
        let gpu = Gpu::all().remove(k).unwrap().that_waits();
        let passes = Arc::new(AtomicUsize::new(0));
        let seen = Arc::clone(&passes);
        let looks =
            move |gpu: &mut Gpu, kept: Kept| look(gpu, seen.fetch_add(1, Relaxed)).then_some(kept);
        let [given, expected] = ticks(20, body, &mut Then(gpu, looks));
        assert_eq!((given, passes.load(Relaxed)), (expected, 40));
    }
}

impl Later {
    fn most(&self) -> u64 {
        #[cfg(test)]
        if let Some(most) = self.most {
            return most;
        }
        MOST_KEPT
    }
}

/// Why a card gave nothing back that was asked for nothing.
fn why(error: Error) -> String {
    match error {
        Error::Lost(why) => why,
        error => unreachable!("{error:?}, where nothing is asked for"),
    }
}

impl Free {
    /// Those that have to go where one more of this size is made: then no more bytes are free than are used. So many of these are
    /// only kept and do not count.
    fn too_many(&mut self, more: u64, kept: u64) -> Vec<Idle> {
        let mut gone = Vec::new();
        while self.bytes + kept > self.lent + more {
            let Some(oldest) = self.buffers.keys().next().copied() else {
                break;
            };
            gone.extend(self.leaves(oldest));
        }
        gone
    }

    /// All of them.
    fn all(&mut self) -> Vec<Idle> {
        self.bytes = 0;
        self.forms.clear();
        self.users.clear();
        self.places.clear();
        std::mem::take(&mut self.buffers).into_values().collect()
    }

    /// One more, which nobody has any more.
    fn puts(&mut self, one: Idle) {
        let (form, place) = (one.form(), self.before);
        self.before += 1;
        self.bytes += one.buffer.size();
        self.places.insert(one.number, place);
        self.forms.entry(form).or_default().insert(place);
        let had = self.users.entry((one.user, form)).or_default();
        had.insert(place);
        self.buffers.insert(place, one);
    }

    /// One of this form, which no work that waits uses where it must not. It is the one that is wished for, if that will do, or
    /// else the last one of this user. Where there is none, it is the last one of all: the passes of a tick come in the same
    /// order as before, so the others are wished for sooner.
    fn takes(&mut self, wish: Wish, form: Form, must_rest: bool) -> Option<Idle> {
        let end = if must_rest {
            self.handed_over
        } else {
            self.before
        };
        let wished = wish.had.and_then(|number| self.places.get(&number));
        let wished = wished.filter(|place| **place < end && self.buffers[place].form() == form);
        let last = |of: Option<&BTreeSet<u64>>| of?.range(..end).next_back().copied();
        let own = || last(self.users.get(&(wish.user, form)));
        let any = || last(self.forms.get(&form));
        let place = wished.copied().or_else(own).or_else(any)?;
        self.leaves(place)
    }

    /// The one in this place.
    fn leaves(&mut self, place: u64) -> Option<Idle> {
        let one = self.buffers.remove(&place)?;
        let form = one.form();
        self.places.remove(&one.number);
        takes_out(&mut self.forms, form, place);
        takes_out(&mut self.users, (one.user, form), place);
        self.bytes -= one.buffer.size();
        Some(one)
    }
}

/// Takes this place out of those of this key, which go with the last one.
fn takes_out<K: Eq + Hash>(places: &mut HashMap<K, BTreeSet<u64>>, of: K, place: u64) {
    if let Entry::Occupied(mut there) = places.entry(of) {
        there.get_mut().remove(&place);
        if there.get().is_empty() {
            there.remove();
        }
    }
}

impl Idle {
    fn form(&self) -> Form {
        (self.buffer.usage(), self.buffer.size())
    }
}

/// Takes these words from a buffer that is mapped, and gives it back.
fn read<T>((bytes, from): (u64, &wgpu::Buffer), take: impl FnOnce(&[[u8; 4]]) -> T) -> T {
    if bytes == 0 {
        return take(&[]);
    }
    let there = from.get_mapped_range(..bytes);
    let there = there.expect("the result is mapped");
    let taken = take(there.as_chunks().0);
    drop(there);
    from.unmap();
    taken
}

/// From so many words on it is worth that another thread writes them: this takes about a tenth of a millisecond.
const WORTH_A_THREAD: usize = 1 << 18;

/// Writes these there, each as a word.
pub(crate) fn copy<T: Copy>(of: &[T], word: impl Fn(T) -> u32, there: wgpu::WriteOnly<'_, [u8]>) {
    in_blocks(of.len(), there, |some, words| {
        for (there, &x) in words.iter_mut().zip(&of[some]) {
            *there = word(x).to_le_bytes();
        }
    });
}

/// Writes the numbers of binary16 that this makes of these there, two to a word, or one where the other row has none: the rows
/// of two channels of one picture are as long as each other.
fn copy_two<T: Copy>(
    [low, high]: [&[T]; 2],
    half: impl Fn(T) -> u16,
    there: wgpu::WriteOnly<'_, [u8]>,
) {
    let low_of = |x: T| u32::from(half(x));
    let high_of = |x: T| u32::from(half(x)) << 16;
    match (low, high) {
        (low, []) => copy(low, low_of, there),
        ([], high) => copy(high, high_of, there),
        (low, high) => {
            debug_assert_eq!(low.len(), high.len());
            in_blocks(low.len(), there, |some, words| {
                let two = low[some.clone()].iter().zip(&high[some]);
                for (word, (&x, &y)) in words.iter_mut().zip(two) {
                    *word = (low_of(x) | high_of(y)).to_le_bytes();
                }
            });
        }
    }
}

/// Writes so many words there, of which this gives those of each block. It has them all at hand, so that it can make many at a
/// time.
fn in_blocks(
    all: usize,
    mut there: wgpu::WriteOnly<'_, [u8]>,
    gives: impl Fn(Range<usize>, &mut [[u8; 4]]),
) {
    const AT_ONCE: usize = 1 << 10;
    let mut words = [[0; 4]; AT_ONCE];
    for first in (0..all).step_by(AT_ONCE) {
        let some = first..all.min(first + AT_ONCE);
        let words = &mut words[..some.len()];
        gives(some, words);
        let bytes = words.as_flattened();
        there
            .slice(4 * first..4 * first + bytes.len())
            .copy_from_slice(bytes);
    }
}

/// The texels that these lanes are.
fn texels_of(lanes: Lanes) -> Texels {
    match lanes {
        Lanes::Int(texels) => Texels::Int(texels),
        Lanes::Float(texels) => Texels::Float(texels),
        Lanes::Bool(texels) => Texels::Bool(texels),
    }
}

/// Words that a pass gives, on the device.
#[derive(Debug)]
pub(crate) struct Words {
    made: OnceLock<Written>,
    /// The pass that gives them, as long as it waits.
    light: Mutex<Option<Arc<Light>>>,
}

/// Where the words of a pass lie that the device was asked for, and what it says of them.
#[derive(Debug)]
struct Written {
    there: Lent,
    said: Arc<Said>,
}

impl Words {
    pub(crate) fn new((there, said): (Lent, Arc<Said>)) -> Words {
        Words {
            made: Written { there, said }.into(),
            light: Mutex::default(),
        }
    }

    /// Those that this pass gives once someone needs them.
    pub(crate) fn later(light: Arc<Light>) -> Words {
        Words {
            made: OnceLock::new(),
            light: Mutex::new(Some(light)),
        }
    }

    /// The pass that gives them, where it waits.
    pub(crate) fn light(&self) -> Option<Arc<Light>> {
        match self.made.get() {
            Some(_) => None,
            None => self.waiting().clone(),
        }
    }

    /// Whether the pass waits that gives them, and no other one computes them itself.
    fn are_for_none(&self) -> bool {
        // Whoever holds it computes them just now.
        let waiting = self.light.try_lock();
        waiting.is_ok_and(|light| light.as_ref().is_some_and(|light| light.is_for_none()))
    }

    fn waiting(&self) -> MutexGuard<'_, Option<Arc<Light>>> {
        self.light.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn made(&self, asks: bool) -> Result<&Written, Error> {
        if self.made.get().is_none() {
            let mut waiting = self.waiting();
            if let Some(light) = waiting.take() {
                let (there, said) = light.computed(asks)?;
                let _ = self.made.set(Written { there, said });
            }
        }
        let made = self.made.get().filter(|_| !self.are_gone());
        let gone = || Error::Lost("there was no memory for the work that gives them".to_string());
        made.ok_or_else(gone)
    }

    /// How many bytes the buffer has where they lie, unless their pass waits.
    pub(crate) fn bytes(&self) -> Option<u64> {
        self.made.get().map(|made| made.there.size())
    }

    /// Lets the device compute them, if it does not yet. This says whether to ask for a shader that would do that in fewer
    /// passes ([`Light::computed`]).
    pub(crate) fn are_computed(&self, asks: bool) -> Result<(), Error> {
        self.made(asks).map(|_| ())
    }

    /// Whether they lie on this device and are not gone.
    pub(crate) fn are_on(&self, card: &Arc<Card>) -> bool {
        match self.made.get() {
            Some(made) => made.there.is_on(card) && !self.are_gone(),
            None => self.light().is_some_and(|light| light.is_on(card)),
        }
    }

    /// Whether they went with the device, or never came as it found no memory.
    pub(crate) fn are_gone(&self) -> bool {
        match self.made.get() {
            Some(made) => made.said.is_gone.load(Relaxed),
            None => self.waiting().is_none() && self.made.get().is_none(),
        }
    }

    /// Where they lie, for work that reads them; or that they are gone.
    pub(crate) fn buffer(&self) -> Result<&wgpu::Buffer, Error> {
        self.made(true).map(|made| &*made.there)
    }

    /// What the pass says that gives them.
    pub(crate) fn said(&self) -> Result<&Arc<Said>, Error> {
        self.made(true).map(|made| &made.said)
    }

    /// The first word of that, where the CPU has heard it already.
    fn has_said(&self) -> Option<u32> {
        let made = self.made.get().filter(|_| !self.are_gone())?;
        made.said.words.get()?.first().copied()
    }
}

/// How the numbers of a raster lie in words, one word for each texel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Lay {
    /// In all 32 bits.
    Whole,
    /// In binary16, in the lower half or in the upper one.
    Low,
    High,
}

impl Lay {
    /// The first or the second one of two in a word.
    pub(crate) const HALVES: [Lay; 2] = [Lay::Low, Lay::High];

    /// The values of this type that lie so in these words.
    pub(crate) fn texels(self, kind: Kind, words: &[[u8; 4]]) -> Texels {
        match self {
            Lay::Whole => {
                let bits = words.iter().map(|&word| u32::from_le_bytes(word));
                texels_of(Lanes::from_bits(kind, bits))
            }
            Lay::Low => Texels::Float(widened_in(words, 0)),
            Lay::High => Texels::Float(widened_in(words, 2)),
        }
    }
}

/// Texels that lie on the device, in some of the words that a pass gives.
#[derive(Debug)]
pub(crate) struct OnTheCard {
    pub(crate) card: Arc<Card>,
    pub(crate) result: Arc<Words>,
    pub(crate) first: usize,
    pub(crate) len: usize,
    pub(crate) kind: Kind,
    pub(crate) lay: Lay,
    /// The same in all 32 bits, once a shader has asked for that.
    pub(crate) whole: OnceLock<Arc<OnTheCard>>,
}

impl OnTheCard {
    pub(crate) fn new(
        card: &Arc<Card>,
        result: &Arc<Words>,
        first: usize,
        len: usize,
        (kind, lay): (Kind, Lay),
    ) -> OnTheCard {
        OnTheCard {
            card: Arc::clone(card),
            result: Arc::clone(result),
            first,
            len,
            kind,
            lay,
            whole: OnceLock::new(),
        }
    }

    /// Whether they lie on this device.
    pub(crate) fn is_on(&self, card: &Arc<Card>) -> bool {
        Arc::ptr_eq(&self.card, card)
    }

    /// Whether they lie in the same words.
    pub(crate) fn shares_words(&self, other: &OnTheCard) -> bool {
        let words = |of: &OnTheCard| (Arc::as_ptr(&of.result), of.first, of.len);
        words(self) == words(other)
    }

    /// Those of these that lie in words of their own, and for each of these which of them has its words.
    fn apart<'t>(all: &[&'t OnTheCard]) -> (Vec<&'t OnTheCard>, Vec<usize>) {
        let mut apart: Vec<&OnTheCard> = Vec::new();
        let places = all.iter().map(|of| {
            let known = apart.iter().position(|other| of.shares_words(other));
            known.unwrap_or_else(|| {
                apart.push(of);
                apart.len() - 1
            })
        });
        let places = places.collect();
        (apart, places)
    }

    /// All of these, which lie on this card.
    fn read(card: &Arc<Card>, all: &[&OnTheCard]) -> Result<Vec<Texels>, String> {
        card.begins_with_all();
        let (apart, places) = OnTheCard::apart(all);
        let read = card.ask(|| {
            let from = apart
                .iter()
                .map(|of| Ok((of.result.buffer()?, of.first, of.len)));
            let from: Vec<_> = from.collect::<Result<_, _>>()?;
            card.answer(&from, |mut words| {
                let apart = apart.iter().map(|of| {
                    let (these, others) = words.split_at(of.len);
                    words = others;
                    these
                });
                let apart: Vec<_> = apart.collect();
                let texels = all.iter().zip(&places);
                texels
                    .map(|(of, &place)| of.lay.texels(of.kind, apart[place]))
                    .collect()
            })
        });
        read.map_err(|error| match error {
            Error::Lost(why) => why,
            error => unreachable!("{error:?}, where a pass has given them"),
        })
    }
}

impl There for OnTheCard {
    fn kind(&self) -> Kind {
        self.kind
    }

    fn len(&self) -> usize {
        self.len
    }

    fn read(&self) -> Result<Texels, String> {
        let mut texels = OnTheCard::read(&self.card, &[self])?;
        Ok(texels.remove(0))
    }

    /// In one go, where all of them lie on this card and one buffer takes them.
    fn read_all(&self, all: &[&Arc<dyn There>]) -> Result<Vec<Texels>, String> {
        let these = all.iter().map(|of| of.as_any().downcast_ref::<OnTheCard>());
        let these: Vec<&OnTheCard> = these.flatten().filter(|of| of.is_on(&self.card)).collect();
        let (apart, _) = OnTheCard::apart(&these);
        let bytes: u64 = apart.iter().map(|of| 4 * of.len as u64).sum();
        match these.len() == all.len() && bytes <= MOST_AT_ONCE {
            true => OnTheCard::read(&self.card, &these),
            false => all.iter().map(|of| of.read()).collect(),
        }
    }

    /// The CPU waits for it where the device has not said it yet.
    fn beyond(&self) -> Beyond {
        // They are gone. So whoever asks looks at them, and hears it.
        let Ok(said) = self.result.said() else {
            return Beyond::Never;
        };
        if said.words.get().is_none() {
            self.card.begins_with_all();
            let _ = self.card.catch_up();
        }
        match said.words.get().and_then(|words| words.first()) {
            Some(0) => Beyond::Nothing,
            Some(1) => Beyond::Some,
            None | Some(_) => Beyond::Never,
        }
    }

    fn are_known_as_finite(&self) -> bool {
        self.result.has_said() == Some(0)
    }

    fn settled(&self, parts: Parts<'_>) -> Option<Result<Vec<Arc<dyn There>>, String>> {
        self.card.settled(parts)
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

#[cfg(test)]
mod packed {
    use fugator::kernel::narrowed;

    use super::{copy, copy_two};

    /// What these rows give together, and what one number after the other does.
    fn give_the_same<T: Copy>(low: &[T], high: &[T], half: fn(T) -> u16) {
        let len = low.len().max(high.len());
        let mut there = vec![0xee; 4 * len];
        copy_two([low, high], half, there[..].as_mut().into());
        let of = |row: &[T], k: usize| row.get(k).map_or([0; 2], |&x| half(x).to_le_bytes());
        let words = (0..len).flat_map(|k| [of(low, k), of(high, k)]);
        assert_eq!(there, words.flatten().collect::<Vec<u8>>());
    }

    /// RASTER-50: in rows of each length the words are those that one number after the other makes, of numbers of binary16 and
    /// of those that become such ones here, also where they are not finite.
    #[test]
    fn many_at_a_time_are_the_words_of_each() {
        let halves: Vec<u16> = (0..5000).map(|k| (k * 40_503 % 65_536) as u16).collect();
        let numbers: Vec<f32> = (0..5000_u32)
            .map(|k| f32::from_bits(k.wrapping_mul(2_654_435_761)))
            .collect();
        for len in [0, 1, 7, 1023, 1024, 1025, 3000] {
            let (low, high) = (0..len, 2000..2000 + len);
            for (low, high) in [(low.clone(), high.clone()), (low, 0..0), (0..0, high)] {
                give_the_same(&halves[low.clone()], &halves[high.clone()], |half| half);
                give_the_same(&numbers[low], &numbers[high], narrowed);
            }
            let mut there = vec![0xee; 4 * len];
            copy(&numbers[..len], f32::to_bits, there[..].as_mut().into());
            let words = numbers[..len]
                .iter()
                .flat_map(|x| x.to_bits().to_le_bytes());
            assert_eq!(there, words.collect::<Vec<u8>>());
        }
    }
}

/// What another thread writes comes into no buffer that somebody else has got meanwhile: neither where nobody has it any more
/// before that is there, nor where the work that waits for it is dropped, as memory ran out.
#[test]
fn what_another_thread_writes_comes_to_nobody_else() {
    use std::sync::mpsc::channel;
    use std::thread;

    use crate::gpu::{Gpu, finds_no_memory};

    const MANY: usize = 1 << 12;
    let wait = Duration::from_millis(50);
    for (gpu, finds_none) in (0..Gpu::all().len()).flat_map(|k| [(k, false), (k, true)]) {
        let gpu = Gpu::all().remove(gpu).unwrap();
        let card = &gpu.card;
        let lends = || {
            let usage = BufferUsages::STORAGE | BufferUsages::COPY_SRC | BufferUsages::COPY_DST;
            card.ask(|| card.lend_to_fill(Wish::default(), usage, 4 * MANY as u64))
                .unwrap()
        };
        let first = lends();
        let (begins, has_begun) = channel();
        let (goes_on, may_go_on) = channel::<()>();
        card.write_beside(&first, 0, MANY, move |there| {
            begins.send(()).unwrap();
            let _ = may_go_on.recv();
            copy(&[1; MANY], |word| word, there);
        });
        // Where all threads are at something else, nobody has begun it: that is as good.
        let _ = has_begun.recv_timeout(20 * wait);
        drop(first);
        let later = thread::spawn(move || {
            thread::sleep(wait);
            drop(goes_on);
        });
        if finds_none {
            finds_no_memory(&gpu);
        }
        let second = lends();
        card.write_words(&second, &[2; MANY]);
        for _ in 0..3 {
            let words = card.ask(|| {
                card.answer(&[(&second, 0, MANY)], |words| {
                    words
                        .iter()
                        .map(|&word| u32::from_le_bytes(word))
                        .collect::<Vec<_>>()
                })
            });
            assert!(
                words.unwrap().iter().all(|&word| word == 2),
                "{}",
                gpu.name()
            );
            thread::sleep(wait);
        }
        later.join().unwrap();
    }
}
