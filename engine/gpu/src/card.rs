//! What lies on a device: the buffers that its passes use again, and texels that stay there until the
//! CPU needs them.

use std::any::Any;
use std::collections::{HashMap, VecDeque};
use std::fmt;
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
use std::rc::Rc;
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};

use fugator::Texels;
use fugator::kernel::{Beyond, Parts, Slice, There};
use wgpu::BufferUsages;

use crate::gpu::{Error, wait};
use crate::lanes::{Kind, Lanes};

/// Who asks the device for work, and every raster that lies there, share this.
pub(crate) struct Card {
    pub(crate) device: wgpu::Device,
    pub(crate) queue: wgpu::Queue,
    /// Why the device is gone, once it is.
    lost: Arc<OnceLock<String>>,
    counts: Mutex<Counts>,
    /// How the buffers of every kernel lie.
    pub(crate) layout: wgpu::BindGroupLayout,
    made: Mutex<Made>,
}

/// The shaders that are compiled.
#[derive(Default)]
struct Made {
    /// Those that lie as `layout` says, each by its text.
    pipelines: HashMap<String, wgpu::ComputePipeline>,
    /// What makes words of a channel of a picture that came from outside, once there was one.
    unpacks: Option<wgpu::ComputePipeline>,
}

/// How many shaders are kept, so that a kernel that comes again in the next tick is not compiled
/// again. At more, all are forgotten: whoever changes a program leaves many behind.
const MOST_PIPELINES: usize = 256;

/// What it knows of its work so far.
#[derive(Default)]
struct Counts {
    /// How many times something came back from there, so that each can tell it from what came before.
    answers: u32,
    travelled: Travelled,
    free: Free,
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
    buffers: VecDeque<wgpu::Buffer>,
    /// How many bytes these have, and how many those that someone has.
    bytes: u64,
    lent: u64,
}

/// A buffer that is free again once nobody has this any more.
#[derive(Debug)]
pub(crate) struct Lent {
    card: Arc<Card>,
    buffer: wgpu::Buffer,
}

impl Drop for Lent {
    fn drop(&mut self) {
        let free = &mut self.card.counts().free;
        free.lent -= self.buffer.size();
        free.bytes += self.buffer.size();
        free.buffers.push_back(self.buffer.clone());
    }
}

