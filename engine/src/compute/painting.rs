//! How the values of the texels that shapes cover mix into a target (`77-draw`): band by band into its probes (DRAW-43), and
//! from these into its texels (DRAW-42). A band has nothing to do with another one, so several threads share them.

use std::ops::Range;

use super::target::{After, Before, Field};
use super::vertex::numbers;
use crate::column::Data;
use crate::draw::{self, Band, Blend, Hit, Kind, MANY, MIDDLE, ONE, Touched};
use crate::half::{half, is_half};
use crate::library::Vector;

/// So many hits are worth a thread.
const HITS_OF_A_THREAD: usize = 1 << 12;

/// Some rows of the target while the shapes cover them.
pub(super) struct Painting {
    pub(super) band: Band,
    /// The texels into which something is mixed, and those of them whose probes do not all hold the same.
    touched: Touched,
    mixed: Touched,
    pub(super) onto: Vec<Onto>,
    /// Whether all shapes have covered it and its texels are in the target.
    pub(super) is_done: bool,
}

/// What a field holds in a band.
pub(super) enum Onto {
    /// Sixteen probes for each component of each texel (DRAW-40).
    Many(Probes),
    /// The one value of each texel (DRAW-44).
    One(Data),
}

/// What the probes of the texels hold. In one that is not touched they hold what it had before.
#[derive(Default)]
pub(super) struct Probes {
    /// What all of them hold, for each component of each touched texel.
    all: Vec<f32>,
    /// What each holds, for each component of each texel that is mixed: there `all` no longer counts.
    each: Vec<[f32; MIDDLE]>,
}

/// The numbers of a field with many probes, as all threads read them.
struct Numbers<'t> {
    /// For each component those that mix in, of all hits of all these bands.
    values: Vec<&'t [f32]>,
    /// For each component what the texels of the target held before: all of them this one, or each its own.
    before: Vec<&'t [f32]>,
    is_one: bool,
    is_a_color: bool,
}

/// A band for one thread.
struct Mix<'t> {
    band: &'t Band,
    touched: &'t mut Touched,
    mixed: &'t mut Touched,
    /// Its hits among those of all these bands, and its texels in the target.
    lanes: Range<usize>,
    texels: Range<usize>,
    /// Each field with many probes, and where the texels of each component go once all shapes are drawn.
    fields: Vec<(&'t Numbers<'t>, &'t mut Probes, Vec<&'t mut [f32]>)>,
    is_done: bool,
}

/// How many of these threads are worth so many hits.
pub(super) fn worth(hits: usize, threads: usize) -> usize {
    threads.min(hits / HITS_OF_A_THREAD + 1)
}

/// What of the value of a shape mixes into a field (DRAW-91).
fn of_the_field<'v>(name: Option<&str>, values: &'v Data) -> &'v Data {
    name.and_then(|name| values.field(name)).unwrap_or(values)
}

