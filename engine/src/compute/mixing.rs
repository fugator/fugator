//! `lerp`, `mix` and the mean of an `xfade` where an `instance` of the program says how two values of a type mix
//! (IFACE-28): each time its method is called, also for a value in a field of a record after `(derive Lerp …)`,
//! and over rasters for each texel (FADE-52, IFACE-36). Where the program has no such instance, the library
//! mixes all by itself (`compute/operators.rs`, `compute/fade.rs`).
//!
//! The mean of the branches of an `xfade` is mixed one branch after another (FADE-17), so the calls for one
//! begin once those for the branch before have given their values.

use std::rc::Rc;

use super::cells::Key;
use super::collections::Loop;
use super::held::{Held, What};
use super::instances::{Callee, TOP, Types};
use super::kernel::{self, Around, At, Builder, Entered, NO_KERNEL};
use super::lifted::LERP;
use super::{Task, Walk, add, both, operators};
use crate::check::NON_FINITE;
use crate::column::{Column, Data};
use crate::library::Head;
use crate::op::Op;
use crate::scope::{Declared, Dimensions, Parts, Role};

/// What mixes two values of a type.
#[derive(Clone)]
pub(super) enum Way {
    /// The library: a `Float` (FADE-18), and each part of a vector, a colour or a record by itself.
    Library,
    /// Each field of a record by itself, in one of them by the program.
    Fields(Vec<Way>),
    /// The method whose definition this node is.
    Own(usize),
}

/// What mixes the values at a place where the program has a part in it.
pub(super) struct Mixer {
    pub(super) way: Way,
    /// Whether it takes whole rasters, by an instance for them (RASTER-32), and not their texels.
    of_rasters: bool,
}

/// A value that comes into a mean: in these lanes, with this share beside what came before it there.
pub(super) struct Portion {
    pub(super) value: Data,
    pub(super) lanes: Vec<bool>,
    pub(super) share: Vec<f32>,
}

impl Portion {
    pub(super) fn is_a_raster(&self) -> bool {
        matches!(self.value, Data::Raster(_))
    }
}

/// A mean that is not computed yet.
pub(super) struct Mixing {
    way: Way,
    /// The mean so far, and the lanes in which something has come into it.
    mean: Data,
    begun: Vec<bool>,
    /// What still comes into it, the next one last.
    rest: Vec<Portion>,
    /// What comes into it now, for which methods compute.
    now: Option<Portion>,
}

/// How many methods a kernel computes within one another at most: one can mix values of its own type.
const DEEPEST: usize = 16;

impl Way {
    /// The methods that mix two values, each with what it gets of them.
    fn calls<'d>(&self, [a, b]: [&'d Data; 2], found: &mut Vec<(usize, [&'d Data; 2])>) {
        match self {
            Way::Library => {}
            Way::Own(method) => found.push((*method, [a, b])),
            Way::Fields(ways) => {
                for (way, fields) in ways.iter().zip(a.fields().iter().zip(b.fields())) {
                    way.calls([fields.0, fields.1], found);
                }
            }
        }
    }

    /// The first and the second value by this share of the second, once the methods have given these values,
    /// in the order of `calls`.
    fn mixed(
        &self,
        [a, b]: [&Data; 2],
        share: &Column,
        given: &mut impl Iterator<Item = Data>,
    ) -> Result<Data, &'static str> {
        Ok(match self {
            Way::Own(_) => given.next().expect("each method has given one"),
            Way::Library => {
                let values = [a, b].map(|of| Column::new(of.clone(), share.active.clone()));
                let [a, b] = &values;
                let mixed = operators::apply(LERP, &[a, b, share], share.active.clone());
                if !mixed.is_finite() {
                    return Err(NON_FINITE);
                }
                mixed.data
            }
            Way::Fields(ways) => {
                let Data::Record(of) = a else {
                    unreachable!("only a record has fields")
                };
                let fields = ways.iter().zip(a.fields().iter().zip(b.fields()));
                let fields = fields.map(|(way, (a, b))| way.mixed([a, b], share, given));
                let fields = fields.collect::<Result<_, _>>()?;
                Data::record(of.names(), fields, share.active.len())
            }
        })
    }
}

