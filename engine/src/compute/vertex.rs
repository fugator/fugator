//! The vertices of curves and meshes (`77-draw`) as the numbers that drawing computes with: where they lie, and
//! what their fields give between them (DRAW-12, DRAW-13, DRAW-36) and at the handles of `fit-curve` (DRAW-80,
//! DRAW-81).

use std::cell::{OnceCell, RefCell};

use super::cells::Key;
use super::{Walk, animation};
use crate::column::{Column, Data, Lists, Mask, Names, Of, Piece};
use crate::draw::{self, Cuts, V3};
use crate::kernel::Kind;
use crate::library::Vector;
use crate::row::Row;
use crate::scope::{FIELDS_OF_A_CAMERA, Geometry};

/// So many vertices between others are worth a thread.
const FOR_A_THREAD: usize = 1 << 12;

/// Whether values of this type mix: a `Float`, a vector of them or a colour, and no other type, such as a `Stereo`
/// (LINE-12). They may lie on a device.
pub(super) fn mixes(of: &Data) -> bool {
    let is_a_float = |of: &Data| of.kind() == Some(Kind::Float);
    match of.vector() {
        Some(names) if Vector::named(&names.name) == Some(Vector::STEREO) => false,
        Some(_) => of.fields().iter().all(is_a_float),
        None => is_a_float(of),
    }
}

/// The numbers of these if they mix, for each component those of all lanes.
pub(super) fn numbers(of: &Data) -> Option<Vec<&[f32]>> {
    let component = |of| match Data::here(of) {
        Data::Float(numbers) => &numbers[..],
        _ => unreachable!("only a Float mixes"),
    };
    mixes(of).then(|| components_of(of).iter().map(component).collect())
}

/// The numbers that a value is made of which mixes, each with those of all lanes.
pub(super) fn components_of(of: &Data) -> &[Data] {
    match of.vector() {
        Some(_) => of.fields(),
        None => std::slice::from_ref(of),
    }
}

/// Values of the type of `of` with these numbers.
pub(super) fn with_numbers(
    of: &Data,
    numbers: impl Iterator<Item = Row<f32>>,
    lanes: usize,
) -> Data {
    let mut components = numbers.map(Data::Float);
    match of.vector() {
        Some(names) => Data::record(names, components.collect(), lanes),
        None => components.next().expect("a Float is one number"),
    }
}

/// Vertices of the type of these: each field, or the whole vertex where it is a vector, given by `made` from its
/// name and its values.
pub(super) fn by_fields(
    vertices: &Data,
    lanes: usize,
    made: impl Fn(Option<&str>, &Data) -> Data,
) -> Data {
    match vertices {
        Data::Record(record) if vertices.vector().is_none() => {
            let names = record.names();
            let fields = names.parts.iter().zip(vertices.fields());
            let fields = fields.map(|(name, field)| made(Some(name), field));
            Data::record(names, fields.collect(), lanes)
        }
        _ => made(None, vertices),
    }
}

/// The vertices between others: each row names the first of `N` in a row, with the weight of each. A value that
/// does not mix comes from the first. So many threads share them.
pub(super) fn between<const N: usize>(
    vertices: &Data,
    rows: &[(usize, [f32; N])],
    threads: usize,
) -> Data {
    let fields = match vertices {
        Data::Record(_) if vertices.vector().is_none() => vertices.fields(),
        vector => std::slice::from_ref(vector),
    };
    let numbers_of: Vec<&[f32]> = fields.iter().filter_map(numbers).flatten().collect();
    let any = |_: &&[f32]| Row::any(0.0, rows.len());
    let mut mixed: Vec<Row<f32>> = numbers_of.iter().map(any).collect();
    let mut left: Vec<&mut [f32]> = mixed.iter_mut().map(|of| &mut of[..]).collect();
    let parts = rows.chunks(FOR_A_THREAD).map(|rows| {
        let these = left.iter_mut().map(|left| {
            let (these, after) = std::mem::take(left).split_at_mut(rows.len());
            *left = after;
            these
        });
        (rows, these.collect::<Vec<_>>())
    });
    let done = draw::each(parts.collect(), threads, |(rows, mixed)| {
        for (of, mixed) in numbers_of.iter().zip(mixed) {
            for (mixed, &(first, weights)) in mixed.iter_mut().zip(rows) {
                *mixed = draw::mixed(weights, std::array::from_fn(|n| of[first + n]));
            }
        }
        Some(())
    });
    done.expect("each is mixed");
    let firsts: OnceCell<Vec<usize>> = OnceCell::new();
    let mixed = RefCell::new(mixed.into_iter());
    by_fields(vertices, rows.len(), |_, field| match numbers(field) {
        Some(numbers) => {
            let mixed = mixed
                .borrow_mut()
                .by_ref()
                .take(numbers.len())
                .collect::<Vec<_>>();
            with_numbers(field, mixed.into_iter(), rows.len())
        }
        None => {
            let firsts = firsts.get_or_init(|| rows.iter().map(|&(first, _)| first).collect());
            field.pick(firsts)
        }
    })
}

