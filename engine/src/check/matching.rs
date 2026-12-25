//! `match` (`58-match`) and `xfade` (`63-transitions`): the patterns belong to the type of the value
//! (MATCH-04, MATCH-05), the branches get their type together (TYPE-04), and a value that no branch
//! fits is a hole (MATCH-06, FADE-12), at which the program stops.

use super::types::{ANY, BOOL, FLOAT, Name, Type};
use super::waiting::Later;
use super::{Checker, MISFIT, Step};
use crate::part::FAULT;
use crate::scope::{Common, Declared, Parts, Role};
use std::rc::Rc;

/// The reason to stop where a value may fit no branch (box `holes` of `20-expressions`).
const HOLES: &str = "holes";

/// How many patterns the engine looks at to tell whether every value fits a branch.
const MOST_LOOKED_AT: usize = 1 << 22;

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
            self.steps.push(Step::Branch(id, branch));
            self.steps.push(Step::Enter(self.expression_of(branch)));
            self.steps.push(Step::Pattern(id, branch));
        }
        if let Some(time) = time {
            self.steps.push(Step::Expect(FLOAT, time));
            self.steps.push(Step::Enter(time));
        }
        self.steps.push(Step::Enter(value));
        let line = self.line(id);
        let result = self.types.var(line);
        self.shared.insert(id, (result, true));
        if matches!(self.scoped.roles[id], Role::Fade { .. }) {
            let cases = self.types.var(line);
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
                // What stands in a case that nobody knows is unknown, too.
                Role::Hole { args: parts, .. } => (&parts[..], vec![ANY; parts.len()]),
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
        }
        BOOL
    }

    /// A single word in a pattern over a value of this type: that of a case is `E-MUSTER-03`, for as a
    /// name it would fit every value (MATCH-05).
    pub(super) fn word(&mut self, of: Type, leaf: usize) {
        let name = self.tree.leaf(leaf).expect("a name");
        let number = self.enum_of(&self.with_cases(of));
        let mut cases = number
            .iter()
            .flat_map(|&of| &self.scoped.types[of].names.parts);
        if cases.any(|case| case == name) {
            self.report("E-MUSTER-03", self.line(leaf));
        }
    }

    /// The expression of a branch: all have one type (TYPE-04).
    pub(super) fn branch_of(&mut self, form: usize, branch: usize) {
        let expression = self.expression_of(branch);
        let (result, fit) = self.shared[&form];
        let fits = self.expect(result, self.typ(expression), expression, MISFIT);
        self.shared.insert(form, (result, fit && fits));
    }

    /// What the branches have together; none where they do not fit, and then that is all the form says
    /// (TYPE-25).
    fn of_the_branches(&mut self, id: usize) -> Option<Type> {
        let (result, fit) = self.shared.remove(&id).expect("the branches are behind");
        fit.then_some(result)
    }

    pub(super) fn leave_match(&mut self, id: usize, value: usize) -> Type {
        let result = self.of_the_branches(id);
        let of = self.types.texel_view(self.typ(value));
        self.soon(Later::Covered {
            of,
            cases: None,
            node: id,
        });
        match result {
            Some(result) => self.no_function(result, id),
            None => ANY,
        }
    }

    /// An `xfade`: its first argument is a value of the enum whose cases the patterns name (FADE-22), and
    /// what its branches give has `Lerp` (FADE-18).
    pub(super) fn leave_fade(&mut self, id: usize, value: usize) -> Type {
        let cases = self.cases.remove(&id).expect("the branches are behind");
        let got = self.typ(value);
        self.expect(cases, got, value, MISFIT);
        let result = self.of_the_branches(id);
        self.soon(Later::Covered {
            of: got,
            cases: Some(cases),
            node: id,
        });
        let Some(result) = result else {
            return ANY;
        };
        self.lifts.insert(id); // over rasters it mixes texel by texel (FADE-52)
        self.soon(Later::Needs {
            interface: self.scoped.common(Common::Lerp),
            of: result,
            node: id,
        });
        self.no_function(result, id)
    }

    /// Whether a branch fits every value of the type: where one is missing, the form has a hole.
    pub(super) fn covered(&mut self, id: usize, of: Type, cases: Option<Type>) {
        if self.types.is_any(of) {
            return;
        }
        let (value, branches) = match &self.scoped.roles[id] {
            Role::Match { value, branches }
            | Role::Fade {
                value, branches, ..
            } => (*value, branches),
            _ => unreachable!("a form with patterns"),
        };
        let is_an_option = |of: &Type| self.types.name(*of) == Some(Name::Option);
        let of = match cases {
            // An `Option` is an enum (LIB-44), so its value can stand there (FADE-21); for the model it is none.
            Some(cases) if [of, cases].iter().all(is_an_option) => {
                self.unstated.get_or_insert(FAULT);
                self.give_up(&[of]);
                return;
            }
            // Weights and a value of an enum are what an `xfade` takes.
            Some(_) if !self.is_an_enum(of) => {
                let (line, _) = self.blamed(value, MISFIT);
                self.report(MISFIT, line);
                self.give_up(&[of]);
                return;
            }
            Some(cases) if !self.is_an_enum(cases) => return,
            Some(cases) => cases,
            None => of,
        };
        let of = self.with_cases(of);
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
            Some(false) => self.leave_open(HOLES),
            None => _ = self.unstated.get_or_insert(super::LARGE_TYPES),
        }
    }

    /// The case that stands in a pattern at this place; none for a name or `_`.
    fn case_at(&self, node: usize) -> Option<usize> {
        matches!(self.scoped.roles[node], Role::Pattern { .. }).then_some(node)
    }

    /// The type as a signature names it, as far as there may be cases in it: those of a value on the GPU are
    /// those of its texel (GPU-79).
    fn with_cases(&self, of: Type) -> Declared {
        let (mut at, mut options) = (self.types.off_the_gpu(of), 0);
        while self.types.name(at) == Some(Name::Option) {
            at = self.types.off_the_gpu(self.types.args(at)[0]);
            options += 1;
        }
        let held = match self.types.name(at) {
            Some(Name::Defined(of)) => Declared::Named(of),
            _ => Declared::Untyped,
        };
        (0..options).fold(held, |held, _| Declared::Option(Rc::new(held)))
    }

    /// The enum that a type is, if it is one.
    fn enum_of(&self, declared: &Declared) -> Option<usize> {
        match declared.off_the_gpu() {
            Declared::Named(of) => self.scoped.types[*of].is_an_enum().then_some(*of),
            Declared::Option(_) => Some(self.scoped.option),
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
            let of_the_library;
            let cases = match (first.off_the_gpu(), &self.scoped.types[of].parts) {
                (Declared::Option(held), _) => {
                    of_the_library = [vec![Declared::clone(held)], Vec::new()];
                    &of_the_library[..]
                }
                (_, Parts::Enum(cases)) => cases,
                _ => unreachable!("an enum"),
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
