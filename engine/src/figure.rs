//! A figure out of a model file (`870-models`): its joints, how they move, its skin and its pictures, as whoever reads
//! the file hands it over. What stands here holds for the program as it is.

use std::fmt::{self, Debug, Formatter};
use std::sync::Arc;

use crate::Value;
use crate::bytes::{In, InBytes, Out, Puts, in_bytes};
use crate::medium::{Fit, Medium, Onto, Picture, Placed};
use crate::message::written;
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
    /// How many there are (MODEL-22), also in a figure without a joint.
    pub postures: usize,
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

    /// What a line of a script says of it, so that a rehearsal computes the same: all but the triangles, with which a program
    /// can only draw, and of a picture its size, as of every other.
    pub(crate) fn line(&self) -> String {
        // All goes into one text: a long motion has millions of numbers.
        let mut out = "(Model :joints ".to_string();
        listed(&mut out, "Joint", &self.joints, |out, joint| {
            *out += "(Joint :name ";
            *out += &written(&Value::String(joint.name.clone()));
            *out += &format!(" :parent {} :rest ", joint.parent);
            pose(out, &joint.rest);
            *out += ")";
        });
        out += " :motions ";
        listed(&mut out, "Motion", &self.motions, |out, motion| {
            *out += "(Motion :name ";
            *out += &written(&Value::String(motion.name.clone()));
            *out += &format!(" :step {STEP} :poses ");
            let many = self.joints.len();
            let postures = (0..motion.postures).map(|n| &motion.poses[n * many..(n + 1) * many]);
            listed(out, "(List Pose)", postures, |out, posture| {
                listed(out, "Pose", posture, pose);
            });
            *out += ")";
        });
        out += " :parts ";
        listed(&mut out, "Part", &self.parts, |out, part| {
            *out += &format!("(Part :mesh {NO_TRIANGLES} :bind ");
            listed(out, "Pose", &part.bind, pose);
            *out += " :color (rgba";
            numbers(out, &part.color);
            *out += &format!(") :image {})", part.image);
        });
        out += " :images [";
        for (k, image) in self.images.iter().enumerate() {
            let [width, height] = image.size();
            let between = if k == 0 { "" } else { " " };
            out += &format!("{between}(Image :size {width} {height})");
        }
        out += "])";
        out
    }

    /// Whether a program computes the same with both: they differ in their triangles and in what their pictures show at most.
    pub(crate) fn gives_the_same(&self, other: &Figure) -> bool {
        let parts = self.parts.iter().map(|of| (of.color, of.image, &of.bind));
        self.joints == other.joints
            && self.motions == other.motions
            && parts.eq(other.parts.iter().map(|of| (of.color, of.image, &of.bind)))
            && self.sizes().eq(other.sizes())
    }

    /// Those of its pictures.
    fn sizes(&self) -> impl Iterator<Item = [u32; 2]> {
        self.images.iter().map(|image| image.size())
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

/// The names of the library in a line that [`Figure::line`] has written.
pub(crate) const IN_A_LINE: [&str; 13] = [
    "Model", "Joint", "Motion", "Part", "Corner", "Pose", "Quat", "List", "list", "pose", "vec3",
    "rgba", "mesh",
];

/// Reads such a line again, without a value for each of its numbers, of which a long motion has a million; nothing for a
/// line that is written in another way.
pub(crate) fn read_again(tree: &Tree<'_>, node: usize) -> Option<Figure> {
    let line = Line(tree);
    let [joints, motions, parts, images] =
        line.record(node, "Model", [":joints", ":motions", ":parts", ":images"])?;
    let joint = |node| {
        let [name, parent, rest] = line.record(node, "Joint", [":name", ":parent", ":rest"])?;
        Some(Joint {
            name: line.text(name)?,
            parent: line.whole(parent)?,
            rest: line.pose(rest)?,
        })
    };
    let joints = line.each(joints, joint)?;
    let motion = |node| {
        let [name, step, poses] = line.record(node, "Motion", [":name", ":step", ":poses"])?;
        let is_the_step = tree.nodes()[step].written() == STEP;
        let postures = line.each(poses, |posture| line.each(posture, |pose| line.pose(pose)))?;
        let is_of_the_joints = postures.iter().all(|of| of.len() == joints.len());
        (is_the_step && is_of_the_joints).then_some(())?;
        Some(Motion {
            name: line.text(name)?,
            postures: postures.len(),
            poses: postures.concat(),
        })
    };
    let part = |node| {
        let [mesh, bind, color, image] =
            line.record(node, "Part", [":mesh", ":bind", ":color", ":image"])?;
        (tree.nodes()[mesh].written() == NO_TRIANGLES).then_some(())?;
        Some(Part {
            corners: Vec::new(),
            bind: line.each(bind, |pose| line.pose(pose))?,
            color: line.numbers(color, "rgba")?,
            image: line.whole(image)?,
        })
    };
    let (motions, parts) = (line.each(motions, motion)?, line.each(parts, part)?);
    let images = tree.square(images)?.iter().enumerate().map(|(k, &image)| {
        let size = Medium::written("Image", tree, image).ok()??.size();
        Some(grey(k, size))
    });
    Some(Figure {
        images: images.collect::<Option<_>>()?,
        joints,
        motions,
        parts,
    })
}

/// A mesh without a triangle.
const NO_TRIANGLES: &str = "(mesh (list Corner))";

/// The k-th picture of a figure in a line.
struct Grey(f32, [u32; 2]);

impl Picture for Grey {
    fn size(&self) -> [u32; 2] {
        self.1
    }

    fn row(&self, _: u32, texels: &mut [[f32; 4]]) {
        texels.fill([self.0, self.0, self.0, 1.0]);
    }
}

/// The k-th picture of a figure of which nobody here knows more than the size.
fn grey(k: usize, size: [u32; 2]) -> Arc<Placed> {
    let onto = Onto {
        size,
        fit: Fit::Cover,
    };
    Arc::new(Placed::of(&Grey(k as f32, size), onto, 1))
}

/// What another computer of the same show has to have of a figure to compute the same: what a line says of it.
#[derive(Clone, Debug)]
pub(crate) struct Values(pub(crate) Arc<Figure>);

in_bytes!(Lie { pos, rot, scale });
in_bytes!(Joint { name, parent, rest });
in_bytes!(Motion {
    name,
    postures,
    poses
});

impl InBytes for Values {
    fn puts(&self, out: &mut Out) -> Puts {
        let Values(figure) = self;
        figure.joints.puts(out)?;
        figure.motions.puts(out)?;
        figure.parts.len().puts(out)?;
        for part in &figure.parts {
            part.bind.puts(out)?;
            part.color.puts(out)?;
            part.image.puts(out)?;
        }
        figure.sizes().collect::<Vec<_>>().puts(out)
    }

    fn takes(from: &mut In<'_>) -> Option<Values> {
        let joints: Vec<Joint> = InBytes::takes(from)?;
        let motions: Vec<Motion> = InBytes::takes(from)?;
        let is_whole = |of: &Motion| of.postures.checked_mul(joints.len()) == Some(of.poses.len());
        motions.iter().all(is_whole).then_some(())?;
        let many = usize::takes(from)?;
        let part = |_| {
            Some(Part {
                corners: Vec::new(),
                bind: InBytes::takes(from)?,
                color: InBytes::takes(from)?,
                image: InBytes::takes(from)?,
            })
        };
        let parts = (0..many).map(part).collect::<Option<_>>()?;
        let sizes: Vec<[u32; 2]> = InBytes::takes(from)?;
        let images = sizes.into_iter().enumerate();
        Some(Values(Arc::new(Figure {
            joints,
            motions,
            parts,
            images: images.map(|(k, size)| grey(k, size)).collect(),
        })))
    }
}

/// Reads what [`Figure::line`] writes.
struct Line<'t, 'a>(&'t Tree<'a>);

impl Line<'_, '_> {
    /// The values of a call with these words, in this order and no other.
    fn record<const N: usize>(
        &self,
        node: usize,
        head: &str,
        words: [&str; N],
    ) -> Option<[usize; N]> {
        let (&first, given) = self.0.call_of(node)?.split_first()?;
        let (pairs, rest) = given.as_chunks::<2>();
        let are_these = pairs
            .iter()
            .map(|of| self.0.keyword(of[0]))
            .eq(words.map(Some));
        let is_one = self.0.leaf(first) == Some(head) && rest.is_empty() && are_these;
        is_one.then(|| std::array::from_fn(|k| pairs[k][1]))
    }

    /// The things of a list; one of the form `(list T)` has none.
    fn each<T>(&self, node: usize, of: impl Fn(usize) -> Option<T>) -> Option<Vec<T>> {
        match self.0.square(node) {
            Some(things) => things.iter().map(|&thing| of(thing)).collect(),
            None => {
                let call = self.0.call_of(node)?;
                (call.len() == 2 && self.0.leaf(call[0]) == Some("list")).then(Vec::new)
            }
        }
    }

    fn text(&self, node: usize) -> Option<String> {
        crate::leaf::text_of(self.0.leaf(node)?)
    }

    fn whole(&self, node: usize) -> Option<i32> {
        let text = self.0.leaf(node).filter(|text| !text.starts_with('+'))?;
        text.parse().ok()
    }

    /// A `Float` as it is written, with a point.
    fn number(&self, node: usize) -> Option<f32> {
        let is_plain = |text: &&str| {
            text.contains('.') && !text.contains(|of: char| !matches!(of, '0'..='9' | '-' | '.'))
        };
        let text = self.0.leaf(node).filter(is_plain)?;
        text.parse().ok().filter(|of: &f32| of.is_finite())
    }

    fn numbers<const N: usize>(&self, node: usize, head: &str) -> Option<[f32; N]> {
        let (&first, given) = self.0.call_of(node)?.split_first()?;
        (self.0.leaf(first) == Some(head)).then_some(())?;
        let numbers: Option<Vec<f32>> = given.iter().map(|&of| self.number(of)).collect();
        numbers?.try_into().ok()
    }

    fn pose(&self, node: usize) -> Option<Lie> {
        if self.0.nodes()[node].written() == NO_POSE {
            return Some(Lie::NONE);
        }
        let [pos, rot, scale] = self.record(node, "pose", [":pos", ":rot", ":scale"])?;
        let [w, x, y, z] = self.record(rot, "Quat", [":w", ":x", ":y", ":z"])?;
        Some(Lie {
            pos: self.numbers(pos, "vec3")?,
            rot: [
                self.number(w)?,
                self.number(x)?,
                self.number(y)?,
                self.number(z)?,
            ],
            scale: self.number(scale)?,
        })
    }
}

/// A pose that changes nothing.
const NO_POSE: &str = "(pose)";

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
        let mut given = pairs
            .iter()
            .filter(|&&[word, _]| tree.keyword(word) == Some(field));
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

/// 1/60 s (MODEL-21). The `Float` next to it is 221 units longer, and no number behind `seconds` is nearer.
const STEP: &str = "(- (seconds 0.016666668) (seconds 0.00000000087))";

/// Adds a list of these as a program writes it; an empty one names the type of what it holds.
fn listed<T>(
    out: &mut String,
    of: &str,
    each: impl IntoIterator<Item = T>,
    adds: impl Fn(&mut String, T),
) {
    let mut each = each.into_iter().peekable();
    if each.peek().is_none() {
        *out += &format!("(list {of})");
        return;
    }
    let mut before = '[';
    for one in each {
        out.push(before);
        adds(out, one);
        before = ' ';
    }
    out.push(']');
}

/// Adds these, each behind a space.
fn numbers(out: &mut String, of: &[f32]) {
    for &number in of {
        out.push(' ');
        *out += &written(&Value::Float(number));
    }
}

fn pose(out: &mut String, of: &Lie) {
    if *of == Lie::NONE {
        *out += NO_POSE;
        return;
    }
    *out += "(pose :pos (vec3";
    numbers(out, &of.pos);
    *out += ") :rot (Quat";
    for (name, number) in ["w", "x", "y", "z"].iter().zip(of.rot) {
        *out += &format!(" :{name}");
        numbers(out, &[number]);
    }
    *out += ") :scale";
    numbers(out, &[of.scale]);
    out.push(')');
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
