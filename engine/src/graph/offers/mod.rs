//! The list from which one takes a new node: the nodes of the library by topic and those that the program defines. Where
//! a wire is to go into the new node, or comes out of it, the list holds only what fits there.
//!
//! What fits says the checker, which looks at the program with each node in its place ([`trial`]). Of a program that it
//! does not know as a whole it says nothing, and the list holds everything then.

mod beside;
mod library;
mod own;
mod trial;
pub mod words;

use std::ops::Range;
use std::sync::Arc;

use super::{End, Graph, Kind};
use crate::edit::{Change, Gesture, Input as Goal, Refusal};
use crate::project::File;
use crate::{Program, Size};
use beside::Brings;

/// Where the new node goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spot {
    /// Into this region, where nobody reads it yet.
    Free(usize),
    /// To the end of a wire that comes from here, into this region.
    Behind(End, usize),
    /// Before this input, or before the lower edge of a region: into the wire that goes in there. A value that stands
    /// there goes into the node if it can, and else the node comes in its place.
    Before(End),
}

/// A node that one can take.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Offer {
    /// The topic under which it stands: one of the library, or the module that defines it.
    pub topic: String,
    /// The word at its head, by which one looks for it.
    pub name: String,
    pub inputs: Vec<Input>,
    /// The type of what it gives, where it is known.
    pub gives: Option<String>,
    /// The comment above its definition.
    pub says: String,
    /// Which of its inputs gets the wire.
    pub wire: Option<usize>,
    /// Its text, with a hole at each of its inputs, and the number of the one for the wire among these.
    node: String,
    hole: Option<usize>,
    /// Where this hole stands in the text of the node.
    at: Option<usize>,
    /// What the program gets with it.
    brings: Option<Arc<Brings>>,
}

/// An input of such a node.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Input {
    pub name: String,
    /// The type that it takes, where it is known.
    pub of: Option<String>,
    /// The keyword before it, where it has one.
    pub word: Option<String>,
    /// Whether a call can do without it. The new node has it only if the wire goes in there.
    pub can_be_left_out: bool,
}

/// A node of the list, before it is known whether it fits.
#[derive(Clone, Debug)]
struct Item {
    topic: String,
    name: String,
    says: String,
    gives: Option<String>,
    /// Its text with the inputs that it needs, each a `_`, and where they stand in it.
    node: String,
    needs: Vec<Need>,
    /// What stands behind them for each input that it can do without, with its `_`.
    more: Vec<(Input, String)>,
    /// What the program needs to have it.
    brings: Option<Arc<Brings>>,
}

/// An input that a node needs.
#[derive(Clone, Debug)]
struct Need {
    input: Input,
    /// Where its `_` stands in the text of the node.
    at: usize,
    /// The wire goes in here before all others.
    is_first: bool,
    /// It stands in a `fn` or another body, where a wire does not go in.
    is_inside: bool,
}

/// The names of the nodes of the library, in their order.
pub fn names_of_the_library() -> impl Iterator<Item = &'static str> {
    trial::library().iter().map(|of| of.name.as_str())
}

impl Offer {
    /// Whether it is a node of the library, and not one that the program defines.
    pub fn is_of_the_library(&self) -> bool {
        library::TOPICS
            .iter()
            .any(|(topic, _)| *topic == self.topic)
    }

    /// The files that the program reaches only with it, where it brings a `use`.
    pub fn files(&self) -> Option<&[File]> {
        Some(&self.brings.as_ref()?.files)
    }
}

impl Input {
    fn of(name: &str) -> Input {
        let name = name.to_string();
        Input {
            name,
            ..Input::default()
        }
    }
}

impl Item {
    /// The call of a definition: what it takes by its position first, then what it names.
    fn of_a_call(
        topic: &str,
        name: &str,
        inputs: Vec<Input>,
        gives: Option<String>,
        says: &str,
    ) -> Item {
        let mut item = Item::of_a_node(topic, name, format!("({name}"), says);
        item.gives = gives;
        for input in inputs {
            let word = input.word.as_ref().map(|word| format!(" {word}"));
            let written = word.unwrap_or_default() + " _";
            if input.can_be_left_out {
                item.more.push((input, written));
                continue;
            }
            item.node += &written;
            item.needs.push(Need {
                input,
                at: item.node.len() - 1,
                is_first: false,
                is_inside: false,
            });
        }
        item.node.push(')');
        item
    }

    /// A node without an input.
    fn of_a_node(topic: &str, name: &str, node: String, says: &str) -> Item {
        Item {
            topic: topic.to_string(),
            name: name.to_string(),
            says: says.to_string(),
            gives: None,
            node,
            needs: Vec::new(),
            more: Vec::new(),
            brings: None,
        }
    }

