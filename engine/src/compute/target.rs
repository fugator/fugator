//! The target of a `draw` or a `draw-strokes` (`77-draw`): how it begins, empty (DRAW-24) or with the content of
//! another (DRAW-50), into which of its fields a value mixes (DRAW-91), and what comes out (DRAW-22, DRAW-38,
//! DRAW-48).

use std::ops::Range;
use std::rc::Rc;

use super::Walk;
use super::cells::Key;
use super::lifted::one_of;
use super::vertex::numbers;
use crate::check::NON_FINITE;
use crate::column::{Data, Extent, Names, Of, Raster};
use crate::draw::{
    self, Band, Blend, FAR, FieldDrawn, Hit, Kind, MANY, MIDDLE, ONE, PROBES, Rays, Watched,
};
use crate::half::half;
use crate::library::Vector;
use crate::scope::{Drawing, OUTPUT_SIZE, Says};
use crate::{Lack, Size};

/// The field of the depths (DRAW-48), and that of a colour where the target has more fields than one.
const DEPTH: &str = "depth";
const COLOR: &str = "color";

/// How many texels are painted at once, as far as a row has not more: each has seventeen probes.
const IN_A_BAND: usize = 1 << 14;

pub(super) struct Target {
    pub(super) width: usize,
    pub(super) height: usize,
    size: Extent,
    blend: Blend,
    /// The fields into which the value of a shape mixes.
    fields: Vec<Field>,
    depths: Option<Depths>,
    /// The fields that stay as they are (DRAW-91).
    kept: Vec<(String, Raster)>,
    gives: Gives,
}

/// What comes out.
enum Gives {
    /// A raster whose texels are no records.
    Raster,
    /// A record of rasters with these fields.
    Rasters(Rc<Names>),
    /// A raster of such records.
    Records(Rc<Names>),
}

struct Field {
    /// Its name, none for the texels themselves of a raster.
    name: Option<String>,
    kind: Kind,
    /// Its texels before anything is drawn, or in a new target the one value of them all.
    before: Before,
    /// Its texels afterwards, in the order of the bands.
    after: Vec<Data>,
}

struct Depths {
    before: Before,
    after: Vec<f32>,
}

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
}

/// Some rows of the target while the shapes cover them.
pub(super) struct Painting {
    pub(super) band: Band,
    /// How many of the shapes have covered it.
    pub(super) shapes: usize,
    onto: Vec<Onto>,
}

/// What a field holds in a band.
enum Onto {
    /// The sixteen probes of each component of each texel (DRAW-40).
    Many(Vec<[f32; MIDDLE]>),
    /// The one value of each texel (DRAW-44).
    One(Data),
}

impl Walk<'_, '_, '_> {
    /// Whether a drawing names behind `:blend` in some lane a way to mix that there is not: then it has no value there
    /// (DRAW-96).
    pub(super) fn mixes_in_no_way(
        &mut self,
        instance: usize,
        drawing: &Drawing,
        active: &[bool],
    ) -> bool {
        let Some(node) = drawing.option(Says::Blend) else {
            return false;
        };
        let Data::Keyword(words) = &self.computed((instance, node)).data else {
            unreachable!("the checker gives it the type Keyword")
        };
        let fails = active.iter().zip(words);
        let fails = fails.map(|(&on, word)| on && Blend::of(word).is_none());
        let fails: Vec<bool> = fails.collect();
        self.fails(&fails, &Lack::of("blend"));
        fails.contains(&true)
    }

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
            Some(target) => Target::with_the_content(target, lane, has_depth, drawn, blend),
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

