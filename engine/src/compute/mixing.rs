//! `lerp`, `mix`, the mean of an `xfade` and a `smooth` where an `instance` of the program says how two values of
//! a type mix (IFACE-28): each time its method is called, also for a value in a field of a record after
//! `(derive Lerp …)`, and over rasters for each texel (FADE-52, IFACE-36). Where the program has no such
//! instance, the library mixes all by itself (`compute/operators.rs`, `compute/fade.rs`, `compute/stateful.rs`).
//!
//! The mean of the branches of an `xfade` is mixed one branch after another (FADE-17), so the calls for one
//! begin once those for the branch before have given their values. The texels of a raster come from a kernel where
//! the blocks compute it, and else in parts, each like the lanes of the node. The rasters in the fields of a record are
//! mixed so too, one after another before the rest of it, with or without a method (IFACE-37).
//!
//! A number whose type a hole leaves open goes this way as well, so that the engine stops only where two of them are
//! mixed: one branch of an `xfade` alone gives its number, and beside a hole there is no value.

use std::collections::BTreeMap;
use std::sync::Arc;

use super::cells::{Cells, Key};
use super::collections::Loop;
use super::function::APPLIED;
use super::held::{Held, What};
use super::instances::{Callee, TOP, Types};
use super::kept::From;
use super::kernel::{self, Around, At, Builder, Entered, NO_KERNEL};
use super::lacking::{Lacks, first_of_each};
use super::lifted::{LERP, Texel, common_size, like_lanes, one_of, texels_of};
use super::raster::AT_ONCE;
use super::{Task, Walk, add, both, operators};
use crate::Value;
use crate::check::{LARGE_TYPES, Typed};
use crate::column::{Column, Counts, Data, Extent, Raster};
use crate::half::in_format;
use crate::library::Head;
use crate::op::Op;
use crate::part::FAULT;
use crate::port::{Post, Turn};
use crate::read::Tree;
use crate::scope::{Declared, Dimensions, Parts, Role, Scoped};

/// What mixes two values of a type.
#[derive(Clone)]
pub(super) enum Way {
    /// The library: a `Float` (FADE-18), and each part of a vector, a colour or a record by itself.
    Library,
    /// Each field of a record or a pair by itself, in one of them by the program. Two fields of one type share theirs: a type
    /// can have many more parts than types lie in it.
    Fields(Arc<[Way]>),
    /// The method whose definition this node is.
    Own(usize),
    /// The texels of a raster in a field, each like this (IFACE-37).
    Texels(Arc<Way>),
    /// The value on the GPU in a field, like this (IFACE-37).
    OnTheGpu(Arc<Way>),
    /// Nobody: an `Int` has no `Lerp`, but a number whose type only a hole leaves open is one (TYPE-39). The model makes a
    /// `Float` of it ([`FAULT`]).
    Unstated,
}

/// What mixes the values at a place where the program has a part in it.
pub(super) struct Mixer {
    pub(super) way: Way,
    /// Whether it takes whole rasters, by an instance for them (RASTER-32), and not their texels.
    pub(super) of_rasters: bool,
}

/// A value that comes into a mean in the lanes in which it is active, with this share beside what came before it
/// there.
#[derive(Clone)]
pub(super) struct Portion {
    pub(super) value: Column,
    /// A `Float`, or a raster of them.
    pub(super) share: Column,
}

impl Portion {
    pub(super) fn new(value: Data, lanes: Vec<bool>, share: Vec<f32>) -> Portion {
        Portion {
            share: Column::new(Data::Float(share.into()), lanes.clone()),
            value: Column::new(value, lanes),
        }
    }

    pub(super) fn lanes(&self) -> &[bool] {
        &self.value.active
    }

    /// The share in each lane, where it is the same for all texels.
    fn shares(&self) -> Option<&[f32]> {
        match &self.share.data {
            Data::Float(shares) => Some(shares),
            _ => None,
        }
    }

    /// The share of a branch of an `xfade` in each lane.
    pub(super) fn of_the_lanes(&self) -> &[f32] {
        self.shares().expect("a branch has one weight")
    }

