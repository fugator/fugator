//! Where the nodes lie that someone has put somewhere, as a file beside the program keeps it (ADR-0158):
//! `malen.layout.json` for `malen.fuga`. It says nothing of the program: no value and no finding depends on
//! it, and one that is missing or cannot be read holds nothing up.
//!
//! A place belongs to a name. A node is called as the text calls it, `bild`, and one in a region as the
//! region and the node, `defop weich > t`. One without a name lies with the one in whose text it stands, and
//! is called as that with its own head in brackets, `licht (weich)`; where there is none, by its head alone,
//! `(output)`. Of several that would be called the same the second is `x 2`, and so on in the order of the
//! text. What stands in a module behind the first of a block has that before it, `farben: defop weich`.
//!
//! Its place is counted from the one it lies with, or else from a point that all in its region share. As soon
//! as someone has put one node of a region somewhere, all in this region have a place, so that a new line in
//! the text does not lay out anew what one has put in order. Those that someone has put there stay
//! (`moved`); the others make room where it is needed (`laid`).

use std::collections::{BTreeMap, HashMap};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use super::layout::{Layout, Point};
use super::{Graph, Kind, Node};
use crate::files::told;
use crate::json::Json;

/// How many letters of the head of a node stand in what it is called.
const LONGEST: usize = 40;

/// No place is farther away than this, in either direction.
const FARTHEST: i64 = 1_000_000;

/// The places of a graph, each by what its node is called.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Places {
    /// Where someone has put a node. Such a place stays here also as long as no node is called so.
    moved: BTreeMap<String, [i64; 2]>,
    /// Where the others of the same regions lie.
    laid: BTreeMap<String, [i64; 2]>,
}

/// The place of a node in its region.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Spot {
    /// From the node it lies with, or from the point that all in its region share.
    pub at: Point,
    /// Whether someone has put it there.
    pub is_moved: bool,
}

/// Where the places of a program are kept: in a file beside it.
pub fn beside(program: &Path) -> PathBuf {
    program.with_extension("layout.json")
}

impl Places {
    /// The places that a file keeps: none at all where there is no such file, and an error where nobody can read
    /// it or what it says.
    pub fn of(file: &Path) -> Result<Places, String> {
        match std::fs::read_to_string(file) {
            Ok(text) => Places::read(&text)
                .ok_or_else(|| format!("{}: this says no places of a graph", file.display())),
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(Places::default()),
            Err(e) => Err(told(file, &e)),
        }
    }

    /// Keeps the places in a file. Where there are none, there is none.
    pub fn keep(&self, file: &Path) -> Result<(), String> {
        let kept = match self.is_empty() {
            false => std::fs::write(file, self.text()),
            true => std::fs::remove_file(file),
        };
        match kept {
            Err(e) if !(self.is_empty() && e.kind() == ErrorKind::NotFound) => Err(told(file, &e)),
            _ => Ok(()),
        }
    }

    /// The places as this text says them; none where it is not one that says them.
    pub fn read(text: &str) -> Option<Places> {
        let all = Json::read(text)?;
        let Json::Object(_) = all else { return None };
        let list = |name| {
            let Some(places) = all.get(name) else {
                return Some(BTreeMap::new());
            };
            let Json::Object(places) = places else {
                return None;
            };
            let places = places.iter().map(|(of, at)| {
                let [x, y] = at.items()? else {
                    return None;
                };
                let at = [x.int()?, y.int()?].map(|n| n.clamp(-FARTHEST, FARTHEST));
                Some((of.clone(), at))
            });
            places.collect()
        };
        Some(Places {
            moved: list("moved")?,
            laid: list("laid")?,
        })
    }

    /// The text that says them, a line for each.
    pub fn text(&self) -> String {
        let list = |of: &BTreeMap<String, [i64; 2]>| {
            let lines = of.iter().map(|(name, [x, y])| {
                let name = Json::Text(name.clone());
                format!("\n    {name}: [{x}, {y}]")
            });
            let lines = lines.collect::<Vec<_>>().join(",");
            let end = if lines.is_empty() { "" } else { "\n  " };
            format!("{{{lines}{end}}}")
        };
        let (moved, laid) = (list(&self.moved), list(&self.laid));
        format!("{{\n  \"moved\": {moved},\n  \"laid\": {laid}\n}}\n")
    }

    /// Whether nobody has put anything anywhere, so that the graph lays itself out.
    pub fn is_empty(&self) -> bool {
        self.moved.is_empty() && self.laid.is_empty()
    }

    /// For each node of the graph its place, if it has one.
    pub(super) fn spots(&self, graph: &Graph) -> Vec<Option<Spot>> {
        if self.is_empty() {
            return vec![None; graph.nodes.len()];
        }
        let spot = |name: &String| {
            let (moved, laid) = (self.moved.get(name), self.laid.get(name));
            let &[x, y] = moved.or(laid)?;
            Some(Spot {
                at: Point {
                    x: x as f64,
                    y: y as f64,
                },
                is_moved: moved.is_some(),
            })
        };
        names(graph).iter().map(spot).collect()
    }

    /// The places after a graph was laid out by these: of each region in which one node has a place, all
    /// have one.
    pub fn after(&self, graph: &Graph, layout: &Layout) -> Places {
        self.with(graph, layout, None)
    }