/// Mixes the values of the hits of these bands, one band after the other, into the probes, and puts the texels of those
/// that all these shapes have covered into the target: they are done, and the others go on. So many threads share them.
pub(super) fn mix(
    (fields, blend, width): (&mut [Field], Blend, usize),
    paintings: &mut [Painting],
    values: Option<&Data>,
    (shapes, threads): (usize, usize),
) {
    let hits = paintings.iter().map(|of| of.band.hits.len()).sum::<usize>();
    let threads = worth(hits, threads);
    // Without a hit they say nothing of their type.
    let values = values.filter(|_| hits > 0);
    if let Some(values) = values {
        mix_in_the_middle(fields, paintings, values);
    }
    let (mut numbers_of, mut left) = (Vec::new(), Vec::new());
    for field in fields {
        let After::Many(after) = &mut field.after else {
            continue;
        };
        let values = values.map(|values| of_the_field(field.name.as_deref(), values));
        let (before, is_one) = match &field.before {
            Before::All(value) => (value, true),
            Before::Each(raster) => (raster.texels(), false),
        };
        numbers_of.push(Numbers {
            values: values.map_or_else(Vec::new, |of| numbers(of).expect("it is made of numbers")),
            before: numbers(before).expect("it is made of numbers"),
            is_one,
            is_a_color: field.kind == Kind::Vector(Vector::COLOR),
        });
        left.push(after.iter_mut().map(|of| &mut of[..]).collect::<Vec<_>>());
    }
    // Where what is left of the target begins, and the hits of the next band.
    let (mut begin, mut lane) = (0, 0);
    let mut bands = Vec::new();
    for painting in paintings.iter_mut().filter(|painting| !painting.is_done) {
        let Painting {
            band,
            touched,
            mixed,
            onto,
            ..
        } = painting;
        let texels = band.rows.start * width..band.rows.end * width;
        let probes = onto.iter_mut().filter_map(|onto| match onto {
            Onto::Many(probes) => Some(probes),
            Onto::One(_) => None,
        });
        let of_the_fields = numbers_of.iter().zip(probes).zip(&mut left);
        let of_the_fields = of_the_fields.map(|((numbers, probes), left)| {
            let these = left
                .iter_mut()
                .map(|left| next(left, texels.start - begin, texels.len()));
            (numbers, probes, these.collect())
        });
        bands.push(Mix {
            fields: of_the_fields.collect(),
            lanes: lane..lane + band.hits.len(),
            is_done: band.shapes == shapes,
            texels: texels.clone(),
            band,
            touched,
            mixed,
        });
        lane += band.hits.len();
        begin = texels.end;
    }
    let mixed = draw::each(bands, threads, |band| {
        band.go_on(blend);
        Some(())
    });
    mixed.expect("each is mixed");
    for painting in paintings {
        painting.band.take_hits();
        painting.is_done = painting.band.shapes == shapes;
        if painting.is_done {
            painting.needs_no_probes();
        }
    }
}

/// So many of what is left, after so many that nobody takes. The others stay for the next one.
fn next<'t>(left: &mut &'t mut [f32], after: usize, many: usize) -> &'t mut [f32] {
    let from_here = std::mem::take(left).split_at_mut(after).1;
    let (these, others) = from_here.split_at_mut(many);
    *left = others;
    these
}

/// The values of the fields that have one probe, which the last one replaces (DRAW-44).
fn mix_in_the_middle(fields: &[Field], paintings: &mut [Painting], values: &Data) {
    let mut lane = 0;
    for painting in paintings {
        let hits = &painting.band.hits;
        for (field, onto) in fields.iter().zip(&mut painting.onto) {
            let Onto::One(held) = onto else { continue };
            let values = of_the_field(field.name.as_deref(), values);
            let texels = held.len();
            let mut from: Vec<usize> = (0..texels).collect();
            for (lane, hit) in hits.iter().enumerate() {
                if hit.probes & ONE > 0 {
                    from[hit.texel as usize] = texels + lane;
                }
            }
            *held = Data::joined(&[(held, 0, texels), (values, lane, hits.len())]).pick(&from);
        }
        lane += hits.len();
    }
}

impl Painting {
    pub(super) fn new(band: Band, onto: Vec<Onto>) -> Painting {
        let texels = band.rows.len() * band.width;
        let [touched, mixed] = [(); 2].map(|()| Touched::new(texels));
        Painting {
            band,
            touched,
            mixed,
            onto,
            is_done: false,
        }
    }

    /// Its texels are there, but others may come into the target before them.
    fn needs_no_probes(&mut self) {
        [self.touched, self.mixed] = [(); 2].map(|()| Touched::new(0));
        for onto in &mut self.onto {
            if let Onto::Many(probes) = onto {
                *probes = Probes::default();
            }
        }
    }
}

impl Mix<'_> {
    fn go_on(self, blend: Blend) {
        let Mix { touched, mixed, .. } = self;
        let place = |hit: &Hit| {
            let texel = hit.texel as usize;
            let mixed = match hit.probes & MANY == MANY {
                true => mixed.known(texel),
                false => Some(mixed.place(texel)),
            };
            (touched.place(texel), mixed)
        };
        let hits = &self.band.hits;
        let places: Vec<(usize, Option<usize>)> = hits.iter().map(place).collect();
        for (numbers, probes, after) in self.fields {
            if !hits.is_empty() {
                let lanes = self.lanes.clone();
                numbers.mix((hits, &places), probes, (lanes, self.texels.start), blend);
            }
            if self.is_done {
                let changed = changed(self.band);
                numbers.texels(
                    probes,
                    [touched, mixed],
                    (after, self.texels.start),
                    changed,
                );
            }
        }
    }
}

