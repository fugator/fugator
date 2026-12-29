//! The target of a `draw` or a `draw-strokes` (`77-draw`): how it begins, empty (DRAW-24) or with the content of
//! another (DRAW-50), into which of its fields a value mixes (DRAW-91), and what comes out (DRAW-22, DRAW-38,
//! DRAW-48).

use std::ops::Range;
use std::rc::Rc;
use std::sync::Arc;

use super::Walk;
use super::cells::Key;
use super::lifted::one_of;
use super::vertex::numbers;
use crate::column::{Data, Extent, Identity, Names, Of, Raster};
use crate::draw::{
    self, Band, Blend, Changes, Depths, FAR, FieldDrawn, Hit, Kind, MANY, MIDDLE, ONE, PROBES,
    Rays, Touched,
};
use crate::drawing::Mixes;
use crate::half::{half, is_half};
use crate::kernel::Kind::{Bool, Int};
use crate::kernel::Slice;
use crate::library::Vector;
use crate::row::Row;
use crate::scope::{Drawing, OUTPUT_SIZE, Says};
use crate::{Size, Texels};

/// The field of the depths (DRAW-48), and that of a colour where the target has more fields than one.
const DEPTH: &str = "depth";
const COLOR: &str = "color";

pub(super) struct Target {
    pub(super) width: usize,
    pub(super) height: usize,
    size: Extent,
    blend: Blend,
    /// The fields into which the value of a shape mixes.
    fields: Vec<Field>,
    depths: Option<DepthsOfAll>,
    /// The fields that stay as they are (DRAW-91).
    kept: Vec<(String, Raster)>,
    gives: Gives,
    /// The last picture, where only some tiles change.
    last: Option<Last>,
}

/// A picture of which a target keeps all but these tiles.
#[derive(Clone)]
struct Last {
    texels: Raster,
    changes: Rc<Changes>,
}

/// What comes out.
#[derive(Clone)]
enum Gives {
    /// A raster whose texels are no records.
    Raster,
    /// A record of rasters with these fields.
    Rasters(Arc<Names>),
    /// A raster of such records.
    Records(Arc<Names>),
}

struct Field {
    /// Its name, none for the texels themselves of a raster.
    name: Option<String>,
    kind: Kind,
    /// Its texels before anything is drawn, or in a new target the one value of them all.
    before: Before,
    after: After,
}

/// The texels of a field afterwards, as far as the bands are painted.
enum After {
    /// Each component of all texels.
    Many(Vec<Row<f32>>),
    /// One band after the other.
    One(Vec<Data>),
    /// What a device has drawn.
    There(Data),
}

impl After {
    fn texels(self, kind: Kind) -> Data {
        let mut components = match self {
            After::Many(components) => components.into_iter().map(Data::Float),
            After::One(bands) => return one_of(bands),
            After::There(texels) => return texels,
        };
        match kind {
            Kind::Vector(of) => {
                let components: Vec<Data> = components.collect();
                let texels = components[0].len();
                Data::record(&of.names(), components, texels)
            }
            _ => components.next().expect("there is one"),
        }
    }
}

struct DepthsOfAll {
    before: Before,
    after: Vec<f32>,
    /// Those that a device has drawn, in the place of `after`.
    there: Option<Data>,
}

impl DepthsOfAll {
    fn new(before: Before) -> DepthsOfAll {
        DepthsOfAll {
            before,
            after: Vec::new(),
            there: None,
        }
    }
}

#[derive(Clone)]
enum Before {
    All(Data),
    Each(Raster),
}

impl Before {
    fn part(&self, texels: Range<usize>) -> Data {
        match self {
            Before::All(value) => value.pick(&vec![0; texels.len()]),
            Before::Each(raster) => raster.texels().part(texels),
        }
    }

    fn data(&self) -> &Data {
        match self {
            Before::All(value) => value,
            Before::Each(raster) => raster.texels(),
        }
    }

