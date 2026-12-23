//! `match` (`58-match`): its value has the type of the cases in its patterns (MATCH-04, MATCH-05),
//! its branches have one type (TYPE-04), it gives no function (FN-29), it does not go over a raster
//! (GPU-30), and a branch fits every value or the model stops (MATCH-06).
//!
//! `xfade` (`63-transitions`): the same, but for its first argument: that is a value of the enum whose
//! cases the patterns name (FADE-21). The type of its branches has `Lerp` (FADE-20), and what stands
//! after `:time` is a `Float` (FADE-29).

use super::later::Later;
use super::types::Type;
use super::{
    CODE_OF_A_FINDING, Checker, Given, LARGE_TYPES, LINE_OF_A_FINDING, NUMBER_OF_FINDINGS, Node,
    UNSEEN, within,
};
use crate::part::HOLES;
use crate::read::Item;
use crate::scope::{Declared, Parts, Role};

/// How many places of patterns the engine looks at to tell whether the branches of the `match` of a
/// program fit every value, before it stops with [`LARGE_TYPES`].
const MOST_LOOKED_AT: usize = 1 << 20;

/// Rows of patterns, one for each branch that is left, and what the values in each column are: an
/// enum, or a type without cases. For a name and `_` a row holds none, else the case that
/// stands there.
struct Rows {
    rows: Vec<Vec<Option<usize>>>,
    types: Vec<Option<usize>>,
    /// The enums met on the way down to these columns.
    met: Vec<usize>,
}

impl Checker<'_, '_> {
    /// What the patterns of an `xfade` are held against: one type for all, whatever its first argument
    /// is. Before its first branch the walk has seen what stands after `:time`.
    pub(super) fn cases_of(&mut self, fade: usize) -> Node {
        let of = match self.cases_of_fades.get(&fade) {
            Some(&of) => of,
            None => {
                let Role::Fade { time, .. } = self.scoped.roles[fade] else {
                    unreachable!("an xfade")
                };
                if let Some(time) = time {
                    self.part(self.line(fade), time, &Declared::Float);
                }
                let of = self.types.var(self.line(fade));
                self.cases_of_fades.insert(fade, of);
                of
            }
        };
        Node {
            given: Given::Typed(of),
            ..UNSEEN
        }
    }

    /// A branch, before its expression: the pattern gives the value the type of its cases, and each
    /// name in it has the type of its place.
    pub(super) fn check_pattern(&mut self, whole: Node, pattern: usize) -> Node {
        if whole.tainted {
            self.unstated(NUMBER_OF_FINDINGS);
        }
        let mut todo = vec![(pattern, whole)];
        while let Some((at, of)) = todo.pop() {
            let line = self.line(at);
            match &self.scoped.roles[at] {
                Role::Caught => {
                    self.known[at] = of;
                    self.keep_own(at);
                    match of.given {
                        Given::Typed(of) => {
                            if !self.word(at, of) {
                                self.later.push(Later::Word { of, leaf: at });
                            }
                        }
                        // Whether a word is a finding where the value has one, no rule says.
                        given => {
                            if self.is_case(at, given.any_type()) {
                                self.unstated(NUMBER_OF_FINDINGS);
                            }
                        }
                    }
                }
                Role::Pattern {
                    of: enum_of,
                    case,
                    parts,
                } => {
                    let fits = self.case_of(at, of, *enum_of);
                    let Parts::Enum(cases) = &self.scoped.types[*enum_of].parts else {
                        unreachable!("a case belongs to an enum")
                    };
                    let payload = &cases[*case];
                    // MATCH-04: a pattern for each part of the payload.
                    let whole = parts.len() == payload.len();
                    if !whole {
                        self.fault("E-MUSTER-02", line);
                    }
                    for (k, &part) in parts.iter().enumerate().rev() {
                        let given = match payload.get(k) {
                            Some(declared) if whole => {
                                let mut of = self.declared(declared);
                                if !fits {
                                    of.given = Given::Spoiled(of.given.any_type());
                                }
                                of
                            }
                            _ => Node {
                                given: Given::Spoiled(None),
                                ..UNSEEN
                            },
                        };
                        todo.push((part, given));
                    }
                }
                // What stands in a case that nobody knows is unknown, too.
                Role::Unknown => {
                    if let Item::Seq { children, .. } = &self.tree.nodes()[at].item {
                        let unknown = Node {
                            given: Given::Typed(Type::Unknown),
                            ..UNSEEN
                        };
                        todo.extend(children[1..].iter().rev().map(|&part| (part, unknown)));
                    }
                }
                _ => {}
            }
        }
        Node {
            names: whole.names,
            outer: whole.outer,
            ..UNSEEN
        }
    }