impl Target {
    fn new(
        size: Extent,
        far: Option<f32>,
        (drawn, record): (&[FieldDrawn], Option<&Rc<Names>>),
        blend: Blend,
        empty: impl Fn(Kind) -> Data,
    ) -> Target {
        let is_a_raster = far.is_none() && matches!(drawn, [(None, _)]);
        let field = |(name, kind): &FieldDrawn| {
            let kind = kind.expect("the checker lets no other be drawn (DRAW-99)");
            let of_a_color = (!is_a_raster).then(|| COLOR.to_string());
            Field {
                name: name.clone().or(of_a_color),
                kind,
                before: Before::All(empty(kind)),
                after: Vec::new(),
            }
        };
        let fields: Vec<Field> = drawn.iter().map(field).collect();
        let names = fields.iter().filter_map(|field| field.name.clone());
        let names = far.map(|_| DEPTH.to_string()).into_iter().chain(names);
        let gives = match record {
            _ if is_a_raster => Gives::Raster,
            // LAYER-01.
            Some(record) if far.is_none() => Gives::Records(Rc::clone(record)),
            _ => Gives::Rasters(Rc::new(Names {
                name: String::new(),
                parts: names.collect(),
                of: Of::Rasters,
            })),
        };
        let depths = far.map(|far| Depths {
            before: Before::All(Data::Float(vec![far].into())),
            after: Vec::new(),
        });
        Target::of(size, blend, fields, depths, Vec::new(), gives)
    }

