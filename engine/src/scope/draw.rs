//! What is drawn (`76-camera`, `77-draw`): the forms `camera`, `curve`, `mesh`, `fit-curve`, `draw` and
//! `draw-strokes`, with `anim`, `anim-at` and `fit-anim` (`81-animation`), whose animations are curves over the
//! time; and the findings on them that need no types: a size beside a target (DRAW-23), and a
//! `random` in `:fragment` that gives each pixel the same number (DRAW-71, `identity.rs`). A target without a
//! size of reference (DRAW-22) stands with the rasters (`raster.rs`), and what is wrong with their types the
//! checker finds (`check/draw.rs`).

use super::{Context, Given, Role, Walk};
use crate::part::LIBRARY;

/// What is made of the vertices of a list, or of its keys.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Geometry {
    /// A curve (DRAW-01).
    Curve,
    /// Triangles (DRAW-16).
    Mesh,
    /// An animation: a curve over the time (ANIM-01).
    Anim,
}

impl Geometry {
    /// Whose type has this name.
    pub(super) fn of(name: &str) -> Option<Geometry> {
        Some(match name {
            "Curve" => Geometry::Curve,
            "Mesh" => Geometry::Mesh,
            "Anim" => Geometry::Anim,
            _ => return None,
        })
    }

    /// The name of the type.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Geometry::Curve => "Curve",
            Geometry::Mesh => "Mesh",
            Geometry::Anim => "Anim",
        }
    }

    /// The finding where it has no vertices, or none that make one (DRAW-02, DRAW-07, DRAW-18, ANIM-04).
    pub(crate) fn finding(self) -> &'static str {
        match self {
            Geometry::Curve | Geometry::Mesh => "E-ZEICHNEN-01",
            Geometry::Anim => "E-ANIMATION-01",
        }
    }
}

/// The fields of a camera, in their order (CAM-03), each behind its keyword in the call.
pub(crate) const FIELDS_OF_A_CAMERA: [&str; 6] = ["eye", "target", "up", "fov", "near", "far"];

/// How many of them a call must name: `near` and `far` have a value without (CAM-05).
const NEEDED: usize = 4;

/// What an option of `draw` or `draw-strokes` says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Says {
    Instances,
    Size,
    Into,
    Blend,
    Order,
    Depth,
    Camera,
    Vertex,
    Fragment,
    Curve,
    Width,
    Color,
    Id,
    Grow,
    Offset,
}

impl Says {
    /// What this word says to `draw` (DRAW-21), or to `draw-strokes` (DRAW-54).
    fn of(word: &str, over_strokes: bool) -> Option<Says> {
        Some(match (word, over_strokes) {
            (":size", _) => Says::Size,
            (":into", _) => Says::Into,
            (":blend", _) => Says::Blend,
            (":order", _) => Says::Order,
            (":depth", _) => Says::Depth,
            (":camera", _) => Says::Camera,
            (":fragment", _) => Says::Fragment,
            (":instances", false) => Says::Instances,
            (":vertex", false) => Says::Vertex,
            (":curve", true) => Says::Curve,
            (":width", true) => Says::Width,
            (":color", true) => Says::Color,
            (":id", true) => Says::Id,
            (":grow", true) => Says::Grow,
            (":offset", true) => Says::Offset,
            _ => return None,
        })
    }

    /// Whether what stands there computes on the GPU (DRAW-31, DRAW-32, DRAW-59).
    pub(crate) fn is_on_the_gpu(self) -> bool {
        matches!(self, Says::Vertex | Says::Fragment | Says::Offset)
    }
}

/// A call of `draw` or `draw-strokes` whose options have each a value and no word twice.
#[derive(Clone, Debug)]
pub(crate) struct Drawing {
    /// Whether it draws strokes, else triangles.
    pub(crate) over_strokes: bool,
    /// The mesh, or the collection of the elements, and what stands beside it.
    pub(crate) args: Vec<usize>,
    /// Each option with its value; none for a word that it does not take.
    pub(crate) options: Vec<(Option<Says>, usize)>,
}

impl Drawing {
    /// Whether it takes what it is called with (DEFOP-34).
    pub(crate) fn fits(&self) -> bool {
        self.args.len() == 1 && self.options.iter().all(|(says, _)| says.is_some())
    }

    /// What stands behind this word.
    pub(crate) fn option(&self, says: Says) -> Option<usize> {
        let mut options = self.options.iter();
        let there = options.find(|&&(other, _)| other == Some(says));
        there.map(|&(_, value)| value)
    }