    /// A node of the library, as [`library::TOPICS`] writes it.
    fn of_the_library(topic: &str, line: &str) -> Item {
        // The call ends where as many brackets are closed as were opened.
        let ends = |&at: &usize| {
            let count = |sign: char| line[..at].matches(sign).count();
            line[..at].ends_with(')') && count('(') == count(')')
        };
        let end = (1..=line.len()).find(ends).unwrap_or(line.len());
        let (call, more) = line.split_at(end);
        let name = call.trim_matches(['(', ')']).split(' ').next();
        let mut item = Item::of_a_node(topic, name.unwrap_or_default(), String::new(), "");
        let mut depth = 0;
        let mut word = None;
        for part in call.split_inclusive([' ', ')', ']']) {
            depth += part.matches(['(', '[']).count();
            let is_inside = depth > 1;
            let named = part.trim_end_matches([' ', ')', ']']);
            if let Some(name) = named.strip_prefix('_') {
                item.needs.push(Need {
                    input: Input {
                        word: word.take(),
                        ..Input::of(name.trim_start_matches('_'))
                    },
                    at: item.node.len(),
                    is_first: name.starts_with('_'),
                    is_inside,
                });
                item.node.push('_');
                item.node += &part[named.len()..];
            } else {
                word = named.starts_with(':').then(|| named.to_string());
                item.node += part;
            }
            depth -= part.matches([')', ']']).count().min(depth);
        }
        for more in more.split(" :").filter(|more| !more.is_empty()) {
            let (word, what) = more.split_once(' ').unwrap_or((more, "_"));
            let at = what.find('_').unwrap_or(0);
            let name = what[at..].trim_matches(['_', ')']);
            let input = Input {
                word: Some(format!(":{word}")),
                can_be_left_out: true,
                ..Input::of(name)
            };
            let written = what.replace(&format!("_{name}"), "_");
            item.more.push((input, format!(" :{word} {written}")));
        }
        item
    }

    /// The text of the node with this input among its inputs, and the place of its `_`. The inputs that it can do without
    /// are counted behind those that it needs.
    fn with(&self, input: usize) -> (String, usize) {
        match self.needs.get(input) {
            Some(need) => (self.node.clone(), need.at),
            None => {
                let written = &self.more[input - self.needs.len()].1;
                let call = &self.node[..self.node.len() - 1];
                let at = call.len() + written.find('_').unwrap_or(0);
                (format!("{call}{written})"), at)
            }
        }
    }

    /// The inputs into which a wire can go, in the order in which they are tried.
    fn takes(&self) -> Vec<usize> {
        let needs = self.needs.iter().enumerate();
        let needs = needs.filter(|(_, of)| !of.is_inside);
        let (first, others): (Vec<_>, Vec<_>) = needs.partition(|(_, of)| of.is_first);
        let more = self.more.iter().enumerate();
        let more = more.filter(|(_, (_, written))| !written.contains('('));
        let more = more.map(|(k, _)| self.needs.len() + k);
        let needs = first.into_iter().chain(others).map(|(k, _)| k);
        needs.chain(more).collect()
    }

    /// Its text with all its inputs, and the places of their `_`.
    fn with_all(&self) -> (String, Vec<usize>) {
        let mut holes: Vec<usize> = self.needs.iter().map(|need| need.at).collect();
        if self.more.is_empty() {
            return (self.node.clone(), holes);
        }
        let mut text = self.node[..self.node.len() - 1].to_string();
        for (_, written) in &self.more {
            holes.push(text.len() + written.find('_').unwrap_or(0));
            text += written;
        }
        text.push(')');
        (text, holes)
    }

    /// The input of this number, counted as in [`Item::with`].
    fn input(&self, number: usize) -> &Input {
        match self.needs.get(number) {
            Some(need) => &need.input,
            None => &self.more[number - self.needs.len()].0,
        }
    }

    /// It as one can take it, with the wire at this input.
    fn offer(&self, wire: Option<usize>) -> Offer {
        let needs = self.needs.iter().map(|need| &need.input);
        let inputs = needs.chain(self.more.iter().map(|(input, _)| input));
        let with = wire.map(|of| self.with(of));
        Offer {
            topic: self.topic.clone(),
            name: self.name.clone(),
            inputs: inputs.cloned().collect(),
            gives: self.gives.clone(),
            says: self.says.clone(),
            wire,
            at: with.as_ref().map(|(_, at)| *at),
            node: with.map_or(self.node.clone(), |(node, _)| node),
            // The one that it could do without is the last of all.
            hole: wire.map(|of| of.min(self.needs.len())),
            brings: self.brings.clone(),
        }
    }
}

