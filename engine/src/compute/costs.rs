//! What the expressions of an island cost, for whoever wants to make the program faster ([`crate::cost`]).
//!
//! Only some ticks are measured, and only while someone asks: else a tick meets no more of this than a look whether there is
//! someone. A tick that is measured computes just what it would without that, by the same ways. The walk reads the clock
//! where it turns to another expression, and the time in between goes to the one before.
//!
//! What a kernel computes for many expressions at once is timed as a whole and divided among them, each by how many steps
//! come from it ([`Shares`]): that is an estimate. A device says some ticks later how long it took for its passes.
//!
//! The time of an expression goes with the calls that led there ([`Chains`]), so that a call can say what it costs as a
//! whole. All that is gathered goes to whoever asked as it is, who sums it up himself, as that takes time.

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};

use super::Walk;
use super::alone;
use super::cells::{Key, Quick};
use super::instances::TOP;
use super::kernel::{At, Ready};
use super::samples::MOST_IN_LOOPS;
use super::small::{Code, Small};
use crate::column::Data;
use crate::cost::{Chains, OfAnIsland, Spent};
use crate::kernel::{By, Kernel, Meter, Step, Timed};
use crate::op::Op;

/// How many steps one counts as that calls a function which is rounded once, and one that reads a texel.
const ROUNDED_ONCE: f64 = 16.0;
const READING: f64 = 4.0;

/// For how many ticks at most it waits for what a device says of its passes, and how many ticks can wait for that.
const PATIENCE: u32 = 30;
const MOST_WAITING: usize = 8;

/// For how many ticks it knows a pass for which the device can have done more meanwhile.
const KNOWN_FOR: u32 = 4;

/// Over how many expressions, each by the calls that led there, it keeps a sum at most. Beyond that it begins anew.
const MOST: usize = 1 << 17;

/// From which node a step of a kernel comes, with the number of its body, and how often it is made at most.
#[derive(Clone, Copy, Debug)]
pub(super) struct Origin {
    at: (u32, u32),
    times: u32,
}

/// No node.
const NOWHERE: (u32, u32) = (u32::MAX, u32::MAX);

impl Origin {
    pub(super) fn of(at: Option<At>, times: u64) -> Origin {
        Origin {
            at: at.map_or(NOWHERE, small),
            times: u32::try_from(times).unwrap_or(u32::MAX),
        }
    }
}

fn small((body, node): At) -> (u32, u32) {
    (body as u32, node as u32)
}

/// Those of all steps of a kernel, and for each of its bodies the node that calls it; none for the first one.
#[derive(Debug, Default)]
pub(super) struct Origins {
    pub(super) of: Vec<Origin>,
    pub(super) called: Vec<Option<At>>,
}

impl Origins {
    /// Those of a kernel that has so many steps, as it makes some more before the last one.
    pub(super) fn with_more_at_the_end(&self, steps: usize) -> Origins {
        let mut of = self.of.clone();
        if let Some(&last) = of.last() {
            of.resize(steps.max(of.len()), last);
        }
        let called = self.called.clone();
        Origins { of, called }
    }
}

/// What part of a kernel comes from which node.
#[derive(Debug)]
pub(super) struct Shares {
    parts: Vec<((u32, u32), f64)>,
    called: Vec<Option<At>>,
}

impl Shares {
    /// Those of these steps, each with its weight.
    fn of(steps: impl Iterator<Item = ((u32, u32), f64)>, called: &[Option<At>]) -> Arc<Shares> {
        let mut sums: HashMap<(u32, u32), f64, Quick> = HashMap::default();
        for (at, weight) in steps.filter(|(at, weight)| *at != NOWHERE && *weight > 0.0) {
            *sums.entry(at).or_default() += weight;
        }
        let all: f64 = sums.values().sum();
        Arc::new(Shares {
            parts: sums.into_iter().map(|(at, of)| (at, of / all)).collect(),
            called: called.to_vec(),
        })
    }

