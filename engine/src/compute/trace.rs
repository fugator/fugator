//! A kernel computed on the CPU, step by step: what a device is compared with.

use std::collections::BTreeMap;
use std::ops::Range;

use super::library::noises;
use super::lifted::same_lanes;
use super::operators::apply;
use super::raster::{field_of_a_place, place};
use super::reading::read_of;
use crate::Texels;
use crate::column::{Column, Data, Extent, TexelPlace};
use crate::half::half;
use crate::identity::Hash;
use crate::kernel::{Chosen, Given, Kernel, Loop, Near, Outside, Read, Scalar, Slice, Step};
use crate::library::Head;
use crate::op::Op;
use crate::reading;
use crate::row::Row;

/// What the CPU gives in some texels, and what each of them meets on the way there.
#[derive(Clone, Debug)]
pub struct Traced {
    /// The values of these texels and what the kernel says of all of them together, as a
    /// [`crate::kernel::Device`] gives it.
    pub given: Given,
    /// For each of them whether a `Float` that it needs is a subnormal number.
    pub subnormal: Vec<bool>,
}

/// The values that are guesses, and what is asked of a kernel with them.
#[derive(Clone, Copy, Default)]
pub(crate) struct Guesses<'k> {
    /// Their marks.
    pub(crate) marks: &'k [usize],
    /// Whether to end with the first round of a loop in which a texel surely needs something: no one asks then
    /// for all it needs, nor for what the texels give.
    pub(crate) briefly: bool,
}

const ON_THE_CPU: &str = "whoever computes on the CPU gives texels that lie there";

/// A loop in which some lanes make a round.
struct Open {
    of: Loop,
    /// The values of its states in this round.
    states: Vec<Column>,
    /// The lanes that have not left it.
    running: Vec<bool>,
    /// The lanes in which no guess has said so far whether they stay.
    sure: Vec<bool>,
    /// For each state in which lanes it is a guess.
    guessed: Vec<Lanes>,
    /// The lanes that have met a subnormal number.
    subnormal: Vec<bool>,
    /// For each step before the loop that a round reads, the lanes in which one has needed it.
    outer: BTreeMap<usize, Vec<bool>>,
}

/// Some lanes; none at all where nothing is there.
type Lanes = Option<Vec<bool>>;

/// A kernel that is computed in some lanes.
struct Trace<'k> {
    kernel: &'k Kernel,
    /// What computes the functions that it does not round exactly.
    near: Option<Near>,
    lanes: usize,
    loops: Vec<Loop>,
    /// The marks of values that are guesses.
    guesses: &'k [usize],
    /// For each step its last value.
    columns: Vec<Option<Column>>,
    /// For each step in which lanes that hangs on a guess.
    guessed: Vec<Lanes>,
    /// The loops around the step that is computed.
    open: Vec<Open>,
    /// The others, once they have ended, by the number of their [`Step::Loop`].
    ended: BTreeMap<usize, Open>,
}

impl Kernel {
    /// Computes these texels of a raster of this size on the CPU, by their numbers along the rows and
    /// then the layers (RASTER-10): what a device has to give, and what it meets on the way there.
    pub fn trace(&self, sides: &[u32], outside: Outside<'_>, texels: Range<usize>) -> Traced {
        let all = self.traced(Guesses::default(), sides, outside, texels, None, |_| true);
        all.expect("nothing ends it before")
    }

    /// The same with the functions of a device, which only comes near to what the CPU gives (AN-03): where it
    /// rounds every other step as the CPU, what it gives has these bits.
    pub fn trace_near(
        &self,
        sides: &[u32],
        outside: Outside<'_>,
        texels: Range<usize>,
        near: Near,
    ) -> Traced {
        let guesses = Guesses::default();
        let all = self.traced(guesses, sides, outside, texels, Some(near), |_| true);
        all.expect("nothing ends it before")
    }

    /// Whether a step calls such a function.
    pub fn calls_near(&self) -> bool {
        let mut steps = self.steps().iter();
        steps.any(|step| matches!(step, Step::Call(Op::Library(head), _) if head.is_rounded_once()))
    }