    /// What stands in its slots on the GPU.
    pub(crate) fn bodies(&self) -> impl Iterator<Item = usize> + '_ {
        let options = self.options.iter();
        let there = options.filter(|(says, _)| says.is_some_and(Says::is_on_the_gpu));
        there.map(|&(_, value)| value)
    }

    /// Its arguments and what stands behind its words, in the order of the text.
    pub(crate) fn parts(&self) -> Vec<usize> {
        let values = self.options.iter().map(|&(_, value)| value);
        self.args.iter().copied().chain(values).collect()
    }
}

impl<'t, 'a> Walk<'t, 'a> {
    /// `(camera :eye … :target … :up … :fov …)` (CAM-04), `(curve xs)` (DRAW-03), `(mesh xs)` (DRAW-19),
    /// `(fit-curve xs :tolerance e)` (DRAW-73), and [`Drawing`]; and `(anim xs)` (ANIM-05), `(anim-at a x)`
    /// (ANIM-07) and `(fit-anim xs :tolerance e)` (ANIM-16).
    pub(super) fn drawing_form(
        &mut self,
        node: usize,
        head: &str,
        children: &[usize],
        context: Context,
    ) {
        let given = &children[1..];
        let parts = self.tree.options_apart(given);
        let words = |options: &[(usize, usize)]| -> Vec<&'a str> {
            let words = options.iter().map(|&(word, _)| self.leaf(word));
            words.map(|word| word.expect("a keyword")).collect()
        };
        let role = match (head, parts) {
            ("camera", Some((args, options))) if args.is_empty() => {
                let field = |word: &str| FIELDS_OF_A_CAMERA.iter().position(|of| *of == &word[1..]);
                let fields: Option<Vec<usize>> = words(&options).into_iter().map(field).collect();
                let fields =
                    fields.filter(|fields| (0..NEEDED).all(|needed| fields.contains(&needed)));
                fields.map(|fields| {
                    let values = options.iter().map(|&(_, value)| value);
                    Role::Camera(fields.into_iter().zip(values).collect())
                })
            }
            // They take no word, and one is a value like any other.
            ("curve" | "mesh" | "anim", _) => match *given {
                [list] => Some(Role::Geometry {
                    of: match head {
                        "curve" => Geometry::Curve,
                        "mesh" => Geometry::Mesh,
                        _ => Geometry::Anim,
                    },
                    list,
                }),
                _ => None,
            },
            ("anim-at", _) => match *given {
                [anim, time] => Some(Role::AnimAt { anim, time }),
                _ => None,
            },
            ("fit-curve" | "fit-anim", Some((args, options))) => match (&args[..], &options[..]) {
                (&[list], &[(_, tolerance)]) if words(&options) == [":tolerance"] => {
                    let of = match head {
                        "fit-curve" => Geometry::Curve,
                        _ => Geometry::Anim,
                    };
                    Some(Role::Fit {
                        of,
                        list,
                        tolerance,
                    })
                }
                _ => None,
            },
            ("draw" | "draw-strokes", Some((args, options))) => {
                let over_strokes = head == "draw-strokes";
                let words = words(&options);
                if over_strokes && words.contains(&":pose") {
                    self.unstated_at(node, LIBRARY);
                }
                let says = words.iter().map(|word| Says::of(word, over_strokes));
                let values = options.iter().map(|&(_, value)| value);
                Some(Role::Draw(Drawing {
                    over_strokes,
                    args,
                    options: says.zip(values).collect(),
                }))
            }
            _ => None,
        };
        let Some(role) = role else {
            let gives = match head {
                "camera" => Given::Camera,
                _ => Given::Hole,
            };
            return self.called_wrong(node, given, gives, false, context);
        };
        let walked = match &role {
            Role::Draw(drawing) => {
                let sizes = [Says::Size, Says::Into].map(|says| drawing.option(says));
                if let [Some(_), Some(_)] = sizes {
                    self.found("E-ZEICHNEN-02", self.line(node));
                }
                drawing.parts()
            }
            Role::Camera(fields) => fields.iter().map(|&(_, value)| value).collect(),
            Role::Fit {
                list, tolerance, ..
            } => vec![*list, *tolerance],
            _ => given.to_vec(),
        };
        self.out.roles[node] = role;
        self.children(node, &walked, context);
    }
}
