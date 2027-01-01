//! `match` (`58-match`) and `xfade` (`63-transitions`): the patterns belong to the type of the value
//! (MATCH-04, MATCH-05), the branches get their type together (TYPE-04), and a value that no branch
//! fits is a hole (MATCH-06, FADE-12), at which the program stops.

use super::types::{ANY, BOOL, FLOAT, Name, Type};
use super::waiting::Later;
use super::{Checker, MISFIT, Step};
use crate::library::BuiltIn;
use crate::module;
use crate::scope::{Common, Declared, Parts, Role};
use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::Arc;

/// How many patterns the engine looks at to tell whether every value fits a branch.
pub(super) const MOST_LOOKED_AT: usize = 1 << 22;

/// The patterns of the branches, column by column: the parts of a value and the type of each.
struct Rows {
    /// The node of each case; none for a name or `_`.
    rows: Vec<Vec<Option<usize>>>,
    types: Vec<Declared>,
    /// The enums around.
    met: Vec<usize>,
}

impl Checker<'_, '_> {
    /// The value, then what stands behind `:time`, then for each branch its pattern and its expression.
    pub(super) fn enter_branches(
        &mut self,
        id: usize,
        value: usize,
        time: Option<usize>,
        branches: &[usize],
    ) {
        self.steps.push(Step::Leave(id));
        for &branch in branches.iter().rev() {
            self.steps.push(Step::Enter(self.expression_of(branch)));
            self.steps.push(Step::Pattern(id, branch));
        }
        if let Some(time) = time {
            self.steps.push(Step::Expect(FLOAT, time));
            self.steps.push(Step::Enter(time));
        }
        self.steps.push(Step::Enter(value));
        if matches!(self.scoped.roles[id], Role::Fade { .. }) {
            let cases = self.types.var(self.line(id));
            self.cases.insert(id, cases);
        }
    }

    fn expression_of(&self, branch: usize) -> usize {
        match self.scoped.roles[branch] {
            Role::Branch { expression, .. } => expression,
            _ => unreachable!("a branch"),
        }
    }

    /// The pattern of a branch: that of a `match` is over the value, that of an `xfade` over the cases
    /// that the weights are of (FADE-23).
    pub(super) fn pattern_of(&mut self, form: usize, branch: usize) {
        let Role::Branch { value, pattern, .. } = self.scoped.roles[branch] else {
            unreachable!("a branch")
        };
        let of = match self.cases.get(&form) {
            Some(&cases) => cases,
            // A value on the GPU has the type of its texel (GPU-79).
            None => self.types.texel_view(self.typ(value)),
        };
        self.pattern(pattern, of);
    }

    /// A case belongs to the type of the value, with a pattern for each part of its payload (MATCH-04);
    /// a name gets the type at its place, and none is a case of that type (MATCH-05).
    pub(super) fn pattern(&mut self, pattern: usize, of: Type) {
        let mut todo = vec![(pattern, of)];
        while let Some((at, of)) = todo.pop() {
            let (parts, payload) = match &self.scoped.roles[at] {
                Role::Caught => {
                    self.of[at] = Some(of);
                    self.bind(at, of);
                    self.soon(Later::Word { of, leaf: at });
                    continue;
                }
                Role::Pattern {
                    of: number,
                    case,
                    parts,
                } => {
                    let line = self.line(at);
                    let (whole, mut payload) = self.payload(*number, *case, line);
                    if !self.expect(of, whole, at, "E-MUSTER-02") {
                        payload.fill(ANY);
                    }
                    if parts.len() != payload.len() {
                        self.report("E-MUSTER-02", self.line(at));
                        payload = vec![ANY; parts.len()];
                    }
                    (&parts[..], payload)
                }
                // What stands in a case that nobody knows is like a hole; which of two cases it is shows only the repair
                // (TYPE-33).
                Role::Hole { args: parts, .. } => {
                    if self.scoped.no_cases.contains(&at) {
                        self.report("E-MUSTER-02", self.line(at));
                    }
                    let is_doubled = self.scoped.doubled_cases.contains(&at);
                    let parts = &parts[..];
                    let payload = parts.iter().map(|&part| match is_doubled {
                        true => ANY,
                        false => self.hole(part),
                    });
                    (parts, payload.collect())
                }
                _ => continue,
            };
            todo.extend(parts.iter().copied().zip(payload).rev());
        }
    }

