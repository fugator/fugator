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
//! It knows one module: a text of several modules or versions, with lines `;; ---` or `;; ===`, is
//! refused, and where a definition is used in another file, that file is not changed with it.
//! Neither a definition nor a declaration can be deleted here, and a declaration, such as a
//! `Control`, and a port of an island not renamed.

mod draft;
mod gestures;
mod ways;

use std::fmt;
use std::ops::Range;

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
    /// was nested at the input stays, as a node that nobody reads.
    Connect {
        /// The node, or the name of a parameter.
        from: Place,
        /// The input.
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
    /// nobody reads; so does a list with nodes in it.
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
    /// Drops a node on a wire.
    Insert {
        /// The expression at the end of the wire.
        at: Place,
        /// The node, with a hole `_` where the wire goes in: the first one counts.
        node: String,
    },
    /// Deletes a node, an effect or a value. What was nested in it stays, as nodes that nobody
    /// reads, but what stands in a body of its own, such as a branch or a `let`, goes with it.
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
    /// Which expression is which, where its place does not say it. A copy is named nowhere: its
    /// state begins anew.
    pub moved: Vec<Moved>,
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
    /// The place is in a chain of `|>`, where the gesture cannot be written.
    Chain,
    /// The arguments of the call do not fit the parameters of the definition.
    Arguments,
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
            Refusal::Chain => write!(f, "this cannot be written into a chain"),
            Refusal::Arguments => write!(f, "the arguments do not fit the definition"),
        }
    }
}

impl std::error::Error for Refusal {}

/// Writes a gesture into a text, or says why it cannot be written.
pub fn change(text: &str, gesture: &Gesture) -> Result<Change, Refusal> {
    gestures::written(text, gesture)
}