impl Lent {
    /// Whether it lies on this device.
    pub(crate) fn is_on(&self, card: &Arc<Card>) -> bool {
        Arc::ptr_eq(&self.card, card)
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
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("kernel"),
            entries: &[buffer(0, true), buffer(1, false), buffer(2, false)],
        });
        Arc::new(Card {
            device,
            queue,
            lost,
            counts: Mutex::default(),
            layout,
            made: Mutex::default(),
        })
    }

    fn made(&self) -> MutexGuard<'_, Made> {
        self.made.lock().expect("nothing breaks down with it")
    }

    /// The pipeline of this shader, which is compiled where it is not yet.
    pub(crate) fn pipeline(&self, shader: &str) -> wgpu::ComputePipeline {
        let known = self.made().pipelines.get(shader).cloned();
        known.unwrap_or_else(|| {
            let pipeline = self.compiled(shader);
            self.has_compiled(shader.to_string(), pipeline.clone());
            pipeline
        })
    }

    pub(crate) fn knows(&self, shader: &str) -> bool {
        self.made().pipelines.contains_key(shader)
    }

    pub(crate) fn has_compiled(&self, shader: String, pipeline: wgpu::ComputePipeline) {
        let known = &mut self.made().pipelines;
        if known.len() >= MOST_PIPELINES {
            known.clear();
        }
        known.insert(shader, pipeline);
    }

    /// What makes words of a channel, which this compiles where it is not yet.
    pub(crate) fn unpacks(
        &self,
        compiled: impl FnOnce(&wgpu::Device) -> wgpu::ComputePipeline,
    ) -> wgpu::ComputePipeline {
        let known = self.made().unpacks.clone();
        known.unwrap_or_else(|| {
            let pipeline = compiled(&self.device);
            self.made().unpacks = Some(pipeline.clone());
            pipeline
        })
    }

    /// Computes with other shaders in the place of those that it has compiled.
    #[cfg(test)]
    pub(crate) fn takes_instead(&self, other: impl Fn(&str) -> String) {
        for (shader, pipeline) in &mut self.made().pipelines {
            *pipeline = self.compiled(&other(shader));
        }
    }

    /// The pipeline of a shader.
    pub(crate) fn compiled(&self, shader: &str) -> wgpu::ComputePipeline {
        let Card { device, layout, .. } = self;
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("kernel"),
            source: wgpu::ShaderSource::Wgsl(shader.into()),
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("kernel"),
            bind_group_layouts: &[Some(layout)],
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

    pub(crate) fn travelled(&self) -> Travelled {
        self.counts().travelled
    }

    fn counts(&self) -> MutexGuard<'_, Counts> {
        self.counts.lock().expect("nothing breaks down with it")
    }

    /// A buffer of at least so many bytes, with whatever its last user left there; or why there is none.
    pub(crate) fn lend(self: &Arc<Card>, usage: BufferUsages, bytes: u64) -> Result<Lent, Error> {
        // Sizes that are near each other share their buffers.
        let part = (bytes.next_power_of_two() / 8).max(256);
        let size = bytes.next_multiple_of(part);
        let size = size.min(self.device.limits().max_buffer_size).max(bytes);
        let fits = |of: &wgpu::Buffer| of.usage() == usage && of.size() == size;
        let (known, gone) = {
            let free = &mut self.counts().free;
            // The last one that was used is the first one again.
            let place = free.buffers.iter().rposition(fits);
            let known = place.and_then(|place| free.buffers.remove(place));
            free.bytes -= known.as_ref().map_or(0, wgpu::Buffer::size);
            let gone = match known {
                Some(_) => VecDeque::new(),
                None => free.too_many(size),
            };
            (known, gone)
        };
        drop(gone);
        let buffer = match known {
            Some(buffer) => buffer,
            None => self.new_buffer(usage, size)?,
        };
        self.counts().free.lent += size;
        Ok(Lent {
            card: Arc::clone(self),
            buffer,
        })
    }

    /// A new buffer. Where memory runs out, all that nobody uses goes first.
    fn new_buffer(&self, usage: BufferUsages, size: u64) -> Result<wgpu::Buffer, Error> {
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
        make().or_else(|_| {
            self.let_go()?;
            make()
        })
    }

    /// Lets go of every buffer that nobody has.
    fn let_go(&self) -> Result<(), Error> {
        let gone = self.counts().free.all();
        drop(gone);
        // Their memory is free once wgpu has seen that no work uses them.
        let seen = self.device.poll(wgpu::PollType::wait_indefinitely());
        seen.map(|_| ()).map_err(|e| Error::Lost(e.to_string()))
    }

    /// Writes these words there, from its beginning on, before the next work begins.
    pub(crate) fn write_words(&self, to: &wgpu::Buffer, words: &[u32]) {
        let bytes: Vec<u8> = words.iter().copied().flat_map(u32::to_le_bytes).collect();
        self.queue.write_buffer(to, 0, &bytes);
        self.has_travelled(bytes.len() as u64, 0);
    }

    /// Writes these numbers of binary16 there, two to a word, from its beginning on, before the next work begins.
    pub(crate) fn write_halves(&self, to: &wgpu::Buffer, numbers: &[u16]) {
        let (pairs, last) = numbers.as_chunks();
        let last = last.first().map(|&last| [last, 0]);
        let of = |[one, other]: [u16; 2]| u32::from(one) | u32::from(other) << 16;
        let bytes = 4 * pairs.len();
        let all = bytes + 4 * last.iter().len();
        let Some(size) = wgpu::BufferSize::new(all as u64) else {
            return;
        };
        let there = self.queue.write_buffer_with(to, 0, size);
        let mut there = there.expect("the buffer takes them");
        copy(pairs, |pair| of(pair).to_le_bytes(), there.slice(..bytes));
        copy(
            last.as_slice(),
            |pair| of(pair).to_le_bytes(),
            there.slice(bytes..),
        );
        self.has_travelled(all as u64, 0);
    }

    /// Writes these texels there, from this word on, before the next work begins.
    pub(crate) fn write(&self, to: &wgpu::Buffer, first: usize, texels: Slice<'_>) {
        let bytes = 4 * texels.len() as u64;
        let Some(size) = wgpu::BufferSize::new(bytes) else {
            return;
        };
        let there = self.queue.write_buffer_with(to, 4 * first as u64, size);
        let mut there = there.expect("the buffer takes them");
        let there = there.slice(..);
        match texels {
            Slice::Int(of) => copy(of, |x| x.to_le_bytes(), there),
            Slice::Float(of) => copy(of, |x| x.to_bits().to_le_bytes(), there),
            Slice::Bool(of) => copy(of, |x| u32::from(x).to_le_bytes(), there),
            Slice::There(_) => unreachable!("what lies there needs no way"),
        }
        self.has_travelled(bytes, 0);
    }

    fn has_travelled(&self, up: u64, down: u64) {
        let so_far = &mut self.counts().travelled;
        so_far.up += up;
        so_far.down += down;
    }

    /// Lets the device do this work and then gives what lies in these buffers from these words on, so
    /// many of each, one after the other.
    ///
    /// Not every driver that breaks down says so by itself, and where it drops the work, the memory that is
    /// read can still hold what came before. So a number that only this work brings there comes back with
    /// the words.
    pub(crate) fn answer<T>(
        self: &Arc<Card>,
        mut work: wgpu::CommandEncoder,
        from: &[(&wgpu::Buffer, usize, usize)],
        take: impl FnOnce(&[[u8; 4]]) -> T,
    ) -> Result<T, Error> {
        let number = {
            let answers = &mut self.counts().answers;
            *answers = answers.wrapping_add(1);
            *answers
        };
        let said = self.lend(BufferUsages::COPY_SRC | BufferUsages::COPY_DST, 4)?;
        self.queue.write_buffer(&said, 0, &number.to_le_bytes());
        let words: usize = from.iter().map(|&(_, _, words)| words).sum();
        let bytes = 4 * words as u64;
        let back = self.lend(BufferUsages::COPY_DST | BufferUsages::MAP_READ, bytes + 4)?;
        let mut at = 0;
        for &(buffer, first, words) in from.iter().chain(&[(&*said, 0, 1)]) {
            let size = 4 * words as u64;
            work.copy_buffer_to_buffer(buffer, 4 * first as u64, &back, at, size);
            at += size;
        }
        self.queue.submit([work.finish()]);
        // Whether it can be read shows below. A panic in here would keep wgpu from telling that the
        // device is gone.
        back.map_async(wgpu::MapMode::Read, ..at, |_| {});
        self.device
            .poll(wgpu::PollType::wait_indefinitely())
            .expect("the device answers");
        let there = back.get_mapped_range(..at).expect("the result is mapped");
        let (number_there, words) = there.as_chunks().0.split_last().expect("the number is one");
        if *number_there != number.to_le_bytes() {
            return Err(Error::Lost(self.is_lost("the driver gave nothing back")));
        }
        let taken = take(words);
        drop(there);
        back.unmap();
        self.has_travelled(0, bytes);
        Ok(taken)
    }

    /// Why the device is gone, for this reason where wgpu has none.
    fn is_lost(&self, why: &str) -> String {
        self.lost.get_or_init(|| why.to_string()).clone()
    }

    /// Asks the device for something, unless it is gone or goes meanwhile. Where memory runs out, what was
    /// asked for cannot be had, but the device is still there for one that asks for less.
    pub(crate) fn ask<T>(&self, work: impl FnOnce() -> Result<T, Error>) -> Result<T, Error> {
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
            // One that is not whole, or that is still mapped, is used no more.
            drop(self.counts().free.all());
        }
        match (self.lost.get(), no_memory, done) {
            (Some(why), ..) => Err(Error::Lost(why.clone())),
            (None, Some(error), _) => Err(Error::Lost(error.to_string())),
            (None, None, Ok(done)) => done,
            (None, None, Err(fault)) => resume_unwind(fault),
        }
    }
}