    /// Whether a value has the type of this case, `E-MUSTER-02` where it has another one
    /// (MATCH-04).
    fn case_of(&mut self, at: usize, value: Node, wanted: usize) -> bool {
        let wanted = Type::Defined(wanted);
        match value.given {
            Given::Typed(of) => {
                if self.unify(of, wanted) {
                    return true;
                }
                // Where the type comes from a name, the model gives the finding at the name, with
                // another code, and no rule does.
                if value.named || value.applied {
                    self.unstated(CODE_OF_A_FINDING);
                }
                // Whether a number that is no `Int` and no `Float` yet fits a second pattern after
                // it did not fit the first, no rule says.
                if let Type::Number(group) = of
                    && self.numbers.kind(group).is_none()
                    && !self.refused.insert(group)
                {
                    self.unstated(NUMBER_OF_FINDINGS);
                }
                self.fault_on(&[of], "E-MUSTER-02", self.line(at));
                self.types.spoil(of);
                false
            }
            given => {
                self.passed_over = true;
                if !self.alike(given.any_type(), Some(wanted)) {
                    self.unstated(NUMBER_OF_FINDINGS);
                }
                false
            }
        }
    }

    /// Whether the text of a leaf is the name of a case of this type.
    fn is_case(&mut self, leaf: usize, of: Option<Type>) -> bool {
        let Some(Type::Defined(of)) = of.map(|of| self.types.now(of)) else {
            return false;
        };
        let defined = &self.scoped.types[of];
        let name = self.leaf(leaf).expect("a name");
        matches!(defined.parts, Parts::Enum(_))
            && defined.names.parts.iter().any(|case| case == name)
    }

    /// A single word in a pattern over a value of this type, once the type is known: that of a case
    /// is `E-MUSTER-03`, for as a name it would fit every value (MATCH-05). Whether it is known.
    pub(super) fn word(&mut self, leaf: usize, of: Type) -> bool {
        if matches!(self.types.now(of), Type::Var(_)) {
            return false;
        }
        if self.is_case(leaf, Some(of)) {
            self.fault("E-MUSTER-03", self.line(leaf));
        }
        true
    }

    /// A `match`: the type that its branches have together (TYPE-04).
    pub(super) fn check_match(&mut self, id: usize, value: usize, branches: &[usize]) -> Node {
        let node = self.of_its_branches(id, &[value], branches);
        let (line, of) = (self.line(id), self.known[value]);
        let in_line = within(of.names, line) && self.line(value) == line;
        // Over a raster it has a finding of its own (GPU-30).
        if self.scoped.shown_on_the_gpu(value).is_some()
            && self.lifted_condition(value, line, in_line)
        {
            self.passed_over = true;
        } else if let Given::Typed(of) = of.given {
            self.later.push(Later::Matched { of, id });
        }
        node
    }