    pub(super) fn is_a_raster(&self) -> bool {
        let mut data = [&self.value.data, &self.share.data].into_iter();
        data.any(|data| matches!(data, Data::Raster(_)))
    }
}

/// Values that are to be mixed.
pub(super) struct Portions {
    pub(super) all: Vec<Portion>,
    /// Whether a `smooth` goes from the first one to the second: where they are the same bit for bit, it is there
    /// (STATE-27).
    pub(super) of_a_smooth: bool,
}

/// What is mixed one after another, because rasters lie in it: each of them, and last the whole without them.
struct Inside {
    /// The next one last.
    left: Vec<(Way, Portions)>,
    /// The rasters that are mixed, in the order of [`Way::rasters`].
    done: Vec<Data>,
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
    /// Whose texels the lanes are, where they are none of the node.
    over: Option<Rasters>,
    inside: Option<Inside>,
}

/// Rasters whose texels are mixed in parts.
struct Rasters {
    portions: Portions,
    /// For each lane of the node its raster, once it is there.
    done: Vec<Raster>,
    /// The lanes that still have none, the next one last, each with the size of its raster.
    left: Vec<(usize, Extent)>,
    /// The parts of the next one that are there, and how many texels they have.
    parts: Vec<Data>,
    texels: usize,
}

/// How many methods a kernel computes within one another at most: one can mix values of its own type.
const DEEPEST: usize = 16;