/// The components of where vertices lie: of themselves, or of their field `pos` (DRAW-06, DRAW-17).
fn components(vertices: &Data) -> Vec<&[f32]> {
    let place = vertices.field("pos").unwrap_or(vertices);
    numbers(place).expect("the checker gives a vertex a place")
}

/// The points of the world where vertices lie: a `Vec2` in the plane of x and y (CAM-02).
pub(super) fn places(vertices: &Data) -> Vec<V3> {
    let of = components(vertices);
    let place = |lane: usize| std::array::from_fn(|n| of.get(n).map_or(0.0, |of| of[lane]));
    (0..vertices.len()).map(place).collect()
}

/// The vectors with these places in the plane of x and y.
pub(super) fn in_the_plane(places: &[V3]) -> Data {
    vectors(Vector::VEC2, places)
}

/// Vectors of `Float` or colours from their components; what is beyond their number is left out.
pub(super) fn vectors<const N: usize>(of: Vector, values: &[[f32; N]]) -> Data {
    let component = |n: usize| Data::Float(values.iter().map(|value| value[n]).collect());
    Data::record(
        &of.names(),
        (0..of.count).map(component).collect(),
        values.len(),
    )
}

/// The vertices of the curve through these (DRAW-73 to DRAW-81).
fn fitted(vertices: &Data, tolerance: f32) -> Data {
    let of = components(vertices);
    let same = |a: usize, b: usize| of.iter().all(|of| of[a] == of[b]);
    // DRAW-74; one that is not finite does not count (FINITE-24).
    let is_finite = |&k: &usize| of.iter().all(|of| of[k].is_finite());
    let mut kept: Vec<usize> = Vec::new();
    for k in (0..vertices.len()).filter(is_finite) {
        if kept.last().is_none_or(|&last| !same(k, last)) {
            kept.push(k);
        }
    }
    if kept.len() < 2 {
        return vertices.pick(&kept.repeat(4));
    }
    let vertices = vertices.pick(&kept);
    match of.len() {
        2 => through::<2>(&vertices, tolerance),
        _ => through::<3>(&vertices, tolerance),
    }
}

/// The curve through at least two vertices, of which no two in a row lie at the same place, that have so many
/// components.
fn through<const N: usize>(vertices: &Data, tolerance: f32) -> Data {
    let of = components(vertices);
    let lanes = 0..vertices.len();
    let places: Vec<[f32; N]> = lanes.map(|k| std::array::from_fn(|n| of[n][k])).collect();
    let pieces = draw::fit(&places, tolerance);
    let firsts: Vec<usize> = pieces.iter().flat_map(|piece| [piece.first; 2]).collect();
    let handles = by_fields(vertices, firsts.len(), |name, field| match numbers(field) {
        Some(numbers) if matches!(name, None | Some("pos")) => {
            let places = pieces.iter().flat_map(|piece| piece.handles);
            let component = |n: usize| places.clone().map(|place| place[n]).collect();
            with_numbers(field, (0..numbers.len()).map(component), firsts.len())
        }
        Some(numbers) => {
            let handles = numbers.into_iter().map(|of| {
                let of_a_piece = |piece: &draw::Piece<N>| {
                    draw::handles(&of[piece.first..=piece.last], &piece.shares)
                };
                pieces.iter().flat_map(of_a_piece).collect()
            });
            with_numbers(field, handles, firsts.len())
        }
        None => field.pick(&firsts),
    });
    let mut out: Vec<Piece<'_>> = vec![(vertices, 0, 1)];
    for (k, piece) in pieces.iter().enumerate() {
        out.extend([(&handles, 2 * k, 2), (vertices, piece.last, 1)]);
    }
    Data::joined(&out)
}