impl Graph {
    /// The nodes that one can put there into the text that the graph was made from. Those of the program come first.
    pub fn offers(&self, text: &str, size: Size, spot: Spot) -> Result<Vec<Offer>, Refusal> {
        self.offers_beside(text, size, spot, &[], || true)
    }

    /// The same with the nodes of the modules in these files, which a `use` in the program would find
    /// ([`files::beside`](crate::files::beside)), as long as anybody waits for it. Else some of them are missing.
    pub fn offers_beside(
        &self,
        text: &str,
        size: Size,
        spot: Spot,
        files: &[File],
        is_wanted: impl Fn() -> bool + Sync,
    ) -> Result<Vec<Offer>, Refusal> {
        let put = |node: &str, hole: Option<usize>, brings: Option<&Brings>| {
            let mut change = self.put_with(text, spot, node, hole, brings)?;
            if let Some(brings) = brings {
                change.text = brings.with_the_files(change.text);
            }
            Ok(change)
        };
        let program = Program { text, size };
        let at = self.at(spot).ok_or(Refusal::Place)?.start;
        let beside = beside::items(text, at, files);
        trial::fitting(&program, own::items(text, at), beside, spot, put, is_wanted)
    }

    /// Puts one of them there, with the `use` that it needs. The change says nothing of its [files](Offer::files).
    pub fn take(&self, text: &str, spot: Spot, offer: &Offer) -> Result<Change, Refusal> {
        self.put_with(text, spot, &offer.node, offer.hole, offer.brings.as_deref())
    }

    /// Puts this node there as [`Graph::put`] does, with what the program needs for it.
    fn put_with(
        &self,
        text: &str,
        spot: Spot,
        node: &str,
        hole: Option<usize>,
        brings: Option<&Brings>,
    ) -> Result<Change, Refusal> {
        let change = self.put(text, spot, node, hole)?;
        let Some(brings) = brings else {
            return Ok(change);
        };
        let at = self.at(spot).ok_or(Refusal::Place)?.start;
        let change = brings.with_the_use(change, text, at);
        change.ok_or(Refusal::Place)
    }

    /// Puts this node there; the wire goes into its hole of this number. Without one the node comes in the place of what
    /// stands there.
    fn put(
        &self,
        text: &str,
        spot: Spot,
        node: &str,
        hole: Option<usize>,
    ) -> Result<Change, Refusal> {
        let at = self.at(spot).ok_or(Refusal::Place)?;
        super::hand::written(text, &at, |module| {
            let node = node.to_string();
            Ok(match (spot, hole) {
                (Spot::Free(_), _) | (Spot::Behind(..), None) => Gesture::Add {
                    at: module.place(&at)?,
                    name: None,
                    node,
                },
                (Spot::Behind(from, _), Some(hole)) => {
                    let from = self.source(from).ok_or(Refusal::Place)?;
                    Gesture::Grow {
                        from: module.place(&from)?,
                        at: module.place(&at)?,
                        node,
                        hole,
                    }
                }
                (Spot::Before(to), _) => match (self.input(module, to)?, hole) {
                    (Goal::At(at), Some(hole)) => Gesture::Insert { at, node, hole },
                    (input, _) => Gesture::Set { input, text: node },
                },
            })
        })
    }

    /// The bytes of the expression by which a gesture says where the node goes.
    fn at(&self, spot: Spot) -> Option<Range<usize>> {
        match spot {
            Spot::Free(region) => self.inside(region),
            Spot::Behind(from, region) => match (self.source(from)?, from) {
                (own, End::Output(node)) if self.nodes[node].parent == Some(region) => Some(own),
                _ => self.inside(region),
            },
            Spot::Before(to) => self.goal(to),
        }
    }

    /// The bytes of an expression whose body is that of a region; none where it has none of its own, as an `if` beside its
    /// branches or a call beside the `fn` in it.
    pub(in crate::graph) fn inside(&self, region: usize) -> Option<Range<usize>> {
        let of = &self.nodes[region];
        use Kind::{Branch, Card, Definition, Divider, Function, Island, Main};
        // In an expression without a result only what gives no value stands in a body.
        let has_a_body = matches!(of.kind, Branch | Definition | Function | Island | Main);
        let is_one = |node: &&usize| match &self.nodes[**node] {
            of if matches!(of.kind, Card | Definition | Divider | Island) => false,
            of if matches!(of.kind, Branch | Function) => has_a_body,
            of => has_a_body || !of.gives,
        };
        let node = || of.inner.iter().rev().find(is_one);
        let node = || node().map(|&node| self.nodes[node].range.clone());
        of.result.clone().or_else(node)
    }
}