impl Way {
    /// The methods that mix two values, each with what it gets of them.
    fn calls<'d>(&self, [a, b]: [&'d Data; 2], found: &mut Vec<(usize, [&'d Data; 2])>) {
        match self {
            // What is there of a raster is mixed.
            Way::Library | Way::Texels(_) | Way::Unstated => {}
            Way::OnTheGpu(way) => way.calls([a, b], found),
            Way::Own(method) => found.push((*method, [a, b])),
            Way::Fields(ways) => {
                for (way, fields) in ways.iter().zip(a.fields().iter().zip(b.fields())) {
                    way.calls([fields.0, fields.1], found);
                }
            }
        }
    }

    /// What mixes the texels of each raster in the fields of such a value, and the raster.
    fn rasters<'d>(&self, of: &'d Data, found: &mut Vec<(Way, &'d Data)>) {
        match self {
            Way::Library | Way::Own(_) | Way::OnTheGpu(_) | Way::Unstated => {}
            Way::Texels(way) => found.push((Way::clone(way), of)),
            Way::Fields(ways) => {
                for (way, field) in ways.iter().zip(of.fields()) {
                    way.rasters(field, found);
                }
            }
        }
    }

    /// The value with these rasters in place of those in it, in the same order.
    fn with_rasters(&self, of: Data, done: &mut impl Iterator<Item = Data>) -> Data {
        match (self, &of) {
            (Way::Texels(_), _) => done.next().expect("each is mixed"),
            (Way::Fields(ways), Data::Record(record)) => {
                let fields = ways.iter().zip(record.fields());
                let fields = fields.map(|(way, field)| way.with_rasters(field.clone(), done));
                Data::record(record.names(), fields.collect(), of.len())
            }
            _ => of,
        }
    }

    /// Whether a raster lies in a field of what it mixes.
    fn has_rasters(&self) -> bool {
        match self {
            Way::Library | Way::Own(_) | Way::OnTheGpu(_) | Way::Unstated => false,
            Way::Texels(_) => true,
            Way::Fields(ways) => ways.iter().any(Way::has_rasters),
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
            // It is put in once the rest is mixed.
            Way::Texels(_) => a.clone(),
            Way::Unstated => return Err(FAULT),
            Way::OnTheGpu(way) => {
                let mixed = way.mixed([a, b], share, given)?;
                in_format(mixed, &share.active)
            }
            Way::Library => {
                let values = [a, b].map(|of| Column::new(of.clone(), share.active.clone()));
                let [a, b] = &values;
                operators::apply(LERP, &[a, b, share], share.active.clone()).data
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

impl Mixing {
    /// Takes this value into the mean, once the methods have given these.
    fn come_in(
        &mut self,
        now: Portion,
        given: &mut impl Iterator<Item = Data>,
    ) -> Result<(), &'static str> {
        let share = Column::new(now.share.data, now.value.active);
        let mixed = self
            .way
            .mixed([&self.mean, &now.value.data], &share, given)?;
        self.mean = Data::select(&share.active, &mixed, &self.mean);
        Ok(())
    }

    /// Lets these values come into the mean, from the first one on.
    fn begin(&mut self, portions: Portions) {
        self.rest = portions.all;
        self.rest.reverse();
        let first = self.rest.last().expect("something is mixed");
        self.mean = first.value.data.clone();
        self.begun = vec![false; first.lanes().len()];
    }
}

impl Inside {
    /// The rasters in these values, and the values.
    fn of(way: &Way, portions: Portions) -> Inside {
        let mut rasters: Vec<(Way, Vec<Portion>)> = Vec::new();
        for of in &portions.all {
            let mut here = Vec::new();
            way.rasters(&of.value.data, &mut here);
            for (k, (way, raster)) in here.into_iter().enumerate() {
                if k == rasters.len() {
                    rasters.push((way, Vec::new()));
                }
                rasters[k].1.push(Portion {
                    value: Column::new(raster.clone(), of.lanes().to_vec()),
                    share: of.share.clone(),
                });
            }
        }
        let rasters = rasters.into_iter().map(|(way, all)| {
            let of_a_smooth = false;
            (way, Portions { all, of_a_smooth })
        });
        let mut left: Vec<(Way, Portions)> = rasters.collect();
        left.push((way.clone(), portions));
        left.reverse();
        let done = Vec::new();
        Inside { left, done }
    }
}

impl Portions {
    /// The same, where a `smooth` that is there has only the value to which it goes. To see that may take as many
    /// steps as are `left`.
    fn that_move(mut self, left: &mut usize) -> Result<Portions, &'static str> {
        if let ([before, value], true) = (&mut self.all[..], self.of_a_smooth) {
            let there = are_the_same(&before.value, &value.value, left)?;
            for (lane, there) in before.value.lanes_mut().iter_mut().zip(there) {
                *lane &= !there;
            }
        }
        Ok(self)
    }

    /// The lanes in which there is a value.
    fn lanes(&self) -> Vec<bool> {
        let mut lanes = Vec::new();
        for of in &self.all {
            add(&mut lanes, of.lanes());
        }
        lanes
    }

    /// What computes a texel from these arguments, in this lane.
    fn texel(&self, lane: usize, way: &Way) -> (Texel, Vec<&Column>) {
        let here = self.all.iter().filter(|of| of.lanes()[lane]);
        let here: Vec<&Portion> = here.collect();
        let mut values: Vec<&Column> = here.iter().map(|of| &of.value).collect();
        let shares = here.iter().map(|of| Some(of.shares()?[lane]));
        let shares: Option<Vec<f32>> = shares.collect();
        let texel = match (self.of_a_smooth, shares) {
            (false, Some(shares)) => return (Texel::Mean(shares, way.clone()), values),
            (false, None) => Texel::Mixed(way.clone()),
            (true, _) => Texel::Smoothed(way.clone()),
        };
        values.extend(here.last().map(|of| &of.share));
        (texel, values)
    }
}

impl Rasters {
    /// What is mixed for the next texels; none where all rasters are there.
    fn next(&self) -> Result<Option<Portions>, &'static str> {
        let Some(&(lane, size)) = self.left.last() else {
            return Ok(None);
        };
        let texels = self.texels..(size.texels() as usize).min(self.texels + AT_ONCE);
        let here = self.portions.all.iter().filter(|of| of.lanes()[lane]);
        let all = here.map(|of| Portion {
            value: texels_of(&of.value, lane, texels.clone()),
            share: texels_of(&of.share, lane, texels.clone()),
        });
        let portions = Portions {
            all: all.collect(),
            ..self.portions
        };
        // No texel holds a list.
        portions.that_move(&mut { usize::MAX }).map(Some)
    }

    /// Takes over the next texels.
    fn take(&mut self, texels: Data) -> Result<(), &'static str> {
        let &(lane, size) = self.left.last().expect("they are of one");
        self.texels += texels.len();
        self.parts.push(texels);
        if self.texels == size.texels() as usize {
            let texels = one_of(std::mem::take(&mut self.parts));
            self.done[lane] = Raster::held(size, texels);
            self.texels = 0;
            self.left.pop();
        }
        Ok(())
    }
}