    /// Whether a step gives a quotient or a root, which WGSL lets be off by a few last digits. That of two `Int` counts too, as
    /// the step does not say of what it is.
    pub(crate) fn divides(&self) -> bool {
        let mut steps = self.steps().iter();
        steps.any(|step| matches!(step, Step::Call(Op::Divide | Op::Library(Head::Sqrt), _)))
    }

    /// The same as [`Kernel::trace`] where some values are guesses. What a texel only seems to need, since a guess
    /// decides it, it says nothing of. A texel that seems to need something needs one of the guesses for sure.
    ///
    /// Once in each round it says how many steps it has made since then, and where `make` does not let it go
    /// on, it gives nothing.
    pub(crate) fn trace_with(
        &self,
        guesses: Guesses<'_>,
        sides: &[u32],
        outside: Outside<'_>,
        texels: Range<usize>,
        make: impl FnMut(u64) -> bool,
    ) -> Option<Traced> {
        self.traced(guesses, sides, outside, texels, None, make)
    }

    fn traced(
        &self,
        guesses: Guesses<'_>,
        sides: &[u32],
        outside: Outside<'_>,
        texels: Range<usize>,
        near: Option<Near>,
        mut make: impl FnMut(u64) -> bool,
    ) -> Option<Traced> {
        let size = Extent::of(sides);
        let lanes = texels.len();
        let places = texels.clone().map(|texel| place(size, texel));
        let places: Vec<TexelPlace> = places.collect();
        let mut trace = Trace {
            kernel: self,
            near,
            lanes,
            loops: self.loops(),
            guesses: guesses.marks,
            columns: vec![None; self.steps().len()],
            guessed: vec![None; self.steps().len()],
            open: Vec::new(),
            ended: BTreeMap::new(),
        };
        let always = match guesses.briefly {
            true => self.always_needed(outside.values),
            false => Vec::new(),
        };
        let mut looked_at = 0;
        let (mut at, mut made) = (0, 0);
        while let Some(step) = self.steps().get(at) {
            made += 1;
            let next = trace.go(at, step);
            if let Some(next) = next {
                if let Step::Next(begin, _) = step {
                    if !make(std::mem::take(&mut made)) {
                        return None;
                    }
                    if always.get(*begin) == Some(&true)
                        && let Some(traced) = trace.surely_needs(&mut looked_at)
                    {
                        return Some(traced);
                    }
                }
                at = next;
                continue;
            }
            let value = trace.value(step, outside, &texels, &places);
            trace.columns[at] = Some(value);
            trace.guessed[at] = trace.guessed_at(at, step);
            at += 1;
        }
        if !make(made) {
            return None;
        }
        let (steps, notes) = self.gives();
        let (subnormal, marks) = trace.met(0, steps, &vec![true; lanes]);
        let given = steps.iter().map(|&k| trace.column(k).data.clone());
        let mut texels: Vec<Texels> = given.map(texels_of).collect();
        for note in notes {
            let nowhere = || vec![false; lanes];
            let needed = marks.get(&note.mark).cloned();
            let needed = needed.unwrap_or_else(nowhere);
            let given = note.gives.iter().map(|&k| trace.column(k).data.clone());
            let given = given.map(|data| only_where(data, &needed));
            let given: Vec<Texels> = given.map(texels_of).collect();
            texels.push(Texels::Bool(needed));
            texels.extend(given);
        }
        let needed = |mark| marks.get(mark).is_some_and(|needed| needed.contains(&true));
        let needed = self.asks().iter().map(needed).collect();
        Some(Traced {
            given: Given { texels, needed },
            subnormal,
        })
    }
}

