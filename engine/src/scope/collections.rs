//! Lists, pools and the operations over collections (`64-collections`): COLL-01, COLL-05, COLL-14,
//! COLL-60, DEFOP-34, PURE-12.
//!
//! The reason to stop here is [`COLLECTION_FINDINGS`]: what the checker reports on a collection
//! where no rule says so.

use super::defop::Reading;
use super::{Context, Declared, Role, Scoped, Step, Walk, finding};
use crate::collection::{Operation, PoolKind};
use crate::leaf::{self, Kind};
use crate::part;
use crate::read::{Bracket, Item, Tree};

/// The reason to stop where no rule says what the checker reports on a collection, or what it means.
pub(crate) const COLLECTION_FINDINGS: &str = "findings on collections";

/// The heads of the types that are written with others in brackets.
const TYPE_HEADS: [&str; 8] = [
    "List", "Fn", "Events", "Op", "Seq", "Option", "Curve", "Mesh",
];

/// The arguments of a call, and its options, each with the leaf of its keyword and its value;
/// and whether that is all of it.
type Parts = (Vec<usize>, Vec<(usize, usize)>, bool);

/// The kinds a collection can have (COLL-06, COLL-07), as far as the text shows them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Kinds(u8);

impl Kinds {
    pub(crate) const LIST: Kinds = Kinds(1);
    pub(crate) const SEQ: Kinds = Kinds(2);
    /// A pool on the CPU.
    pub(crate) const POOL: Kinds = Kinds(4);
    /// A pool on the GPU (GPU-03).
    pub(crate) const GPU_POOL: Kinds = Kinds(32);
    /// The text does not show one.
    pub(crate) const UNKNOWN: Kinds = Kinds(8);
    /// That of a `for-each` whose body has a finding: whether the text still shows it, no rule
    /// says.
    pub(crate) const UNSURE: Kinds = Kinds(16);

    /// The one kind it has, where the text shows it.
    pub(crate) fn only(self) -> Option<Kinds> {
        [Kinds::LIST, Kinds::SEQ, Kinds::POOL, Kinds::GPU_POOL]
            .into_iter()
            .find(|&kind| kind == self)
    }

    /// The one kind it has if it is a collection at all: that of a `for-each` as if its body gives a
    /// value.
    pub(crate) fn if_any(self) -> Option<Kinds> {
        Kinds(self.0 & !Kinds::UNSURE.0).only()
    }

    pub(crate) fn holds(self, kind: Kinds) -> bool {
        self.0 & kind.0 != 0
    }

    /// Whether the text does not show what it is.
    pub(crate) fn is_open(self) -> bool {
        self.holds(Kinds(Kinds::UNKNOWN.0 | Kinds::UNSURE.0))
    }

    fn or(self, other: Kinds) -> Kinds {
        Kinds(self.0 | other.0)
    }

    /// With another kind where it can be a `Seq`.
    fn seq_as(self, other: Kinds) -> Kinds {
        if self.holds(Kinds::SEQ) {
            Kinds(self.0 & !Kinds::SEQ.0 | other.0)
        } else {
            self
        }
    }
}

/// For each expression the kinds that its value can have. Whether an expression gives a value, as
/// far as its type says (EACH-03): none where it has a finding.
pub(crate) fn kinds(
    tree: &Tree<'_>,
    scoped: &Scoped,
    has_a_value: impl Fn(usize) -> Option<bool>,
) -> Vec<Kinds> {
    let mut of = vec![Kinds::UNKNOWN; scoped.roles.len()];
    // An expression comes after what stands in it and after the bindings it can read.
    for &id in &scoped.order {
        of[id] = match &scoped.roles[id] {
            Role::List(_) | Role::Empty(_) => Kinds::LIST,
            Role::Pool { kind, .. } if kind.on_the_gpu => Kinds::GPU_POOL,
            Role::Pool { .. } => Kinds::POOL,
            Role::Operation { of: head, args, .. } => match (head, args.first()) {
                (Operation::Range | Operation::Bounded, _) => Kinds::SEQ,
                (Operation::IterateAll, _) => Kinds::LIST,
                (Operation::Filter, Some(&k)) => of[k],
                (Operation::Append, Some(&k)) => of[k].seq_as(Kinds::UNKNOWN),
                _ => Kinds::UNKNOWN,
            },
            Role::Name(used) if tree.leaf(id).is_some_and(|text| !text.contains('.')) => {
                of[scoped.bindings[scoped.uses[*used].binding].expression]
            }
            // Where a `Seq` goes into a cell, it becomes a list (COLL-08).
            Role::Prev {
                start: Some(start),
                delay: None,
                ..
            } => of[*start].seq_as(Kinds::LIST),
            Role::If {
                then, otherwise, ..
            } => of[*then].or(of[*otherwise]),
            Role::Body { body, .. } if tree.head(id) == Some("let") => of[body[body.len() - 1]],
            Role::ForEach { pairs, body, .. } => match has_a_value(body[body.len() - 1]) {
                Some(true) => of[pairs[0].1],
                Some(false) => Kinds::UNKNOWN,
                None => of[pairs[0].1].or(Kinds::UNSURE),
            },
            _ => Kinds::UNKNOWN,
        };
    }
    of
}