    /// Those of a kernel that many texels go through. What gives the same for all of them the CPU computes only once.
    fn of_a_kernel(kernel: &Kernel, origins: &Origins, on_a_device: bool) -> Arc<Shares> {
        let mut is_the_same: Vec<bool> = Vec::with_capacity(kernel.steps().len());
        for step in kernel.steps() {
            let of_a_texel = matches!(
                step,
                Step::Texel(_)
                    | Step::Read(_)
                    | Step::Place(..)
                    | Step::Loop(_)
                    | Step::State(..)
                    | Step::While(..)
                    | Step::Next(..)
                    | Step::After(..)
            );
            let takes = step.takes();
            let is_so = !of_a_texel && takes.iter().all(|&(step, _)| is_the_same[step]);
            is_the_same.push(is_so);
        }
        let steps = kernel.steps().iter().zip(&origins.of).zip(is_the_same);
        let steps = steps.map(|((step, of), is_the_same)| {
            let is_done_once = is_the_same && !on_a_device;
            let times = if is_done_once { 0 } else { of.times };
            (of.at, weight(step) * f64::from(times))
        });
        Shares::of(steps, &origins.called)
    }
}

/// How long a step takes beside others.
fn weight(step: &Step) -> f64 {
    match step {
        Step::Literal(_)
        | Step::Outside(_)
        | Step::Side(..)
        | Step::With(..)
        | Step::Mark
        | Step::Give(..)
        | Step::Loop(_)
        | Step::State(..)
        | Step::After(..) => 0.0,
        Step::Read(_) => READING,
        Step::Call(Op::Library(head), _) if head.is_rounded_once() => ROUNDED_ONCE,
        _ => 1.0,
    }
}

/// From which node each step of a list of small ones comes ([`super::samples::Way`]).
pub(super) struct OfSmall {
    /// For each place of the row the node whose number it holds.
    places: Vec<(u32, u32)>,
    called: Vec<Option<At>>,
    /// The shares where each step is made once.
    known: OnceLock<Vec<((u32, u32), f64)>>,
}

impl OfSmall {
    /// Those of a kernel whose steps lie at these places of a row of so many.
    pub(super) fn of(origins: &Origins, places: &[alone::Place], row: usize) -> OfSmall {
        let mut of_a_place = vec![NOWHERE; row];
        // What two steps share belongs to the first one.
        for (origin, &(place, ..)) in origins.of.iter().zip(places).rev() {
            if place != 0 {
                of_a_place[place as usize] = origin.at;
            }
        }
        OfSmall {
            places: of_a_place,
            called: origins.called.clone(),
            known: OnceLock::new(),
        }
    }

    /// What part of these steps comes from which node, where each was made so often.
    fn shares(&self, steps: &[Small], times: Option<&[u32]>) -> Arc<Shares> {
        let of_all = |times: &dyn Fn(usize) -> f64| {
            let mut sums: Vec<((u32, u32), f64)> = Vec::new();
            let mut last = NOWHERE;
            for (k, step) in steps.iter().enumerate() {
                let is_a_jump = matches!(step.code, Code::Unless | Code::Begins | Code::Back);
                let at = self.places.get(step.to as usize).filter(|_| !is_a_jump);
                // What belongs to no node goes to the one that stands before it.
                let at = *at.filter(|at| **at != NOWHERE).unwrap_or(&last);
                let weight = match step.code.is_rounded_once() {
                    true => ROUNDED_ONCE,
                    false => 1.0,
                };
                let weight = weight * times(k);
                match sums.last_mut().filter(|(of, _)| *of == at) {
                    Some((_, sum)) => *sum += weight,
                    None => sums.push((at, weight)),
                }
                last = at;
            }
            sums
        };
        let parts = match times {
            Some(times) => of_all(&|k| f64::from(times[k])),
            None => self.known.get_or_init(|| of_all(&|_| 1.0)).clone(),
        };
        Shares::of(parts.into_iter(), &self.called)
    }
}

/// What a tick has cost so far.
struct Now {
    /// The expression that is computed, since when, and what the device had done by then.
    at: Option<Key>,
    since: Instant,
    meter: Meter,
    begun: Instant,
    /// What the device had done before the tick.
    first: Meter,
    /// How long it has been occupied with measuring.
    apart: Duration,
    /// How long each expression took, in nanoseconds, as often as the walk came to it, and what the device did for it.
    took: Vec<(Key, u32)>,
    moved: Vec<(Key, Meter)>,
    /// How many bytes a value has.
    given: Vec<(Key, u64)>,
    /// The kernels: for which expression, for how long, and who shares that.
    kernels: Vec<(Base, u32, Arc<Shares>)>,
    /// The passes of the device, each by its number, and for which expression.
    passes: Vec<(u64, Base, Option<Arc<Shares>>)>,
    /// What each instance was made for.
    made: HashMap<usize, Key, Quick>,
}

