//! Writes a gesture of the graph into the text of a program.
//!
//! The text is what holds, and the graph is a view of it. So a gesture changes the form it touches
//! and nothing else: every other byte stays, with its comments, its names and its line breaks, and
//! every comment that stood in the text stands in the new one. What moves takes the lines below its
//! first along by as many columns as it moves itself.
//!
//! [`change`] takes a text, where nodes are named by their place in the tree of `read::read`
//! ([`Tree::place`](crate::read::Tree::place)), and gives a [`Change`]: the pieces of the text that
//! are replaced, and which expression of the old text is which of the new one, where that is not
//! seen from its place.
//!
//! It neither checks nor computes a program. An open input is a hole `_`, a node that nobody reads
//! is a binding that nobody uses, and a wire that is wrong is written as it is drawn, so that the
//! checker says what is wrong with it. What it does see to is that every other name goes on to
//! mean what it meant: where a gesture would change that, it is refused ([`Refusal`]).
//!
//! It knows one module: [`change`] refuses a text of several modules or versions, with lines `;; ---`
//! or `;; ===`, and [`change_at`] changes the module that a place of such a text stands in. Where a
//! definition is used in another module, that one is not changed with it, and a declaration, such as
//! a `Control`, and a port of an island are not renamed: [`everywhere`] does both.
//! A gesture deletes neither a definition nor a declaration: [`without`] does, where nothing reads it. Which control of MIDI
//! moves a Control writes [`turned_by`].

mod clip;
mod draft;
mod everywhere;
mod gestures;
mod series;
mod turned;
mod ways;
mod without;

use std::collections::HashSet;
use std::fmt;
use std::ops::Range;

use crate::block;
use crate::module::brought_to;

pub use clip::Clip;
pub use everywhere::{Beside, Renamed, everywhere, places};
pub(crate) use gestures::declared;
pub(crate) use gestures::{Called, called, can_have_a_name, read_by_these};
pub use turned::turned_by;
pub use without::without;
pub(crate) use without::{declared_by_a_chain, new_error};

/// The place of a node in the tree of the text.
pub type Place = Vec<usize>;

/// Where a wire ends: an input of a node.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Input {
    /// The input at which this expression stands: a literal, a name, a nested node or a hole.
    At(Place),
    /// The named parameter of a call, whether the call names it yet or not.
    Named {
        /// The call.
        node: Place,
        /// The keyword, with its colon.
        word: String,
    },
    /// A further input of a call, which becomes its child of this number.
    Extra {
        /// The call.
        node: Place,
        /// The number among the children of the call, whose head is 0.
        number: usize,
    },
}

