//! Lists, pools and the operations over collections (`64-collections`): COLL-01, COLL-05, COLL-14,
//! COLL-60, DEFOP-34, PURE-12.

use super::defop::Reading;
use super::{Context, Declared, Given, Role, Scoped, Step, Walk};
use crate::collection::{Operation, PoolKind};
use crate::leaf::{self, Kind};
use crate::part::FAULT;
use crate::read::{Bracket, Item, Tree};

/// The heads of the types that are written with others in brackets.
const TYPE_HEADS: [&str; 15] = [
    "List", "Fn", "Events", "Pool", "Seq", "Texture", "Volume", "GpuValue", "Option", "Curve",
    "Mesh", "Anim", "Pair", "Map", "Result",
];

/// The words that name an option of a pool (COLL-14).
pub(super) const OF_A_POOL: [&str; 4] = [":capacity", ":init", ":domain", ":overflow"];

/// The arguments of a call, and its options, each with the leaf of its keyword and its value.
pub(crate) type Parts = (Vec<usize>, Vec<(usize, usize)>);

/// The kinds a collection can have (COLL-06, COLL-07), as far as the text shows them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Kinds(u8);

impl Kinds {
    pub(crate) const LIST: Kinds = Kinds(1);
    pub(crate) const SEQ: Kinds = Kinds(2);
    /// A pool on the CPU.
    pub(crate) const POOL: Kinds = Kinds(4);
    /// A pool on the GPU (GPU-03).
    pub(crate) const GPU_POOL: Kinds = Kinds(8);
    /// A pool on either side: a hole stands behind its `:domain` (FIND-17).
    pub(crate) const EITHER_POOL: Kinds = Kinds(16);
    /// The text does not show one.
    pub(crate) const UNKNOWN: Kinds = Kinds(32);
    /// It is like a hole (FIND-12), and so none that counts beside another.
    pub(crate) const NONE: Kinds = Kinds(0);
    /// How many there are.
    const COUNT: usize = 6;

    /// The one kind it has, where the text shows it.
    pub(crate) fn only(self) -> Option<Kinds> {
        let known = [
            Kinds::LIST,
            Kinds::SEQ,
            Kinds::POOL,
            Kinds::GPU_POOL,
            Kinds::EITHER_POOL,
        ];
        known.into_iter().find(|&kind| kind == self)
    }

    /// Whether it is a pool, on whichever side.
    pub(crate) fn is_a_pool(self) -> bool {
        [Kinds::POOL, Kinds::GPU_POOL, Kinds::EITHER_POOL].contains(&self)
    }

    /// Whether it lies on the GPU, where the text says it.
    pub(crate) fn lies_there(self) -> Option<bool> {
        match self {
            Kinds::POOL => Some(false),
            Kinds::GPU_POOL => Some(true),
            _ => None,
        }
    }

    /// Whether it can be a pool that lies on one of the two sides.
    fn is_on_a_side(self) -> bool {
        self.on_the_sides() != Kinds::NONE
    }

    /// Of its kinds those of a pool on one of the two sides.
    pub(crate) fn on_the_sides(self) -> Kinds {
        Kinds(self.0 & (Kinds::POOL.0 | Kinds::GPU_POOL.0))
    }

    pub(crate) fn without(self, kind: Kinds) -> Kinds {
        Kinds(self.0 & !kind.0)
    }

    pub(crate) fn holds(self, kind: Kinds) -> bool {
        self.0 & kind.0 != 0
    }

