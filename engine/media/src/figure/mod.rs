//! What a `Model` names (`870-models`): a file in the format FBX or glTF, with its joints, how they move, its skin and
//! its pictures. Each format says in its own words what stands in it ([`Scene`]), and here a figure is made of that, the
//! same for both.

mod fbx;
mod gltf;
mod json;
mod solid;

use std::collections::{BTreeMap, HashMap};
use std::io::Read as _;
use std::sync::Arc;

use fugator::figure::{Corner, Figure, Joint, Lie, Motion, Part};
use fugator::media::{Lies, Opened, Opening};
use fugator::medium::{Fit, Medium, Onto, Picture as _, Placed};

use crate::still::unpacked;
use crate::{guarded, threads};
use solid::{Matrix, Point, Stands};

/// How many postures a second of a motion has (MODEL-21).
const RATE: f64 = 60.0;
/// The most bytes that are read of a file.
const LARGEST: u64 = 1 << 31;
/// How many corners a figure has at most: half a gigabyte.
const MOST: usize = 1 << 23;
/// How many lies its motions have together at most, and how many `bind` of all its parts, each of which has one for every
/// joint.
const MOST_LIES: usize = 1 << 22;
const MOST_BINDS: usize = 1 << 23;

/// What stands in a file, whatever its format.
#[derive(Default)]
struct Scene<'f> {
    /// Each behind the one that it hangs at (MODEL-13).
    knots: Vec<Knot>,
    motions: Vec<Moves<'f>>,
    nets: Vec<Net>,
    materials: Vec<Material>,
    pictures: Vec<Named>,
    /// What does not arrive as it stands in the file, for whoever plays.
    missed: Vec<(String, String)>,
}

/// A node.
struct Knot {
    name: String,
    parent: Option<usize>,
    rest: Stands,
    /// Whether a motion has keys for how large it is.
    has_keys: bool,
}

/// A motion as curves.
struct Moves<'f> {
    name: String,
    /// The time of its first key and of its last (MODEL-20).
    span: (f64, f64),
    /// The nodes that it moves, by their places, each with where it stands at a time. Before the first key of a node and
    /// behind its last it stands as there (MODEL-23).
    moved: Vec<(usize, Path<'f>)>,
}

/// Where a node stands at a time.
type Path<'f> = Box<dyn Fn(f64) -> Stands + 'f>;

/// The triangles of a mesh at a node.
struct Net {
    knot: usize,
    /// What brings a corner into the space of a joint, for each joint that pulls at this skin; none without a skin.
    skin: Option<Vec<(usize, Matrix)>>,
    /// Each with the place of its material.
    triangles: Vec<([Corner; 3], Option<usize>)>,
}

#[derive(Clone, Copy)]
struct Material {
    color: [f32; 4],
    /// With which colour its picture is multiplied, where that is there.
    beneath: [f32; 4],
    /// The place of its picture among those of the file.
    picture: Option<usize>,
}

/// A picture that the file names.
struct Named {
    name: String,
    bytes: Result<Vec<u8>, String>,
}

/// Reads a `Model`.
pub(crate) fn figure(of: &Opening<'_>) -> Result<Opened, String> {
    let ending = of
        .path
        .extension()
        .map(|ending| ending.to_ascii_lowercase());
    let bytes = whole(of.lies.opens(None))?;
    let (figure, missed) = guarded(|| {
        let scene = match ending.as_deref().and_then(|ending| ending.to_str()) {
            Some("fbx") => return fbx::read(&bytes, &**of.lies),
            Some("glb" | "gltf") => gltf::read(&bytes, &**of.lies)?,
            _ => return Err("a figure comes from .fbx, .glb or .gltf".to_string()),
        };
        built(scene)
    })?;
    Ok(Opened {
        medium: Medium::figure(Arc::new(figure)),
        unreadable: missed,
    })
}

/// The bytes of a file.
fn whole(file: std::io::Result<std::fs::File>) -> Result<Vec<u8>, String> {
    let mut bytes = Vec::new();
    let read = file.and_then(|file| file.take(LARGEST + 1).read_to_end(&mut bytes));
    read.map_err(|problem| problem.to_string())?;
    match bytes.len() as u64 > LARGEST {
        true => Err("it is larger than two gigabytes".to_string()),
        false => Ok(bytes),
    }
}