/// Where a kernel is computed.
#[derive(Clone, Copy, Debug)]
pub(super) enum Base {
    /// It computes the expressions of the island itself.
    Island,
    /// It computes for this expression.
    At(Key),
}

/// Which part of something belongs to which expression, by the calls that led there.
struct Parts {
    of: Vec<((u32, u32), f64)>,
    /// For which expression all of it was, where the parts of several are an estimate.
    all_for: Option<(u32, u32)>,
}

impl Parts {
    /// What each expression has of so much, and how much of that is an estimate, with what makes one of the parts together
    /// none ([`Spent::guessed`]). Where so much is itself a part of something, all of it is one.
    fn shares(&self, much: f64, is_a_part: bool) -> impl Iterator<Item = ((u32, u32), f64, f64)> {
        let is_a_guess = self.of.len() > 1 || is_a_part;
        let parts = self.of.iter().map(move |&(at, part)| {
            let has = part * much;
            (at, has, if is_a_guess { has } else { 0.0 })
        });
        let all = self.all_for.filter(|_| is_a_guess && !is_a_part);
        parts.chain(all.map(|at| (at, 0.0, -much)))
    }
}

/// Passes of a tick of which the device has not said yet how long they took.
struct Waiting {
    /// For each its number, and which part of it is whose.
    passes: Vec<(u64, Parts)>,
    /// What came by now.
    took: Vec<((u32, u32), f64, f64)>,
    all: f64,
    /// For how many units of show time it computed, and since how many ticks it waits.
    covers: i128,
    age: u32,
}

/// What the expressions of an island cost, as long as someone asks.
pub(crate) struct Costs {
    now: RefCell<Now>,
    sums: RefCell<Sums>,
    /// The number of the passes that belong to no expression.
    beside: Cell<Option<u64>>,
    /// Whether the ticks that come are measured, and how many were since that began.
    is_on: Cell<bool>,
    measured: Cell<u32>,
}

#[derive(Default)]
struct Sums {
    chains: Chains,
    /// Of each expression, by the calls that led there, what it cost.
    of: HashMap<(u32, u32), Spent, Quick>,
    /// How much show time those ticks computed, how many they were, how long they took, and the longest of them.
    covers: f64,
    ticks: f64,
    took: f64,
    longest: f64,
    longest_before: f64,
    /// How long the CPU has waited for the device in them, how long that computed, and what went to and fro.
    waited: f64,
    took_there: f64,
    up: f64,
    down: f64,
    /// The show time for which it is known what the device needed.
    covers_there: f64,
    waiting: VecDeque<Waiting>,
    /// The passes of which the device has said it, each with the number of ticks for which it stays here: where something reads only in
    /// the next tick what one gives, the device can compute it only then.
    said: Vec<(u64, Parts, u32)>,
}

/// How long it takes to read the clock. That is found out only once, so what else the computer does meanwhile must not count:
/// of several times the shortest does.
fn a_look_at_the_clock() -> Duration {
    static KNOWN: OnceLock<Duration> = OnceLock::new();
    *KNOWN.get_or_init(|| {
        let times = (0..20).map(|_| {
            let since = Instant::now();
            for _ in 0..100 {
                std::hint::black_box(Instant::now());
            }
            since.elapsed()
        });
        times.min().unwrap_or_default() / 100
    })
}

/// The next number of a pass, for all that measure in this process: one device computes for several of them.
fn next_number() -> u64 {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    NEXT.fetch_add(1, Ordering::Relaxed)
}

impl Costs {
    pub(crate) fn new() -> Costs {
        let now = Instant::now();
        Costs {
            now: RefCell::new(Now {
                at: None,
                since: now,
                meter: Meter::default(),
                begun: now,
                first: Meter::default(),
                apart: Duration::ZERO,
                took: Vec::new(),
                moved: Vec::new(),
                given: Vec::new(),
                kernels: Vec::new(),
                passes: Vec::new(),
                made: HashMap::default(),
            }),
            sums: RefCell::default(),
            beside: Cell::new(None),
            is_on: Cell::new(false),
            measured: Cell::new(0),
        }
    }

    /// For the next tick alone.
    pub(crate) fn of_one_tick() -> Costs {
        let costs = Costs::new();
        costs.measures(true);
        costs
    }

