//! What the library gives for values of any type: `Option` with its cases `Some` and `None`, `or-else` and the
//! functions over lists (`73-library`), and those of curves, pairs, maps and further ones over lists (`85-data`).

use super::types::{ANY, BOOL, FLOAT, INT, Left, Name, Type};
use super::waiting::Later;
use super::{Checker, MISFIT};
use crate::library::Generic;
use crate::scope::{Common, Geometry};

impl Checker<'_, '_> {
    pub(super) fn generic(&mut self, id: usize, of: Generic, args: &[usize]) -> Type {
        match of {
            Generic::Some | Generic::None => self.case_of_an_option(id, of, args),
            // Its first argument says over what it goes.
            Generic::OrElse => {
                let out = self.types.left(self.line(id), Left::Waits);
                let given = args.iter().map(|&arg| self.typ(arg));
                self.followers.push(given.chain([out]).collect());
                self.soon(Later::OrElse {
                    of: self.typ(args[0]),
                    node: id,
                    out,
                });
                out
            }
            _ => self.with_its_signature(id, of, args),
        }
    }

    pub(super) fn or_else(&mut self, node: usize, out: Type) {
        let args = self.args(node);
        let given = self.given(args);
        let of = match self.types.is_any(given[0].0) && self.unknown(&given) {
            true => ANY,
            false => self.with_its_signature(node, Generic::OrElse, args),
        };
        self.becomes(of, out, node);
    }

    pub(super) fn option(&mut self, of: Type) -> Type {
        self.types.made(Name::Option, &[of])
    }

    /// `(Some x)` is an `(Option T)` where `x` is a `T`, and `(None)` is one of any `T` (LIB-44). Their payload
    /// stands by position like that of every case (ENUM-05).
    fn case_of_an_option(&mut self, id: usize, of: Generic, args: &[usize]) -> Type {
        let line = self.line(id);
        let given: Vec<Type> = args.iter().map(|&arg| self.typ(arg)).collect();
        let fits = args.len() == of.takes();
        if !fits {
            self.report("E-AUFRUF-02", line);
            self.give_up(&given);
        }
        let held = match (of, &given[..]) {
            (Generic::Some, &[held]) if fits => held,
            (Generic::Some, []) => self.types.var(line),
            (Generic::Some, _) => return ANY,
            _ => self.types.left(line, Left::Empty),
        };
        self.option(held)
    }

    /// A call with the signature that the library gives this name, whose variables stand for no function
    /// (E-FUNKTION-03). One over lists or a curve may give anything where nobody knows the type of an argument.
    fn with_its_signature(&mut self, id: usize, of: Generic, args: &[usize]) -> Type {
        let line = self.line(id);
        let a = self.types.left(line, Left::Call);
        let b = match of.is_of_pairs() || of == Generic::SortBy {
            true => self.types.left(line, Left::Call),
            false => ANY,
        };
        let wants = self.wanted_by(of, [a, b]);
        let in_each: Vec<_> = wants.iter().map(|&want| self.types.open(want)).collect();
        let mut known = [a, b];
        // Behind the place of an `at` may stand an edge rule that is none.
        let given = self.given(&args[..wants.len()]);
        for (k, (&want, &(got, arg))) in wants.iter().zip(&given).enumerate() {
            let want = match self.types.name(want) {
                Some(Name::List) => self.listed(self.types.args(want)[0], id),
                _ => want,
            };
            // An argument that does not fit says nothing of the variables in its type.
            if !self.expect(want, got, arg, MISFIT) {
                for (known, variable) in known.iter_mut().zip([a, b]) {
                    if in_each[k].iter().any(|&v| Type::Var(v) == variable) {
                        *known = ANY;
                    }
                }
            }
        }
        for of in known {
            self.soon(Later::NoFunction { of, node: id });
        }
        // DATA-21, DATA-23, DATA-36.
        let needed = match of {
            Generic::SortBy => Some((Common::Ord, known[1])),
            Generic::Sort => Some((Common::Ord, known[0])),
            Generic::Contains | Generic::Distinct => Some((Common::Eq, known[0])),
            _ => None,
        };
        if let Some((interface, of)) = needed {
            self.soon(Later::Needs {
                interface: self.scoped.common(interface),
                of,
                node: id,
            });
        }
        if let (Generic::At(_), &[_, _, rule]) = (of, args) {
            // Another edge rule, or a hole that may become one (DATA-29).
            self.give_up(&[self.typ(rule)]);
        }
        let gives_what_it_gives = matches!(of, Generic::OrElse | Generic::At(_));
        if !gives_what_it_gives && self.unknown(&given) {
            return ANY;
        }
        // What becomes the key of a map is one (DATA-15, DATA-43).
        if matches!(of, Generic::FromEntries | Generic::GroupBy) {
            self.soon(Later::Key {
                of: known[0],
                node: id,
            });
        }
        self.given_by(of, known)
    }