    pub(crate) fn or(self, other: Kinds) -> Kinds {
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

/// For each expression the kinds that its value can have. An expression gives a value where its type is
/// none of `Unit` (EACH-03).
pub(crate) fn kinds(
    tree: &Tree<'_>,
    scoped: &Scoped,
    has_a_value: impl Fn(usize) -> bool,
) -> Vec<Kinds> {
    let mut of = vec![Kinds::UNKNOWN; scoped.roles.len()];
    let mut place = vec![0; scoped.roles.len()];
    for (k, &id) in scoped.order.iter().enumerate() {
        place[id] = k;
    }
    // The names whose expression comes later: a `prev` or a `readback` looks back at it, or it is a circle.
    let uses = scoped.uses.iter().filter(|used| is_plain(tree, used.node));
    let read = uses.map(|used| (used.node, scoped.bindings[used.binding].expression));
    let late: Vec<(usize, usize)> = read.filter(|&(name, of)| place[name] < place[of]).collect();
    // Each time but the last one of them gets a kind that it had not.
    for _ in 0..=late.len().saturating_mul(Kinds::COUNT) {
        find_kinds(tree, scoped, &has_a_value, &mut of);
        let mut is_settled = true;
        for &(name, expression) in &late {
            is_settled &= of[name] == of[expression];
            of[name] = of[expression];
        }
        if is_settled {
            break;
        }
    }
    of
}

fn is_plain(tree: &Tree<'_>, name: usize) -> bool {
    tree.leaf(name).is_some_and(|text| !text.contains('.'))
}

/// Goes over all expressions once; a name has the kinds that were last found for its expression.
fn find_kinds(
    tree: &Tree<'_>,
    scoped: &Scoped,
    has_a_value: impl Fn(usize) -> bool,
    of: &mut [Kinds],
) {
    // An expression comes after what stands in it and after the bindings it can read.
    for &id in &scoped.order {
        of[id] = match &scoped.roles[id] {
            // Any kind may come there.
            _ if scoped.is_known_by_nobody(tree, id) => Kinds::NONE,
            Role::List(_) | Role::Empty(_) => Kinds::LIST,
            Role::Pool { side, .. } => *side,
            Role::Operation { of: head, .. }
            | Role::Miscalled {
                gives: Given::Of(head),
                ..
            } => match (head, tree.children(id).get(1)) {
                (Operation::Range | Operation::Bounded, _) => Kinds::SEQ,
                (Operation::IterateAll, _) => Kinds::LIST,
                // To a `Seq` nothing is appended (COLL-65).
                (Operation::Append, Some(&k)) if of[k] == Kinds::NONE => Kinds::LIST,
                (Operation::Filter | Operation::Append, Some(&k)) => of[k],
                _ => Kinds::UNKNOWN,
            },
            // It lies on the GPU as far as its options are read (GPU-03).
            Role::Miscalled {
                gives: Given::Pool { side, .. },
                ..
            } => *side,
            Role::Name(used) if is_plain(tree, id) => {
                of[scoped.bindings[scoped.uses[*used].binding].expression]
            }
            // Where a `Seq` goes into a cell, it becomes a list (COLL-08). A pool that it writes may lie on the other
            // side than the one it begins with (NR-247).
            Role::Prev {
                target,
                start: Some(start),
                delay: None,
            } => {
                let begins = of[*start].seq_as(Kinds::LIST);
                let writes = match begins.is_on_a_side() {
                    true => of[scoped.looked_at(*target)].on_the_sides(),
                    false => Kinds::NONE,
                };
                begins.or(writes)
            }
            Role::If {
                then, otherwise, ..
            } => of[*then].or(of[*otherwise]),
            Role::Body { body, .. } if tree.head(id) == Some("let") => of[body[body.len() - 1]],
            Role::ForEach { pairs, body, .. } => match has_a_value(body[body.len() - 1]) {
                true => of[pairs[0].1],
                false => Kinds::UNKNOWN,
            },
            _ => Kinds::UNKNOWN,
        };
    }
}

/// For each expression the sides on which a pool can lie that it gives, as far as the text shows where it comes from
/// (GPU-03), with [`Kinds::UNKNOWN`] where it does not, and none where nobody knows it. This goes further than [`kinds`],
/// which tells a pool from a list: also through what gives the value of its last expression, and through a `match`.
/// What the `prev` `without` gives counts as nothing.
pub(crate) fn sides_of_pools(
    tree: &Tree<'_>,
    scoped: &Scoped,
    without: Option<usize>,
) -> Vec<Kinds> {
    let mut of = vec![Kinds::UNKNOWN; scoped.roles.len()];
    let uses = scoped.uses.iter().filter(|used| is_plain(tree, used.node));
    let read = uses.map(|used| (used.node, scoped.bindings[used.binding].expression));
    let read: Vec<(usize, usize)> = read.collect();
    let names = read.iter().map(|(name, _)| name);
    names
        .chain(&scoped.order)
        .for_each(|&id| of[id] = Kinds::NONE);
    // Each time but the last one of them gets a side that it had not.
    loop {
        let mut is_settled = true;
        // Also the names that a `prev` looks back at.
        for &(name, expression) in &read {
            is_settled &= of[name] == of[expression];
            of[name] = of[expression];
        }
        for &id in &scoped.order {
            let side = match without == Some(id) {
                true => Kinds::NONE,
                false => side_here(tree, scoped, &of, id),
            };
            is_settled &= of[id] == side;
            of[id] = side;
        }
        if is_settled {
            return of;
        }
    }
}

/// The expressions that get no type because a name gives their value that is wrong itself (TYPE-23, FIND-12), as far as
/// the text shows it. Of two branches the first one gives the type.
pub(super) fn without_a_type(tree: &Tree<'_>, scoped: &Scoped) -> Vec<bool> {
    let twice = scoped.bound_twice(tree);
    let mut of = vec![false; scoped.roles.len()];
    for &id in &scoped.order {
        let behind = match &scoped.roles[id] {
            Role::Name(used) if is_plain(tree, id) => {
                let used = &scoped.uses[*used];
                let is_wrong =
                    used.is_too_early() || scoped.on_circle[used.binding] || twice[used.binding];
                if is_wrong {
                    of[id] = true;
                    continue;
                }
                Some(scoped.bindings[used.binding].expression)
            }
            Role::Body { body, .. }
            | Role::ResetWhen { body, .. }
            | Role::EveryWhen { body, .. } => body.last().copied(),
            Role::If { then, .. } => Some(*then),
            Role::Match { branches, .. } => branches.first().and_then(|&k| match scoped.roles[k] {
                Role::Branch { expression, .. } => Some(expression),
                _ => None,
            }),
            Role::ForEach { pairs, .. } => Some(pairs[0].1),
            Role::Operation {
                of: Operation::Filter | Operation::Append,
                ..
            } => tree.children(id).get(1).copied(),
            _ => None,
        };
        of[id] = behind.is_some_and(|behind| of[behind]);
    }
    of
}

fn side_here(tree: &Tree<'_>, scoped: &Scoped, of: &[Kinds], id: usize) -> Kinds {
    let last = |body: &[usize]| of[body[body.len() - 1]];
    match &scoped.roles[id] {
        _ if scoped.is_known_by_nobody(tree, id) => Kinds::NONE,
        Role::Pool { side, .. }
        | Role::Miscalled {
            gives: Given::Pool { side, .. },
            ..
        } => *side,
        Role::Name(used) if is_plain(tree, id) => {
            of[scoped.bindings[scoped.uses[*used].binding].expression]
        }
        // What it writes may lie on the other side than its start value (NR-247).
        Role::Prev {
            target,
            start: Some(start),
            delay: None,
        } => match of[*start] {
            Kinds::NONE => Kinds::NONE,
            begins => begins.or(of[scoped.looked_at(*target)].without(Kinds::UNKNOWN)),
        },
        Role::If {
            then, otherwise, ..
        } => of[*then].or(of[*otherwise]),
        Role::Body { body, .. } | Role::ResetWhen { body, .. } | Role::EveryWhen { body, .. } => {
            last(body)
        }
        Role::Match { branches, .. } => {
            let expression = |&branch: &usize| match scoped.roles[branch] {
                Role::Branch { expression, .. } => of[expression],
                _ => Kinds::UNKNOWN,
            };
            let each = branches.iter().map(expression);
            each.fold(Kinds::NONE, Kinds::or)
        }
        Role::ForEach { pairs, .. } => of[pairs[0].1],
        Role::Operation { of: head, .. }
        | Role::Miscalled {
            gives: Given::Of(head),
            ..
        } if matches!(head, Operation::Filter | Operation::Append) => {
            let first = tree.children(id).get(1);
            first.map_or(Kinds::NONE, |&first| of[first])
        }
        _ => Kinds::UNKNOWN,
    }
}

impl Tree<'_> {
    /// The arguments up to the first keyword, and the options from there on. None where one has no value or
    /// stands twice (DEFOP-34).
    pub(crate) fn options_apart(&self, given: &[usize]) -> Option<Parts> {
        let first = given.iter().position(|&k| self.keyword(k).is_some());
        let (args, rest) = given.split_at(first.unwrap_or(given.len()));
        let mut options: Vec<(usize, usize)> = Vec::new();
        for pair in rest.chunks(2) {
            let &[word, value] = pair else {
                return None;
            };
            let text = self.keyword(word)?;
            if options
                .iter()
                .any(|&(other, _)| self.leaf(other) == Some(text))
            {
                return None;
            }
            options.push((word, value));
        }
        Some((args.to_vec(), options))
    }
}

impl<'t, 'a> Walk<'t, 'a> {
    /// `[a b c]` or `(list a b c)` (COLL-05). In the call every keyword is a value, as it takes any
    /// number of arguments (DEFOP-26).
    pub(super) fn list(&mut self, node: usize, items: &[usize], context: Context) {
        self.out.roles[node] = Role::List(items.to_vec());
        self.children(node, items, context);
    }