    /// The expression that has taken most of the time so far, without what it consists of, and how long. What a device
    /// computes says itself only some ticks later, and counts as far as the CPU has waited for it.
    pub(crate) fn dearest(&self) -> Option<(usize, Duration)> {
        let sums = self.sums.borrow();
        let mut of_each: HashMap<u32, f64, Quick> = HashMap::default();
        for (&(_, node), of) in &sums.of {
            *of_each.entry(node).or_default() += of.cpu + of.waits;
        }
        let most = of_each
            .into_iter()
            .max_by(|a, b| a.1.total_cmp(&b.1).then(b.0.cmp(&a.0)));
        most.map(|(node, took)| (node as usize, Duration::from_nanos(took as u64)))
    }

    /// Whether the next tick is measured.
    pub(crate) fn is_on(&self) -> bool {
        self.is_on.get()
    }

    /// The ticks from now on are measured, or not.
    pub(crate) fn measures(&self, is_on: bool) {
        self.is_on.set(is_on);
        self.measured.set(0);
    }

    /// Whether it has measured a tick since it was told to.
    pub(crate) fn has_measured(&self) -> bool {
        self.measured.get() > 0
    }

    pub(crate) fn begins(&self, by: &mut By<'_>) {
        a_look_at_the_clock();
        // What the device does beside the kernels counts, too.
        self.beside.set(by.tells_time().then(next_number));
        self.goes_on_beside(by);
        let mut now = self.now.borrow_mut();
        now.took.clear();
        now.moved.clear();
        now.given.clear();
        now.kernels.clear();
        now.passes.clear();
        now.made.clear();
        now.meter = by.meter();
        now.first = now.meter;
        now.at = None;
        now.apart = Duration::ZERO;
        now.begun = Instant::now();
        now.since = now.begun;
    }

    /// The next passes of the device belong to no expression.
    pub(super) fn goes_on_beside(&self, by: &By<'_>) {
        if by.is_a_device() {
            by.device().times(self.beside.get());
        }
    }

    /// From now on this expression is computed; gives the one before.
    pub(super) fn turns_to(&self, at: Option<Key>, by: &By<'_>) -> Option<Key> {
        let mut now = self.now.borrow_mut();
        let before = now.at;
        if before != at {
            now.charges(by);
            now.at = at;
        }
        before
    }

    /// Computes a kernel and divides the time that this took.
    fn kernel<T>(
        &self,
        base: Base,
        by: &By<'_>,
        computes: impl FnOnce() -> T,
        shares: impl FnOnce(&T) -> Arc<Shares>,
    ) -> T {
        self.now.borrow_mut().charges(by);
        let since = Instant::now();
        let given = computes();
        let until = Instant::now();
        let shares = shares(&given);
        let mut now = self.now.borrow_mut();
        now.kernels.push((base, nanoseconds(until - since), shares));
        now.since = Instant::now();
        let apart = now.since - until;
        now.apart += apart;
        given
    }

    /// The tick is over, which computed for so many units of show time.
    pub(crate) fn ends(&self, by: &By<'_>, covers: i128) {
        if by.is_a_device() {
            by.device().times(None);
        }
        let now = &mut *self.now.borrow_mut();
        now.charges(by);
        let took = (now.since - now.begun).saturating_sub(now.apart);
        let looks = a_look_at_the_clock() * now.took.len() as u32;
        let took = took.saturating_sub(looks).as_nanos() as f64;
        self.measured.set(self.measured.get() + 1);
        self.sums
            .borrow_mut()
            .takes(now, covers, (took, self.beside.get()));
    }

    /// What a device has said of its passes since the last time.
    pub(crate) fn hears(&self, timed: &[Timed]) {
        self.sums.borrow_mut().hears(timed);
    }

    /// All that is known by now, with the name of the island. What came before counts half from then on.
    pub(crate) fn told(&self, name: &str, every: i128) -> Option<OfAnIsland> {
        let mut sums = self.sums.borrow_mut();
        (sums.covers > 0.0).then(|| sums.told(name, every))
    }
}

fn nanoseconds(of: Duration) -> u32 {
    u32::try_from(of.as_nanos()).unwrap_or(u32::MAX)
}

