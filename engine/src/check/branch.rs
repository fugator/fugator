//! `if` (`35-if`): its two branches have one type (IF-01, TYPE-04), its condition is a `Bool`
//! (IF-04), and it gives no function (FN-29).

use super::later::Later;
use super::types::Type;
use super::{Checker, FINDINGS_ON_PREV_AND_IF, Given, NUMBER_OF_FINDINGS, Node, span, within};

impl Checker<'_, '_> {
    /// An `if`: the condition and the two branches, in this order.
    pub(super) fn check_if(&mut self, id: usize, parts: [usize; 3]) -> Node {
        let nodes = self.tree.nodes();
        let line = nodes[id].line;
        let [c, a, b] = parts.map(|k| self.known[k]);
        let names = span(c.names, span(a.names, b.names));
        let same_line = parts.iter().all(|&k| nodes[k].line == line) && within(names, line);
        if c.tainted || a.tainted || b.tainted {
            self.unstated(NUMBER_OF_FINDINGS);
        }
        let given = self.condition(line, c, a, b, same_line);
        let named = a.named || b.named;
        if let Given::Typed(of) = given {
            self.later.push(Later::NoFunction {
                of,
                named,
                code: "E-FUNKTION-01",
                line,
            });
        }
        Node {
            given,
            anchor: a.anchor.or(b.anchor),
            names,
            outer: a.outer.min(b.outer),
            pointed: a.pointed || b.pointed,
            bare: a.bare && b.bare,
            named,
            applied: a.applied || b.applied,
            deep: c.deep || a.deep || b.deep,
            chained: c.chained || a.chained || b.chained,
            chosen: named,
            renewed: a.renewed || b.renewed,
            flawed: c.flawed || a.flawed || b.flawed,
            tainted: false,
        }
    }

    /// What an `if` over a condition and two branches is: a `Bool` as condition (IF-04), one
    /// type for both branches (IF-01, TYPE-04).
    fn condition(&mut self, line: u32, c: Node, a: Node, b: Node, same_line: bool) -> Given {
        let before = (self.faults.len(), self.torn.len());
        match self.now(c.given) {
            Given::Typed(Type::Bool | Type::Unknown) => {}
            Given::Typed(t @ Type::Var(_)) => {
                self.unify(t, Type::Bool);
            }
            Given::Typed(t) => self.fault_on(&[t], "E-TYP-09", line),
            _ => {
                self.passed_over = true;
                if c.given.any_type().is_some_and(|t| t != Type::Bool) {
                    self.unstated(NUMBER_OF_FINDINGS);
                }
            }
        }
        let given = match (self.now(a.given), self.now(b.given)) {
            (Given::Typed(x), Given::Typed(y)) if x == Type::Unknown || y == Type::Unknown => {
                Given::Typed(self.branch_beside_unknown(x, y))
            }
            (Given::Typed(x), Given::Typed(y)) => {
                let fits = match (x, y) {
                    (Type::Number(g), Type::Number(h)) => {
                        self.join(line, g, h, a.anchor.is_some() && b.anchor.is_some())
                    }
                    (x, y) if x == y => true,
                    (Type::Var(_), _) | (_, Type::Var(_)) | (Type::Made(_), Type::Made(_))
                        if self.unify(x, y) =>
                    {
                        self.parts_beside_unknown(x, y);
                        true
                    }
                    // Whether the branches and FN-29 give a finding each, no rule says.
                    _ if self.types.is_function(x) || self.types.is_function(y) => {
                        self.unstated(NUMBER_OF_FINDINGS);
                        false
                    }
                    (x, y) => {
                        self.fault_on(&[x, y], "E-TYP-09", line);
                        false
                    }
                };
                if fits {
                    Given::Typed(x)
                } else {
                    Given::Spoiled(Some(x))
                }
            }
            (x, y) => {
                self.passed_over = true;
                // Whether FN-29 gives a finding for a function beside a branch without a type, no
                // rule says.
                let function = |t: Option<Type>| t.is_some_and(|t| self.types.is_function(t));
                let functions = function(x.any_type()) || function(y.any_type());
                if functions || !self.alike(x.any_type(), y.any_type()) {
                    self.unstated(NUMBER_OF_FINDINGS);
                }
                Given::Spoiled(x.any_type().or(y.any_type()))
            }
        };
        if (self.faults.len(), self.torn.len()) != before && !same_line {
            self.unstated(FINDINGS_ON_PREV_AND_IF);
        }
        given
    }
}