/// What someone does in the graph.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Gesture {
    /// Writes an expression at an input, in the place of what stands there: a number from a
    /// slider, or a piece that was typed anew. A word at the head of a call may be written, too.
    Set {
        /// The input.
        input: Input,
        /// The expression.
        text: String,
    },
    /// Draws a wire from the output of a node to an input. A node without a name gets one. What
    /// was nested at the input stays, as a node that nobody reads. Where a `prev` looks back at a
    /// name, a wire that carries one goes in as well.
    Connect {
        /// The node, or the name of a parameter.
        from: Place,
        /// The input.
        to: Input,
    },
    /// Takes the wire off an input, where a hole stays, and draws it to another one, with what it
    /// takes of the value, such as `.x`. What was nested at the first gets a name.
    Move {
        /// The input it is taken off.
        at: Place,
        /// The other one.
        to: Input,
    },
    /// Draws a wire back over one tick, as a `prev`.
    Back {
        /// The node whose value of the tick before is read.
        from: Place,
        /// The input.
        to: Input,
        /// What the `prev` gives in the first tick; `_` where nobody has said it yet.
        start: String,
    },
    /// Takes the wire off an input and leaves a hole. What was nested there stays, as a node that
    /// nobody reads; so does a list with nodes in it. A `prev` then looks back at a hole.
    Disconnect {
        /// The input.
        at: Place,
    },
    /// Puts a new node into the body in which this expression stands, or into this `let`: as its
    /// last binding, and an effect as the last of its effects.
    Add {
        /// An expression of the body, or a `let`.
        at: Place,
        /// Its name; without one the tool gives it one. An effect has none.
        name: Option<String>,
        /// The node.
        node: String,
    },
    /// Puts a new node into a body as `Add` does, and draws a wire to it from the output of another one.
    Grow {
        /// The node that the wire comes from, or the name of a parameter.
        from: Place,
        /// An expression of the body, or a `let`.
        at: Place,
        /// The new node, with a hole `_` where the wire goes in.
        node: String,
        /// The number of that hole among those of the node, from 0.
        hole: usize,
    },
    /// Drops a node on a wire.
    Insert {
        /// The expression at the end of the wire.
        at: Place,
        /// The node, with a hole `_` where the wire goes in.
        node: String,
        /// The number of that hole among those of the node, from 0.
        hole: usize,
    },
    /// Deletes a node, an effect or a value. What was nested in it stays, as nodes that nobody
    /// reads, but what stands in a body of its own, such as a branch, a `let` or a `fn`, goes with it.
    /// The first input of a stage of `|>` is what the chain gives before it, and a chain is its
    /// last stage.
    Delete {
        /// The node.
        node: Place,
        /// The number of its child whose wire goes on to where the output went. Without one, holes
        /// stay where the node was read.
        through: Option<usize>,
    },
    /// Gives a node, a parameter or a definition another name, and a node without a name its first.
    Name {
        /// The node, the name where it is bound, or the definition.
        node: Place,
        /// The name.
        name: String,
    },
    /// Takes the name off a node that is read in one place, and nests it there.
    Unname {
        /// The node, or its name where it is bound.
        node: Place,
    },
    /// Takes away a name that only stands for another one: who read it reads the other one.
    Pass {
        /// The name where it is bound, or what stands behind it.
        node: Place,
    },
    /// Gives a node that stands in another one a name that the tool chooses, so that it stands beside that one. A node with
    /// a name stays as it is.
    Apart {
        /// The node.
        node: Place,
    },
    /// Puts a copy of a node beside it, under a name of its own; an effect happens twice then.
    Copy {
        /// The node.
        node: Place,
    },
    /// Gives a definition a further input, named and with a default, so that no call of it changes.
    Parameter {
        /// The `defop`.
        definition: Place,
        /// The name.
        name: String,
        /// The type.
        of: String,
        /// The default.
        default: String,
    },
    /// Puts an expression, or several bindings of one `let`, into a definition of their own. A
    /// binding that looks back at itself goes with its name.
    Group {
        /// The expression, or the bindings.
        nodes: Vec<Place>,
        /// The name of the definition.
        name: String,
        /// The type of each name that the selection reads from outside, as the checker knows it.
        types: Vec<(String, String)>,
        /// The type of what the selection gives.
        result: String,
    },
    /// Writes what a definition does into the place of one of its calls. A literal without a point
    /// gets one where the signature makes a `Float` of it. Any other `Int` that the signature makes
    /// a `Float` of is an `Int` in the copy, and `/` gives another value with it: this part knows
    /// no types, so who offers the gesture has to look at them.
    Dissolve {
        /// The call.
        call: Place,
    },
    /// Writes definitions or declarations on the top level.
    Declare {
        /// The forms.
        text: String,
    },
    /// Writes the comment behind the line in which a node ends.
    Remark {
        /// The node.
        node: Place,
        /// The comment, without its semicolon; an empty one takes it away.
        text: String,
    },
}

/// A piece of the old text and what stands there now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Splice {
    /// Where it stood in the old text, in bytes. An empty range is a place between two of them.
    pub range: Range<usize>,
    /// What stands there now.
    pub text: String,
}