    /// The parts of its values.
    fn holds(&self) -> impl Iterator<Item = Holds<'_>> {
        let parts = match self.data() {
            Data::Record(record) => record.fields(),
            one => std::slice::from_ref(one),
        };
        parts.iter().map(move |part| match (self, part) {
            (Before::All(_), Data::Float(of)) => Holds::One(of[0].to_bits()),
            (Before::All(_), Data::Int(of)) => Holds::One(of[0].cast_unsigned()),
            (Before::All(_), Data::Bool(of)) => Holds::One(of[0].into()),
            (before, Data::Case(_)) => {
                let cases = part.cases().expect("it is an enum");
                match before {
                    Before::All(_) => Holds::One(cases[0] as u32),
                    Before::Each(_) => {
                        Holds::Cases(cases.iter().map(|&case| case as i32).collect())
                    }
                }
            }
            (Before::All(_), _) => unreachable!("an empty target is made of numbers"),
            _ => Holds::Each(part.slice()),
        })
    }

    /// The bits that all texels hold, where they hold the same.
    fn of_all(&self) -> impl Iterator<Item = u32> {
        self.holds().filter_map(|part| part.one())
    }

    /// The names of the enum of its values.
    fn names(&self) -> &Arc<Names> {
        let names = match self.data() {
            Data::Away(of) => of.cases.as_ref(),
            here => here.names_of_cases(),
        };
        names.expect("it is an enum")
    }

    /// The components of its numbers, and where in them the texel at this place of the target lies.
    fn numbers(&self) -> (Vec<&[f32]>, impl Fn(usize) -> usize) {
        let (of, is_one) = match self {
            Before::All(value) => (value, true),
            Before::Each(raster) => (raster.texels(), false),
        };
        let components = numbers(of).expect("it is made of numbers");
        (components, move |texel| if is_one { 0 } else { texel })
    }
}

/// What a target has before a device draws into it.
pub(super) struct Content<'t> {
    pub(super) fields: Vec<Mixes>,
    /// The parts of all these fields, and then the depths, where it has some.
    pub(super) before: Vec<Holds<'t>>,
    pub(super) has_depths: bool,
    /// The parts of the last picture, where it keeps that but for these tiles.
    pub(super) last: Option<(Vec<Slice<'t>>, &'t Changes)>,
}

/// What the texels hold of a part of a field.
pub(super) enum Holds<'t> {
    /// All of them these bits.
    One(u32),
    /// Each its own.
    Each(Slice<'t>),
    /// Each its own number of a case.
    Cases(Vec<i32>),
}

impl Holds<'_> {
    pub(super) fn one(&self) -> Option<u32> {
        match self {
            Holds::One(bits) => Some(*bits),
            Holds::Each(_) | Holds::Cases(_) => None,
        }
    }

    pub(super) fn each(&self) -> Option<Slice<'_>> {
        match self {
            Holds::One(_) => None,
            Holds::Each(texels) => Some(*texels),
            Holds::Cases(cases) => Some(Slice::Int(cases)),
        }
    }
}

/// What a target held before anything was drawn, to tell whether another one holds the same.
pub(super) struct Began {
    size: Extent,
    blend: Blend,
    /// Of each field into which a value mixes, and of the depths.
    before: Vec<Was>,
}

enum Was {
    /// All texels these bits.
    All(Vec<u32>),
    Each(Identity),
}

impl Began {
    pub(super) fn is_that_of(&self, target: &Target) -> bool {
        let mut now = all_before(&target.fields, target.depths.as_ref());
        (self.size, self.blend) == (target.size, target.blend)
            && (self.before.iter()).all(|was| now.next().is_some_and(|now| was.is(now)))
            && now.next().is_none()
    }
}

impl Was {
    fn new(before: &Before) -> Was {
        match before {
            Before::All(_) => Was::All(before.of_all().collect()),
            Before::Each(raster) => Was::Each(raster.identity()),
        }
    }

    fn is(&self, before: &Before) -> bool {
        match (self, before) {
            (Was::All(was), Before::All(_)) => before.of_all().eq(was.iter().copied()),
            (Was::Each(was), Before::Each(raster)) => was.has_the_texels_of(raster),
            _ => false,
        }
    }
}

/// Some rows of the target while the shapes cover them.
pub(super) struct Painting {
    pub(super) band: Band,
    /// The texels into which something is mixed, and those of them whose probes do not all hold the same.
    touched: Touched,
    mixed: Touched,
    onto: Vec<Onto>,
}