    /// The target that `:into` names, whose rasters lie in this lane.
    fn with_the_content(
        of: &Data,
        lane: usize,
        has_depth: bool,
        drawn: &[FieldDrawn],
        blend: Blend,
    ) -> Target {
        let raster = |of: &Data| match of {
            Data::Raster(rasters) => rasters[lane].clone(),
            _ => unreachable!("the checker gives a target its rasters"),
        };
        let of_these = |names: &Rc<Names>, raster: &dyn Fn(usize) -> Raster| {
            let names = names.parts.iter().cloned().enumerate();
            names.map(|(k, name)| (Some(name), raster(k))).collect()
        };
        let (mut rasters, gives): (Vec<(Option<String>, Raster)>, Gives) = match of {
            // A raster of records is a record of rasters, too (RASTER-08).
            Data::Raster(_) => {
                let whole = raster(of);
                match whole.texels() {
                    Data::Record(record) if whole.texels().vector().is_none() => {
                        let names = Rc::clone(record.names());
                        (of_these(&names, &|k| whole.part(k)), Gives::Records(names))
                    }
                    _ => (vec![(None, whole)], Gives::Raster),
                }
            }
            Data::Record(record) => {
                let fields = |k: usize| raster(&of.fields()[k]);
                let names = Rc::clone(record.names());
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
        let depths = has_depth.then(|| Depths {
            before: Before::Each(take(Some(DEPTH)).expect("the checker sees it (DRAW-51)")),
            after: Vec::new(),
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
            Field {
                name,
                kind,
                before: Before::Each(raster),
                after: Vec::new(),
            }
        };
        let fields: Vec<Field> = drawn.iter().map(field).collect();
        let before = fields.iter().map(|field| &field.before);
        let mut before = before.chain(depths.iter().map(|depths| &depths.before));
        let size = before.find_map(|before| match before {
            Before::Each(raster) => Some(raster.size),
            Before::All(_) => None,
        });
        let kept = rasters
            .into_iter()
            .filter_map(|(name, raster)| Some((name?, raster)));
        let kept: Vec<(String, Raster)> = kept.collect();
        let size = size.or(kept.first().map(|(_, raster)| raster.size));
        let size = size.expect("a target has a raster");
        Target::of(size, blend, fields, depths, kept, gives)
    }

    fn of(
        size: Extent,
        blend: Blend,
        fields: Vec<Field>,
        depths: Option<Depths>,
        kept: Vec<(String, Raster)>,
        gives: Gives,
    ) -> Target {
        let &[width, height] = size.sides() else {
            unreachable!("the checker draws only in two directions (DRAW-94)")
        };
        let (width, height) = (width as usize, height as usize);
        Target {
            width,
            height,
            size,
            blend,
            fields,
            depths,
            kept,
            gives,
        }
    }

    /// How many rows are painted at once.
    fn rows_of_a_band(&self) -> usize {
        (IN_A_BAND / self.width).max(1)
    }

    /// How many plain values the probes of a band hold.
    pub(super) fn probes(&self) -> usize {
        let fields = self.fields.iter().map(|field| match field.kind {
            Kind::Vector(of) if !of.of_int => MIDDLE * of.count,
            Kind::Float => MIDDLE,
            _ => 1,
        });
        let of_a_texel = fields.sum::<usize>() + self.depths.as_ref().map_or(0, |_| PROBES);
        of_a_texel * self.width * self.rows_of_a_band().min(self.height)
    }

    /// The next rows from this one on, as they are before anything is drawn; none after the last.
    pub(super) fn paint_from(&self, row: usize) -> Option<Painting> {
        let rows = row..self.height.min(row + self.rows_of_a_band());
        if rows.is_empty() {
            return None;
        }
        let texels = rows.start * self.width..rows.end * self.width;
        let onto = self.fields.iter().map(|field| {
            let before = field.before.part(texels.clone());
            if field.kind.has_one_probe() {
                return Onto::One(before);
            }
            let components = numbers(&before).expect("it is made of numbers");
            let texels = 0..texels.len();
            let probes =
                texels.flat_map(|texel| components.iter().map(move |of| [of[texel]; MIDDLE]));
            Onto::Many(probes.collect())
        });
        let onto: Vec<Onto> = onto.collect();
        // The depth of a texel comes from the sixteen, too (DRAW-49).
        let by_the_depths = if self.depths.is_some() { MANY } else { 0 };
        let wanted = onto.iter().fold(by_the_depths, |all, onto| match onto {
            Onto::Many(_) => all | MANY,
            Onto::One(_) => all | ONE,
        });
        let depths = self.depths.as_ref().map(|depths| {
            let Data::Float(depths) = depths.before.part(texels) else {
                unreachable!("the checker gives it the type Float (DRAW-51)")
            };
            depths.iter().map(|&depth| [depth; PROBES]).collect()
        });
        let band = Band {
            width: self.width,
            rows,
            wanted,
            depths,
            hits: Vec::new(),
        };
        Some(Painting {
            band,
            shapes: 0,
            onto,
        })
    }

    /// Mixes the values of these hits, in their order, into the probes (DRAW-43).
    pub(super) fn mix(
        &self,
        painting: &mut Painting,
        hits: &[Hit],
        values: &Data,
        steps: &Watched,
    ) {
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
                    let is_a_color = field.kind == Kind::Vector(Vector::COLOR);
                    for (lane, hit) in hits.iter().enumerate() {
                        let mut value = [0.0; 4];
                        for (value, of) in value.iter_mut().zip(&components) {
                            *value = of[lane];
                        }
                        let first = hit.texel as usize * components.len();
                        let onto = &mut probes[first..][..components.len()];
                        let opacity = is_a_color.then_some(value[3]);
                        let value = &value[..components.len()];
                        self.blend.mix(hit.probes, onto, value, opacity, steps);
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
    pub(super) fn take(&mut self, painting: Painting, steps: &Watched) -> Result<(), &'static str> {
        for (field, onto) in self.fields.iter_mut().zip(painting.onto) {
            let texels = match onto {
                Onto::One(texels) => texels,
                Onto::Many(probes) => {
                    let mut means: Vec<f32> =
                        probes.iter().map(|of| draw::mean(of, steps)).collect();
                    let (count, names) = match field.kind {
                        Kind::Vector(of) => (of.count, Some(of.names())),
                        _ => (1, None),
                    };
                    if field.kind == Kind::Vector(Vector::COLOR) {
                        // RASTER-50.
                        for mean in &mut means {
                            *mean = half(*mean).ok_or(NON_FINITE)?;
                        }
                    }
                    let component =
                        |n: usize| means.iter().skip(n).step_by(count).copied().collect();
                    let mut components = (0..count).map(|n| Data::Float(component(n)));
                    match names {
                        Some(names) => {
                            Data::record(&names, components.collect(), means.len() / count)
                        }
                        None => components.next().expect("there is one"),
                    }
                }
            };
            field.after.push(texels);
        }
        if let (Some(depths), Some(of_the_band)) = (&mut self.depths, &painting.band.depths) {
            depths.after.extend(of_the_band.iter().map(draw::least));
        }
        Ok(())
    }

    /// What comes out once all bands are drawn, in one lane.
    pub(super) fn done(self) -> Data {
        let mut depths = self.depths.map(|depths| Data::Float(depths.after.into()));
        let size = self.size;
        let mut fields: Vec<(Option<String>, Raster)> = self
            .fields
            .into_iter()
            .map(|field| (field.name, Raster::new(size, Rc::new(one_of(field.after)))))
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
    pub(super) fn rays(&self, view: draw::View, steps: &Watched) -> Rays {
        Rays::new(view, self.width, self.height, steps)
    }
}