impl Trace<'_> {
    fn column(&self, step: usize) -> &Column {
        self.columns[step].as_ref().expect("it is computed")
    }

    /// What the lanes need by now, if they surely need a guess in the rounds of a loop that all of them need. It has
    /// looked at so many needs already.
    fn surely_needs(&self, looked_at: &mut usize) -> Option<Traced> {
        let [open] = &self.open[..] else {
            return None;
        };
        let needs = open.outer.values().flatten().filter(|&&on| on).count();
        let mut subnormal = open.subnormal.clone();
        if std::mem::replace(looked_at, needs) == needs {
            return None;
        }
        let mut marks: Vec<bool> = vec![false; self.kernel.asks().len()];
        for (&step, on) in &open.outer {
            let (before, needed) = self.met(0, &[step], on);
            or(&mut subnormal, both(&before, on));
            for (all, mark) in marks.iter_mut().zip(self.kernel.asks()) {
                *all |= needed
                    .get(mark)
                    .is_some_and(|needed| needed.contains(&true));
            }
        }
        marks.contains(&true).then(|| Traced {
            given: Given {
                texels: Vec::new(),
                needed: marks,
            },
            subnormal,
        })
    }

    /// The lanes in which the value of this step hangs on a guess.
    fn guessed_at(&self, at: usize, step: &Step) -> Lanes {
        match step {
            _ if self.guesses.is_empty() => None,
            Step::Mark => self.guesses.contains(&at).then(|| vec![true; self.lanes]),
            Step::State(_, k) => {
                let open = self.open.last().expect("it stands in its loop");
                open.guessed[*k].clone()
            }
            Step::After(begin, k) => self.ended[begin].guessed[*k].clone(),
            _ => {
                let mut guessed: Lanes = None;
                for (of, under) in step.takes() {
                    let Some(of) = &self.guessed[of] else {
                        continue;
                    };
                    let all = guessed.get_or_insert_with(|| vec![false; self.lanes]);
                    match under {
                        None => or(all, of.iter().copied()),
                        Some((condition, holding)) => {
                            let under = holds(self.column(condition)).iter();
                            or(
                                all,
                                of.iter()
                                    .zip(under)
                                    .map(|(&of, &holds)| of && holds == holding),
                            );
                        }
                    }
                }
                guessed
            }
        }
    }

    /// Goes through a step that gives no value: which one is next; none for any other step.
    fn go(&mut self, at: usize, step: &Step) -> Option<usize> {
        match step {
            Step::Loop(first) => {
                let mut loops = self.loops.iter();
                let of = *loops.find(|of| of.begin == at).expect("it ends");
                let states = first.iter().map(|&k| self.column(k).clone());
                let states = states.collect();
                self.open.push(Open {
                    of,
                    states,
                    running: vec![true; self.lanes],
                    sure: vec![true; self.lanes],
                    guessed: first.iter().map(|&k| self.guessed[k].clone()).collect(),
                    subnormal: vec![false; self.lanes],
                    outer: BTreeMap::new(),
                });
                Some(at + 1)
            }
            Step::While(_, condition) => {
                self.met_in_the_loop(&[*condition]);
                let holds = holds(self.column(*condition)).to_vec();
                let open = self.open.last_mut().expect("it stands in its loop");
                if let Some(guessed) = &self.guessed[*condition] {
                    let guessed = guessed.iter().zip(&open.running);
                    let sure = open.sure.iter_mut().zip(guessed);
                    sure.for_each(|(sure, (guessed, running))| *sure &= !(guessed & running));
                }
                for (running, holds) in open.running.iter_mut().zip(holds) {
                    *running &= holds;
                }
                if open.running.contains(&true) {
                    return Some(at + 1);
                }
                let mut open = self.open.pop().expect("it is there");
                if open.sure.contains(&false) {
                    for state in &mut open.guessed {
                        let all = state.get_or_insert_with(|| vec![false; self.lanes]);
                        or(all, open.sure.iter().map(|&sure| !sure));
                    }
                }
                let next = open.of.next;
                self.ended.insert(open.of.begin, open);
                Some(next + 1)
            }
            Step::Next(begin, steps) => {
                self.met_in_the_loop(steps);
                let values: Vec<Column> = steps.iter().map(|&k| self.column(k).clone()).collect();
                let on = vec![true; self.lanes];
                let open = self.open.last_mut().expect("it stands in its loop");
                for (state, &value) in open.guessed.iter_mut().zip(steps) {
                    let value = &self.guessed[value];
                    if state.is_none() && value.is_none() {
                        continue;
                    }
                    let nowhere = || vec![false; self.lanes];
                    let value = value.clone().unwrap_or_else(nowhere);
                    let state = state.get_or_insert_with(nowhere);
                    let value = value.iter().zip(&open.running);
                    let state = state.iter_mut().zip(value);
                    state.for_each(|(state, (&value, &on))| {
                        *state = if on { value } else { *state }
                    });
                }
                for (state, value) in open.states.iter_mut().zip(&values) {
                    let kinds = [&*state, value].map(|of| std::mem::discriminant(&of.data));
                    debug_assert_eq!(kinds[0], kinds[1], "a state keeps its type");
                    *state = Column::select(&open.running, Some(value), Some(state), &on);
                }
                Some(begin + 1)
            }
            Step::Give(..) => Some(at + 1),
            _ => None,
        }
    }

    /// The value of any other step.
    fn value(
        &self,
        step: &Step,
        outside: Outside<'_>,
        texels: &Range<usize>,
        places: &[TexelPlace],
    ) -> Column {
        let lanes = self.lanes;
        let all = |value: Scalar| match value {
            Scalar::Int(x) => Data::Int(Row::all(x, lanes)),
            Scalar::Float(x) => Data::Float(Row::all(x, lanes)),
            Scalar::Bool(x) => Data::Bool(Row::all(x, lanes)),
        };
        let on = vec![true; lanes];
        let data = match step {
            Step::Literal(value) => all(*value),
            // Only a note says something of it.
            Step::Mark => all(Scalar::Bool(true)),
            Step::Outside(k) => all(outside.values[*k]),
            Step::Texel(k) => match outside.rasters[*k].texels {
                // One without texels no texel needs.
                Slice::Float([]) => all(Scalar::Float(0.0)),
                Slice::Int(of) => Data::Int(Row::from(&of[texels.clone()])),
                Slice::Float(of) => Data::Float(Row::from(&of[texels.clone()])),
                Slice::Bool(of) => Data::Bool(Row::from(&of[texels.clone()])),
                Slice::There(_) => unreachable!("{ON_THE_CPU}"),
            },
            Step::Side(k, direction, None) => {
                all(Scalar::Float(outside.rasters[*k].sides[*direction] as f32))
            }
            Step::Side(first, direction, chosen) => {
                let side =
                    |lane| outside.rasters[self.raster(*first, *chosen, lane)].sides[*direction];
                Data::Float((0..lanes).map(|lane| side(lane) as f32).collect())
            }
            Step::Read(read) if read.chosen.is_some() => self.of_the_chosen(read, outside, lanes),
            Step::Read(read) => {
                let raster = outside.rasters[read.raster];
                let texel = (0..lanes).map(|lane| self.texel(read, raster.sides, lane));
                let texel: Vec<Option<usize>> = texel.collect();
                match raster.texels {
                    Slice::Int(of) => Data::Int(read_of(of, &texel)),
                    Slice::Float(of) => Data::Float(read_of(of, &texel)),
                    Slice::Bool(of) => Data::Bool(read_of(of, &texel)),
                    Slice::There(_) => unreachable!("{ON_THE_CPU}"),
                }
            }
            Step::Place(field, k) => field_of_a_place(places, *field, *k),
            Step::Call(op, args) => {
                let args: Vec<&Column> = args.iter().map(|&k| self.column(k)).collect();
                match (op, self.near) {
                    (Op::Library(head), Some(near)) if head.is_rounded_once() => {
                        let of = |k: usize| floats(args.get(k).unwrap_or(&args[0]));
                        let both = of(0).iter().zip(of(1));
                        Data::Float(both.map(|(&a, &b)| near(*head, a, b)).collect())
                    }
                    _ => return apply(*op, &args, on.into()),
                }
            }
            Step::Hash(before, value) => {
                let before = hashes(self.column(*before));
                let value = self.column(*value);
                let mixed = before.enumerate().map(|(lane, mut hash)| {
                    hash.value(&value.value(lane));
                    hash.int()
                });
                Data::Int(mixed.collect())
            }
            Step::Noise(at, seed) => {
                let at: Vec<&Column> = at.iter().map(|&k| self.column(k)).collect();
                Data::Float(noises(&at, self.column(*seed)))
            }
            Step::Same(a, b) => {
                let [a, b] = [a, b].map(|&k| &self.column(k).data);
                Data::Bool(same_lanes(a, b, &on))
            }
            Step::HashFloat(of) => Data::Float(hashes(self.column(*of)).map(Hash::float).collect()),
            Step::Half(of) => {
                let of = floats(self.column(*of)).iter();
                Data::Float(of.map(|&x| half(x)).collect())
            }
            Step::If(condition, then, otherwise) => {
                let [then, otherwise] = [then, otherwise].map(|&k| Some(self.column(k)));
                return Column::select(holds(self.column(*condition)), then, otherwise, &on);
            }
            Step::Words(..) => unreachable!("only a sample has a time in words"),
            Step::With(value, _) => return self.column(*value).clone(),
            Step::State(_, k) => {
                return self.open.last().expect("it stands in its loop").states[*k].clone();
            }
            Step::After(begin, k) => return self.ended[begin].states[*k].clone(),
            Step::Loop(_) | Step::While(..) | Step::Next(..) | Step::Give(..) => {
                unreachable!("it gives no value")
            }
        };
        Column::new(data, on)
    }

    /// The number of the raster that this lane reads: this one, or the one of those from it on that it chooses.
    fn raster(&self, first: usize, chosen: Option<Chosen>, lane: usize) -> usize {
        let behind = |of: Chosen| match &self.column(of.place).data {
            Data::Int(places) => of.behind(places[lane]),
            _ => unreachable!("a place is an Int"),
        };
        first + chosen.map_or(0, behind)
    }

    /// What each lane reads of the raster that it chooses.
    fn of_the_chosen(&self, read: &Read, outside: Outside<'_>, lanes: usize) -> Data {
        let texel = |lane| {
            let raster = outside.rasters[self.raster(read.raster, read.chosen, lane)];
            Some((raster.texels, self.texel(read, raster.sides, lane)?))
        };
        let texels = (0..lanes).map(texel);
        // All of them are of the type of the first one.
        match outside.rasters[read.raster].texels {
            Slice::Int(_) => Data::Int(
                texels
                    .map(|of| match of {
                        Some((Slice::Int(of), at)) => of[at],
                        _ => 0,
                    })
                    .collect(),
            ),
            Slice::Float(_) => Data::Float(
                texels
                    .map(|of| match of {
                        Some((Slice::Float(of), at)) => of[at],
                        _ => 0.0,
                    })
                    .collect(),
            ),
            Slice::Bool(_) => Data::Bool(
                texels
                    .map(|of| matches!(of, Some((Slice::Bool(of), at)) if of[at]))
                    .collect(),
            ),
            Slice::There(_) => unreachable!("{ON_THE_CPU}"),
        }
    }

    /// The number of the texel that is read in this lane, none for the neutral value.
    fn texel(&self, read: &Read, sides: &[u32], lane: usize) -> Option<usize> {
        let index = |&(step, next): &(usize, bool)| {
            let index = match &self.column(step).data {
                Data::Int(of) => i64::from(of[lane]),
                Data::Float(of) => reading::index(of[lane]),
                _ => unreachable!("an index is a number"),
            };
            index + i64::from(next)
        };
        reading::texel(read.at.iter().map(index), sides, read.edge)
    }

    /// Adds to the loop around what the lanes that run there meet on the way to these steps, and what
    /// they need from before it.
    fn met_in_the_loop(&mut self, steps: &[usize]) {
        let open = self.open.last().expect("the step stands in its loop");
        let sure = open.running.iter().zip(&open.sure).map(|(a, b)| a & b);
        let (subnormal, outer) = self.met(open.of.begin + 1, steps, &sure.collect::<Vec<bool>>());
        let open = self.open.last_mut().expect("it is there");
        or(&mut open.subnormal, subnormal);
        for (step, needed) in outer {
            let lanes = needed.len();
            let all = open.outer.entry(step).or_insert_with(|| vec![false; lanes]);
            or(all, needed);
        }
    }

    /// What the lanes `on` that need these steps meet on the way to them, from the step `first` on,
    /// and which steps before that and which marks they need.
    fn met(
        &self,
        first: usize,
        steps: &[usize],
        on: &[bool],
    ) -> (Vec<bool>, BTreeMap<usize, Vec<bool>>) {
        let mut subnormal = vec![false; self.lanes];
        let mut needed: BTreeMap<usize, Vec<bool>> = BTreeMap::new();
        let mut outer = BTreeMap::new();
        for &step in steps {
            needed.insert(step, on.to_vec());
        }
        while let Some((step, lanes)) = needed.pop_last() {
            if step < first || matches!(self.kernel.steps()[step], Step::Mark) {
                outer.insert(step, lanes);
                continue;
            }
            let mut need = |of: usize, under: &[bool]| {
                let all = needed.entry(of).or_insert_with(|| vec![false; lanes.len()]);
                or(
                    all,
                    lanes.iter().zip(under).map(|(&on, &under)| on && under),
                );
            };
            match &self.kernel.steps()[step] {
                Step::After(begin, _) => need(self.ended[begin].of.next, &lanes),
                Step::Next(begin, _) => {
                    let ended = &self.ended[begin];
                    or(&mut subnormal, both(&ended.subnormal, &lanes));
                    for (&of, under) in &ended.outer {
                        need(of, under);
                    }
                    need(*begin, &lanes);
                }
                _ => {
                    for (of, under) in self.kernel.steps()[step].takes() {
                        match under {
                            None => need(of, &lanes),
                            Some((condition, holding)) => {
                                let holds = holds(self.column(condition)).iter();
                                let mut under: Vec<bool> =
                                    holds.map(|&holds| holds == holding).collect();
                                without(&mut under, &self.guessed[condition]);
                                need(of, &under);
                            }
                        }
                    }
                }
            }
            if let Some(Data::Float(values)) = self.columns[step].as_ref().map(|of| &of.data) {
                let here = values.iter().zip(&lanes);
                or(&mut subnormal, here.map(|(x, &on)| on && x.is_subnormal()));
            }
        }
        (subnormal, outer)
    }
}