/// What a field holds in a band.
enum Onto {
    /// Sixteen probes for each component of each texel (DRAW-40).
    Many(Probes),
    /// The one value of each texel (DRAW-44).
    One(Data),
}

/// What the probes of the texels hold. In one that is not touched they hold what it had before.
#[derive(Default)]
struct Probes {
    /// What all of them hold, for each component of each touched texel.
    all: Vec<f32>,
    /// What each holds, for each component of each texel that is mixed: there `all` no longer counts.
    each: Vec<[f32; MIDDLE]>,
}

impl Walk<'_, '_, '_> {
    /// The target of a drawing in this lane, as it begins.
    pub(super) fn target(
        &mut self,
        (instance, id): Key,
        drawing: &Drawing,
        lane: usize,
    ) -> Result<Target, &'static str> {
        let given = |says| {
            let node = drawing.option(says)?;
            Some(&self.computed((instance, node)).data)
        };
        let blend = match given(Says::Blend) {
            Some(Data::Keyword(words)) => {
                Blend::of(&words[lane]).expect("there is this way to mix")
            }
            Some(_) => unreachable!("the checker gives it the type Keyword"),
            None => Blend::Over,
        };
        let has_depth = match given(Says::Depth) {
            Some(Data::Bool(says)) => says[lane],
            Some(_) => unreachable!("the checker gives it the type Bool"),
            None => false,
        };
        let (drawn, record) = &self.typed.drawn[&id];
        let target = match given(Says::Into) {
            Some(target) => Target::with_the_content(target, lane, has_depth, drawn, blend)?,
            None => {
                let size = match (given(Says::Size), self.scoped.size) {
                    (Some(Data::Size(sizes)), _) => sizes[lane],
                    (Some(_), _) => unreachable!("the checker gives it a size"),
                    (None, Size::Of(width, height)) => Extent::of(&[width, height]),
                    (None, Size::Unknown) => return Err(OUTPUT_SIZE),
                    (None, Size::Without) => {
                        unreachable!("without a size of reference it is an error (DRAW-22)")
                    }
                };
                let far = has_depth.then(|| match given(Says::Camera) {
                    Some(camera) => match camera.field("far") {
                        Some(Data::Float(far)) => far[lane],
                        _ => unreachable!("a camera has it (CAM-03)"),
                    },
                    None => FAR,
                });
                let empty = |kind| self.empty(kind);
                let record = record.map(|of| &self.scoped.types[of].names);
                Target::new(size, far, (drawn, record), blend, empty)
            }
        };
        for _ in 0..target.fields.len() + usize::from(target.depths.is_some()) {
            self.count(target.size)?;
        }
        Ok(target)
    }

    /// The value of an empty texel (DRAW-24), in one lane.
    fn empty(&self, kind: Kind) -> Data {
        match kind {
            Kind::Float => Data::Float(vec![0.0].into()),
            Kind::Int => Data::Int(vec![0].into()),
            Kind::Bool => Data::Bool(vec![false].into()),
            Kind::Vector(of) => {
                let component = match of.of_int {
                    true => Data::Int(vec![0].into()),
                    false => Data::Float(vec![0.0].into()),
                };
                Data::record(&of.names(), vec![component; of.count], 1)
            }
            Kind::Enum(of) => Data::without_payload(&self.scoped.types[of].names, vec![0]),
        }
    }
}

impl Field {
    fn new(name: Option<String>, kind: Kind, before: Before) -> Field {
        Field {
            name,
            kind,
            before,
            after: After::One(Vec::new()),
        }
    }

    /// The mean of the sixteen probes of a texel (DRAW-42), as the raster holds it (RASTER-50).
    fn rounded(&self, mean: f32) -> f32 {
        match self.kind == Kind::Vector(Vector::COLOR) {
            true => half(mean),
            false => mean,
        }
    }
}