/// In which lanes both compute and have the same value bit for bit.
fn are_the_same(a: &Column, b: &Column, left: &mut usize) -> Result<Vec<bool>, &'static str> {
    let lanes = both(&a.active, &b.active);
    a.data.bring_in(&lanes)?;
    b.data.bring_in(&lanes)?;
    Ok(like_lanes(&a.data, &b.data, &lanes, Counts::Bits, left))
}

impl Mixer {
    /// What mixes two values of this type; none where the library does it alone.
    fn of(scoped: &Scoped, of: &Declared) -> Option<Mixer> {
        let (way, of_rasters) = match (of, scoped.own_lerp(of)) {
            (Declared::Raster(..), Some(method)) => (Way::Own(method), true),
            (Declared::Raster(_, texel), None) => (way(scoped, texel, &mut BTreeMap::new()), false),
            _ => (way(scoped, of, &mut BTreeMap::new()), false),
        };
        let has_a_part = !matches!(way, Way::Library);
        has_a_part.then_some(Mixer { way, of_rasters })
    }
}

/// What mixes two values of this type. No value of it need be there yet, so each type in it is looked at once.
fn way(scoped: &Scoped, of: &Declared, known: &mut BTreeMap<usize, Way>) -> Way {
    if let Declared::Untyped = of {
        return Way::Unstated;
    }
    if let Some(method) = scoped.own_lerp(of) {
        return Way::Own(method);
    }
    let of = match of {
        Declared::Named(of) => *of,
        // DATA-07.
        Declared::Pair(parts) => return way_of(scoped, &parts[..], known),
        Declared::Int => return Way::Unstated,
        _ => return Way::Library,
    };
    let Parts::Record(fields) = &scoped.types[of].parts else {
        return Way::Library;
    };
    if let Some(way) = known.get(&of) {
        return way.clone();
    }
    let way = way_of(scoped, fields, known);
    known.insert(of, way.clone());
    way
}

/// The same of two values with such fields.
fn way_of(scoped: &Scoped, fields: &[Declared], known: &mut BTreeMap<usize, Way>) -> Way {
    let ways = fields
        .iter()
        .map(|field| match (field, scoped.own_lerp(field)) {
            (Declared::Raster(Dimensions::Zero, texel), None) => {
                Way::OnTheGpu(Arc::new(way(scoped, texel, known)))
            }
            (Declared::Raster(_, texel), None) => Way::Texels(Arc::new(way(scoped, texel, known))),
            _ => way(scoped, field, known),
        });
    let ways: Arc<[Way]> = ways.collect();
    match ways.iter().all(|way| matches!(way, Way::Library)) {
        true => Way::Library,
        false => Way::Fields(ways),
    }
}

/// How many methods can mix two values of one type.
const MOST_METHODS: usize = 1 << 16;

/// The definitions of the methods that mix two values of this type, one for each part, in their order (IFACE-28).
pub(super) fn methods(scoped: &Scoped, of: &Declared) -> Result<Vec<usize>, &'static str> {
    let mut todo: Vec<Way> = Mixer::of(scoped, of).map(|of| of.way).into_iter().collect();
    let mut out = Vec::new();
    while let Some(way) = todo.pop() {
        match way {
            Way::Library | Way::Unstated => {}
            Way::Own(method) => out.push(method),
            Way::Texels(way) | Way::OnTheGpu(way) => todo.push(Way::clone(&way)),
            Way::Fields(ways) => {
                let with_a_part = ways.iter().filter(|way| !matches!(way, Way::Library));
                todo.extend(with_a_part.rev().cloned());
            }
        }
        if out.len() + todo.len() > MOST_METHODS {
            return Err(LARGE_TYPES);
        }
    }
    Ok(out)
}

/// Two values that the host mixes for a fader on its way (CUE-24).
pub(crate) struct ToMix<'v> {
    /// The type of both.
    pub(crate) of: &'v Declared,
    /// The declaration of the Control, another one for each fader.
    pub(crate) node: usize,
    pub(crate) values: [&'v Value; 2],
    /// The share of the second one.
    pub(crate) share: f32,
}

