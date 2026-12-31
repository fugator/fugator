//! Times (`74-time`): `now`, `tick-dt` and `tick-rate`, `seconds` and `cycle`, and the operators over
//! times.
//!
//! In the body of an `every-when` that runs, `tick-dt` is the time since its last run (EVERY-07):
//! the sum of the `tick-dt` around it at each of its activations since. A run that a swap has brought
//! leaves the sum adding up (EVERY-17).

use super::cells::Key;
use super::instances::Context;
use super::literal::literal;
use super::{Walk, over, put};
use crate::column::{Column, Data, Mask};
use crate::island::{Lapse, SECOND};
use crate::op::Op;
use crate::scope::Role;
use crate::time::{self, Moment, Timed};

impl Walk<'_, '_, '_> {
    /// The innermost `every-when` in whose body a node stands, with its instance: in its own code
    /// (also around a `fn`), or around the call of its operator.
    pub(super) fn slower(&self, instance: usize, node: usize) -> Option<Context> {
        match *self.scoped.slower.get(node)? {
            Some(every) => Some(self.own(instance, every)),
            None => self.frames[&instance].slower().cloned(),
        }
    }

    /// The time that ends with this tick at a node in each lane.
    pub(super) fn lapse(&self, instance: usize, node: usize) -> Vec<Lapse> {
        let mut lapses = match self.slower(instance, node) {
            Some((every, lanes)) => over(&self.lapses[&every], &lanes),
            None => vec![self.turn.lapse(); self.frames[&instance].lanes()],
        };
        if lapses.iter().any(|lapse| lapse.gap() > 0) {
            let begins = self.only_begins((instance, node), lapses.len());
            for (lapse, _) in lapses.iter_mut().zip(begins).filter(|(_, begins)| *begins) {
                *lapse = lapse.of_what_begins();
            }
        }
        lapses
    }

    /// In which of the lanes of its instance this node only begins to compute in this tick, after a pause or for the first
    /// time: a branch around it that does, inside the `every-when` in whose body it stands (LAG-15).
    fn only_begins(&self, (mut here, mut node): Key, lanes: usize) -> Vec<bool> {
        let every = |instance, node| self.slower(instance, node).map(|(every, _)| every);
        let body = every(here, node);
        let mut begins = vec![false; lanes];
        // The lane there for each lane here.
        let mut there: Vec<usize> = (0..lanes).collect();
        loop {
            let frame = &self.frames[&here];
            for of in std::iter::successors(Some(node), |&of| self.tree.around(of))
                .take_while(|&of| frame.holds(of))
            {
                if every(here, of) != body {
                    return begins;
                }
                if let Some(entering) = self.entering.get(&(here, of)) {
                    for (begins, &lane) in begins.iter_mut().zip(&there) {
                        *begins |= entering[lane];
                    }
                }
            }
            let Some(((outer, at), lanes)) = frame.stands_at() else {
                return begins;
            };
            there.iter_mut().for_each(|lane| *lane = lanes[*lane]);
            (here, node) = (outer, at);
        }
    }

    /// `tick-dt` at a node in each lane.
    pub(super) fn tick_dt(&self, instance: usize, node: usize) -> Vec<i128> {
        let lapse = self.lapse(instance, node);
        lapse.iter().map(|lapse| lapse.dt).collect()
    }

    /// The whole time at a node in each lane, as what counts time itself does (LAG-14).
    pub(super) fn whole_time(&self, instance: usize, node: usize) -> Vec<i128> {
        let lapse = self.lapse(instance, node);
        lapse.iter().map(|lapse| lapse.whole).collect()
    }

    /// Adds the length of the tick around it to the sum of an `every-when` that is active: its body
    /// takes it where it runs, and where it is due then, it begins anew.
    pub(super) fn add_up(&mut self, at: Key, around: &[Lapse], active: &[bool], due: &[bool]) {
        if self.scoped.slower.is_empty() && !self.cells.keeps {
            return;
        }
        let lanes = active.len();
        let sums = &mut self.cells.sums;
        let sums = sums.entry(at).or_insert_with(|| vec![None; lanes]);
        let mut since = vec![Lapse::default(); lanes];
        for lane in (0..lanes).filter(|&lane| active[lane]) {
            since[lane] = sums[lane].unwrap_or_default() + around[lane];
            sums[lane] = Some(if due[lane] {
                Lapse::default()
            } else {
                since[lane]
            });
        }
        put(self.lapses.entry(at).or_default(), &since, active);
    }

    pub(super) fn compute_moment(
        &self,
        (instance, id): Key,
        moment: Moment,
        active: Mask,
    ) -> Result<Column, &'static str> {
        let data = match moment {
            Moment::Now => Data::ShowTime(vec![self.turn.clock.time(self.turn.k); active.len()]),
            Moment::WallClock => self.wall_clock(self.tree.fields(id), &active)?,
            _ => of_a_length(moment, &self.tick_dt(instance, id), &active),
        };
        Ok(Column::new(data, active))
    }

    /// The same at this node where all lanes have one, in the body of this `every-when` in its lane there, if in
    /// one.
    pub(super) fn one_moment(
        &self,
        node: usize,
        moment: Moment,
        slower: Option<(Key, usize)>,
    ) -> Result<Data, &'static str> {
        let lapse = || match slower {
            Some((every, lane)) => self.lapses[&every][lane],
            None => self.turn.lapse(),
        };
        match moment {
            Moment::Now => Ok(Data::ShowTime(vec![self.turn.clock.time(self.turn.k)])),
            Moment::WallClock => self.wall_clock(self.tree.fields(node), &[true]),
            _ => Ok(of_a_length(moment, &[lapse().dt], &[true])),
        }
    }

    /// What this node gives where it computes with `now` and with nothing else but what stands there.
    pub(super) fn by_the_clock(&self, node: usize) -> Option<Data> {
        let (data, has_now) = self.with_the_clock(node)?;
        has_now.then_some(data)
    }

    /// The same, also without `now`, and whether it is there.
    fn with_the_clock(&self, node: usize) -> Option<(Data, bool)> {
        match self.scoped.roles[node] {
            Role::Moment(Moment::Now) => {
                let now = self.one_moment(node, Moment::Now, None).ok()?;
                Some((now, true))
            }
            Role::Literal => {
                let is_a_float = self.typed.floats[node];
                let literal = literal(self.tree.leaf(node)?, is_a_float, [true].into());
                Some((literal.data, false))
            }
            Role::Timed(timed) => {
                let args = self.arguments(node).iter();
                let args = args.map(|&arg| self.with_the_clock(arg));
                let args: Vec<(Data, bool)> = args.collect::<Option<_>>()?;
                let has_now = args.iter().any(|&(_, has_now)| has_now);
                let args: Vec<&Data> = args.iter().map(|(arg, _)| arg).collect();
                Some((apply(timed, &args, &[true]), has_now))
            }
            _ => None,
        }
    }

    pub(super) fn compute_timed(&self, (instance, id): Key, timed: Timed, active: Mask) -> Column {
        let args = self.arguments(id).iter();
        let args: Vec<&Data> = args.map(|&k| &self.computed((instance, k)).data).collect();
        Column::new(apply(timed, &args, &active), active)
    }
}