/// The lanes that are among these and those.
fn both<'a>(these: &'a [bool], those: &'a [bool]) -> impl Iterator<Item = bool> + 'a {
    these.iter().zip(those).map(|(&a, &b)| a && b)
}

/// Takes these lanes away.
fn without(all: &mut [bool], less: &Lanes) {
    if let Some(less) = less {
        let all = all.iter_mut().zip(less);
        all.for_each(|(all, less)| *all &= !less);
    }
}

fn or(all: &mut [bool], more: impl IntoIterator<Item = bool>) {
    for (all, more) in all.iter_mut().zip(more) {
        *all |= more;
    }
}

/// The values of a step as the texels of a raster.
fn texels_of(data: Data) -> Texels {
    match data {
        Data::Int(values) => Texels::Int(values.into()),
        Data::Float(values) => Texels::Float(values.into()),
        Data::Bool(values) => Texels::Bool(values.into()),
        _ => unreachable!("a step gives a number or a Bool"),
    }
}

/// The same, with a 0 or a `false` in the other lanes.
fn only_where(mut data: Data, lanes: &[bool]) -> Data {
    fn clear<T: Default>(values: &mut [T], lanes: &[bool]) {
        for (value, _) in values.iter_mut().zip(lanes).filter(|&(_, &on)| !on) {
            *value = T::default();
        }
    }
    match &mut data {
        Data::Int(values) => clear(values, lanes),
        Data::Float(values) => clear(values, lanes),
        Data::Bool(values) => clear(values, lanes),
        _ => unreachable!("a step gives a number or a Bool"),
    }
    data
}

/// The values of a condition.
fn holds(condition: &Column) -> &[bool] {
    let Data::Bool(holds) = &condition.data else {
        unreachable!("the checker gives a condition the type Bool")
    };
    holds
}

fn floats(of: &Column) -> &[f32] {
    let Data::Float(of) = &of.data else {
        unreachable!("the checker gives it the type Float")
    };
    of
}

/// What `hash` has given so far in each lane.
fn hashes(given: &Column) -> impl Iterator<Item = Hash> {
    let Data::Int(given) = &given.data else {
        unreachable!("a hash is an Int")
    };
    given.iter().map(|&given| Hash::after(given))
}