/// A piece of the old text that the new one holds, where it stood or somewhere else.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Kept {
    /// Where it stood in the old text, in bytes.
    pub from: Range<usize>,
    /// Where it begins in the new one.
    pub to: usize,
}

/// One expression of both texts, so that a swap can leave its state with it.
///
/// Each side is a way: the calls from outside inwards, last the expression, all in bytes of its
/// text. Both begin in the same body. A pair speaks for all that stands in the expression, but for
/// what a pair further inside names itself.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Moved {
    /// The way in the old text.
    pub from: Vec<Range<usize>>,
    /// The way in the new text.
    pub to: Vec<Range<usize>>,
}

/// What a gesture does to a text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Change {
    /// The new text.
    pub text: String,
    /// What is replaced, in the order of the text. All between two of them is as it was.
    pub splices: Vec<Splice>,
    /// All of the old text that the new one holds, in the order of the new one. A copy is none of it.
    pub kept: Vec<Kept>,
    /// Which expression is which, where its place does not say it. A copy is named nowhere: its
    /// state begins anew.
    pub moved: Vec<Moved>,
    /// Where in the new text the names are bound that the tool chose itself (ADR-0157), in the order
    /// in which it needed them.
    pub named: Vec<Range<usize>>,
    /// Where in the new text the words of a [`Clip`] stand that was put in, each with its number there.
    pub put: Vec<(usize, Range<usize>)>,
}