    /// An `is`: its case belongs to the type of the value, as in the pattern of a `match` (LIB-56, MATCH-04).
    pub(super) fn is_of_a_case(
        &mut self,
        id: usize,
        value: usize,
        case: Option<(usize, usize)>,
    ) -> Type {
        // In a `became?` the name of the case stands for the `is`.
        let form = match self.tree.leaf(id) {
            Some(_) => self.tree.parent(id).expect("the case stands in a form"),
            None => id,
        };
        // A value on the GPU has the type of its texel (GPU-79).
        let of = self.types.texel_view(self.typ(value));
        if let Some((number, case)) = case {
            let (whole, _) = self.payload(number, case, self.line(form));
            self.expect(of, whole, form, "E-MUSTER-02");
        } else {
            // Its name stands there, but for a `became?` in its own place.
            let name = self.tree.children(id).last().copied().unwrap_or(id);
            if self.scoped.no_cases.contains(&name) {
                self.report("E-MUSTER-02", self.line(form));
            }
        }
        BOOL
    }

    /// A single word in a pattern over a value of this type: that of a case is `E-MUSTER-03`, for as a
    /// name it would fit every value (MATCH-05). It binds the word as it is written, whichever module has a case of it.
    pub(super) fn word(&mut self, of: Type, leaf: usize) {
        let name = module::written(self.tree.leaf(leaf).expect("a name"));
        let number = self.enum_of(&self.with_cases(of));
        let mut cases = number
            .iter()
            .flat_map(|&of| &self.scoped.types[of].names.parts);
        if cases.any(|case| module::written(case) == name) {
            self.report("E-MUSTER-03", self.line(leaf));
        }
    }

    /// The type that these branches have together (TYPE-04).
    fn of_the_branches(&mut self, branches: &[usize]) -> Type {
        let given = branches.iter().map(|&branch| {
            let expression = self.expression_of(branch);
            (self.typ(expression), expression)
        });
        let given: Vec<(Type, usize)> = given.collect();
        self.together(&given)
    }

    pub(super) fn leave_match(&mut self, id: usize, value: usize, branches: &[usize]) -> Type {
        let of = self.types.texel_view(self.typ(value));
        self.soon(Later::Covered {
            of,
            cases: None,
            node: id,
        });
        let result = self.of_the_branches(branches);
        self.no_function(result, id)
    }

    /// An `xfade`: its first argument is a value of the enum whose cases the patterns name (FADE-22), and
    /// what its branches give has `Lerp` (FADE-18).
    pub(super) fn leave_fade(&mut self, id: usize, value: usize, branches: &[usize]) -> Type {
        let cases = self.cases.remove(&id).expect("the branches are behind");
        let got = self.typ(value);
        self.expect(cases, got, value, MISFIT);
        self.soon(Later::Covered {
            of: got,
            cases: Some(cases),
            node: id,
        });
        let result = self.of_the_branches(branches);
        self.soon(Later::Lifted {
            of: result,
            node: id,
        });
        self.soon(Later::Needs {
            interface: self.scoped.common(Common::Lerp),
            of: result,
            node: id,
        });
        self.no_function(result, id)
    }

    /// Over rasters an `xfade` mixes texel by texel (FADE-52), unless an instance of `Lerp` may be for them.
    pub(super) fn lifts_a_fade(&mut self, of: Type, node: usize) {
        let lerp = self.scoped.common(Common::Lerp);
        let has_one = match self.types.written(of) {
            Some(of) => self.scoped.interfaces[lerp].instances.contains_key(&of),
            None => self.may_be_one_with_an_instance(lerp, of),
        };
        if !has_one {
            self.lifts.insert(node);
        }
    }