impl Now {
    /// The time since the last look at the clock goes to the expression that was computed.
    fn charges(&mut self, by: &By<'_>) {
        let until = Instant::now();
        let took = until - self.since;
        self.since = until;
        let Some(at) = self.at else {
            if by.is_a_device() {
                self.meter = by.meter();
            }
            return;
        };
        let took = took.saturating_sub(a_look_at_the_clock());
        self.took.push((at, nanoseconds(took)));
        if by.is_a_device() {
            let meter = by.meter();
            let more = meter.since(&self.meter);
            if more != Meter::default() {
                self.moved.push((at, more));
            }
            self.meter = meter;
        }
    }

    /// The calls that led to an instance, by the number of their chain.
    fn chain(
        &self,
        instance: usize,
        known: &mut HashMap<usize, u32, Quick>,
        chains: &mut Chains,
    ) -> u32 {
        let (mut at, mut way) = (instance, Vec::new());
        let mut chain = loop {
            if at == TOP {
                break 0;
            }
            if let Some(&chain) = known.get(&at) {
                break chain;
            }
            let Some(&(around, node)) = self.made.get(&at) else {
                break 0;
            };
            way.push((at, node));
            at = around;
        };
        for (instance, node) in way.into_iter().rev() {
            chain = chains.with(chain, node as u32);
            known.insert(instance, chain);
        }
        chain
    }
}

impl Sums {
    fn takes(&mut self, now: &Now, covers: i128, (took, beside): (f64, Option<u64>)) {
        if self.of.len() > MOST {
            *self = Sums::default();
        }
        let mut known = HashMap::default();
        let Sums { chains, of, .. } = self;
        let mut last = (usize::MAX, 0);
        let mut place = |(instance, node): Key, chains: &mut Chains| {
            if last.0 != instance {
                last = (instance, now.chain(instance, &mut known, chains));
            }
            (last.1, node as u32)
        };
        for &(at, took) in &now.took {
            of.entry(place(at, chains)).or_default().cpu += f64::from(took);
        }
        for (at, meter) in &now.moved {
            let of = of.entry(place(*at, chains)).or_default();
            let waited = meter.waited.as_nanos() as f64;
            of.waits += waited;
            of.cpu = (of.cpu - waited).max(0.0);
            of.up += meter.up as f64;
            of.down += meter.down as f64;
        }
        for &(at, bytes) in &now.given {
            of.entry(place(at, chains)).or_default().gives += bytes as f64;
        }
        // Whose part of a kernel is whose, by the calls that led to its bodies.
        let mut whose = |base: Base, shares: Option<&Shares>, chains: &mut Chains| {
            let (chain, at) = match base {
                Base::Island => (0, None),
                Base::At(at) => {
                    let at = place(at, chains);
                    (chains.with(at.0, at.1), Some(at))
                }
            };
            let Some(shares) = shares.filter(|of| !of.parts.is_empty()) else {
                return Parts {
                    of: Vec::from_iter(at.map(|at| (at, 1.0))),
                    all_for: None,
                };
            };
            let mut bodies: Vec<u32> = Vec::with_capacity(shares.called.len());
            for called in &shares.called {
                let chain = match called {
                    Some((body, node)) => chains.with(bodies[*body], *node as u32),
                    None => chain,
                };
                bodies.push(chain);
            }
            let parts = shares.parts.iter();
            let parts = parts.map(|&((body, node), part)| ((bodies[body as usize], node), part));
            Parts {
                of: parts.collect(),
                all_for: at,
            }
        };
        for (base, took, shares) in &now.kernels {
            let whose = whose(*base, Some(shares), chains);
            for (at, has, guessed) in whose.shares(f64::from(*took), false) {
                let of = of.entry(at).or_default();
                of.cpu += has;
                of.guessed += guessed;
            }
        }
        let passes = now.passes.iter();
        let passes =
            passes.map(|(number, base, shares)| (*number, whose(*base, shares.as_deref(), chains)));
        let of_none = |number| {
            let of = Vec::new();
            (number, Parts { of, all_for: None })
        };
        let passes = passes.chain(beside.map(of_none));
        let passes: Vec<_> = passes.collect();
        self.covers += covers as f64;
        self.ticks += 1.0;
        self.took += took;
        let all = now.meter.since(&now.first);
        self.waited += all.waited.as_nanos() as f64;
        self.up += all.up as f64;
        self.down += all.down as f64;
        self.longest = self.longest.max(took);
        self.said.retain_mut(|(.., known)| {
            *known -= 1;
            *known > 0
        });
        self.waiting.iter_mut().for_each(|of| of.age += 1);
        self.waiting.retain(|of| of.age < PATIENCE);
        match passes.is_empty() {
            true => self.covers_there += covers as f64,
            false if self.waiting.len() < MOST_WAITING => self.waiting.push_back(Waiting {
                passes,
                took: Vec::new(),
                all: 0.0,
                covers,
                age: 0,
            }),
            false => {}
        }
    }