    /// The places after someone has put this node where it lies in this layout. All in its region have a
    /// place then.
    pub fn moved(&self, graph: &Graph, layout: &Layout, node: usize) -> Places {
        self.with(graph, layout, Some(node))
    }

    fn with(&self, graph: &Graph, layout: &Layout, node: Option<usize>) -> Places {
        let mut out = Places {
            moved: self.moved.clone(),
            laid: BTreeMap::new(),
        };
        let names = names(graph);
        let around = node.map(|node| graph.nodes[node].parent);
        let mut points: HashMap<Option<usize>, Option<Point>> = HashMap::new();
        for (k, name) in names.into_iter().enumerate() {
            let region = graph.nodes[k].parent;
            let point = points.entry(region).or_insert_with(|| {
                let point = layout.point_of(region);
                point.or_else(|| (around == Some(region)).then(|| corner(graph, layout, region)))
            });
            let Some(point) = *point else { continue };
            let from = match graph.nodes[k].with {
                Some(other) => layout.boxes[other].corner(),
                None => point,
            };
            let at = layout.boxes[k].corner();
            let at = [at.x - from.x, at.y - from.y].map(|n| n.round() as i64);
            // One that stays while the node it lies with makes room is farther from that afterwards.
            if node == Some(k) || self.moved.contains_key(&name) {
                out.moved.insert(name, at);
            } else {
                out.laid.insert(name, at);
            }
        }
        out
    }
}

/// The upper left corner around all that lies in a region, or on the sheet.
fn corner(graph: &Graph, layout: &Layout, region: Option<usize>) -> Point {
    let all = layout.boxes.iter().zip(&graph.nodes);
    let inside = all.filter(|(_, node)| node.parent == region);
    let first = Point {
        x: f64::INFINITY,
        y: f64::INFINITY,
    };
    inside.fold(first, |of, (at, _)| Point {
        x: of.x.min(at.x),
        y: of.y.min(at.y),
    })
}

/// What each node of a graph is called, as `Places` calls it. No two are called the same.
pub fn names(graph: &Graph) -> Vec<String> {
    let count = graph.nodes.len();
    let modules = modules(graph);
    let mut names: Vec<Option<String>> = vec![None; count];
    let mut met: HashMap<String, usize> = HashMap::new();
    for node in 0..count {
        // What it is called after comes first: the region it lies in and the node it lies with.
        let mut todo = vec![node];
        while let Some(&k) = todo.last() {
            let of = &graph.nodes[k];
            let around = of.with.or(of.parent);
            if let Some(around) = around.filter(|&k| names[k].is_none()) {
                todo.push(around);
                continue;
            }
            todo.pop();
            if names[k].is_some() {
                continue;
            }
            let after = |k: usize| names[k].as_deref().unwrap_or_default();
            let own = own_name(of);
            let name = match (of.with, of.parent) {
                (Some(other), _) => format!("{} {own}", after(other)),
                // What lies on the sheet of `main` needs no word for that.
                (None, Some(region)) if graph.nodes[region].kind == Kind::Main => {
                    format!("{}{own}", modules[region])
                }
                (None, Some(region)) => format!("{} > {own}", after(region)),
                (None, None) => format!("{}{own}", modules[k]),
            };
            let several = met.entry(name.clone()).or_insert(0);
            *several += 1;
            names[k] = Some(match several {
                1 => name,
                several => format!("{name} {several}"),
            });
        }
    }
    names.into_iter().flatten().collect()
}

/// What stands before the names of the nodes on the sheet: nothing in the first module of a block, and else
/// what that is called, or its number.
fn modules(graph: &Graph) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut before = String::new();
    let mut number = 1;
    for (k, node) in graph.nodes.iter().enumerate() {
        if node.kind == Kind::Divider {
            number += 1;
            let rest = graph.nodes[k + 1..].iter();
            let mut cards = rest
                .take_while(|of| of.kind != Kind::Divider)
                .filter(|of| of.kind == Kind::Card);
            let name = cards.find_map(|of| own_name(of).strip_prefix("module ").map(String::from));
            before = format!("{}: ", name.unwrap_or_else(|| number.to_string()));
        }
        out.push(before.clone());
    }
    out
}

/// What a node is called among those around it: its name, or else its head in brackets.
fn own_name(node: &Node) -> String {
    let head = match node.kind {
        // The first two words of a form that is no program say what it is: `Control tempo`.
        Kind::Card => {
            let words = node.lines.first().map_or("", String::as_str);
            let words = words.trim_start_matches('(').split_whitespace().take(2);
            let words = words.collect::<Vec<_>>().join(" ");
            return words.trim_end_matches(')').to_string();
        }
        Kind::Definition | Kind::Island => return node.title.clone(),
        _ if !node.names.is_empty() => return node.names[0].clone(),
        // One changes such a value and means the same node.
        Kind::Value | Kind::Text | Kind::Main | Kind::Divider => node.kind.word(),
        _ if node.title.is_empty() => node.kind.word(),
        _ => &node.title,
    };
    let head: String = head.chars().take(LONGEST).collect();
    format!(
        "({})",
        head.split_whitespace().collect::<Vec<_>>().join(" ")
    )
}