    /// `{k v …}` (DATA-09). Where a key has no value, nobody knows to what an expression belongs (DATA-10).
    pub(super) fn map(&mut self, node: usize, items: &[usize], context: Context) {
        if !items.len().is_multiple_of(2) {
            return self.broken(node, "E-FORM-03", items, context);
        }
        self.out.roles[node] = Role::Map(items.to_vec());
        self.children(node, items, context);
    }

    /// A call of `list`, `pool` or an operation over collections.
    pub(super) fn operation(
        &mut self,
        node: usize,
        head: &str,
        children: &[usize],
        context: Context,
    ) {
        let given = &children[1..];
        if head == "list" {
            return match *given {
                // COLL-60: the empty list of this type.
                [only] if self.is_a_type(only) => {
                    self.out.roles[node] = Role::Empty(self.type_written(only));
                    self.out.order.push(node);
                }
                _ => self.list(node, given, context),
            };
        }
        let parts = self.tree.options_apart(given);
        let Some(of) = Operation::of(head) else {
            return self.pool(node, given, parts, context);
        };
        // The first of a `retain` is its list, whatever stands there, as with any operator that has parameters.
        let parts = match *given {
            [list, ref rest @ ..] if of == Operation::Retain && self.keyword(list).is_some() => {
                let rest = self.tree.options_apart(rest);
                let rest = rest.filter(|(others, _)| others.is_empty());
                rest.map(|(_, options)| (vec![list], options))
            }
            _ => parts,
        };
        let Some((args, options)) = parts else {
            let counts = of == Operation::Retain;
            return self.called_wrong(node, given, Given::Of(of), counts, context);
        };
        let walked: Vec<usize> = args
            .iter()
            .copied()
            .chain(options.iter().map(|o| o.1))
            .collect();
        let is_an_init = |&&(word, _): &&(usize, usize)| {
            of != Operation::Retain && self.leaf(word) == Some(":init")
        };
        let init = options.iter().find(is_an_init).map(|&(_, value)| value);
        self.out.roles[node] = Role::Operation { of, args, options };
        if of == Operation::Retain {
            self.site(node, context);
        }
        self.children_with(node, &walked, init, context);
    }