/// Why a gesture is not written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// The text cannot be read, so it has no nodes (READ-01).
    Unread,
    /// The text holds several modules or several versions.
    Several,
    /// At this place stands nothing that the gesture could take.
    Place,
    /// This is not one expression, or lacks the hole that the gesture asks for.
    Text(String),
    /// This cannot be a name there.
    Name(String),
    /// Something else has this name: a name would mean another than it should, or it would be
    /// bound twice.
    Taken(String),
    /// The name is not seen there: the wire would leave the body in which its node stands.
    Reach(String),
    /// The expression stands in a declaration or a signature, where no node can have a name.
    Fixed,
    /// The node is an effect and gives no value: it has no output and no name.
    Effect,
    /// The node cannot be nested: it is read in as many places as this, and not in one.
    Readers(usize),
    /// The node cannot be nested where it is read: a `prev` or a field path there needs its name,
    /// or it reads itself, or the place has a context of its own, such as a branch, and would
    /// compute it at other times.
    Nested,
    /// No definition of this name stands in the text.
    Definition(String),
    /// The selection gives more than one result: these names are read outside of it.
    Results(Vec<String>),
    /// The selection reads this name from outside, and no type is given for it.
    Type(String),
    /// The selection looks back at this name, which is computed in other ticks than it, as it stands around a branch.
    Before(String),
    /// Nobody knows the type of what the selection gives.
    Gives,
    /// The selected nodes do not stand in the same body, so no definition can hold them all.
    Bodies,
    /// A value of the first type would stand where the definition gives or takes one of the second.
    Becomes(String, String),
    /// The checker would find this error then.
    Finds(String),
    /// The engine would stop at the program then, for this reason.
    Stops(String),
    /// The place is in a chain of `|>`, where the gesture cannot be written.
    Chain,
    /// The arguments of the call do not fit the parameters of the definition.
    Arguments,
    /// A comment behind an expression would come to stand alone in its line, and divide the text there into versions or
    /// modules.
    Divides,
    /// Nothing else stands in the form, which would be none without it.
    Last,
    /// Something that stands beside it would no longer be what it is.
    Beside,
    /// The program reads it under this name.
    Read(String),
    /// Something outside of the program knows it by this name, such as who sends a message.
    Outside(String),
    /// Nobody can say who would miss a form with this head, or what another one of it would do.
    Stays(String),
    /// It belongs to a step of a `sequence` and is something else outside of it.
    Step,
    /// An `xfade` follows the fade of a cue only where the Control stands in it itself (CUE-29).
    Fades,
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Refusal::Unread => write!(f, "the text cannot be read"),
            Refusal::Several => write!(f, "the text holds several modules or versions"),
            Refusal::Place => write!(f, "nothing stands there that the gesture could take"),
            Refusal::Text(text) => write!(f, "this is not the expression it needs: {text}"),
            Refusal::Name(name) => write!(f, "this cannot be a name there: {name}"),
            Refusal::Taken(name) => write!(f, "something else has this name: {name}"),
            Refusal::Reach(name) => write!(f, "this name is not seen there: {name}"),
            Refusal::Fixed => write!(f, "a declaration or a signature holds no nodes"),
            Refusal::Effect => write!(f, "an effect gives no value"),
            Refusal::Readers(count) => write!(f, "{count} places read the node, and not one"),
            Refusal::Nested => write!(f, "the place that reads the node needs its name"),
            Refusal::Definition(name) => write!(f, "the text does not define this: {name}"),
            Refusal::Results(names) => {
                write!(f, "the selection has several results: {}", names.join(", "))
            }
            Refusal::Type(name) => write!(f, "the type of this name is not given: {name}"),
            Refusal::Before(name) => write!(
                f,
                "a tick before is another one there than where this is computed: {name}"
            ),
            Refusal::Gives => write!(f, "the type of what it gives is not known"),
            Refusal::Bodies => write!(f, "these do not all stand in the same body"),
            Refusal::Becomes(is, needs) => {
                write!(
                    f,
                    "a value of type {is} would stand there in place of a {needs}"
                )
            }
            Refusal::Finds(code) => write!(f, "the program would have an error by it: {code}"),
            Refusal::Stops(reason) => {
                write!(
                    f,
                    "the engine could not go on with the program then: {reason}"
                )
            }
            Refusal::Chain => write!(f, "this cannot be written into a chain"),
            Refusal::Arguments => write!(f, "the arguments do not fit the definition"),
            Refusal::Divides => write!(f, "a comment there would divide the text"),
            Refusal::Last => write!(f, "it is the only one there, and one has to stay"),
            Refusal::Beside => write!(f, "what stands beside it would not fit any more"),
            Refusal::Read(name) => write!(f, "the program still reads it: {name}"),
            Refusal::Outside(name) => {
                write!(
                    f,
                    "something outside of the program knows it by this name: {name}"
                )
            }
            Refusal::Stays(head) => {
                write!(
                    f,
                    "this goes only in the text, as others may need it: {head}"
                )
            }
            Refusal::Step => {
                write!(
                    f,
                    "it belongs to a step of a sequence and cannot stand outside of it"
                )
            }
            Refusal::Fades => {
                write!(
                    f,
                    "the xfade follows the fade of a cue only where the Control stands in it"
                )
            }
        }
    }
}

impl std::error::Error for Refusal {}

/// Writes a gesture into a text, or says why it cannot be written.
pub fn change(text: &str, gesture: &Gesture) -> Result<Change, Refusal> {
    gestures::written(&Own::of(text, 0..text.len()), gesture)
}

/// One module of a text, as it stands by itself.
pub(crate) struct Own<'t> {
    pub(crate) text: &'t str,
    /// The words that a `use` brings into it from other modules of the program: they mean nothing of the library (MOD-11).
    pub(crate) brought: HashSet<String>,
}

impl<'t> Own<'t> {
    pub(crate) fn of(text: &'t str, module: Range<usize>) -> Self {
        let brought = brought_to(text, std::slice::from_ref(&module)).pop();
        Own {
            text: &text[module],
            brought: brought.unwrap_or_default(),
        }
    }
}

/// The same in a text of several modules, for the module in which this byte of the text stands: the
/// places of the gesture count in the tree of that module alone, and what comes back is of the whole
/// text.
pub fn change_at(text: &str, at: usize, gesture: &Gesture) -> Result<Change, Refusal> {
    in_its_module(text, at, |module| gestures::written(module, gesture))
}