    /// An `xfade`: its first argument, and what its branches have together.
    pub(super) fn check_fade(
        &mut self,
        id: usize,
        value: usize,
        time: Option<usize>,
        branches: &[usize],
    ) -> Node {
        let line = self.line(id);
        let first: Vec<usize> = [value].into_iter().chain(time).collect();
        let node = self.of_its_branches(id, &first, branches);
        let cases = self.cases_of_fades[&id];
        let of = self.known[value];
        if of.tainted {
            self.unstated(NUMBER_OF_FINDINGS);
        }
        match self.now(of.given) {
            Given::Typed(of) if self.unify(cases, of) && !self.is_no_enum(of) => {
                self.later.push(Later::Matched { of: cases, id });
            }
            Given::Typed(of) => {
                self.fault("E-TYP-09", line);
                // Whether a collection there is `E-TYP-06` as well (COLL-03), no rule says.
                if self.types.is_collection(of) {
                    self.unstated(NUMBER_OF_FINDINGS);
                }
                if self.line(value) != line {
                    self.unstated(LINE_OF_A_FINDING);
                }
                self.types.spoil(of);
            }
            given => {
                self.passed_over = true;
                if !self.alike(given.any_type(), Some(cases)) {
                    self.unstated(NUMBER_OF_FINDINGS);
                }
                self.later.push(Later::Matched { of: cases, id });
            }
        }
        match node.given {
            Given::Typed(of) => {
                let expressions = branches.iter().map(|&k| self.expression_of(k));
                let givens: Vec<Given> = expressions.map(|k| self.known[k].given).collect();
                let is_open = |given: Given| matches!(self.now(given), Given::Typed(Type::Var(_)));
                let of_a_parameter = givens.into_iter().any(is_open);
                self.needs_lerp(of, of_a_parameter, line);
            }
            // Whether a type that is missing `Lerp` is a second finding here, no rule says.
            Given::Spoiled(Some(of)) if node.named || !self.is_float(of) => {
                self.unstated(NUMBER_OF_FINDINGS);
            }
            _ => {}
        }
        node
    }

    /// Whether the type is known and none of an enum. One that nobody knows may be one (TYPE-06).
    fn is_no_enum(&mut self, of: Type) -> bool {
        match self.seen(of) {
            Type::Var(_) | Type::Unknown => false,
            Type::Defined(of) => self.enum_of(&Declared::Named(of)).is_none(),
            _ => true,
        }
    }

    /// What the branches of a `match` or an `xfade` have together, and what they and `first`, the
    /// expressions before them, bring into it.
    fn of_its_branches(&mut self, id: usize, first: &[usize], branches: &[usize]) -> Node {
        let line = self.line(id);
        let expressions: Vec<usize> = branches.iter().map(|&k| self.expression_of(k)).collect();
        let mut node = Node {
            bare: true,
            ..UNSEEN
        };
        for &k in first {
            node.take(self.known[k]);
        }
        for &k in &expressions {
            let of = self.known[k];
            if of.tainted {
                self.unstated(NUMBER_OF_FINDINGS);
            }
            node.take(of);
            node.pointed |= of.pointed;
            node.bare &= of.bare;
            node.named |= of.named;
            node.applied |= of.applied;
            node.renewed |= of.renewed;
        }
        node.chosen = node.named;
        let in_line = |k: &usize| self.line(*k) == line;
        let same_line = within(node.names, line) && expressions.iter().all(in_line);
        let before = (self.faults.len(), self.torn.len());
        let mut all = self.known[expressions[0]];
        if let Given::NoValue = all.given {
            all.given = Given::Spoiled(None);
        }
        for (before, &k) in (1..).zip(&expressions[1..]) {
            let of = self.known[k];
            all.given = match (all.given, of.given) {
                // A name whose place in the payload is none (MATCH-04) fixes no type of a branch.
                (given, _) if self.is_misplaced(k) => Given::Spoiled(given.any_type()),
                (_, given) if expressions[..before].iter().all(|&k| self.is_misplaced(k)) => {
                    Given::Spoiled(given.any_type())
                }
                _ => self.one_type(self.line(k), all, of),
            };
            all.anchor = all.anchor.or(of.anchor);
            self.beside(expressions[0], k, false);
        }
        if (self.faults.len(), self.torn.len()) != before && !same_line {
            self.unstated(LINE_OF_A_FINDING);
        }
        if let Given::Typed(_) = all.given {
            self.no_function(all.given, all.named, "E-FUNKTION-01", line);
        }
        node.given = all.given;
        node.anchor = all.anchor;
        node
    }

    /// Whether an expression is a name from a pattern that gives it no type.
    fn is_misplaced(&self, expression: usize) -> bool {
        let Role::Name(used) = self.scoped.roles[expression] else {
            return false;
        };
        let leaf = self.scoped.bindings[self.scoped.uses[used].binding].expression;
        matches!(self.scoped.roles[leaf], Role::Caught)
            && self.known[leaf].given == Given::Spoiled(None)
    }