    /// Reads these parts of a form, of which one may be the start value of the places of a pool: no state of its own
    /// arises there (PURE-12).
    fn children_with(
        &mut self,
        node: usize,
        parts: &[usize],
        init: Option<usize>,
        context: Context,
    ) {
        self.out.inits.extend(init);
        self.steps.push(Step::Leave(node));
        for &part in parts.iter().rev() {
            let is_an_init = init == Some(part);
            self.steps.extend(is_an_init.then_some(Step::InitDone));
            self.steps.push(Step::Enter(part, context));
            self.steps.extend(is_an_init.then_some(Step::Init(part)));
        }
    }

    /// A call of a built-in form that takes other arguments (DEFOP-34): the checker looks at each alone, but
    /// at no keyword.
    pub(super) fn called_wrong(
        &mut self,
        node: usize,
        given: &[usize],
        gives: Given,
        counts: bool,
        context: Context,
    ) {
        let args = given.iter().copied().filter(|&k| self.keyword(k).is_none());
        let args: Vec<usize> = args.collect();
        self.out.roles[node] = Role::Miscalled {
            args: args.clone(),
            gives,
            counts,
        };
        if counts {
            self.site(node, context);
        }
        self.children(node, &args, context);
    }

    /// Whether the argument of a `list` or a `pool` is written as a type: a name with a capital letter first
    /// that nothing binds but the definition of a record, or a type with others in brackets.
    fn is_a_type(&self, node: usize) -> bool {
        match &self.tree.nodes()[node].item {
            Item::Leaf(text) => {
                leaf::begins_with_a_capital(text)
                    && leaf::kind(text) == Kind::Name
                    && self.sight.get(text).is_none_or(Vec::is_empty)
                    && self.is_no_value(text)
            }
            Item::Seq {
                bracket: Bracket::Round,
                children,
            } => {
                let head = children.first().and_then(|&k| self.leaf(k));
                head.is_some_and(|head| {
                    TYPE_HEADS.contains(&head)
                        && self.sight.get(head).is_none_or(Vec::is_empty)
                        && !self.definitions.meanings.contains_key(head)
                })
            }
            Item::Seq { .. } => false,
        }
    }

