//! What the clips of a track give whose source is a `fn` (`95-timeline`, LINE-40 to LINE-55): it computes where the track is
//! read, with the time of the source, and only where what it gives counts.

use std::collections::HashSet;

use super::cells::Key;
use super::held::{Held, What};
use super::kept::{From, Place, Question};
use super::kernel::{Around, At, Builder, NO_KERNEL};
use super::medium::time_of;
use super::mixing::Portion;
use super::operators::apply;
use super::outside::Type;
use super::{Task, Walk};
use crate::column::{Column, Data, Mask};
use crate::op::Op;
use crate::scope::{Reader, Role, TimelineRead};
use crate::time;

/// A clip whose `fn` computes in some lanes.
pub(super) struct Computing {
    /// Its number in the track.
    pub(super) clip: usize,
    /// Its `fn`, as it stands beside the form that reads the track.
    function: usize,
    pub(super) lanes: Vec<bool>,
    /// The time in its source, and what its fades leave of it (LINE-34), in each of them.
    times: Vec<i64>,
    shares: Vec<Vec<f32>>,
}

impl Computing {
    /// All shares of a lane as one (LINE-48).
    fn share(&self, lane: usize) -> f32 {
        self.shares[lane].iter().fold(1.0, |all, share| all * share)
    }

    /// What it gives, times each of its shares, one after the other (LINE-34).
    pub(super) fn faded(&self, given: Column) -> Column {
        let most = self.shares.iter().map(Vec::len).max().unwrap_or(0);
        (0..most).fold(given, |given, k| {
            let share = |of: &Vec<f32>| of.get(k).copied().unwrap_or(1.0);
            let shares: Vec<f32> = self.shares.iter().map(share).collect();
            let share = Column::new(Data::Float(shares.into()), given.active.clone());
            apply(Op::Multiply, &[&given, &share], given.active.clone())
        })
    }
}

impl Walk<'_, '_, '_> {
    /// The clips that compute in some of these lanes, in their order: those that hold at the place there and whose value
    /// comes into what the form gives (LINE-42).
    fn computing(
        &self,
        instance: usize,
        reading: &TimelineRead,
        active: &[bool],
    ) -> Vec<Computing> {
        let track = self.track(reading);
        let places = self.read_places(instance, reading);
        let lanes = active.len();
        let clips = reading.clips.iter().map(|&(clip, function)| Computing {
            clip,
            function,
            lanes: vec![false; lanes],
            times: vec![0; lanes],
            shares: vec![Vec::new(); lanes],
        });
        let mut clips: Vec<Computing> = clips.collect();
        for lane in (0..lanes).filter(|&lane| active[lane]) {
            let showing = track.clips_at(places[lane]);
            let first = match reading.by {
                Reader::Track => showing.iter().rposition(|of| of.fades.is_empty()),
                _ => None,
            };
            for showing in &showing[first.unwrap_or(0)..] {
                let Some(clip) = clips.iter_mut().find(|of| of.clip == showing.clip) else {
                    continue;
                };
                clip.lanes[lane] = true;
                clip.times[lane] = time::bounded(showing.time);
                clip.shares[lane] = showing.shares().collect();
            }
        }
        clips.retain(|of| of.lanes.contains(&true));
        clips
    }

    /// Calls the `fn` of each clip that computes, once the place is known.
    pub(super) fn begin_the_clips(
        &mut self,
        (instance, _): Key,
        reading: &TimelineRead,
        active: &Mask,
    ) -> Result<bool, &'static str> {
        if reading.clips.is_empty() || !self.has((instance, reading.args[0]), active) {
            return Ok(false);
        }
        for of in self.computing(instance, reading, active) {
            let Role::Fn { branch, reader, .. } = self.scoped.roles[of.function] else {
                unreachable!("its source is a `fn`")
            };
            let at = (instance, of.function);
            let function = self.compute_function(at, branch, reader, of.lanes.clone().into());
            let Data::Function(functions) = function.data else {
                unreachable!("it is a function")
            };
            let times = Column::new(Data::Duration(of.times), of.lanes.clone());
            self.apply(at, &functions, vec![times], &of.lanes)?;
        }
        Ok(true)
    }

    /// What it needs then: what they give.
    pub(super) fn needs_of_the_clips(
        &self,
        instance: usize,
        reading: &TimelineRead,
        active: &[bool],
    ) -> Vec<Task> {
        let clips = self.computing(instance, reading, active).into_iter();
        let needs = clips.map(|of| self.needs_of_the_applied((instance, of.function), &of.lanes));
        needs.flatten().collect()
    }

    /// What each clip that computes gives.
    pub(super) fn given_by_clips(
        &self,
        instance: usize,
        reading: &TimelineRead,
        active: &[bool],
    ) -> Vec<(Computing, Column)> {
        let clips = self.computing(instance, reading, active).into_iter();
        let given = clips.map(|of| {
            let given = self.applied((instance, of.function), &of.lanes);
            (of, given)
        });
        given.collect()
    }

    /// What comes into the value of a `track` in the order of the text: what stands behind `:else` where nothing covers it,
    /// and each clip (LINE-44, LINE-45, LINE-48); none while one of them is not computed.
    pub(super) fn portions_of_the_clips(
        &self,
        instance: usize,
        reading: &TimelineRead,
        active: &[bool],
    ) -> Option<Vec<Portion>> {
        let clips = self.computing(instance, reading, active);
        let covers = |lane: usize| {
            let mut clips = clips.iter();
            clips.any(|of| of.lanes[lane] && of.shares[lane].is_empty())
        };
        let below = (0..active.len()).map(|lane| active[lane] && !covers(lane));
        let below: Vec<bool> = below.collect();
        let otherwise = (instance, reading.otherwise?);
        let mut portions = Vec::new();
        if below.contains(&true) {
            if !self.has(otherwise, &below) {
                return None;
            }
            let value = self.computed(otherwise).data.clone();
            portions.push(Portion::new(value, below, vec![1.0; active.len()]));
        }
        for of in clips {
            let at = (instance, of.function);
            if !self.has_applied(at, &of.lanes) {
                return None;
            }
            let shares = (0..active.len()).map(|lane| of.share(lane)).collect();
            let value = self.applied(at, &of.lanes).data;
            portions.push(Portion::new(value, of.lanes, shares));
        }
        Some(portions)
    }

    /// The value of a `track` over clips that compute.
    pub(super) fn compute_the_clips(
        &mut self,
        at: Key,
        reading: &TimelineRead,
        active: Mask,
    ) -> Result<Column, &'static str> {
        let portions = self.portions_of_the_clips(at.0, reading, &active);
        let portions = portions.expect("what counts is computed");
        self.mean_of(at, &portions, active)
    }
}