    pub(super) fn expression_of(&self, branch: usize) -> usize {
        match self.scoped.roles[branch] {
            Role::Branch { expression, .. } => expression,
            _ => unreachable!("a branch"),
        }
    }

    /// Stops where a value of this type may fit no branch of the `match` or the `xfade`: a hole,
    /// which is no error (MATCH-06, FADE-12).
    pub(super) fn matched(&mut self, id: usize, of: Type) {
        let branches = match &self.scoped.roles[id] {
            Role::Match { branches, .. } => branches,
            Role::Fade { branches, .. } => {
                if self.is_no_enum(of) {
                    self.fault("E-TYP-09", self.line(id));
                    return;
                }
                branches
            }
            _ => unreachable!("a form with patterns"),
        };
        self.stranger(&[of]);
        let of = match self.types.now(of) {
            Type::Defined(of) => self.enum_of(&Declared::Named(of)),
            _ => None,
        };
        let row = |&branch: &usize| match self.scoped.roles[branch] {
            Role::Branch { pattern, .. } => vec![self.case_at(pattern)],
            _ => unreachable!("a branch"),
        };
        let rows = Rows {
            rows: branches.iter().map(row).collect(),
            types: vec![of],
            met: Vec::new(),
        };
        match self.every_value_fits(rows) {
            Some(true) => {}
            Some(false) => self.open = Some(HOLES),
            None => self.unstated(LARGE_TYPES),
        }
    }

    /// The case that stands in a pattern at this place; none for a name or `_`.
    fn case_at(&self, node: usize) -> Option<usize> {
        matches!(self.scoped.roles[node], Role::Pattern { .. }).then_some(node)
    }

    /// The enum that a definition names, if it is one.
    fn enum_of(&self, declared: &Declared) -> Option<usize> {
        match declared {
            Declared::Named(of) => {
                matches!(self.scoped.types[*of].parts, Parts::Enum(_)).then_some(*of)
            }
            _ => None,
        }
    }

    /// Whether some row fits every value of the columns, one column after the other; none where that
    /// takes too long to tell. A name and `_` fit every value of their type. Without rows, an enum
    /// that is met again on the way down has a value that none fits.
    fn every_value_fits(&self, rows: Rows) -> Option<bool> {
        let mut looked = 0;
        let mut todo = vec![rows];
        while let Some(Rows { rows, types, met }) = todo.pop() {
            looked += 1 + rows.len() * types.len() + met.len();
            if looked > MOST_LOOKED_AT {
                return None;
            }
            let Some((&first, others)) = types.split_first() else {
                if rows.is_empty() {
                    return Some(false);
                }
                continue;
            };
            let any = rows.iter().filter(|row| row[0].is_none()).count();
            let of = match first {
                Some(of) if rows.is_empty() || any < rows.len() => of,
                _ => {
                    let rows = rows.into_iter().filter(|row| row[0].is_none());
                    todo.push(Rows {
                        rows: rows.map(|row| row[1..].to_vec()).collect(),
                        types: others.to_vec(),
                        met,
                    });
                    continue;
                }
            };
            if rows.is_empty() && met.contains(&of) {
                return Some(false);
            }
            let Parts::Enum(cases) = &self.scoped.types[of].parts else {
                unreachable!("an enum")
            };
            for (number, payload) in cases.iter().enumerate() {
                let fitting = rows.iter().filter_map(|row| {
                    let mut parts = match row[0] {
                        None => vec![None; payload.len()],
                        Some(node) => match &self.scoped.roles[node] {
                            Role::Pattern {
                                of: enum_of,
                                case,
                                parts,
                            } if (*enum_of, *case) == (of, number)
                                && parts.len() == payload.len() =>
                            {
                                parts.iter().map(|&part| self.case_at(part)).collect()
                            }
                            _ => return None,
                        },
                    };
                    parts.extend(&row[1..]);
                    Some(parts)
                });
                let of_payload = payload.iter().map(|part| self.enum_of(part));
                todo.push(Rows {
                    rows: fitting.collect(),
                    types: of_payload.chain(others.iter().copied()).collect(),
                    met: met.iter().copied().chain([of]).collect(),
                });
            }
        }
        Some(true)
    }
}