    /// Whether a record or an enum and an operator have the name that stands here.
    fn is_a_record_and_an_operator(&self, node: usize) -> bool {
        let Some(name) = self.name(node) else {
            return false;
        };
        let has_it = |&of: &usize| self.leaf(of) == Some(name);
        let is_a_record = self.definitions.types.contains_key(name);
        is_a_record
            && self
                .operators()
                .any(|of| self.tree.children(of).get(1).is_some_and(has_it))
    }

    fn type_written(&mut self, node: usize) -> Declared {
        let mut reading = Reading::default();
        let of = self.declared(node, 0, &mut reading);
        self.read_types(&reading);
        of
    }

    /// `(pool T :capacity n :init f :domain d :overflow o)` (COLL-14).
    fn pool(&mut self, node: usize, given: &[usize], parts: Option<Parts>, context: Context) {
        // The first argument, and only at the head of the pool is it its type.
        let first = match &parts {
            Some((args, _)) => args.first().copied(),
            None => given.iter().copied().find(|&k| self.keyword(k).is_none()),
        };
        let unread = first.filter(|&k| self.is_a_type(k));
        let written = unread.filter(|&k| k == given[0]);
        let of = written.map(|written| self.type_written(written));
        if given.first() == first.as_ref() {
            first.map(|first| self.is_to_come(first));
        }
        let option = |word: &str| {
            let (_, options) = parts.as_ref()?;
            let found = options.iter().find(|&&(k, _)| self.leaf(k) == Some(word));
            found.map(|&(_, value)| value)
        };
        let (capacity, init) = (option(":capacity"), option(":init"));
        // A pool lies on the GPU unless it says otherwise (GPU-03, GPU-04).
        let domain = option(":domain").map(|k| self.leaf(k));
        let side = match domain {
            Some(Some("_")) => Kinds::EITHER_POOL,
            Some(Some(":cpu")) => Kinds::POOL,
            _ => Kinds::GPU_POOL,
        };
        let overflow = option(":overflow").map(|k| self.leaf(k));
        let fits = parts.as_ref().is_some_and(|(args, options)| {
            let is_known = |&(word, _): &(usize, usize)| {
                self.leaf(word)
                    .is_some_and(|word| OF_A_POOL.contains(&word))
            };
            args.len() == 1 && options.iter().all(is_known)
        });
        let words = [option(":domain"), option(":overflow")];
        let is_a_domain = matches!(domain, None | Some(Some(":cpu" | ":gpu")));
        let is_an_overflow = matches!(overflow, None | Some(Some(":ring")));
        let no_words = [
            words[0].filter(|_| !is_a_domain),
            words[1].filter(|_| !is_an_overflow),
        ];
        for no_word in no_words {
            self.no_word(no_word);
        }
        let Some(capacity) = capacity.filter(|_| fits) else {
            let gives = Given::Pool {
                of: of.unwrap_or(Declared::Untyped),
                written,
                side,
                is_read: parts.is_some(),
            };
            let rest = given.iter().copied();
            let rest = rest.filter(|&k| Some(k) != unread && self.keyword(k).is_none());
            let rest: Vec<usize> = rest.collect();
            self.out.roles[node] = Role::Miscalled {
                args: rest.clone(),
                gives,
                counts: false,
            };
            return self.children_with(node, &rest, init, context);
        };
        if first.is_some_and(|first| self.is_a_record_and_an_operator(first)) {
            // Which one is meant shows only the repair (TYPE-33); the model says that no type stands there.
            self.unstated_at(node, FAULT);
        }
        // What stands there and is neither the type nor a word the checker looks at alone.
        let words = words.into_iter().flatten();
        let no_type = given.first().copied().filter(|_| written.is_none());
        let beside: Vec<usize> = no_type
            .into_iter()
            .chain(words.filter(|&k| self.keyword(k).is_none()))
            .collect();
        let mut walked: Vec<usize> = [capacity]
            .into_iter()
            .chain(init)
            .chain(beside.iter().copied())
            .collect();
        walked.sort_unstable();
        self.out.roles[node] = Role::Pool {
            of,
            capacity,
            init,
            beside,
            kind: PoolKind {
                ring: overflow.is_some(),
                on_the_gpu: side == Kinds::GPU_POOL,
            },
            side,
        };
        self.children_with(node, &walked, init, context);
    }
}

/// Whether the head of a call is that of a list, a pool or an operation over collections (`64-collections`).
pub(super) fn is_of_collections(head: &str) -> bool {
    matches!(head, "list" | "pool") || Operation::of(head).is_some()
}