/// A clip that holds where a kernel reads its track.
pub(super) struct Holds {
    /// The body of its `fn` there.
    body: usize,
    /// All its shares as one, where a fade of it goes on.
    share: Option<f32>,
}

impl<'t> Builder<'_, 't, '_, '_> {
    /// Where the CPU can compute the whole form that reads a track: around the delegate, where all that stands in it has its
    /// value from there and gives each element the same. No clip reads anything of the delegate (LINE-41), as it stands in the
    /// `Timeline`.
    fn around_the_track(&self, (body, node): At, reading: &TimelineRead) -> Option<(From, Place)> {
        if self.fed.is_some() {
            // Each sample has a time of its own.
            return None;
        }
        let (walk, mut around) = (&self.walk, body);
        let mut is_in_the_text = true;
        loop {
            let of = &self.bodies[around];
            is_in_the_text &= matches!(walk.scoped.roles[of.code.start], Role::Fn { .. });
            match of.around {
                Around::Body(outer) => around = outer,
                Around::Outside(..) => break,
            }
        }
        // An `every-when` around a call has another tick (EVERY-07).
        if !is_in_the_text && self.slower((body, node)).is_some() {
            return None;
        }
        let (ends, roles) = (&walk.scoped.ends, &walk.scoped.roles);
        let mut parts = reading.args.clone();
        let mut looked_at = 0;
        while let Some(&at) = parts.get(looked_at) {
            looked_at += 1;
            for part in at..ends[at] {
                let (Role::Name(used) | Role::Apply(used)) = roles[part] else {
                    continue;
                };
                let of = walk.expression(used);
                if (node..ends[node]).contains(&of) || parts.contains(&of) {
                    continue;
                }
                if let Around::Body(_) = self.owner(body, of) {
                    // A name of the delegate is one for all where what a `let` binds to it is.
                    let is_bound = walk.tree.leaf(of).is_none()
                        || matches!(roles[of], Role::Literal | Role::Name(_) | Role::Constant(_));
                    if !is_in_the_text || !is_bound {
                        return None;
                    }
                    parts.push(of);
                }
            }
        }
        parts.extend(reading.clips.iter().map(|of| of.1));
        self.is_one_for_all(parts).then(|| self.begins(body))
    }

    /// Whether these expressions, which read nothing of the elements around them, give each of these the same: nothing in them
    /// has state of its own (EACH-14), asks whether it begins to compute (ENTER-01), draws a number or an id (RAND-02, ID-03)
    /// or acts.
    fn is_one_for_all(&self, mut todo: Vec<usize>) -> bool {
        let (walk, ends) = (&self.walk, &self.walk.scoped.ends);
        let mut seen: HashSet<usize> = todo.iter().copied().collect();
        while let Some(at) = todo.pop() {
            for node in at..ends[at] {
                let role = &walk.scoped.roles[node];
                let runs = match role {
                    Role::Make(_)
                    | Role::Send { .. }
                    | Role::Act
                    | Role::Save { .. }
                    | Role::ToWrite { .. } => return false,
                    _ if role.is_state(walk.tree) => return false,
                    Role::Call { defop, .. } | Role::Bare { defop, .. } => {
                        Some(walk.scoped.defops[*defop].node)
                    }
                    Role::Name(used) | Role::Apply(used) => {
                        let of = walk.expression(*used);
                        let is_a_function = matches!(walk.scoped.roles[of], Role::Fn { .. });
                        if !is_a_function && matches!(role, Role::Apply(_)) {
                            return false;
                        }
                        is_a_function.then_some(of)
                    }
                    _ => None,
                };
                todo.extend(runs.filter(|&of| seen.insert(of)));
            }
        }
        true
    }

    /// What must be there before a track is read.
    pub(super) fn before_a_track(&self, at: At, reading: &TimelineRead) -> Vec<At> {
        if !reading.clips.is_empty() && self.around_the_track(at, reading).is_some() {
            return Vec::new();
        }
        let args = reading.args.iter().map(|&arg| (at.0, arg));
        let clips = self.clips.get(&at).into_iter().flatten();
        args.chain(clips.map(|of| self.result_of(of.body)))
            .collect()
    }

    /// The same as [`Walk::compute_the_clips`]; none while the clips that hold there are not computed.
    pub(super) fn reads_the_clips(
        &mut self,
        at: At,
        reading: &TimelineRead,
    ) -> Result<Option<Held>, &'static str> {
        let (body, node) = at;
        if let Some((from, begins)) = self.around_the_track(at, reading) {
            return self.ask(Question::whole(from, node), begins);
        }
        let Some(otherwise) = reading.otherwise.filter(|_| reading.by == Reader::Track) else {
            return Err(NO_KERNEL);
        };
        let args: Vec<Held> = reading
            .args
            .iter()
            .map(|&arg| self.given((body, arg)))
            .collect();
        let steps: Vec<usize> = args.iter().filter_map(|arg| arg.step).collect();
        let Some(clips) = self.clips.remove(&at) else {
            let place = self.given((body, reading.args[0]));
            if matches!(place.what, What::Unknown) {
                return Ok(Some(What::Unknown.into()));
            }
            if self.are_late(std::slice::from_ref(&place))? {
                // The place itself is not computed yet.
                let of = self.type_of(node);
                let any = self.any_outside(of)?.ok_or(NO_KERNEL)?;
                let mut held = self.held_outside(&any, 0, of)?;
                for step in steps {
                    held = self.with_its_mark(&held, step)?;
                }
                return Ok(Some(held));
            }
            let place = self.alike(&place)?.ok_or(NO_KERNEL)?;
            let clips = self.that_hold(at, reading, time_of(&place, 0))?;
            self.clips.insert(at, clips);
            return Ok(None);
        };
        let way = self.way_at(at);
        let mut mean = self.given((body, otherwise));
        for clip in clips {
            let value = self.given(self.result_of(clip.body));
            mean = match clip.share {
                None => value,
                Some(share) => {
                    let share = Data::Float(vec![share].into());
                    let share = self.held_outside(&share, 0, Type::Unknown)?;
                    self.mixed_by(&way, [&mean, &value], &share)?
                }
            };
        }
        self.with(mean, steps).map(Some)
    }

    /// The clips that hold at this place and count there, each with the body that it computes.
    fn that_hold(
        &mut self,
        (body, _): At,
        reading: &TimelineRead,
        place: i128,
    ) -> Result<Vec<Holds>, &'static str> {
        let showing = self.walk.beside().track(reading).clips_at(place);
        let first = showing.iter().rposition(|of| of.fades.is_empty());
        let mut out = Vec::new();
        for showing in &showing[first.unwrap_or(0)..] {
            let function = reading.clips.iter().find(|of| of.0 == showing.clip);
            let Some(&(_, function)) = function else {
                continue;
            };
            let Role::Fn { branch, reader, .. } = self.walk.scoped.roles[function] else {
                unreachable!("its source is a `fn`")
            };
            let code = (function, Default::default());
            let callee = self.inside((body, function), code, (branch, reader));
            let time = Data::Duration(vec![time::bounded(showing.time)]);
            let time = self.held_outside(&time, 0, Type::Unknown)?;
            out.push(Holds {
                body: self.body(callee, vec![time])?,
                share: (!showing.fades.is_empty()).then(|| showing.shares().product()),
            });
        }
        Ok(out)
    }
}
