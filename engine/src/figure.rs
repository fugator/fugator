//! A figure out of a model file (`870-models`): its joints, how they move, its skin and its pictures, as whoever reads
//! the file hands it over. What stands here holds for the program as it is.

use std::fmt::{self, Debug, Formatter};
use std::sync::Arc;

use crate::medium::{Medium, Placed};
use crate::read::Tree;

/// How a joint lies in the one it hangs at, or in the space of the figure (MODEL-17).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lie {
    pub pos: [f32; 3],
    /// `w`, `x`, `y` and `z`.
    pub rot: [f32; 4],
    pub scale: f32,
}

impl Lie {
    /// `(pose)`: it changes nothing.
    pub const NONE: Lie = Lie {
        pos: [0.0; 3],
        rot: [1.0, 0.0, 0.0, 0.0],
        scale: 1.0,
    };

    fn is_finite(&self) -> bool {
        let numbers = self.pos.iter().chain(&self.rot).chain([&self.scale]);
        numbers.into_iter().all(|number| number.is_finite())
    }
}

/// A node of the file (MODEL-13).
#[derive(Clone, Debug, PartialEq)]
pub struct Joint {
    pub name: String,
    /// The place of the joint at which it hangs, or -1 (MODEL-16).
    pub parent: i32,
    pub rest: Lie,
}

/// A motion as postures, 60 in a second (MODEL-21).
#[derive(Clone, Debug, PartialEq)]
pub struct Motion {
    pub name: String,
    /// The postures one after the other, each with a lie for every joint (MODEL-24).
    pub poses: Vec<Lie>,
}

/// A corner of the skin (MODEL-31, MODEL-37, MODEL-38).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Corner {
    pub pos: [f32; 3],
    pub normal: [f32; 3],
    pub uv: [f32; 2],
    pub joints: [i32; 4],
    pub weights: [f32; 4],
}

/// The triangles at a node that have the same material (MODEL-27).
#[derive(Clone, Debug, PartialEq)]
pub struct Part {
    /// Three for each triangle.
    pub corners: Vec<Corner>,
    /// For every joint what brings a corner into its space (MODEL-28).
    pub bind: Vec<Lie>,
    /// Red, green, blue and the opacity, with which the colours are multiplied (LIB-42).
    pub color: [f32; 4],
    /// The place of its picture, or -1 (MODEL-30).
    pub image: i32,
}

/// What stands in a model file.
#[derive(Clone, Default, PartialEq)]
pub struct Figure {
    pub joints: Vec<Joint>,
    pub motions: Vec<Motion>,
    pub parts: Vec<Part>,
    /// Each on a raster as large as itself (MODEL-30).
    pub images: Vec<Arc<Placed>>,
}

impl Debug for Figure {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "a figure of {} joints", self.joints.len())
    }
}

impl Figure {
    /// What it is, for a person.
    pub(crate) fn says(&self) -> String {
        let corners: usize = self.parts.iter().map(|part| part.corners.len()).sum();
        let count = |many: usize, one: &str| match many {
            1 => format!("1 {one}"),
            _ => format!("{many} {one}s"),
        };
        let motions = count(self.motions.len(), "motion");
        let joints = count(self.joints.len(), "joint");
        format!("{joints}, {motions}, {}", count(corners / 3, "triangle"))
    }

    /// Whether every number is finite; else no one can read the file (MODEL-06).
    pub fn is_finite(&self) -> bool {
        let joints = self.joints.iter().map(|joint| &joint.rest);
        let poses = self.motions.iter().flat_map(|motion| &motion.poses);
        let binds = self.parts.iter().flat_map(|part| &part.bind);
        let of_corners = |part: &Part| {
            let numbers = |of: &Corner| {
                let numbers = of.pos.iter().chain(&of.normal).chain(&of.uv);
                numbers.chain(&of.weights).all(|number| number.is_finite())
            };
            part.corners.iter().all(numbers) && part.color.iter().all(|of| of.is_finite())
        };
        joints.chain(poses).chain(binds).all(Lie::is_finite) && self.parts.iter().all(of_corners)
    }
}

/// The model that a line of a script writes, with an empty list for each field that it leaves out and with a grey of the
/// value k for its k-th picture, as `870-models` writes it out; nothing for another line.
pub(crate) fn written_out(tree: &Tree<'_>, node: usize) -> Option<String> {
    const FIELDS: [&str; 4] = [":joints", ":motions", ":parts", ":images"];
    let (&head, given) = tree.call_of(node)?.split_first()?;
    let (pairs, rest) = given.as_chunks::<2>();
    let mut words = pairs.iter().map(|&[word, _]| tree.keyword(word));
    let is_whole = tree.leaf(head) == Some("Model") && rest.is_empty();
    if !is_whole || !words.all(|word| word.is_some_and(|word| FIELDS.contains(&word))) {
        return None;
    }
    let mut out = "(Model".to_string();
    for field in FIELDS {
        let mut given = pairs.iter().filter(|&&[word, _]| tree.keyword(word) == Some(field));
        let value = match given.next() {
            _ if given.next().is_some() => return None,
            None => "[]".to_string(),
            Some(&[_, value]) if field == ":images" => greys(tree, value)?,
            Some(&[_, value]) => tree.nodes()[value].written().to_string(),
        };
        out += &format!(" {field} {value}");
    }
    Some(out + ")")
}

/// The pictures of a model that a script writes.
fn greys(tree: &Tree<'_>, images: usize) -> Option<String> {
    let mut out = String::new();
    for (k, &image) in tree.square(images)?.iter().enumerate() {
        let image = Medium::written("Image", tree, image).ok()??;
        let [width, height] = image.size_of(0);
        out += &format!("(fill (pixels {width} {height}) (rgb {k}.0 {k}.0 {k}.0))");
    }
    Some(format!("[{out}]"))
}