impl Walk<'_, '_, '_> {
    /// CAM-04, CAM-05.
    pub(super) fn compute_camera(
        &self,
        instance: usize,
        given: &[(usize, usize)],
        active: Mask,
    ) -> Column {
        let field = |(number, name): (usize, &&str)| {
            let mut given = given.iter();
            match (given.find(|(field, _)| *field == number), *name) {
                (Some(&(_, value)), _) => self.computed((instance, value)).data.clone(),
                (None, "near") => Data::Float(Row::all(draw::NEAR, active.len())),
                (None, _) => Data::Float(Row::all(draw::FAR, active.len())),
            }
        };
        let fields = FIELDS_OF_A_CAMERA.iter().enumerate().map(field);
        let camera = Data::record(&Names::of_a_camera(), fields.collect(), active.len());
        Column::new(camera, active)
    }

    /// DRAW-03, DRAW-19.
    pub(super) fn compute_geometry(&self, of: Geometry, list: Key, active: Mask) -> Column {
        let vertices = Data::List(self.elements_in(list));
        Column::new(Data::geometry(of, vertices, active.len()), active)
    }

    /// What `fit-curve` or `fit-anim` gives.
    pub(super) fn compute_fit(
        &mut self,
        of: Geometry,
        list: Key,
        tolerance: Key,
        active: Mask,
    ) -> Result<Column, &'static str> {
        let lists = self.elements_in(list);
        let Data::Float(tolerance) = &self.computed(tolerance).data else {
            unreachable!("the checker gives it the type Float")
        };
        let tolerance = tolerance.clone();
        let mut curves = Vec::with_capacity(active.len());
        for (lane, &active) in active.iter().enumerate() {
            let (vertices, begin, length) = lists.piece(lane);
            if !active || length == 0 {
                curves.push(Data::joined(&[]));
                continue;
            }
            // Each split looks at all vertices of its section again, and at each number of a key.
            let numbers = match of {
                Geometry::Anim => animation::along(vertices).len().max(1),
                _ => 1,
            };
            let looks = length.saturating_mul(length);
            self.more_steps(looks.saturating_mul(numbers))?;
            let vertices = vertices.part(begin..begin + length);
            let curve = match of {
                Geometry::Anim => animation::fitted(&vertices, tolerance[lane]),
                _ => fitted(&vertices, tolerance[lane]),
            };
            self.more_elements(curve.len())?;
            curves.push(curve);
        }
        let pieces: Vec<Piece<'_>> = curves.iter().map(|of| (of, 0, of.len())).collect();
        let curves = Lists::of_lengths(curves.iter().map(Data::len), Data::joined(&pieces));
        let curves = Data::geometry(of, Data::List(curves), active.len());
        Ok(Column::new(curves, active))
    }

    /// DATA-40.
    pub(super) fn compute_length(
        &mut self,
        curve: Key,
        active: Mask,
    ) -> Result<Column, &'static str> {
        let curves = self.computed(curve).data.vertices().clone();
        // Those with a full piece; the others have the length 0.
        let on = (0..active.len()).filter(|&lane| active[lane]);
        let on: Vec<usize> = on
            .filter(|&lane| Cuts::count(curves.length(lane)) > 0)
            .collect();
        let points = on.iter().map(|&lane| Cuts::count(curves.length(lane)));
        let points = points.fold(0, usize::saturating_add);
        self.more_steps(points.saturating_mul(curves.of.size()))?;
        let mut lengths = vec![0.0; active.len()];
        for lane in on {
            let (vertices, begin, count) = curves.piece(lane);
            lengths[lane] = length_of(vertices, begin, count);
        }
        Ok(Column::new(Data::Float(lengths.into()), active))
    }
}

/// The length of the curve with so many vertices from this one on (DATA-40).
/// What the vertices have beside their places is a number at each point ([`Cuts`]) and says nothing here.
fn length_of(vertices: &Data, begin: usize, count: usize) -> f32 {
    let (cuts, of) = (Cuts::new(), components(vertices));
    let places = cuts.points(count).map(|(first, weights)| {
        let at = |of: &&[f32]| draw::mixed(weights, std::array::from_fn(|n| of[begin + first + n]));
        std::array::from_fn(|n| of.get(n).map_or(0.0, at))
    });
    draw::length(places)
}

/// The names of what `:fragment` of `draw-strokes` gets of a stroke (DRAW-65).
pub(super) fn names_of_a_stroke_point() -> Names {
    Names {
        name: String::from("StrokePoint"),
        parts: ["color", "u", "normal"].map(String::from).to_vec(),
        of: Of::Named,
    }
}