/// Mixes each of these outside of any tick of the program.
pub(crate) fn mixed_alone(
    (tree, scoped, typed): (&Tree<'_>, &Scoped, &Typed),
    all: &[ToMix<'_>],
) -> Result<Vec<Value>, &'static str> {
    let active = vec![true];
    let parts = |to_mix: &ToMix<'_>| {
        let [a, b] = to_mix
            .values
            .map(|value| Column::of(value, &active, &scoped.types));
        let share = Column::new(Data::Float(vec![to_mix.share].into()), active.clone());
        (a, b, share)
    };
    let mut out = vec![Value::Unit; all.len()];
    let mut with_a_method = Vec::new();
    for (k, to_mix) in all.iter().enumerate() {
        if let Some(mixer) = Mixer::of(scoped, to_mix.of) {
            with_a_method.push((k, mixer));
            continue;
        }
        let (a, b, share) = parts(to_mix);
        let mixed = Way::Library.mixed([&a.data, &b.data], &share, &mut std::iter::empty())?;
        out[k] = Column::new(mixed, active.clone()).value(0);
    }
    if with_a_method.is_empty() {
        return Ok(out);
    }
    let post = &mut Post::new(tree, scoped, 0)?;
    let (mut cells, mut turn) = (Cells::default(), Turn::of_show(post));
    let mut walk = Walk::new(tree, scoped, typed, &mut cells, &mut turn);
    for (k, mixer) in with_a_method {
        let (a, b, share) = parts(&all[k]);
        let first = Portion {
            value: a,
            share: share.clone(),
        };
        let portions = Portions {
            all: vec![first, Portion { value: b, share }],
            of_a_smooth: false,
        };
        let at = (TOP, all[k].node);
        walk.begin_a_mean(at, mixer, portions)?;
        while let Some(needed) = walk.needs_of_the_methods(at)
            && !needed.is_empty()
        {
            walk.compute_these(needed.clone())?;
            // Where a fader stands whose `lerp` gives no value, no rule says, and the model fails (#1332).
            if !walk.are_there(&needed) {
                return Err(FAULT);
            }
            walk.advance_the_mixing(at)?;
        }
        let mixed = walk.all_mixed(at).ok_or(FAULT)?;
        out[k] = Column::new(mixed, active.clone()).value(0);
    }
    Ok(out)
}