/// What a texel gives whose sixteen probes hold what it had, for each of these.
fn untouched(field: &Field, before: &[f32], after: &mut [f32]) {
    /// So many at once.
    const AT_ONCE: usize = 16;
    let all_the_same = |x: f32| field.rounded(draw::mean(&[x; MIDDLE]));
    let is_a_color = field.kind == Kind::Vector(Vector::COLOR);
    let (before, after) = (before.chunks(AT_ONCE), after.chunks_mut(AT_ONCE));
    for (before, after) in before.zip(after) {
        // The sum of sixteen times the same number of binary16 is exact, so their mean is that number.
        if is_a_color && before.iter().fold(true, |all, &x| all & is_half(x)) {
            after.copy_from_slice(before);
        } else {
            for (after, &x) in after.iter_mut().zip(before) {
                *after = all_the_same(x);
            }
        }
    }
}

/// What is there in each field that is drawn into, and in that of the depths.
fn all_before<'t>(
    fields: &'t [Field],
    depths: Option<&'t DepthsOfAll>,
) -> impl Iterator<Item = &'t Before> {
    let before = fields.iter().map(|field| &field.before);
    before.chain(depths.map(|depths| &depths.before))
}

impl Target {
    /// Brings what is drawn into from the device, where the CPU mixes it, and puts there what it keeps of the last picture. The
    /// fields that stay as they are stay on the device.
    pub(super) fn bring(&mut self) -> Result<(), &'static str> {
        for before in all_before(&self.fields, self.depths.as_ref()) {
            if let Before::Each(raster) = before {
                raster.texels().bring()?;
            }
        }
        if let Some(last) = &self.last {
            let texels = last.texels.texels();
            texels.bring()?;
            let components = numbers(texels).expect("a colour is made of numbers");
            let After::Many(after) = &mut self.fields[0].after else {
                unreachable!("a colour has many probes")
            };
            for (after, last) in after.iter_mut().zip(components) {
                after.copy_from_slice(last);
            }
        }
        Ok(())
    }

    /// Whether it may keep some tiles of the last picture: one of colours alone.
    pub(super) fn may_keep_tiles(&self) -> bool {
        let of_a_color = |field: &Field| field.kind == Kind::Vector(Vector::COLOR);
        matches!(self.gives, Gives::Raster) && self.fields.iter().all(of_a_color)
    }

    /// Only these tiles are drawn; all others keep what this picture has, which came from a target that began as this one
    /// does.
    pub(super) fn keeps_but(&mut self, picture: &Data, changes: Changes) {
        let Data::Raster(rasters) = picture else {
            unreachable!("it gives one raster (`may_keep_tiles`)")
        };
        self.last = Some(Last {
            texels: rasters[0].clone(),
            changes: Rc::new(changes),
        });
    }

    /// Lets all of it be drawn. Whether some tiles were to keep the last picture.
    pub(super) fn keeps_nothing(&mut self) -> bool {
        self.last.take().is_some()
    }

    /// What a device draws onto.
    pub(super) fn content(&self) -> Content<'_> {
        let mixes = |field: &Field| match field.kind {
            Kind::Vector(Vector::COLOR) => Mixes::AsAColor,
            Kind::Vector(of) if of.of_int => Mixes::Never(of.count, Int),
            Kind::Vector(of) => Mixes::AsNumbers(of.count),
            Kind::Float => Mixes::AsNumbers(1),
            Kind::Int | Kind::Enum(_) => Mixes::Never(1, Int),
            Kind::Bool => Mixes::Never(1, Bool),
        };
        let before = all_before(&self.fields, self.depths.as_ref());
        Content {
            fields: self.fields.iter().map(mixes).collect(),
            before: before.flat_map(Before::holds).collect(),
            has_depths: self.depths.is_some(),
            last: self.last.as_ref().map(|last| {
                let parts = last.texels.texels().fields().iter();
                (parts.map(Data::slice).collect(), &*last.changes)
            }),
        }
    }

    /// The same, to tell later whether another target begins so; none where it has fields that nothing is drawn into.
    pub(super) fn began(&self) -> Option<Began> {
        let before = all_before(&self.fields, self.depths.as_ref());
        self.kept.is_empty().then(|| Began {
            size: self.size,
            blend: self.blend,
            before: before.map(Was::new).collect(),
        })
    }

    /// How many plain values all its texels hold.
    pub(super) fn values(&self) -> usize {
        let fields = self.fields.iter().map(|field| match field.kind {
            Kind::Vector(of) => of.count,
            _ => 1,
        });
        let of_a_texel = fields.sum::<usize>() + usize::from(self.depths.is_some());
        of_a_texel.saturating_mul(self.width * self.height)
    }

    /// The names of the fields into which a value mixes.
    pub(super) fn drawn(&self) -> Vec<Option<String>> {
        let names = self.fields.iter().map(|field| field.name.clone());
        names.collect()
    }

    /// Takes the texels that a device has drawn onto [`Target::content`], a raster for each part of each field and then the
    /// depths.
    pub(super) fn is_drawn(&mut self, parts: Vec<Data>) {
        let texels = self.width * self.height;
        let mut parts = parts.into_iter();
        for field in &mut self.fields {
            let mut next = || parts.next().expect("the device gives each part");
            let drawn = match field.kind {
                Kind::Vector(of) => {
                    let parts = (0..of.count).map(|_| next());
                    Data::record(&of.names(), parts.collect(), texels)
                }
                Kind::Enum(_) => {
                    let names = field.before.names();
                    match next() {
                        Data::Away(cases) => Data::Away(Rc::new(cases.of_an_enum(names))),
                        cases => Data::without_payload(names, cases.numbers_of_cases()),
                    }
                }
                Kind::Float | Kind::Int | Kind::Bool => next(),
            };
            field.after = After::There(drawn);
        }
        if let Some(depths) = &mut self.depths {
            depths.there = parts.next();
        }
    }

    /// The same target before anything is drawn.
    pub(super) fn again(&self) -> Target {
        let fields = self
            .fields
            .iter()
            .map(|field| Field::new(field.name.clone(), field.kind, field.before.clone()));
        let depths = self.depths.as_ref();
        let depths = depths.map(|depths| DepthsOfAll::new(depths.before.clone()));
        let (kept, gives) = (self.kept.clone(), self.gives.clone());
        Target {
            last: self.last.clone(),
            ..Target::of(self.size, self.blend, fields.collect(), depths, kept, gives)
        }
    }

    /// How its shapes mix.
    pub(super) fn blend(&self) -> Blend {
        self.blend
    }

    fn new(
        size: Extent,
        far: Option<f32>,
        (drawn, record): (&[FieldDrawn], Option<&Arc<Names>>),
        blend: Blend,
        empty: impl Fn(Kind) -> Data,
    ) -> Target {
        let is_a_raster = far.is_none() && matches!(drawn, [(None, _)]);
        let field = |(name, kind): &FieldDrawn| {
            let kind = kind.expect("the checker lets no other be drawn (DRAW-99)");
            let of_a_color = (!is_a_raster).then(|| COLOR.to_string());
            Field::new(name.clone().or(of_a_color), kind, Before::All(empty(kind)))
        };
        let fields: Vec<Field> = drawn.iter().map(field).collect();
        let names = fields.iter().filter_map(|field| field.name.clone());
        let names = far.map(|_| DEPTH.to_string()).into_iter().chain(names);
        let gives = match record {
            _ if is_a_raster => Gives::Raster,
            // LAYER-01.
            Some(record) if far.is_none() => Gives::Records(Arc::clone(record)),
            _ => Gives::Rasters(Arc::new(Names {
                name: String::new(),
                parts: names.collect(),
                of: Of::Rasters,
            })),
        };
        let far = far.map(|far| Before::All(Data::Float(vec![far].into())));
        let depths = far.map(DepthsOfAll::new);
        Target::of(size, blend, fields, depths, Vec::new(), gives)
    }

    /// The target that `:into` names, whose rasters lie in this lane.
    pub(super) fn with_the_content(
        of: &Data,
        lane: usize,
        has_depth: bool,
        drawn: &[FieldDrawn],
        blend: Blend,
    ) -> Result<Target, &'static str> {
        let raster = |of: &Data| match of {
            Data::Raster(rasters) => rasters[lane].clone(),
            _ => unreachable!("the checker gives a target its rasters"),
        };
        let of_these = |names: &Arc<Names>, raster: &dyn Fn(usize) -> Raster| {
            let names = names.parts.iter().cloned().enumerate();
            names.map(|(k, name)| (Some(name), raster(k))).collect()
        };
        let (mut rasters, gives): (Vec<(Option<String>, Raster)>, Gives) = match of {
            // A raster of records is a record of rasters, too (RASTER-08).
            Data::Raster(_) => {
                let whole = raster(of);
                match whole.texels() {
                    Data::Record(record) if whole.texels().vector().is_none() => {
                        let names = Arc::clone(record.names());
                        (of_these(&names, &|k| whole.part(k)), Gives::Records(names))
                    }
                    _ => (vec![(None, whole)], Gives::Raster),
                }
            }
            Data::Record(record) => {
                let fields = |k: usize| raster(&of.fields()[k]);
                let names = Arc::clone(record.names());
                (of_these(&names, &fields), Gives::Rasters(names))
            }
            _ => unreachable!("the checker gives a target its rasters"),
        };
        let mut take = |name: Option<&str>| {
            let place = rasters
                .iter()
                .position(|(other, _)| other.as_deref() == name);
            Some(rasters.remove(place?).1)
        };
        let depths = has_depth.then(|| {
            let raster = take(Some(DEPTH)).expect("the checker sees it (DRAW-51)");
            DepthsOfAll::new(Before::Each(raster))
        });
        let field = |(name, kind): &FieldDrawn| {
            let kind = kind.expect("the checker lets no other be drawn (DRAW-93)");
            let (name, raster) = match (name, take(name.as_deref())) {
                (name, Some(raster)) => (name.clone(), raster),
                (_, None) => {
                    let raster = take(Some(COLOR)).expect("the checker sees it (DRAW-92)");
                    (Some(COLOR.to_string()), raster)
                }
            };
            Field::new(name, kind, Before::Each(raster))
        };
        let fields: Vec<Field> = drawn.iter().map(field).collect();
        let mut size = None;
        for before in all_before(&fields, depths.as_ref()) {
            if let Before::Each(raster) = before {
                size = size.or(Some(raster.size));
            }
        }
        let kept = rasters
            .into_iter()
            .filter_map(|(name, raster)| Some((name?, raster)));
        let kept: Vec<(String, Raster)> = kept.collect();
        let size = size.or(kept.first().map(|(_, raster)| raster.size));
        let size = size.expect("a target has a raster");
        Ok(Target::of(size, blend, fields, depths, kept, gives))
    }

    fn of(
        size: Extent,
        blend: Blend,
        mut fields: Vec<Field>,
        depths: Option<DepthsOfAll>,
        kept: Vec<(String, Raster)>,
        gives: Gives,
    ) -> Target {
        let &[width, height] = size.sides() else {
            unreachable!("the checker draws only in two directions (DRAW-94)")
        };
        let (width, height) = (width as usize, height as usize);
        for field in &mut fields {
            if !field.kind.has_one_probe() {
                let components = match field.kind {
                    Kind::Vector(of) => of.count,
                    _ => 1,
                };
                let all = || Row::any(0.0, width * height);
                field.after = After::Many((0..components).map(|_| all()).collect());
            }
        }
        Target {
            width,
            height,
            size,
            blend,
            fields,
            depths,
            kept,
            gives,
            last: None,
        }
    }

    /// How many plain values the probes of a band hold.
    pub(super) fn probes(&self) -> usize {
        let fields = self.fields.iter().map(|field| match field.kind {
            Kind::Vector(of) if !of.of_int => MIDDLE * of.count,
            Kind::Float => MIDDLE,
            _ => 1,
        });
        let of_a_texel = fields.sum::<usize>() + self.depths.as_ref().map_or(0, |_| PROBES);
        of_a_texel * self.width * draw::rows_of_a_band(self.width).min(self.height)
    }

    /// The next rows from this one on in which something changes, as they are before anything is drawn; none after the last.
    pub(super) fn paint_from(&self, row: usize) -> Option<Painting> {
        let most = draw::rows_of_a_band(self.width);
        let [rows, columns] = match &self.last {
            Some(last) => last.changes.next(row, most)?,
            None => [row..self.height.min(row + most), 0..self.width],
        };
        if rows.is_empty() {
            return None;
        }
        let texels = rows.start * self.width..rows.end * self.width;
        let onto = self
            .fields
            .iter()
            .map(|field| match field.kind.has_one_probe() {
                true => Onto::One(field.before.part(texels.clone())),
                false => Onto::Many(Probes::default()),
            });
        let onto: Vec<Onto> = onto.collect();
        // The depth of a texel comes from the sixteen, too (DRAW-49).
        let by_the_depths = if self.depths.is_some() { MANY } else { 0 };
        let wanted = onto.iter().fold(by_the_depths, |all, onto| match onto {
            Onto::Many(_) => all | MANY,
            Onto::One(_) => all | ONE,
        });
        let depths = self.depths.as_ref().map(|depths| {
            let Data::Float(depths) = depths.before.part(texels.clone()) else {
                unreachable!("the checker gives it the type Float (DRAW-51)")
            };
            Depths::new(depths)
        });
        let [touched, mixed] = [(); 2].map(|()| Touched::new(texels.len()));
        let band = Band {
            columns,
            ..Band::new(self.width, rows, wanted, depths)
        };
        Some(Painting {
            band,
            touched,
            mixed,
            onto,
        })
    }

    /// Mixes the values of these hits, in their order, into the probes (DRAW-43).
    pub(super) fn mix(&self, painting: &mut Painting, hits: &[Hit], values: &Data) {
        let first = painting.band.rows.start * self.width;
        let place = |hit: &Hit| {
            let texel = hit.texel as usize;
            let mixed = match hit.probes & MANY == MANY {
                true => painting.mixed.known(texel),
                false => Some(painting.mixed.place(texel)),
            };
            (painting.touched.place(texel), mixed)
        };
        let places: Vec<(usize, Option<usize>)> = hits.iter().map(place).collect();
        for (field, onto) in self.fields.iter().zip(&mut painting.onto) {
            // DRAW-91.
            let values = field
                .name
                .as_deref()
                .and_then(|name| values.field(name))
                .unwrap_or(values);
            match onto {
                Onto::Many(probes) => {
                    let components = numbers(values).expect("it is made of numbers");
                    let (before, lane_of) = field.before.numbers();
                    let count = components.len();
                    let is_a_color = field.kind == Kind::Vector(Vector::COLOR);
                    for (lane, (hit, &(place, mixed))) in hits.iter().zip(&places).enumerate() {
                        let mut value = [0.0; 4];
                        for (value, of) in value.iter_mut().zip(&components) {
                            *value = of[lane];
                        }
                        let through = is_a_color.then_some(1.0 - value[3]);
                        let value = &value[..count];
                        // The places come one after the other.
                        if place * count == probes.all.len() {
                            let texel = lane_of(first + hit.texel as usize);
                            probes.all.extend(before.iter().map(|of| of[texel]));
                        }
                        let all = &mut probes.all[place * count..][..count];
                        let Some(mixed) = mixed else {
                            for (onto, &value) in all.iter_mut().zip(value) {
                                *onto = self.blend.mixed(*onto, value, through);
                            }
                            continue;
                        };
                        if mixed * count == probes.each.len() {
                            probes.each.extend(all.iter().map(|&x| [x; MIDDLE]));
                        }
                        let onto = &mut probes.each[mixed * count..][..count];
                        self.blend.mix(hit.probes, onto, value, through);
                    }
                }
                Onto::One(held) => {
                    let texels = held.len();
                    let mut from: Vec<usize> = (0..texels).collect();
                    for (lane, hit) in hits
                        .iter()
                        .enumerate()
                        .filter(|(_, hit)| hit.probes & ONE > 0)
                    {
                        from[hit.texel as usize] = texels + lane;
                    }
                    *held = Data::joined(&[(held, 0, texels), (values, 0, hits.len())]).pick(&from);
                }
            }
        }
    }

    /// Takes the texels of a band whose shapes are all drawn (DRAW-42, DRAW-48).
    pub(super) fn take(&mut self, painting: Painting) {
        let Band { rows, columns, .. } = &painting.band;
        let texels = rows.start * self.width..rows.end * self.width;
        // What it does not keep of the last picture.
        let (at_once, columns) = match columns.len() == self.width {
            true => (texels.len(), 0..texels.len()),
            false => (self.width, columns.clone()),
        };
        let rows = (0..texels.len()).step_by(at_once.max(1));
        let changed = rows.map(|row| row + columns.start..row + columns.end);
        for (field, onto) in self.fields.iter_mut().zip(painting.onto) {
            let mut after = std::mem::replace(&mut field.after, After::One(Vec::new()));
            match (onto, &mut after) {
                (Onto::One(texels), After::One(after)) => after.push(texels),
                (Onto::Many(probes), After::Many(after)) => {
                    let (before, _) = field.before.numbers();
                    let count = before.len();
                    for (n, (before, after)) in before.into_iter().zip(after).enumerate() {
                        let after = &mut after[texels.clone()];
                        for changed in changed.clone() {
                            let after = &mut after[changed.clone()];
                            match &field.before {
                                Before::All(_) => {
                                    untouched(field, before, &mut after[..1]);
                                    after.fill(after[0]);
                                }
                                Before::Each(_) => {
                                    let before = &before[texels.clone()][changed];
                                    untouched(field, before, after);
                                }
                            }
                        }
                        let all = probes.all.iter().skip(n).step_by(count);
                        for (&texel, &x) in painting.touched.texels().iter().zip(all) {
                            after[texel] = field.rounded(draw::mean(&[x; MIDDLE]));
                        }
                        let each = probes.each.iter().skip(n).step_by(count);
                        for (&texel, probes) in painting.mixed.texels().iter().zip(each) {
                            after[texel] = field.rounded(draw::mean(probes));
                        }
                    }
                }
                _ => unreachable!("a field has many probes from its first band to its last"),
            }
            field.after = after;
        }
        if let (Some(depths), Some(of_the_band)) = (&mut self.depths, painting.band.depths) {
            depths.after.extend_from_slice(&of_the_band.least());
        }
    }

    /// The fields once all bands are drawn, a raster for each part of them, and then the depths.
    pub(super) fn painted(self) -> Vec<Texels> {
        let mut parts = Vec::new();
        for field in self.fields {
            let texels = field.after.texels(field.kind);
            match &texels {
                Data::Record(record) => parts.extend(record.fields().iter().map(Data::as_texels)),
                Data::Case(_) => {
                    let cases = texels.cases().expect("it is an enum");
                    parts.push(Texels::Int(cases.iter().map(|&case| case as i32).collect()));
                }
                part => parts.push(part.as_texels()),
            }
        }
        parts.extend(self.depths.map(|depths| Texels::Float(depths.after)));
        parts
    }

    /// What comes out once all bands are drawn, in one lane.
    pub(super) fn done(self) -> Data {
        let depths = |of: DepthsOfAll| of.there.unwrap_or_else(|| Data::Float(of.after.into()));
        let mut depths = self.depths.map(depths);
        let size = self.size;
        let mut fields: Vec<(Option<String>, Raster)> = self
            .fields
            .into_iter()
            .map(|field| {
                let texels = field.after.texels(field.kind);
                (field.name, Raster::new(size, Rc::new(texels)))
            })
            .collect();
        fields.extend(
            self.kept
                .into_iter()
                .map(|(name, raster)| (Some(name), raster)),
        );
        fields.extend(
            depths
                .take()
                .map(|of| (Some(DEPTH.to_string()), Raster::new(size, Rc::new(of)))),
        );
        let raster_of = |name: &String| {
            let mut fields = fields.iter();
            let field = fields.find(|(other, _)| other.as_ref() == Some(name));
            &field.expect("each field is drawn or kept").1
        };
        match self.gives {
            Gives::Raster => Data::Raster(vec![fields[0].1.clone()]),
            Gives::Rasters(names) => {
                let rasters = names
                    .parts
                    .iter()
                    .map(|name| Data::Raster(vec![raster_of(name).clone()]));
                Data::record(&names, rasters.collect(), 1)
            }
            Gives::Records(names) => {
                let texels = names
                    .parts
                    .iter()
                    .map(|name| raster_of(name).texels().clone());
                let texels = Data::record(&names, texels.collect(), size.texels() as usize);
                Data::Raster(vec![Raster::new(size, Rc::new(texels))])
            }
        }
    }

    /// The rays of a view through its probes.
    pub(super) fn rays(&self, view: draw::View) -> Rays {
        Rays::new(view, self.width, self.height)
    }
}