/// The bytes of a file that lies beside the model and is named there; `%20` and the like stand for signs.
fn beside(lies: &dyn Lies, name: &str) -> Result<Vec<u8>, String> {
    whole(lies.beside(&name.replace('\\', "/")))
}

type Built = Result<(Figure, Vec<(String, String)>), String>;

/// The figure as the program has it.
fn built(scene: Scene<'_>) -> Built {
    let Scene {
        knots,
        motions,
        nets,
        materials,
        pictures,
        mut missed,
    } = scene;
    let grows = grows(&knots, &motions)?;
    let baked = baked(&knots, &grows, &mut missed);
    let rests: Vec<Lie> = knots
        .iter()
        .zip(&baked)
        .map(|(knot, of)| lies(&knot.rest, of))
        .collect();
    let rests: Vec<Lie> = rests.into_iter().map(upright).collect();
    let joints = knots.iter().zip(&rests).map(|(knot, &rest)| Joint {
        name: knot.name.clone(),
        parent: knot.parent.map_or(-1, |of| of as i32),
        rest,
    });
    let joints = joints.collect();
    let motions = sampled(motions, &rests, &baked)?;
    let (images, places) = unpacked_all(&pictures, &materials, &nets, &mut missed);
    let count: usize = nets.iter().map(|net| net.triangles.len()).sum();
    if count > MOST / 3 {
        return Err(format!("{count} triangles are more than the engine reads"));
    }
    let mut left = MOST_BINDS;
    let mut parts = Vec::new();
    for net in in_the_order_of_their_knots(nets) {
        parts_of(net, &baked, (&materials, &places), &mut left, &mut parts)?;
    }
    let figure = Figure {
        joints,
        motions,
        parts,
        images,
    };
    match figure.is_finite() {
        true => Ok((figure, missed)),
        false => Err("a number in it is not finite".to_string()),
    }
}

/// For each node the scales that stand in the corners of its parts without a skin, and in what binds a skin to it, if they do
/// (MODEL-18).
fn baked(knots: &[Knot], grows: &[bool], missed: &mut Vec<(String, String)>) -> Vec<Option<Point>> {
    let mut has_below = vec![false; knots.len()];
    for knot in knots {
        if let Some(parent) = knot.parent {
            has_below[parent] = true;
        }
    }
    let of_each = knots.iter().zip(has_below).zip(grows);
    let baked = of_each.map(|((knot, has_below), grows)| {
        let [x, y, z] = knot.rest.scales;
        if is_even(knot.rest.scales) {
            return None;
        }
        if !has_below && !grows {
            return Some([x, y, z]);
        }
        missed.push((
            knot.name.clone(),
            format!("its sizes {x}, {y} and {z} become one for all axes"),
        ));
        None
    });
    baked.collect()
}

/// Whether a size is the same along each axis and not below 0. What a file has computed is seldom the same to the last digit.
fn is_even([x, y, z]: Point) -> bool {
    let (largest, least) = (x.max(y).max(z), x.min(y).min(z));
    largest - least <= largest / 100_000.0
}

/// How many postures a motion has (MODEL-22).
fn postures(motion: &Moves<'_>) -> Result<usize, String> {
    let (begin, end) = motion.span;
    let steps = ((end - begin) * RATE + 0.5).floor();
    match steps >= 0.0 && steps < MOST_LIES as f64 {
        true => Ok(steps as usize + 1),
        false => Err(is_too_long(motion)),
    }
}

fn is_too_long(motion: &Moves<'_>) -> String {
    format!(
        "with the motion {:?} its motions are longer than the engine reads",
        motion.name
    )
}

