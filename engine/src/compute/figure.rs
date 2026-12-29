//! What `model` gives (MODEL-01): the figure of a model file as records and lists, laid out so that a mesh of many corners
//! is there without a value for each.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::{Arc, Weak};

use crate::Value;
use crate::column::{Data, Extent, Lists, Raster};
use crate::figure::{Corner, Figure, Lie};
use crate::island::SECOND;
use crate::library::{Figured, Spatial, Vector};
use crate::row::InRows;
use crate::scope::{Defined, Geometry};

thread_local! {
    /// The figures that this thread computes with, each once as long as someone has it.
    static LAID: RefCell<Vec<(Weak<Figure>, Data)>> = const { RefCell::new(Vec::new()) };
}

/// What stands in a model file, in one lane; without one empty lists (MODEL-03).
pub(super) fn data(stands: Option<&Value>, types: &[Defined]) -> Data {
    let figure = match stands {
        Some(Value::Medium(medium)) => medium.inside_a_model(),
        // A line of a script writes one out.
        Some(value @ Value::Record { .. }) => return Data::of(value, 1, types),
        _ => None,
    };
    let Some(figure) = figure else {
        return of_a_figure(&Figure::default());
    };
    LAID.with_borrow_mut(|laid| {
        laid.retain(|(of, _)| of.strong_count() > 0);
        let is_it = |of: &&(Weak<Figure>, Data)| of.0.as_ptr() == Arc::as_ptr(figure);
        if let Some((_, data)) = laid.iter().find(is_it) {
            return data.clone();
        }
        let data = of_a_figure(figure);
        laid.push((Arc::downgrade(figure), data.clone()));
        data
    })
}

fn of_a_figure(figure: &Figure) -> Data {
    let Figure {
        joints,
        motions,
        parts,
        images,
    } = figure;
    let names = joints.iter().map(|joint| joint.name.as_str().into());
    let rests: Vec<Lie> = joints.iter().map(|joint| joint.rest).collect();
    let of_joints = vec![
        Data::String(names.collect()),
        Data::Int(row(joints, |joint| joint.parent)),
        poses(&rests),
    ];
    // An empty motion has no posture, and without joints every posture is empty.
    let postures = motions.iter().map(|motion| match joints.len() {
        0 => motion.poses.len(),
        many => motion.poses.len() / many,
    });
    let postures: Vec<usize> = postures.collect();
    let all: Vec<Lie> = motions
        .iter()
        .flat_map(|motion| motion.poses.iter().copied())
        .collect();
    let each = std::iter::repeat_n(joints.len(), postures.iter().sum());
    let of_motions = vec![
        Data::String(
            motions
                .iter()
                .map(|motion| motion.name.as_str().into())
                .collect(),
        ),
        Data::Duration(vec![(SECOND / 60) as i64; motions.len()]),
        Data::List(Lists::of_lengths(
            postures,
            Data::List(Lists::of_lengths(each, poses(&all))),
        )),
    ];
    let corners: Vec<Corner> = parts
        .iter()
        .flat_map(|part| part.corners.iter().copied())
        .collect();
    let binds: Vec<Lie> = parts
        .iter()
        .flat_map(|part| part.bind.iter().copied())
        .collect();
    let lengths = parts.iter().map(|part| part.corners.len());
    let meshes = Data::List(Lists::of_lengths(lengths, of_corners(&corners)));
    let of_parts = vec![
        Data::geometry(Geometry::Mesh, meshes, parts.len()),
        Data::List(Lists::of_lengths(
            parts.iter().map(|part| part.bind.len()),
            poses(&binds),
        )),
        vectors(Vector::COLOR, parts, |part| part.color),
        Data::Int(row(parts, |part| part.image)),
    ];
    let images = images
        .iter()
        .map(|image| Raster::new(Extent::of(&image.size()), Rc::new(image.data(false))));
    let list = |of: Data, many| Data::List(Lists::of_lengths([many], of));
    record(
        Figured::Model,
        vec![
            list(
                record(Figured::Joint, of_joints, joints.len()),
                joints.len(),
            ),
            list(
                record(Figured::Motion, of_motions, motions.len()),
                motions.len(),
            ),
            list(record(Figured::Part, of_parts, parts.len()), parts.len()),
            list(Data::Raster(images.collect()), figure.images.len()),
        ],
        1,
    )
}

fn record(of: Figured, fields: Vec<Data>, lanes: usize) -> Data {
    Data::record(&Arc::new(of.names()), fields, lanes)
}

fn row<A, T: InRows>(of: &[A], number: impl Fn(&A) -> T) -> crate::row::Row<T> {
    of.iter().map(number).collect::<Vec<T>>().into()
}

fn vectors<A, const N: usize>(kind: Vector, of: &[A], vector: impl Fn(&A) -> [f32; N]) -> Data {
    let parts = (0..N).map(|k| Data::Float(row(of, |of| vector(of)[k])));
    Data::record(&kind.names(), parts.collect(), of.len())
}

/// The poses (POSE-05).
fn poses(of: &[Lie]) -> Data {
    let turns = (0..4).map(|k| Data::Float(row(of, |of| of.rot[k])));
    let fields = vec![
        vectors(Vector::VEC3, of, |of| of.pos),
        Data::record(&Spatial::Quat.names(), turns.collect(), of.len()),
        Data::Float(row(of, |of| of.scale)),
    ];
    Data::record(&Spatial::Pose.names(), fields, of.len())
}

fn of_corners(of: &[Corner]) -> Data {
    let mut fields = vec![
        vectors(Vector::VEC3, of, |of| of.pos),
        vectors(Vector::VEC3, of, |of| of.normal),
        vectors(Vector::VEC2, of, |of| of.uv),
    ];
    fields.extend((0..4).map(|k| Data::Int(row(of, |of| of.joints[k]))));
    fields.extend((0..4).map(|k| Data::Float(row(of, |of| of.weights[k]))));
    record(Figured::Corner, fields, of.len())
}