/// A change of the module in which this byte of a text stands, as one of the whole text.
fn in_its_module(
    text: &str,
    at: usize,
    changes: impl FnOnce(&Own<'_>) -> Result<Change, Refusal>,
) -> Result<Change, Refusal> {
    let module = module_at(text, at)?;
    let Change {
        text: written,
        mut splices,
        mut kept,
        mut moved,
        mut named,
        mut put,
    } = changes(&Own::of(text, module.clone()))?;
    let by = module.start;
    let shift = |range: &mut Range<usize>| *range = range.start + by..range.end + by;
    splices.iter_mut().for_each(|of| shift(&mut of.range));
    let sides = moved.iter_mut().flat_map(|of| [&mut of.from, &mut of.to]);
    sides.flatten().for_each(shift);
    named.iter_mut().for_each(shift);
    put.iter_mut().for_each(|(_, of)| shift(of));
    for of in &mut kept {
        shift(&mut of.from);
        of.to += by;
    }
    // The other modules stay as they are.
    let (from, to) = (module.end..text.len(), by + written.len());
    kept.insert(0, Kept { from: 0..by, to: 0 });
    kept.push(Kept { from, to });
    kept.retain(|of| !of.from.is_empty());
    Ok(Change {
        text: [&text[..by], &written, &text[module.end..]].concat(),
        splices,
        kept,
        moved,
        named,
        put,
    })
}

impl Change {
    /// What replaces only these pieces of a text, which stand there one behind the other.
    pub(crate) fn replacing(text: &str, splices: Vec<Splice>) -> Change {
        let mut change = Change {
            text: String::new(),
            splices: Vec::new(),
            kept: Vec::new(),
            moved: Vec::new(),
            named: Vec::new(),
            put: Vec::new(),
        };
        let mut at = 0;
        let keeps = |change: &mut Change, from: Range<usize>| {
            let to = change.text.len();
            change.text += &text[from.clone()];
            if !from.is_empty() {
                change.kept.push(Kept { from, to });
            }
        };
        for of in &splices {
            keeps(&mut change, at..of.range.start);
            change.text += &of.text;
            at = of.range.end;
        }
        keeps(&mut change, at..text.len());
        Change { splices, ..change }
    }

    /// The same with one more piece put into the old text, that lies in none of the others. None where it lies in one, or
    /// where it takes the place of something.
    pub(crate) fn and(mut self, piece: Splice) -> Option<Change> {
        // Of two at one place this one stands first.
        let first = self
            .splices
            .partition_point(|of| of.range.start < piece.range.start);
        let (before, behind) = self.splices.split_at(first);
        let is_free = before.iter().all(|of| of.range.end <= piece.range.start)
            && behind.iter().all(|of| piece.range.end <= of.range.start);
        if !is_free || !piece.range.is_empty() {
            return None;
        }
        let new = before.iter().map(|of| of.text.len()).sum::<usize>();
        let old = before.iter().map(|of| of.range.len()).sum::<usize>();
        self.puts_in(piece.range.start + new - old, &piece.text);
        self.splices.insert(first, piece);
        Some(self)
    }

    /// The new text is this one from now on, which holds these pieces of it, each from this place on: as where its files
    /// stand in another order, with new ones among them. What lies in none of them is not kept.
    pub fn goes_into(&mut self, text: String, pieces: &[(Range<usize>, usize)]) {
        let goes = |of: &Range<usize>| {
            let is_in = |(piece, _): &&(Range<usize>, usize)| {
                piece.start <= of.start && of.end <= piece.end
            };
            let (piece, to) = pieces.iter().find(is_in)?;
            Some(to + of.start - piece.start..to + of.end - piece.start)
        };
        let mut kept = Vec::new();
        for of in &self.kept {
            for (piece, _) in pieces {
                let start = piece.start.max(of.to);
                let end = piece.end.min(of.to + of.from.len());
                if let Some(to) = Some(start..end)
                    .filter(|of| start < of.end)
                    .and_then(|of| goes(&of))
                {
                    let from = of.from.start + start - of.to..of.from.start + end - of.to;
                    kept.push(Kept { from, to: to.start });
                }
            }
        }
        kept.sort_by_key(|of| of.to);
        self.kept = kept;
        self.moved.retain_mut(|of| {
            let to: Option<Vec<_>> = of.to.iter().map(goes).collect();
            let is_there = to.is_some();
            of.to = to.unwrap_or_default();
            is_there
        });
        self.named = self.named.iter().filter_map(goes).collect();
        self.put
            .retain_mut(|(_, of)| goes(of).map(|to| *of = to).is_some());
        self.text = text;
    }

    /// The new text gets this at this place.
    fn puts_in(&mut self, at: usize, text: &str) {
        self.text.insert_str(at, text);
        let kept = std::mem::take(&mut self.kept).into_iter();
        self.kept = kept
            .flat_map(|of| {
                let first = at.saturating_sub(of.to).min(of.from.len());
                let middle = of.from.start + first;
                let behind = Kept {
                    from: middle..of.from.end,
                    to: of.to + first + text.len(),
                };
                let before = Kept {
                    from: of.from.start..middle,
                    to: of.to,
                };
                [before, behind]
            })
            .filter(|of| !of.from.is_empty())
            .collect();
        let ranges = self.moved.iter_mut().flat_map(|of| &mut of.to);
        let put = self.put.iter_mut().map(|(_, of)| of);
        for range in ranges.chain(&mut self.named).chain(put) {
            if range.start >= at {
                range.start += text.len();
            }
            if range.end > at {
                range.end += text.len();
            }
        }
    }

    /// Where an expression of the old text stands in the new one, if that holds its first letter and its last.
    pub fn place_of(&self, of: &Range<usize>) -> Option<Range<usize>> {
        let now = |at: usize| {
            let mut kept = self.kept.iter();
            let of = kept.find(|of| of.from.contains(&at))?;
            Some(of.to + at - of.from.start)
        };
        let (start, end) = (now(of.start)?, now(of.end.checked_sub(1)?)? + 1);
        (start < end).then_some(start..end)
    }

    /// What stands in the new text where an expression of the old one stood: what was written for it alone, or all between
    /// the letters around it, if the new text holds both.
    pub fn instead_of(&self, of: &Range<usize>) -> Option<Range<usize>> {
        // The new text is as long before a splice as the old one with those before it.
        let mut added = 0;
        let mut gone = 0;
        for splice in &self.splices {
            if splice.range == *of && !splice.text.is_empty() {
                let start = of.start + added - gone;
                return Some(start..start + splice.text.len());
            }
            added += splice.text.len();
            gone += splice.range.len();
        }
        let start = match of.start.checked_sub(1) {
            Some(before) => self.place_of(&(before..of.start))?.end,
            None => 0,
        };
        let goes_on = self.kept.iter().any(|kept| kept.from.end > of.end);
        let end = match goes_on {
            true => self.place_of(&(of.end..of.end + 1))?.start,
            false => self.text.len(),
        };
        (start < end).then_some(start..end)
    }
}

/// The bytes of the module in which a byte of a text stands.
pub(crate) fn module_at(text: &str, at: usize) -> Result<Range<usize>, Refusal> {
    let (mut from, mut end) = (0, text.len());
    let mut line_begins = 0;
    for line in text.split_inclusive('\n') {
        let begins = line_begins;
        line_begins += line.len();
        if block::is_stage(line) {
            return Err(Refusal::Several);
        }
        if block::divides(line) {
            if at < begins {
                end = end.min(begins);
            } else {
                from = line_begins;
            }
        }
    }
    (from <= end).then_some(from..end).ok_or(Refusal::Place)
}