    /// Whether a branch fits every value of the type: where one is missing, the form has a hole.
    pub(super) fn covered(&mut self, id: usize, of: Type, cases: Option<Type>) {
        let is_known = !self.types.is_any(of);
        if !is_known && cases.is_none() {
            return;
        }
        let (value, branches) = match &self.scoped.roles[id] {
            Role::Match { value, branches }
            | Role::Fade {
                value, branches, ..
            } => (*value, branches),
            _ => unreachable!("a form with patterns"),
        };
        let is_an_enum =
            |checker: &Self, of: Type| checker.enum_of(&checker.with_cases(of)).is_some();
        let of = match cases {
            // Weights and a value of an enum are what an `xfade` takes.
            Some(_) if is_known && !is_an_enum(self, of) => {
                let (line, _) = self.blamed(value, MISFIT);
                self.report(MISFIT, line);
                self.give_up(&[of]);
                return;
            }
            Some(cases) if !is_an_enum(self, cases) => return,
            Some(cases) => cases,
            None => of,
        };
        let of = self.with_cases(of);
        let pattern = |&branch: &usize| match self.scoped.roles[branch] {
            Role::Branch { pattern, .. } => pattern,
            _ => unreachable!("a branch"),
        };
        let patterns: Vec<usize> = branches.iter().map(pattern).collect();
        let rows = Rows {
            rows: patterns.iter().map(|&of| vec![self.case_at(of)]).collect(),
            types: vec![of.clone()],
            met: Vec::new(),
        };
        match self.every_value_fits(rows) {
            Some(true) => {}
            Some(false) => {
                self.list_cases(id, &patterns, &of);
                let of_no_enum = self.of_no_enum(&patterns, &of);
                self.note_lacking(id, of_no_enum);
            }
            None => _ = self.unstated.get_or_insert(super::LARGE_TYPES),
        }
    }

    /// The cases in these patterns for a value of this type that stand where nothing says what enum the value is of.
    fn of_no_enum(&self, patterns: &[usize], of: &Declared) -> Vec<usize> {
        let mut todo: Vec<(usize, Declared)> = Vec::new();
        todo.extend(patterns.iter().rev().map(|&pattern| (pattern, of.clone())));
        let mut found = Vec::new();
        while let Some((pattern, of)) = todo.pop() {
            let Role::Pattern { case, parts, .. } = &self.scoped.roles[pattern] else {
                continue;
            };
            let Some(cases) = self.enum_of(&of).map(|number| self.payloads(&of, number)) else {
                found.push(pattern);
                continue;
            };
            let payload = cases.get(*case).into_iter().flatten().cloned();
            todo.extend(parts.iter().copied().zip(payload));
        }
        found
    }