    /// What a call gives that has another number of arguments.
    pub(super) fn of_a_wrong_generic(&mut self, of: Generic, args: &[usize]) -> Type {
        match of {
            Generic::OrElse => ANY,
            _ if self.unknown(&self.given(args)) => ANY,
            _ => self.given_by(of, [ANY; 2]),
        }
    }

    /// What these names take, where their type variables stand for `a` and `b`: in a map `a` is the key and `b` the
    /// value, in every other list `a` is the element.
    fn wanted_by(&mut self, of: Generic, [a, b]: [Type; 2]) -> Vec<Type> {
        let types = &mut self.types;
        match of {
            Generic::Some | Generic::None => unreachable!("a case stands for itself"),
            Generic::OrElse => vec![types.made(Name::Option, &[a]), a],
            Generic::First | Generic::Last | Generic::DropLast => vec![types.list(a)],
            Generic::RemoveWhere | Generic::Find | Generic::FindLast => {
                vec![types.list(a), types.function(&[a], BOOL)]
            }
            Generic::UpdateWhere => {
                let [test, change] = [BOOL, a].map(|of| types.function(&[a], of));
                vec![types.list(a), test, change]
            }
            Generic::Flatten => {
                let list = types.list(a);
                vec![types.list(list)]
            }
            Generic::Take | Generic::TakeLast => vec![types.list(a), INT],
            Generic::Points | Generic::LengthOf => {
                vec![types.made(Name::Geometry(Geometry::Curve), &[a])]
            }
            Generic::Pair => vec![a, b],
            Generic::Entries | Generic::Keys | Generic::Values => {
                vec![types.made(Name::Map, &[a, b])]
            }
            Generic::Get | Generic::Remove => vec![types.made(Name::Map, &[a, b]), a],
            Generic::Put => vec![types.made(Name::Map, &[a, b]), a, b],
            Generic::FromEntries => {
                let pair = types.made(Name::Pair, &[a, b]);
                vec![types.list(pair)]
            }
            Generic::GroupBy => vec![types.list(b), types.function(&[b], a)],
            Generic::SortBy => vec![types.list(a), types.function(&[a], b)],
            Generic::Sort | Generic::Reverse | Generic::Distinct => vec![types.list(a)],
            Generic::Drop | Generic::At(_) | Generic::AtOrFail => vec![types.list(a), INT],
            Generic::SetAt => vec![types.list(a), INT, a],
            Generic::Contains => vec![types.list(a), a],
            Generic::IsNone => vec![types.made(Name::Option, &[a])],
        }
    }

    /// What they give.
    fn given_by(&mut self, of: Generic, [a, b]: [Type; 2]) -> Type {
        let types = &mut self.types;
        match of {
            Generic::OrElse | Generic::AtOrFail => a,
            Generic::Contains | Generic::IsNone => BOOL,
            Generic::Some
            | Generic::None
            | Generic::First
            | Generic::Last
            | Generic::Find
            | Generic::FindLast
            | Generic::At(_) => types.made(Name::Option, &[a]),
            Generic::RemoveWhere
            | Generic::UpdateWhere
            | Generic::Flatten
            | Generic::Take
            | Generic::TakeLast
            | Generic::DropLast
            | Generic::Points
            | Generic::Keys
            | Generic::SortBy
            | Generic::Sort
            | Generic::Reverse
            | Generic::Drop
            | Generic::SetAt
            | Generic::Distinct => types.list(a),
            Generic::LengthOf => FLOAT,
            Generic::Pair => types.made(Name::Pair, &[a, b]),
            Generic::Get => types.made(Name::Option, &[b]),
            Generic::Entries => {
                let pair = types.made(Name::Pair, &[a, b]);
                types.list(pair)
            }
            Generic::Values => types.list(b),
            Generic::Put | Generic::Remove | Generic::FromEntries => types.made(Name::Map, &[a, b]),
            Generic::GroupBy => {
                let group = types.list(b);
                types.made(Name::Map, &[a, group])
            }
        }
    }
}
