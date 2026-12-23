//! `match` (`58-match`) and `xfade` (`63-transitions`): the patterns belong to the type of the value
//! (MATCH-04, MATCH-05), the branches get their type together (TYPE-04), and a value that no branch
//! fits is a hole (MATCH-06, FADE-12), at which the program stops.

use super::types::{ANY, FLOAT, Name, Type};
use super::waiting::Later;
use super::{Checker, MISFIT, Step};
use crate::scope::{Declared, Parts, Role};

/// The reason to stop where a value may fit no branch (box `holes` of `20-expressions`).
const HOLES: &str = "holes";

/// How many patterns the engine looks at to tell whether every value fits a branch.
const MOST_LOOKED_AT: usize = 1 << 22;

/// The patterns of the branches, column by column: the parts of a value and the enum that each is, if it
/// is one.
struct Rows {
    /// The node of each case; none for a name or `_`.
    rows: Vec<Vec<Option<usize>>>,
    types: Vec<Option<usize>>,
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
            None => self.typ(value),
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
                    let (whole, mut payload) = self.payload(*number, *case);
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
                Role::Unknown => {
                    let parts = self.children(at).get(1..).unwrap_or(&[]);
                    (parts, vec![ANY; parts.len()])
                }
                _ => continue,
            };
            todo.extend(parts.iter().copied().zip(payload).rev());
        }
    }

    /// A single word in a pattern over a value of this type: that of a case is `E-MUSTER-03`, for as a
    /// name it would fit every value (MATCH-05).
    pub(super) fn word(&mut self, of: Type, leaf: usize) {
        let name = self.tree.leaf(leaf).expect("a name");
        if let Some(Name::Defined(number)) = self.types.name(of)
            && self.is_an_enum(of)
            && (self.scoped.types[number].names.parts.iter()).any(|case| case == name)
        {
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
    fn of_the_branches(&mut self, id: usize, branches: &[usize]) -> Option<Type> {
        let expressions = branches.iter().map(|&branch| self.expression_of(branch));
        self.beside.push(expressions.collect());
        let (result, fit) = self.shared.remove(&id).expect("the branches are behind");
        fit.then_some(result)
    }

    pub(super) fn leave_match(&mut self, id: usize, value: usize, branches: &[usize]) -> Type {
        let result = self.of_the_branches(id, branches);
        self.soon(Later::Covered {
            of: self.typ(value),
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
    pub(super) fn leave_fade(&mut self, id: usize, value: usize, branches: &[usize]) -> Type {
        let cases = self.cases.remove(&id).expect("the branches are behind");
        let got = self.typ(value);
        self.expect(cases, got, value, MISFIT);
        let result = self.of_the_branches(id, branches);
        self.soon(Later::Covered {
            of: got,
            cases: Some(cases),
            node: id,
        });
        let Some(result) = result else {
            return ANY;
        };
        self.soon(Later::Lerped { of: result });
        self.soon(Later::Needs {
            interface: self.lerp(),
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
            Role::Match { value, branches } | Role::Fade {
                value, branches, ..
            } => (*value, branches),
            _ => unreachable!("a form with patterns"),
        };
        let of = match cases {
            // Weights and a value of an enum are what an `xfade` takes.
            Some(_) if !self.is_an_enum(of) => {
                let (wrong, _) = self.blamed(value, MISFIT);
                self.report(MISFIT, self.line(wrong));
                self.give_up(&[of]);
                return;
            }
            Some(cases) if !self.is_an_enum(cases) => return,
            Some(cases) => cases,
            None => of,
        };
        let of = match self.types.name(of) {
            Some(Name::Defined(of)) => self.enum_of(&Declared::Named(of)),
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
            Some(false) => self.leave_open(HOLES),
            None => _ = self.unstated.get_or_insert(super::LARGE_TYPES),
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