impl Walk<'_, '_, '_> {
    /// What mixes the values at this node, by what its type stands for; none where the library does it alone.
    pub(super) fn mixer(
        &self,
        node: usize,
        stands_for: impl Fn(&Declared) -> Declared,
    ) -> Option<Mixer> {
        Mixer::of(self.scoped, &stands_for(self.typed.mixed.get(&node)?))
    }

    pub(super) fn mixer_at(&self, (instance, node): Key) -> Option<Mixer> {
        self.mixer(node, |of| self.stands_for(instance, of))
    }

    /// What mixes the texels at this place, or by `None` the library.
    pub(super) fn way_of_the_texels(&self, at: Key) -> Way {
        let mixer = self.mixer_at(at);
        mixer.map_or(Way::Library, |mixer| mixer.way)
    }

    /// A `lerp` or `mix` in which a method of the program has a part begins once its arguments are computed.
    pub(super) fn begin_to_mix(&mut self, at: Key, active: &[bool]) -> Result<bool, &'static str> {
        let (instance, id) = at;
        let Some(mixer) = self.mixer_at(at) else {
            return Ok(false);
        };
        let nodes = self.arguments(id);
        if nodes.iter().any(|&k| !self.has((instance, k), active)) {
            return Ok(false);
        }
        let [a, b, share] = [0, 1, 2].map(|k| {
            let data = self.computed((instance, nodes[k])).data.clone();
            Column::new(data, active.to_vec())
        });
        let first = Portion {
            value: a,
            share: share.clone(),
        };
        let portions = Portions {
            all: vec![first, Portion { value: b, share }],
            of_a_smooth: false,
        };
        self.begin_a_mean(at, mixer, portions)
    }

    /// The same for the mean of the branches of an `xfade` that run, or of the clips of a track (LINE-48), once they are
    /// computed.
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
        let portions = match &self.scoped.roles[at.1] {
            Role::Reads(reading) => self.portions_of_the_clips(at.0, reading, active),
            _ => self.portions_of_the_branches(at, active),
        };
        let Some(all) = portions else {
            return Ok(());
        };
        let of_a_smooth = false;
        self.begin_a_mean(at, mixer, Portions { all, of_a_smooth })?;
        Ok(())
    }

    /// The same for a `smooth` in the lanes in which it goes from a value before to another one.
    pub(super) fn begin_to_smooth(
        &mut self,
        at: Key,
        args: &[usize],
        active: &[bool],
    ) -> Result<bool, &'static str> {
        let (instance, _) = at;
        let Some(mixer) = self.mixer_at(at) else {
            return Ok(false);
        };
        if args.iter().any(|&k| !self.has((instance, k), active)) {
            return Ok(false);
        }
        let Some([before, share]) = self.on_the_way(at, args, active)? else {
            return Ok(false);
        };
        let value = self.computed((instance, args[0])).data.clone();
        let first = Portion {
            value: before,
            share: share.clone(),
        };
        let value = Column::new(value, active.to_vec());
        let portions = Portions {
            all: vec![first, Portion { value, share }],
            of_a_smooth: true,
        };
        self.begin_a_mean(at, mixer, portions)
    }

    /// Begins to mix these values. Over the texels of rasters it does not where a device computes them.
    pub(super) fn begin_a_mean(
        &mut self,
        at: Key,
        mixer: Mixer,
        portions: Portions,
    ) -> Result<bool, &'static str> {
        let Mixer { way, of_rasters } = mixer;
        let over_texels = !of_rasters && portions.all.iter().any(Portion::is_a_raster);
        if over_texels && self.turn.by.is_a_device() {
            return Ok(false);
        }
        if over_texels {
            let values: Vec<&Column> = portions.all.iter().map(|of| &of.value).collect();
            let lanes = portions.lanes();
            if self.of_one_size(&values, &lanes) != lanes {
                return Ok(false);
            }
        }
        let mut mixing = Mixing {
            way,
            mean: Data::Unit(Vec::new()),
            begun: Vec::new(),
            rest: Vec::new(),
            now: None,
            over: None,
            inside: None,
        };
        match over_texels {
            true => self.begin_with_the_texels(&mut mixing, portions)?,
            false => {
                let portions = self.compare(|left| portions.that_move(left))??;
                match mixing.way.has_rasters() {
                    true => {
                        let inside = Inside::of(&mixing.way, portions);
                        if !self.fit_inside(&inside) {
                            return Ok(false);
                        }
                        mixing.inside = Some(inside);
                        self.go_on_inside(&mut mixing)?;
                    }
                    false => mixing.begin(portions),
                }
            }
        }
        self.mix_the_next(at, mixing)?;
        Ok(true)
    }

    /// Whether what is mixed of each raster in these values has one size: a value of two sizes in one field gives no
    /// value of the whole.
    fn fit_inside(&mut self, inside: &Inside) -> bool {
        let mut fit = true;
        // The whole lies at the bottom.
        for (_, portions) in inside.left[1..].iter().rev() {
            let values: Vec<&Column> = portions.all.iter().map(|of| &of.value).collect();
            let lanes = portions.lanes();
            fit &= self.of_one_size(&values, &lanes) == lanes;
        }
        fit
    }

    fn begin_with_the_texels(
        &mut self,
        mixing: &mut Mixing,
        portions: Portions,
    ) -> Result<(), &'static str> {
        mixing.over = Some(self.rasters_of(portions, &mixing.way)?);
        self.go_on_with_the_texels(mixing)
    }

    /// Begins with the next of what is mixed one after another.
    fn go_on_inside(&mut self, mixing: &mut Mixing) -> Result<(), &'static str> {
        let inside = mixing.inside.as_mut().expect("rasters lie in it");
        let (way, portions) = inside.left.pop().expect("the whole comes last");
        mixing.way = way;
        match inside.left.is_empty() {
            true => {
                mixing.begin(portions);
                Ok(())
            }
            false => self.begin_with_the_texels(mixing, portions),
        }
    }

    /// The rasters of the means of these texels, as far as the blocks compute them.
    fn rasters_of(&mut self, portions: Portions, way: &Way) -> Result<Rasters, &'static str> {
        let lanes = portions.all[0].lanes().len();
        let (mut done, mut left) = (vec![Raster::none(); lanes], Vec::new());
        for lane in 0..lanes {
            let here = portions.all.iter().filter(|of| of.lanes()[lane]);
            match here.collect::<Vec<_>>()[..] {
                [] => {}
                // One alone is the mean.
                [alone] if let Data::Raster(rasters) = &alone.value.data => {
                    done[lane] = rasters[lane].clone();
                }
                _ => {
                    let (texel, args) = portions.texel(lane, way);
                    if self.turn.by.is_a_device() || matches!(way, Way::Library) {
                        done[lane] = self.raster_over(&texel, None, &args, lane)?;
                        continue;
                    }
                    let size = common_size(&args, lane);
                    self.count(size)?;
                    match self.in_blocks_over(&texel, &args, lane, size)? {
                        Some(raster) => done[lane] = raster,
                        None => left.push((lane, size)),
                    }
                }
            }
        }
        left.reverse();
        Ok(Rasters {
            portions,
            done,
            left,
            parts: Vec::new(),
            texels: 0,
        })
    }

    /// Goes on until a method has to compute for the next value, or to the end.
    fn mix_the_next(&mut self, at: Key, mut mixing: Mixing) -> Result<(), &'static str> {
        loop {
            while let Some(next) = mixing.rest.pop() {
                let is_first = next.lanes().iter().zip(&mixing.begun);
                let is_first: Vec<bool> = is_first.map(|(&on, &begun)| on && !begun).collect();
                let lanes = both(next.lanes(), &mixing.begun);
                if is_first.contains(&true) {
                    mixing.mean = Data::select(&is_first, &next.value.data, &mixing.mean);
                    add(&mut mixing.begun, &is_first);
                }
                if lanes.contains(&true) {
                    let value = Column::new(next.value.data, lanes);
                    let now = Portion { value, ..next };
                    if !self.call_the_methods(at, &mixing, &now)? {
                        mixing.come_in(now, &mut std::iter::empty())?;
                        continue;
                    }
                    mixing.now = Some(now);
                    self.loops.insert(at, Loop::Mixing(Box::new(mixing)));
                    return Ok(());
                }
            }
            let texels = std::mem::replace(&mut mixing.mean, Data::Unit(Vec::new()));
            match &mut mixing.over {
                Some(over) if !over.left.is_empty() => over.take(texels)?,
                _ => {
                    mixing.over = None;
                    let whole = match &mut mixing.inside {
                        Some(inside) if !inside.left.is_empty() => {
                            inside.done.push(texels);
                            self.go_on_inside(&mut mixing)?;
                            continue;
                        }
                        Some(inside) => {
                            let done = std::mem::take(&mut inside.done);
                            mixing.way.with_rasters(texels, &mut done.into_iter())
                        }
                        None => texels,
                    };
                    mixing.mean = whole;
                    break;
                }
            }
            self.go_on_with_the_texels(&mut mixing)?;
        }
        self.more_elements(mixing.mean.entries(false))?;
        self.loops.insert(at, Loop::Mixing(Box::new(mixing)));
        Ok(())
    }

    /// Begins with the next texels, or gives the rasters where all are there.
    fn go_on_with_the_texels(&mut self, mixing: &mut Mixing) -> Result<(), &'static str> {
        let over = mixing.over.as_mut().expect("it is over texels");
        match over.next()? {
            Some(portions) => mixing.begin(portions),
            None => mixing.mean = Data::Raster(std::mem::take(&mut over.done)),
        }
        Ok(())
    }

    /// Begins the calls that mix this value with the mean so far, if there are any. A method captures nothing, has no
    /// state and reads no time (IFACE-28, PURE-22).
    fn call_the_methods(
        &mut self,
        at: Key,
        mixing: &Mixing,
        now: &Portion,
    ) -> Result<bool, &'static str> {
        let (instance, id) = at;
        let lanes = now.lanes();
        let over = mixing.over.as_ref().and_then(|over| over.left.last());
        let mut calls = Vec::new();
        mixing
            .way
            .calls([&mixing.mean, &now.value.data], &mut calls);
        if calls.is_empty() {
            return Ok(false);
        }
        let mut callees = Vec::new();
        for (method, [a, b]) in calls {
            let callee = Callee {
                base: method,
                types: Types::default(),
                stateless: true,
                around: None,
                branch: None,
                reader: None,
                slower: None,
                name: None,
                owed: Vec::new(),
            };
            let callee = self.make(at, callee, lanes.len())?;
            let given = [a, b, &now.share.data].map(|of| Column::new(of.clone(), lanes.to_vec()));
            self.give(callee, given.to_vec())?;
            callees.push(callee);
        }
        if over.is_some() {
            self.more_steps((1 + 3 * callees.len()) * APPLIED * lanes.len())?;
        }
        self.compute_in(at, callees, lanes);
        let on_the_gpu = self.typed.gpu_values.get(&id);
        let on_the_gpu = on_the_gpu.map(|of| self.stands_for(instance, of));
        if over.is_some() || matches!(on_the_gpu, Some(Declared::Raster(Dimensions::Zero, _))) {
            self.calls_on_the_gpu(at);
        }
        Ok(true)
    }

    /// What the methods have to compute; nothing once all is mixed. None where nothing is mixed here.
    pub(super) fn needs_of_the_methods(&self, at: Key) -> Option<Vec<Task>> {
        let Some(Loop::Mixing(mixing)) = self.loops.get(&at) else {
            return None;
        };
        let now = mixing.now.as_ref();
        Some(now.map_or(Vec::new(), |now| self.needs_of_the_applied(at, now.lanes())))
    }

    /// Why what is mixed gives no value in each of so many lanes, where a method gives none.
    pub(super) fn lacks_in_the_mixing(&self, at: Key, lanes: usize) -> Lacks {
        let Some(Loop::Mixing(mixing)) = self.loops.get(&at) else {
            unreachable!("it mixes")
        };
        let Some(now) = &mixing.now else {
            return vec![None; lanes];
        };
        let why = self.lacks_of_the_applied(at, now.lanes());
        match mixing.over.as_ref().and_then(|over| over.left.last()) {
            Some(&(lane, _)) => first_of_each(why, &vec![lane; now.lanes().len()], lanes),
            None => why,
        }
    }

    /// Goes on with the next value once the methods have computed for this one.
    pub(super) fn advance_the_mixing(&mut self, at: Key) -> Result<(), &'static str> {
        let needed = self.needs_of_the_methods(at).unwrap_or_default();
        if needed.is_empty() || !self.are_there(&needed) {
            return Ok(());
        }
        let Some(Loop::Mixing(mixing)) = self.loops.remove(&at) else {
            unreachable!("it is there")
        };
        let mut mixing = *mixing;
        let now = mixing.now.take().expect("methods compute");
        mixing.come_in(now, &mut self.given_in(at).into_iter())?;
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
            Way::Texels(_) => Err(NO_KERNEL),
            Way::Unstated => Err(FAULT),
            Way::OnTheGpu(way) => {
                let mixed = self.mixed_by(way, [a, b], share)?;
                self.in_format(&mixed)
            }
            Way::Fields(ways) => {
                let (What::Record(x), What::Record(y)) = (&a.what, &b.what) else {
                    return Err(NO_KERNEL);
                };
                let fields = ways.iter().zip(x.fields.iter().zip(&y.fields));
                let fields = fields.map(|(way, (a, b))| self.mixed_by(way, [a, b], share));
                let fields = fields.collect::<Result<_, _>>()?;
                let held = self.record(Arc::clone(&x.names), fields)?;
                self.with(held, a.step.into_iter().chain(b.step))
            }
            Way::Own(method) => {
                if self.within == DEEPEST {
                    return Err(NO_KERNEL);
                }
                let method = kernel::Callee {
                    base: *method,
                    types: Arc::default(),
                    around: Around::Outside(TOP, 0),
                    entered: Entered::Inside,
                    slower: None,
                    call: None,
                    from: From::Top,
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