    /// What each case of this enum holds, for a value of this type.
    pub(super) fn payloads(&self, value: &Declared, of: usize) -> Cow<'_, [Vec<Declared>]> {
        match (value.off_the_gpu(), &self.scoped.types[of].parts) {
            (Declared::Option(held), _) => vec![vec![Declared::clone(held)], Vec::new()].into(),
            (Declared::Result(held), _) => held.iter().map(|held| vec![held.clone()]).collect(),
            (edit @ Declared::Edit(_), _) => {
                let cases = 0..self.scoped.types[of].names.parts.len();
                let held = cases.filter_map(|case| edit.held_in(case));
                held.map(<[Declared]>::to_vec).collect()
            }
            (_, Parts::Enum(cases)) => cases.into(),
            _ => unreachable!("an enum"),
        }
    }

    /// The case that stands in a pattern at this place, also one that nobody knows; none for a name or `_`.
    pub(super) fn case_at(&self, node: usize) -> Option<usize> {
        let role = &self.scoped.roles[node];
        matches!(role, Role::Pattern { .. } | Role::Hole { .. }).then_some(node)
    }

    /// The cases in a pattern for this case of this enum with so many parts; none where it is another one.
    pub(super) fn cases_in(
        &self,
        pattern: usize,
        case: (usize, usize),
        count: usize,
    ) -> Option<Vec<Option<usize>>> {
        match &self.scoped.roles[pattern] {
            Role::Pattern {
                of,
                case: number,
                parts,
            } if (*of, *number) == case && parts.len() == count => {
                Some(parts.iter().map(|&part| self.case_at(part)).collect())
            }
            // One of two of its name stands for both (TYPE-33).
            Role::Hole { args: parts, .. }
                if parts.len() == count && self.scoped.doubled_cases.contains(&pattern) =>
            {
                let (of, number) = case;
                let is_it =
                    self.tree.head(pattern) == Some(&self.scoped.types[of].names.parts[number]);
                is_it.then(|| parts.iter().map(|&part| self.case_at(part)).collect())
            }
            _ => None,
        }
    }

    /// The type as a signature names it, as far as there may be cases in it: those of a value on the GPU are
    /// those of its texel (GPU-79).
    pub(super) fn with_cases(&self, of: Type) -> Declared {
        // Each type once all that it holds is known, those of one that several hold together.
        let mut known: HashMap<Type, Declared> = HashMap::new();
        let mut todo = vec![of];
        while let Some(&next) = todo.last() {
            let at = self.types.off_the_gpu(next);
            let name = self.types.name(at);
            let held = match name {
                Some(Name::Option | Name::Result | Name::Edit) => self.types.args(at),
                _ => &[],
            };
            let lacks = held.iter().filter(|of| !known.contains_key(of));
            let lacks: Vec<Type> = lacks.copied().collect();
            if !lacks.is_empty() {
                todo.extend(lacks);
                continue;
            }
            let of = match (name, held) {
                (Some(Name::Defined(of)), _) => Declared::Named(of),
                (Some(Name::Option), &[held]) => Declared::Option(Arc::new(known[&held].clone())),
                (Some(Name::Result), &[value, error]) => {
                    Declared::Result(Arc::new([value, error].map(|of| known[&of].clone())))
                }
                (Some(Name::Edit), &[what]) => Declared::edit(known[&what].clone()),
                _ => Declared::Untyped,
            };
            known.insert(next, of);
            todo.pop();
        }
        known.remove(&of).expect("the last of them")
    }

    /// The enum that a type is, if it is one.
    pub(super) fn enum_of(&self, declared: &Declared) -> Option<usize> {
        match declared.off_the_gpu() {
            Declared::Named(of) => self.scoped.types[*of].is_an_enum().then_some(*of),
            Declared::Option(_) => Some(self.scoped.option),
            Declared::Result(_) => Some(self.scoped.built_in(BuiltIn::Result)),
            Declared::Edit(_) => Some(self.scoped.built_in(BuiltIn::Edit)),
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
            let Some((first, others)) = types.split_first() else {
                if rows.is_empty() {
                    return Some(false);
                }
                continue;
            };
            let any = rows.iter().filter(|row| row[0].is_none()).count();
            let of = match self.enum_of(first) {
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
            for (number, payload) in self.payloads(first, of).iter().enumerate() {
                let fitting = rows.iter().filter_map(|row| {
                    let mut parts = match row[0] {
                        None => vec![None; payload.len()],
                        Some(node) => self.cases_in(node, (of, number), payload.len())?,
                    };
                    parts.extend(&row[1..]);
                    Some(parts)
                });
                todo.push(Rows {
                    rows: fitting.collect(),
                    types: payload.iter().chain(others).cloned().collect(),
                    met: met.iter().copied().chain([of]).collect(),
                });
            }
        }
        Some(true)
    }
}