/// Whether a motion changes how large each node is, as far as that matters for its rest (MODEL-18). Many programs write keys
/// that all say the same.
fn grows(knots: &[Knot], motions: &[Moves<'_>]) -> Result<Vec<bool>, String> {
    let mut grows = vec![false; knots.len()];
    for motion in motions {
        let count = postures(motion)?;
        for (knot, stands) in &motion.moved {
            let of = &knots[*knot];
            if !of.has_keys || grows[*knot] || is_even(of.rest.scales) {
                continue;
            }
            grows[*knot] = (0..count).any(|n| {
                let there = stands(motion.span.0 + n as f64 / RATE).scales;
                let is_same = |(a, b): (f64, &f64)| (a - b).abs() <= b.abs() / 100_000.0;
                !there.into_iter().zip(&of.rest.scales).all(is_same)
            });
        }
    }
    Ok(grows)
}

fn lies(stands: &Stands, baked: &Option<Point>) -> Lie {
    match baked {
        Some(_) => Stands {
            scales: [1.0; 3],
            ..*stands
        }
        .lie(),
        None => stands.lie(),
    }
}

/// With a rotation whose `w` is not below 0 (MODEL-17).
fn upright(of: Lie) -> Lie {
    match of.rot[0] < 0.0 {
        true => turned_over(of),
        false => of,
    }
}

/// The same rotation, written the other way.
fn turned_over(of: Lie) -> Lie {
    let rot = of.rot.map(|k| -k);
    Lie { rot, ..of }
}

/// The motions as postures (MODEL-20 to MODEL-26).
fn sampled(
    motions: Vec<Moves<'_>>,
    rests: &[Lie],
    baked: &[Option<Point>],
) -> Result<Vec<Motion>, String> {
    let mut left = MOST_LIES;
    let mut sampled = Vec::new();
    for motion in motions {
        let begin = motion.span.0;
        let count = postures(&motion)?;
        let needs = count.saturating_mul(rests.len());
        left = left
            .checked_sub(needs)
            .ok_or_else(|| is_too_long(&motion))?;
        let mut poses: Vec<Lie> = Vec::with_capacity(needs);
        for _ in 0..count {
            poses.extend(rests);
        }
        for (knot, stands) in &motion.moved {
            let mut before = rests[*knot];
            for n in 0..count {
                let lie = lies(&stands(begin + n as f64 / RATE), &baked[*knot]);
                let along: f32 = lie.rot.iter().zip(before.rot).map(|(a, b)| a * b).sum();
                before = if along < 0.0 { turned_over(lie) } else { lie };
                poses[n * rests.len() + knot] = before;
            }
        }
        sampled.push(Motion {
            name: motion.name,
            postures: count,
            poses,
        });
    }
    Ok(sampled)
}

/// Those pictures that a part has for its colour, and for each of the file its place among them.
fn unpacked_all(
    pictures: &[Named],
    materials: &[Material],
    nets: &[Net],
    missed: &mut Vec<(String, String)>,
) -> (Vec<Arc<Placed>>, Vec<i32>) {
    let mut is_shown = vec![false; pictures.len()];
    let used = nets
        .iter()
        .flat_map(|net| &net.triangles)
        .filter_map(|of| of.1);
    for picture in used.filter_map(|material| materials[material].picture) {
        is_shown[picture] = true;
    }
    let (mut images, mut places) = (Vec::new(), Vec::new());
    for (picture, is_shown) in pictures.iter().zip(is_shown) {
        if !is_shown {
            places.push(-1);
            continue;
        }
        let still = picture.bytes.clone().and_then(|bytes| unpacked(&bytes));
        places.push(match still {
            Ok(still) => {
                let size = still.size();
                let onto = Onto {
                    size,
                    fit: Fit::Cover,
                };
                images.push(Arc::new(Placed::of(&still, onto, threads())));
                images.len() as i32 - 1
            }
            Err(reason) => {
                missed.push((picture.name.clone(), reason));
                -1
            }
        });
    }
    (images, places)
}

/// Those of one node in the order of the file (MODEL-14).
fn in_the_order_of_their_knots(mut nets: Vec<Net>) -> Vec<Net> {
    nets.sort_by_key(|net| net.knot);
    nets
}

/// Adds the parts of this mesh, one for each of its materials (MODEL-27).
fn parts_of(
    net: Net,
    baked: &[Option<Point>],
    (materials, places): (&[Material], &[i32]),
    left: &mut usize,
    parts: &mut Vec<Part>,
) -> Result<(), String> {
    let mut bind = vec![Lie::NONE; baked.len()];
    for (joint, matrix) in net.skin.iter().flatten() {
        // The scales of a joint that stand in the corners of its parts are missing there.
        let matrix = baked[*joint].map_or(*matrix, |scales| solid::after(&stretch(scales), matrix));
        bind[*joint] = solid::lie_of(&matrix);
    }
    let stretch = baked[net.knot].filter(|_| net.skin.is_none()).map(stretch);
    let mut found: HashMap<Option<usize>, usize> = HashMap::new();
    for (mut corners, material) in net.triangles {
        if let Some(stretch) = &stretch {
            stretched(&mut corners, stretch);
        }
        for corner in &mut corners {
            if corner.normal == NOWHERE {
                corner.normal = FORWARD;
            }
        }
        let place = match found.get(&material) {
            Some(&place) => place,
            None => {
                *left = left.checked_sub(bind.len()).ok_or_else(|| {
                    let (parts, joints) = (parts.len() + 1, bind.len());
                    format!("{parts} parts, each with a lie for all of {joints} joints, are more than the engine reads")
                })?;
                let of = material.map(|material| materials[material]);
                let image = of.and_then(|of| of.picture).map_or(-1, |of| places[of]);
                let color = of.map_or([1.0; 4], |of| if image < 0 { of.color } else { of.beneath });
                parts.push(Part {
                    corners: Vec::new(),
                    bind: bind.clone(),
                    color,
                    image,
                });
                found.insert(material, parts.len() - 1);
                parts.len() - 1
            }
        };
        parts[place].corners.extend(corners);
    }
    Ok(())
}

fn stretch(scales: Point) -> Matrix {
    let [x, y, z] = scales;
    [[x, 0.0, 0.0, 0.0], [0.0, y, 0.0, 0.0], [0.0, 0.0, z, 0.0]]
}

/// The corners of a triangle where the matrix brings them. In a mirror image they run the other way (MODEL-45).
fn stretched(corners: &mut [Corner; 3], matrix: &Matrix) {
    for corner in corners.iter_mut() {
        corner.pos = solid::placed(matrix, corner.pos.map(f64::from)).map(|k| k as f32);
        corner.normal = normal_of(solid::turned(matrix, corner.normal.map(f64::from)));
    }
    if solid::volume(matrix) < 0.0 {
        corners.swap(1, 2);
    }
}

/// The normal of what has none (MODEL-42).
const FORWARD: [f32; 3] = [0.0, 0.0, 1.0];
/// What stands there until every corner is where it belongs.
const NOWHERE: [f32; 3] = [0.0; 3];

/// This normal with the length 1 (MODEL-38); [`NOWHERE`] where it has no length.
fn normal_of(of: Point) -> [f32; 3] {
    solid::unit(of).map_or(NOWHERE, |of| of.map(|k| k as f32))
}

/// The joints that pull most at a corner, and how much (MODEL-31); without any it hangs at its own node (MODEL-32).
fn pulled(pulls: impl IntoIterator<Item = (usize, f64)>, own: usize) -> ([i32; 4], [f32; 4]) {
    let mut by_joint = BTreeMap::new();
    for (joint, weight) in pulls {
        *by_joint.entry(joint).or_insert(0.0) += weight;
    }
    // A number that is not finite stays, so that it is seen (MODEL-06).
    let mut most: Vec<(usize, f64)> = by_joint
        .into_iter()
        .filter(|of| of.1 > 0.0 || of.1.is_nan())
        .collect();
    most.sort_by(|a, b| b.1.total_cmp(&a.1));
    most.truncate(4);
    if most.is_empty() {
        most.push((own, 1.0));
    }
    let sum: f64 = most.iter().map(|of| of.1).sum();
    let (mut joints, mut weights) = ([0; 4], [0.0; 4]);
    for (k, (joint, weight)) in most.into_iter().enumerate() {
        joints[k] = joint as i32;
        weights[k] = (weight / sum) as f32;
    }
    (joints, weights)
}

/// Gives the corners of a triangle the normal of the triangle (MODEL-38).
fn faceted(corners: &mut [Corner; 3]) {
    let normal = solid::normal(corners.map(|corner| corner.pos.map(f64::from)));
    let normal = normal.map_or(NOWHERE, |of| of.map(|k| k as f32));
    for corner in corners {
        corner.normal = normal;
    }
}