impl Walk<'_, '_, '_> {
    /// What mixes the values at this node, by what its type stands for; none where the library does it alone.
    pub(super) fn mixer(
        &self,
        node: usize,
        stands_for: impl Fn(&Declared) -> Declared,
    ) -> Option<Mixer> {
        let of = stands_for(self.typed.mixed.get(&node)?);
        let (way, of_rasters) = match (&of, self.scoped.own_lerp(&of)) {
            (Declared::Raster(..), Some(method)) => (Way::Own(method), true),
            (Declared::Raster(_, texel), None) => (self.way(texel), false),
            _ => (self.way(&of), false),
        };
        let has_a_part = !matches!(way, Way::Library);
        has_a_part.then_some(Mixer { way, of_rasters })
    }

    fn mixer_at(&self, (instance, node): Key) -> Option<Mixer> {
        self.mixer(node, |of| self.stands_for(instance, of))
    }

    /// What mixes the texels at this place, or by `None` the library.
    pub(super) fn way_of_the_texels(&self, at: Key) -> Way {
        let mixer = self.mixer_at(at);
        mixer.map_or(Way::Library, |mixer| mixer.way)
    }

    /// What mixes two values of this type. Values of it are there, so it is no larger than they are.
    fn way(&self, of: &Declared) -> Way {
        if let Some(method) = self.scoped.own_lerp(of) {
            return Way::Own(method);
        }
        let Declared::Named(of) = of else {
            return Way::Library;
        };
        let Parts::Record(fields) = &self.scoped.types[*of].parts else {
            return Way::Library;
        };
        let ways: Vec<Way> = fields.iter().map(|field| self.way(field)).collect();
        match ways.iter().all(|way| matches!(way, Way::Library)) {
            true => Way::Library,
            false => Way::Fields(ways),
        }
    }

    /// A `lerp` or `mix` in which a method of the program has a part begins once its arguments are computed; over
    /// the texels of rasters `over_rasters` computes it.
    pub(super) fn begin_to_mix(&mut self, at: Key, active: &[bool]) -> Result<bool, &'static str> {
        let (instance, id) = at;
        let Some(mixer) = self.mixer_at(at) else {
            return Ok(false);
        };
        let nodes = self.arguments(id);
        if nodes.iter().any(|&k| !self.has((instance, k), active)) {
            return Ok(false);
        }
        let data = [0, 1, 2].map(|k| &self.computed((instance, nodes[k])).data);
        if !mixer.of_rasters && data.iter().any(|data| matches!(data, Data::Raster(_))) {
            return Ok(false);
        }
        let [a, b, Data::Float(share)] = data else {
            unreachable!("the checker gives the weight the type Float")
        };
        let portion = |value: &Data, share| Portion {
            value: value.clone(),
            lanes: active.to_vec(),
            share,
        };
        let portions = vec![
            portion(a, vec![0.0; active.len()]),
            portion(b, share.clone()),
        ];
        self.mix_all(at, mixer.way, portions)?;
        Ok(true)
    }

    /// The same for the mean of the branches of an `xfade` that run, once they are computed.
    pub(super) fn begin_to_mix_the_branches(
        &mut self,
        at: Key,
        active: &[bool],
    ) -> Result<(), &'static str> {
        if !self.has_begun(at, active) {
            return Ok(());
        }
        let Some(mixer) = self.mixer_at(at) else {
            return Ok(());
        };
        let Some(portions) = self.portions_of_the_branches(at, active) else {
            return Ok(());
        };
        if !mixer.of_rasters && portions.iter().any(Portion::is_a_raster) {
            return Ok(());
        }
        self.mix_all(at, mixer.way, portions)
    }

    /// Lets these values come into a mean, from the first one on.
    fn mix_all(
        &mut self,
        at: Key,
        way: Way,
        mut portions: Vec<Portion>,
    ) -> Result<(), &'static str> {
        portions.reverse();
        let first = portions.last().expect("something is mixed");
        let mixing = Mixing {
            way,
            mean: first.value.clone(),
            begun: vec![false; first.lanes.len()],
            rest: portions,
            now: None,
        };
        self.mix_the_next(at, mixing)
    }

    /// Goes on until a method has to compute for the next value, or to the end.
    fn mix_the_next(&mut self, at: Key, mut mixing: Mixing) -> Result<(), &'static str> {
        while let Some(next) = mixing.rest.pop() {
            let is_first: Vec<bool> = (next.lanes.iter().zip(&mixing.begun))
                .map(|(&on, &begun)| on && !begun)
                .collect();
            let lanes = both(&next.lanes, &mixing.begun);
            mixing.mean = Data::select(&is_first, &next.value, &mixing.mean);
            add(&mut mixing.begun, &is_first);
            if lanes.contains(&true) {
                let now = Portion { lanes, ..next };
                self.call_the_methods(at, &mixing, &now)?;
                mixing.now = Some(now);
                break;
            }
        }
        self.more_elements(mixing.mean.entries(false))?;
        self.loops.insert(at, Loop::Mixing(mixing));
        Ok(())
    }

    /// Begins the calls that mix this value with the mean so far. A method captures nothing and has no state
    /// (IFACE-28, PURE-22).
    fn call_the_methods(
        &mut self,
        at: Key,
        mixing: &Mixing,
        now: &Portion,
    ) -> Result<(), &'static str> {
        let (instance, id) = at;
        let mut calls = Vec::new();
        mixing.way.calls([&mixing.mean, &now.value], &mut calls);
        let share = Data::Float(now.share.clone());
        let mut callees = Vec::new();
        for (method, [a, b]) in calls {
            let callee = Callee {
                base: method,
                types: Types::default(),
                stateless: true,
                around: None,
                branch: None,
                reader: None,
                slower: self.slower(instance, id),
            };
            let callee = self.make(at, callee, now.lanes.len())?;
            let given = [a, b, &share].map(|of| Column::new(of.clone(), now.lanes.clone()));
            self.give(callee, given.to_vec());
            callees.push(callee);
        }
        self.compute_in(at, callees, &now.lanes);
        let on_the_gpu = self.typed.gpu_values.get(&id);
        let on_the_gpu = on_the_gpu.map(|of| self.stands_for(instance, of));
        if let Some(Declared::Raster(Dimensions::Zero, _)) = on_the_gpu {
            self.calls_on_the_gpu(at);
        }
        Ok(())
    }

    /// What the methods have to compute; nothing once all is mixed. None where nothing is mixed here.
    pub(super) fn needs_of_the_methods(&self, at: Key) -> Option<Vec<Task>> {
        let Some(Loop::Mixing(mixing)) = self.loops.get(&at) else {
            return None;
        };
        let now = mixing.now.as_ref();
        Some(now.map_or(Vec::new(), |now| self.needs_of_the_applied(at, &now.lanes)))
    }

    /// Goes on with the next value once the methods have computed for this one.
    pub(super) fn advance_the_mixing(&mut self, at: Key) -> Result<(), &'static str> {
        let needed = self.needs_of_the_methods(at).unwrap_or_default();
        if needed.is_empty() || needed.iter().any(|task| !self.has(task.at, &task.active)) {
            return Ok(());
        }
        let Some(Loop::Mixing(mut mixing)) = self.loops.remove(&at) else {
            unreachable!("it is there")
        };
        let now = mixing.now.take().expect("methods compute");
        let mut given = self.given_in(at).into_iter();
        let share = Column::new(Data::Float(now.share), now.lanes);
        let values = [&mixing.mean, &now.value];
        let mixed = mixing.way.mixed(values, &share, &mut given)?;
        mixing.mean = Data::select(&share.active, &mixed, &mixing.mean);
        self.leave(at);
        self.mix_the_next(at, mixing)
    }

    /// The mean, where all is mixed.
    pub(super) fn all_mixed(&mut self, at: Key) -> Option<Data> {
        match self.loops.remove(&at)? {
            Loop::Mixing(mixing) => Some(mixing.mean),
            _ => unreachable!("what mixes has no other loop"),
        }
    }
}