/// `tick-dt` or `tick-rate` where a tick has these lengths.
fn of_a_length(moment: Moment, length: &[i128], active: &[bool]) -> Data {
    // A lane that does not compute has a value of no meaning.
    let lanes = length.iter().zip(active);
    let of = lanes.map(|(&length, &active)| if active { length } else { SECOND });
    match moment {
        Moment::TickRate => {
            let rates = of.map(time::rate);
            Data::Float(rates.collect())
        }
        _ => {
            // TIME-49.
            Data::Duration(of.map(time::bounded).collect())
        }
    }
}

/// What `seconds` or `cycle` gives for these arguments.
pub(super) fn apply(timed: Timed, args: &[&Data], active: &[bool]) -> Data {
    match (timed, args) {
        (Timed::Seconds, [Data::Int(v)]) => {
            Data::Duration(each(active, |lane| time::of_int(v[lane])))
        }
        (Timed::Seconds, [Data::Float(v)]) => {
            Data::Duration(each(active, |lane| time::of_float(v[lane])))
        }
        (Timed::Seconds, [Data::ShowTime(v)]) => {
            Data::Float(each(active, |lane| time::in_seconds(v[lane])))
        }
        (Timed::Seconds, [Data::Duration(v)]) => {
            Data::Float(each(active, |lane| time::in_seconds(v[lane].into())))
        }
        (Timed::Cycle, [Data::ShowTime(t), Data::Duration(d)]) => {
            Data::Float(each(active, |lane| time::share(t[lane], d[lane])))
        }
        // TIME-19.
        (Timed::Cycle, [Data::Duration(t), Data::Duration(d)]) => {
            Data::Float(each(active, |lane| time::share(t[lane].into(), d[lane])))
        }
        _ => unreachable!("the checker gives the arguments their types"),
    }
}

/// One value for each lane; a lane that does not compute has one of no meaning.
pub(super) fn each<T: Clone + Default, V: FromIterator<T>>(
    active: &[bool],
    value: impl Fn(usize) -> T,
) -> V {
    let lanes = active.iter().enumerate();
    let of = |(lane, &active)| if active { value(lane) } else { T::default() };
    lanes.map(of).collect()
}

/// An operator over times, lane by lane (TIME-05, TIME-06); none where an argument is no time. A
/// `ShowTime` wraps around at 128 bits and a `Duration` at 64 (TIME-07).
pub(super) fn over_times(op: Op, args: &[&Column]) -> Option<Data> {
    let lanes = args[0].active.len();
    // Each lane from the left, as whether it is a `ShowTime` and how many units it has.
    let units = |of: &Column, lane: usize| match &of.data {
        Data::ShowTime(v) => Some((true, v[lane])),
        Data::Duration(v) => Some((false, v[lane].into())),
        _ => None,
    };
    let mut values = Vec::new();
    for lane in 0..lanes {
        let of: Option<Vec<(bool, i128)>> = args.iter().map(|of| units(of, lane)).collect();
        values.push(of?);
    }
    let pairs = values.iter().map(|of| (of[0].1, of[of.len() - 1].1));
    match op {
        Op::Equal => return Some(Data::Bool(pairs.map(|(a, b)| a == b).collect())),
        Op::Less => return Some(Data::Bool(pairs.map(|(a, b)| a < b).collect())),
        _ => {}
    }
    let mut point = false;
    let mut units = Vec::new();
    for of in values {
        let (mut so_far, rest) = (of[0], &of[1..]);
        if rest.is_empty() {
            so_far.1 = 0i128.wrapping_sub(so_far.1);
        }
        for &(point, next) in rest {
            so_far = match op {
                // With a point of time on either side the sum is one (TIME-15).
                Op::Add => (so_far.0 || point, so_far.1.wrapping_add(next)),
                _ => (so_far.0 && !point, so_far.1.wrapping_sub(next)),
            };
            if !so_far.0 {
                so_far.1 = wrapped(so_far.1).into();
            }
        }
        point = so_far.0;
        units.push(so_far.1);
    }
    Some(match point {
        true => Data::ShowTime(units),
        false => Data::Duration(units.into_iter().map(wrapped).collect()),
    })
}

/// The lower 64 bits, as a `Duration` has them.
fn wrapped(units: i128) -> i64 {
    units as i64
}