impl<'t, 'a> Walk<'t, 'a> {
    /// `[a b c]` or `(list a b c)` (COLL-05). In the call every keyword is a value, as it takes any
    /// number of arguments (DEFOP-26).
    pub(super) fn list(&mut self, node: usize, items: &[usize], context: Context) {
        self.out.roles[node] = Role::List(items.to_vec());
        self.children(node, items, context);
    }

    /// Whether the head of a call is that of a list, a pool or an operation over collections.
    pub(super) fn is_of_collections(head: &str) -> bool {
        matches!(head, "list" | "pool") || Operation::of(head).is_some()
    }

    /// A call of `list`, `pool` or an operation over collections.
    pub(super) fn operation(
        &mut self,
        node: usize,
        head: &str,
        children: &[usize],
        context: Context,
    ) -> Result<(), &'static str> {
        let given = &children[1..];
        if head == "list" {
            if let &[only] = given
                && self.is_a_type(only)
            {
                // COLL-60: the empty list of this type.
                self.out.roles[node] = Role::Empty(self.type_written(only)?);
                self.out.order.push(node);
            } else {
                self.list(node, given, context);
            }
            return Ok(());
        }
        let (args, options, whole) = self.options_apart(given);
        let Some(of) = Operation::of(head) else {
            if whole {
                return self.pool(node, &args, options, context);
            }
            self.unread_call(node, given);
            // It lies on the GPU as far as it is read (GPU-03), and so does a `for-each` over it.
            if (0..self.tree.nodes().len()).any(|k| self.leaf(k) == Some("for-each")) {
                self.unstated(COLLECTION_FINDINGS);
            }
            return Ok(());
        };
        if !whole {
            let line = self.line(node);
            self.out.findings.push(finding("E-AUFRUF-01", line));
            self.out.half_read = Some(node);
            if !self.all_in_line(node, given) {
                self.unstated(COLLECTION_FINDINGS);
            }
        }
        let mut walked = args.clone();
        for &(_, value) in &options {
            // The checker of the model gives a keyword no type here.
            if self.is_a_keyword(value) {
                self.unstated(COLLECTION_FINDINGS);
            }
            walked.push(value);
        }
        self.out.roles[node] = Role::Operation { of, args, options };
        let one_line = self.all_in_line(node, children);
        for _ in 0..self.out.roles[node].cells() {
            self.state_in_a_start(node, self.starts.len(), one_line);
            self.state_in_a_fn(node, self.fns.len(), one_line);
        }
        self.children(node, &walked, context);
        Ok(())
    }

    fn is_a_keyword(&self, node: usize) -> bool {
        self.leaf(node)
            .is_some_and(|text| leaf::kind(text) == Kind::Keyword)
    }

    /// The arguments up to the first keyword, and the options from there on up to one that has no
    /// value or stands twice (DEFOP-34): whether there is none.
    pub(super) fn options_apart(&self, given: &[usize]) -> Parts {
        let first = given.iter().position(|&k| self.is_a_keyword(k));
        let (args, rest) = given.split_at(first.unwrap_or(given.len()));
        let mut options: Vec<(usize, usize)> = Vec::new();
        for pair in rest.chunks(2) {
            let twice = |&(other, _): &(usize, usize)| self.leaf(other) == self.leaf(pair[0]);
            match *pair {
                [word, value] if self.is_a_keyword(word) && !options.iter().any(twice) => {
                    options.push((word, value));
                }
                _ => return (args.to_vec(), options, false),
            }
        }
        (args.to_vec(), options, true)
    }

    /// A call whose arguments do not fit in a way that leaves open which is which: `E-AUFRUF-01`.
    /// What the checker reports in arguments that are more than values, no rule says.
    pub(super) fn unread_call(&mut self, node: usize, given: &[usize]) {
        self.broken(node, "E-AUFRUF-01");
        let plain = given.iter().all(|&k| {
            self.leaf(k).is_some_and(|text| {
                matches!(
                    leaf::kind(text),
                    Kind::Bool | Kind::Number | Kind::String | Kind::Keyword
                )
            })
        });
        if !plain || !self.all_in_line(node, given) {
            self.unstated(COLLECTION_FINDINGS);
        }
    }

    /// Whether the argument of a `list` or a `pool` is written as a type: a name with a capital
    /// letter first that nothing binds, or a type with others in brackets.
    fn is_a_type(&self, node: usize) -> bool {
        let named = |text: &str| {
            text.starts_with(char::is_uppercase)
                && leaf::kind(text) == Kind::Name
                && self.sight.get(text).is_none_or(Vec::is_empty)
        };
        match &self.tree.nodes()[node].item {
            Item::Leaf(text) => named(text),
            Item::Seq {
                bracket: Bracket::Round,
                children,
            } => {
                let head = children.first().and_then(|&k| self.leaf(k));
                head.is_some_and(|head| TYPE_HEADS.contains(&head))
            }
            Item::Seq { .. } => false,
        }
    }

    fn type_written(&self, node: usize) -> Result<Declared, &'static str> {
        let mut reading = Reading::default();
        let of = self.declared(node, 0, &mut reading)?;
        match reading.wrong.is_empty() {
            true => Ok(of),
            false => Err(part::LIBRARY),
        }
    }

    /// `(pool T :capacity n :init f :domain d :overflow o)` (COLL-14).
    fn pool(
        &mut self,
        node: usize,
        args: &[usize],
        options: Vec<(usize, usize)>,
        context: Context,
    ) -> Result<(), &'static str> {
        let option = |word: &str| {
            let mut options = options.iter();
            options
                .find(|&&(k, _)| self.leaf(k) == Some(word))
                .map(|&(_, value)| value)
        };
        let known = |&(word, _): &(usize, usize)| {
            matches!(
                self.leaf(word),
                Some(":capacity" | ":init" | ":domain" | ":overflow")
            )
        };
        let (capacity, init) = (option(":capacity"), option(":init"));
        // A pool lies on the GPU unless it says otherwise (GPU-03, GPU-04).
        let on_the_gpu = match option(":domain") {
            None => true,
            Some(k) if self.leaf(k) == Some(":gpu") => true,
            Some(k) if self.leaf(k) == Some(":cpu") => false,
            // Which others there are, the library says.
            Some(_) => return Err(part::LIBRARY),
        };
        let ring = match option(":overflow") {
            None => false,
            Some(k) if self.leaf(k) == Some(":ring") => true,
            // Which others there are, the library says.
            Some(_) => return Err(part::LIBRARY),
        };
        // One that is written wrong is `E-AUFRUF-01` (DEFOP-34); whether a type that lacks is a
        // finding of its own beside it, and what the others say of its options, no rule says.
        let (&[written], true) = (args, options.iter().all(known)) else {
            return Err(COLLECTION_FINDINGS);
        };
        if capacity.is_none() && init.is_some() {
            return Err(COLLECTION_FINDINGS);
        }
        // No type (TYPE-09).
        if !self.is_a_type(written) {
            return Err(part::LIBRARY);
        }
        let of = self.type_written(written)?;
        self.out.roles[node] = Role::Pool {
            of,
            capacity,
            init,
            kind: PoolKind { ring, on_the_gpu },
        };
        self.steps.push(Step::Leave(node));
        // The checker of the model gives a keyword no type here.
        let given = capacity.into_iter().chain(init);
        if given.into_iter().any(|k| self.is_a_keyword(k)) {
            self.unstated(COLLECTION_FINDINGS);
        }
        if let Some(init) = init {
            // It is the start value of every place (PURE-12): state in a `fn` there has the
            // finding of one beside that of the `fn`. No rule says so of state elsewhere in it.
            let function =
                |children: &[usize]| children.first().and_then(|&k| self.leaf(k)) == Some("fn");
            let plain = match &self.tree.nodes()[init].item {
                Item::Leaf(_) => true,
                Item::Seq { children, .. } => function(children),
            };
            if !plain {
                self.unstated(COLLECTION_FINDINGS);
            }
            self.steps.push(Step::Started);
            self.steps.push(Step::Enter(init, context));
            self.steps.push(Step::Start(init));
        }
        if let Some(capacity) = capacity {
            self.steps.push(Step::Enter(capacity, context));
        }
        Ok(())
    }
}