    fn hears(&mut self, timed: &[Timed]) {
        for of in timed {
            let took = of.took.as_nanos() as f64;
            let is_it = |number: u64| number == of.number;
            let waiting = self.waiting.iter_mut().find_map(|waiting| {
                let place = waiting
                    .passes
                    .iter()
                    .position(|(number, _)| is_it(*number))?;
                Some((waiting, place))
            });
            if let Some((waiting, place)) = waiting {
                let (number, whose) = waiting.passes.swap_remove(place);
                waiting.all += took;
                waiting.took.extend(whose.shares(took, of.is_a_part));
                self.said.push((number, whose, KNOWN_FOR));
            } else if let Some((_, whose, _)) = self.said.iter().find(|said| is_it(said.0)) {
                self.took_there += took;
                for (at, took, guessed) in whose.shares(took, of.is_a_part) {
                    let of = self.of.entry(at).or_default();
                    of.gpu += took;
                    of.guessed_there += guessed;
                }
            }
        }
        // Only of a tick of which all is known one can say how long it took.
        while let Some(done) = self.waiting.pop_front_if(|of| of.passes.is_empty()) {
            self.covers_there += done.covers as f64;
            self.took_there += done.all;
            for (at, took, guessed) in done.took {
                let of = self.of.entry(at).or_default();
                of.gpu += took;
                of.guessed_there += guessed;
            }
        }
    }

    fn told(&mut self, name: &str, every: i128) -> OfAnIsland {
        let known = self.of.iter();
        let told = OfAnIsland {
            name: name.to_string(),
            every: every as f64,
            covers: self.covers,
            covers_there: self.covers_there,
            ticks: self.ticks,
            took: self.took,
            longest: self.longest.max(self.longest_before),
            waited: self.waited,
            took_there: self.took_there,
            up: self.up,
            down: self.down,
            chains: self.chains.clone(),
            of: known
                .map(|(&(chain, node), &of)| (chain, node, of))
                .collect(),
        };
        for of in self.of.values_mut() {
            of.halves();
        }
        self.of.retain(|_, of| !of.is_nothing());
        for of in [
            &mut self.covers,
            &mut self.covers_there,
            &mut self.ticks,
            &mut self.took,
            &mut self.waited,
            &mut self.took_there,
            &mut self.up,
            &mut self.down,
        ] {
            *of /= 2.0;
        }
        self.longest_before = std::mem::take(&mut self.longest);
        told
    }
}

/// How many bytes these numbers have.
fn bytes(of: &Data) -> u64 {
    let mut all = 0_u64;
    let mut todo = vec![of];
    let mut seen = HashSet::new();
    while let Some(of) = todo.pop() {
        all += match of {
            Data::Int(of) => 4 * of.len() as u64,
            Data::Float(of) => 4 * of.len() as u64,
            Data::Bool(of) => of.len() as u64,
            Data::Away(of) => 4 * of.there().len() as u64,
            Data::Record(record) => {
                todo.extend(of.fields());
                let _ = record;
                0
            }
            Data::Case(of) => {
                todo.extend(of.payloads().iter().flat_map(|(_, of)| of));
                4 * of.numbers().len() as u64
            }
            Data::List(of) => {
                todo.push(&of.of);
                0
            }
            Data::Pool(of) => {
                todo.push(&of.values.of);
                0
            }
            Data::Score(of) => {
                todo.extend(of.iter().flat_map(|score| score.pieces()));
                0
            }
            Data::Raster(of) => {
                // Lanes can share the texels.
                let texels = of.iter().map(|of| of.texels());
                todo.extend(texels.filter(|of| seen.insert(std::ptr::from_ref::<Data>(of))));
                0
            }
            _ => 0,
        };
    }
    all
}