impl Builder<'_, '_, '_, '_> {
    /// What mixes the values at this place (`Walk::mixer`).
    pub(super) fn way_at(&self, (body, node): At) -> Way {
        let mixer = self.walk.mixer(node, |of| self.stands_for(body, of));
        mixer.map_or(Way::Library, |mixer| mixer.way)
    }

    /// The first and the second value by this share of the second.
    pub(super) fn mixed_by(
        &mut self,
        way: &Way,
        values: [&Held; 2],
        share: &Held,
    ) -> Result<Held, &'static str> {
        let [a, b] = values;
        let is_unknown = |of: &Held| matches!(of.what, What::Unknown);
        if [a, b, share].into_iter().any(is_unknown) {
            return Ok(What::Unknown.into());
        }
        match way {
            Way::Library => self.operator(LERP, &[a.clone(), b.clone(), share.clone()]),
            Way::Fields(ways) => {
                let (What::Record(x), What::Record(y)) = (&a.what, &b.what) else {
                    return Err(NO_KERNEL);
                };
                let fields = ways.iter().zip(x.fields.iter().zip(&y.fields));
                let fields = fields.map(|(way, (a, b))| self.mixed_by(way, [a, b], share));
                let fields = fields.collect::<Result<_, _>>()?;
                let held = self.record(Rc::clone(&x.names), fields)?;
                self.with(held, a.step.into_iter().chain(b.step))
            }
            Way::Own(method) => {
                if self.within == DEEPEST {
                    return Err(NO_KERNEL);
                }
                let method = kernel::Callee {
                    base: *method,
                    types: Rc::default(),
                    around: Around::Outside(TOP, 0),
                    entered: Entered::Inside,
                    slower: None,
                    call: None,
                };
                let round = self.round;
                self.within += 1;
                let held = self.value_of(method, vec![a.clone(), b.clone(), share.clone()])?;
                self.within -= 1;
                self.round = round;
                // The values are computed also where the method does not read them, as those of a call.
                let given = [a, b, share].into_iter().filter_map(|of| of.step);
                self.with(held, given)
            }
        }
    }
}

/// Whether it is an operator that mixes two values.
pub(super) fn mixes(role: &Role) -> bool {
    matches!(role, Role::Operator(Op::Library(Head::Mix | Head::Lerp)))
}