impl Free {
    /// Those that have to go where one more of this size is made: then no more bytes are free than are used.
    fn too_many(&mut self, more: u64) -> VecDeque<wgpu::Buffer> {
        let mut gone = VecDeque::new();
        while self.bytes > self.lent + more {
            let Some(oldest) = self.buffers.pop_front() else {
                break;
            };
            self.bytes -= oldest.size();
            gone.push_back(oldest);
        }
        gone
    }

    /// All of them.
    fn all(&mut self) -> VecDeque<wgpu::Buffer> {
        self.bytes = 0;
        std::mem::take(&mut self.buffers)
    }
}

/// Writes these there, each as a word.
fn copy<T: Copy>(of: &[T], word: impl Fn(T) -> [u8; 4], mut there: wgpu::WriteOnly<'_, [u8]>) {
    const AT_ONCE: usize = 1 << 10;
    let mut words = [[0; 4]; AT_ONCE];
    for (k, some) in of.chunks(AT_ONCE).enumerate() {
        for (word_there, &x) in words.iter_mut().zip(some) {
            *word_there = word(x);
        }
        let first = 4 * AT_ONCE * k;
        let bytes = words[..some.len()].as_flattened();
        there
            .slice(first..first + bytes.len())
            .copy_from_slice(bytes);
    }
}

/// The values of these words.
pub(crate) fn lanes_of(kind: Kind, words: &[[u8; 4]]) -> Lanes {
    Lanes::from_bits(kind, words.iter().map(|&word| u32::from_le_bytes(word)))
}

/// The texels that these lanes are.
pub(crate) fn texels_of(lanes: Lanes) -> Texels {
    match lanes {
        Lanes::Int(texels) => Texels::Int(texels),
        Lanes::Float(texels) => Texels::Float(texels),
        Lanes::Bool(texels) => Texels::Bool(texels),
    }
}

/// Texels that lie on the device: some of the words that a pass gave.
#[derive(Debug)]
pub(crate) struct OnTheCard {
    pub(crate) result: Rc<Lent>,
    pub(crate) first: usize,
    pub(crate) len: usize,
    pub(crate) kind: Kind,
    pub(crate) beyond: Beyond,
}

impl OnTheCard {
    /// Whether they lie on this device.
    pub(crate) fn is_on(&self, card: &Arc<Card>) -> bool {
        self.result.is_on(card)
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
        let card = &self.result.card;
        let read = card.ask(|| {
            let work = card.device.create_command_encoder(&Default::default());
            let from = [(&**self.result, self.first, self.len)];
            card.answer(work, &from, |words| lanes_of(self.kind, words))
        });
        match read {
            Ok(lanes) => Ok(texels_of(lanes)),
            Err(Error::Lost(why)) => Err(why),
            Err(error) => unreachable!("{error:?}, where a pass has given them"),
        }
    }

    fn beyond(&self) -> Beyond {
        self.beyond
    }

    fn settled(&self, parts: Parts<'_>) -> Option<Result<Vec<Rc<dyn There>>, String>> {
        self.result.card.settled(parts)
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}