impl Walk<'_, '_, '_> {
    /// The walk turns to this expression, or to none.
    #[inline]
    pub(super) fn turns_to(&self, at: Option<Key>) -> Option<Key> {
        self.turn.costs?.turns_to(at, &self.turn.by)
    }

    /// This instance was made for what stands there.
    pub(super) fn costs_for(&self, instance: usize, at: Key) {
        if let Some(costs) = self.turn.costs {
            costs.now.borrow_mut().made.insert(instance, at);
        }
    }

    /// This expression gives this.
    #[inline]
    pub(super) fn flows(&self, at: Key, data: &Data) {
        if let Some(costs) = self.turn.costs {
            let bytes = bytes(data);
            // Of what a few numbers have nobody asks.
            if bytes > 256 {
                costs.now.borrow_mut().given.push((at, bytes));
            }
        }
    }

    /// Computes this kernel for the expression at which the walk is.
    pub(super) fn costs_of_a_kernel<T>(&self, ready: &Ready, computes: impl FnOnce() -> T) -> T {
        let Some(costs) = self.turn.costs else {
            return computes();
        };
        let Some(at) = costs.now.borrow().at else {
            return computes();
        };
        let shares = |_: &T| Shares::of_a_kernel(&ready.kernel, &ready.origins, false);
        costs.kernel(Base::At(at), &self.turn.by, computes, shares)
    }

    /// The number of the next pass on the device, which computes this kernel, or draws, for the expression at which the
    /// walk is; none where nobody asks how long it takes.
    pub(super) fn costs_a_pass(&self, ready: Option<&Ready>) -> Option<u64> {
        let costs = self.turn.costs.filter(|_| self.turn.by.tells_time())?;
        let mut now = costs.now.borrow_mut();
        let at = now.at?;
        now.charges(&self.turn.by);
        let number = next_number();
        let shares = ready.map(|of| Shares::of_a_kernel(&of.kernel, &of.origins, true));
        now.passes.push((number, Base::At(at), shares));
        // That took time only because someone asks.
        let until = Instant::now();
        let apart = until - now.since;
        now.apart += apart;
        now.since = until;
        Some(number)
    }
}

/// Goes through these steps of an island by `computes`, whose numbers lie in the row, and divides the time. `read` gives
/// what a step reads of a source.
pub(super) fn of_small<T>(
    costs: Option<&Costs>,
    by: &By<'_>,
    (steps, of, has_loops): (&[Small], &OfSmall, bool),
    read: impl Fn(&Small, &[[u32; 1]]) -> u32,
    row: &mut Vec<u32>,
    computes: impl FnOnce(&mut Vec<u32>) -> T,
) -> T {
    let Some(costs) = costs else {
        return computes(row);
    };
    let computes = move || (computes(row), row);
    // Loops are counted from where these steps have left the row: with what the last sample was given they go as they went.
    let shares = |(_, row): &(T, &mut Vec<u32>)| {
        let mut row = has_loops.then(|| Vec::clone(row));
        let times = row.as_mut();
        let times = times.map(|row| alone::counted(steps, row, MOST_IN_LOOPS, read));
        of.shares(steps, times.as_deref())
    };
    costs.kernel(Base::Island, by, computes, shares).0
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What a device computes for a number later than for the others of its tick belongs to the same expression, for some ticks. A part
    /// of what several share is an estimate, as a whole, too.
    #[test]
    fn what_comes_later_belongs_to_the_same() {
        let (at, costs) = ((0, 3), Costs::new());
        let mut sums = Sums::default();
        let timed = |nanos, is_a_part| Timed {
            number: 7,
            took: Duration::from_nanos(nanos),
            is_a_part,
        };
        let of = Vec::from([(at, 1.0)]);
        sums.waiting.push_back(Waiting {
            passes: vec![(
                7,
                Parts {
                    of,
                    all_for: Some(at),
                },
            )],
            took: Vec::new(),
            all: 0.0,
            covers: 1,
            age: 0,
        });
        sums.hears(&[timed(0, false)]);
        assert_eq!((sums.took_there, sums.covers_there), (0.0, 1.0));
        sums.hears(&[timed(200, false)]);
        let said = |sums: &Sums| (sums.of[&at].gpu, sums.of[&at].guessed_there);
        assert_eq!((sums.took_there, said(&sums)), (200.0, (200.0, 0.0)));
        sums.hears(&[timed(100, true)]);
        assert_eq!((sums.took_there, said(&sums)), (300.0, (300.0, 100.0)));
        for _ in 0..KNOWN_FOR {
            sums.takes(&costs.now.borrow(), 1, (0.0, None));
        }
        sums.hears(&[timed(100, false)]);
        assert_eq!(sums.took_there, 300.0);
        assert!(sums.said.is_empty());
    }
}