/// The texels of a band in which something can have changed since the last picture, one part of it after the other.
fn changed(band: &Band) -> impl Iterator<Item = Range<usize>> + Clone {
    let Band { width, columns, .. } = band;
    let texels = band.rows.len() * width;
    let (at_once, columns) = match columns.len() == *width {
        true => (texels, 0..texels),
        false => (*width, columns.clone()),
    };
    let rows = (0..texels).step_by(at_once.max(1));
    rows.map(move |row| row + columns.start..row + columns.end)
}

impl Numbers<'_> {
    /// Mixes the values in these lanes, one of each hit, into the probes of a band that begins at this texel of the target.
    fn mix(
        &self,
        (hits, places): (&[Hit], &[(usize, Option<usize>)]),
        probes: &mut Probes,
        (lanes, first): (Range<usize>, usize),
        blend: Blend,
    ) {
        let count = self.before.len();
        let values: Vec<&[f32]> = self.values.iter().map(|of| &of[lanes.clone()]).collect();
        for (lane, (hit, &(place, mixed))) in hits.iter().zip(places).enumerate() {
            let mut value = [0.0; 4];
            for (value, of) in value.iter_mut().zip(&values) {
                *value = of[lane];
            }
            let through = self.is_a_color.then_some(1.0 - value[3]);
            let value = &value[..count];
            // The places come one after the other.
            if place * count == probes.all.len() {
                let texel = if self.is_one {
                    0
                } else {
                    first + hit.texel as usize
                };
                probes.all.extend(self.before.iter().map(|of| of[texel]));
            }
            let all = &mut probes.all[place * count..][..count];
            let Some(mixed) = mixed else {
                for (onto, &value) in all.iter_mut().zip(value) {
                    *onto = blend.mixed(*onto, value, through);
                }
                continue;
            };
            if mixed * count == probes.each.len() {
                probes.each.extend(all.iter().map(|&x| [x; MIDDLE]));
            }
            let onto = &mut probes.each[mixed * count..][..count];
            blend.mix(hit.probes, onto, value, through);
        }
    }

    /// The texels of a band whose shapes are all drawn, each the mean of its probes (DRAW-42).
    fn texels(
        &self,
        probes: &Probes,
        [touched, mixed]: [&Touched; 2],
        (after, first): (Vec<&mut [f32]>, usize),
        changed: impl Iterator<Item = Range<usize>> + Clone,
    ) {
        let count = self.before.len();
        for (n, (before, after)) in self.before.iter().zip(after).enumerate() {
            for changed in changed.clone() {
                let after = &mut after[changed.clone()];
                if self.is_one {
                    self.untouched(before, &mut after[..1]);
                    after.fill(after[0]);
                } else {
                    self.untouched(&before[first..][changed], after);
                }
            }
            let all = probes.all.iter().skip(n).step_by(count);
            for (&texel, &x) in touched.texels().iter().zip(all) {
                after[texel] = self.rounded(draw::mean(&[x; MIDDLE]));
            }
            let each = probes.each.iter().skip(n).step_by(count);
            for (&texel, probes) in mixed.texels().iter().zip(each) {
                after[texel] = self.rounded(draw::mean(probes));
            }
        }
    }

    /// The mean of the sixteen probes of a texel, as the raster holds it (RASTER-50).
    fn rounded(&self, mean: f32) -> f32 {
        match self.is_a_color {
            true => half(mean),
            false => mean,
        }
    }

    /// What a texel gives whose sixteen probes hold what it had, for each of these.
    fn untouched(&self, before: &[f32], after: &mut [f32]) {
        /// So many at once.
        const AT_ONCE: usize = 16;
        let all_the_same = |x: f32| self.rounded(draw::mean(&[x; MIDDLE]));
        let (before, after) = (before.chunks(AT_ONCE), after.chunks_mut(AT_ONCE));
        for (before, after) in before.zip(after) {
            // The sum of sixteen times the same number of binary16 is exact, so their mean is that number.
            if self.is_a_color && before.iter().fold(true, |all, &x| all & is_half(x)) {
                after.copy_from_slice(before);
            } else {
                for (after, &x) in after.iter_mut().zip(before) {
                    *after = all_the_same(x);
                }
            }
        }
    }
}
