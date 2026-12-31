//! What the library gives for values of any type: `Option` with its cases `Some` and `None`, `or-else` and the
//! functions over lists (`73-library`), those of curves, pairs, maps and further ones over lists (`85-data`), and
//! `Result` with its cases and the functions over it (`88-failure`).

use std::collections::HashSet;

use super::types::{ANY, BOOL, FLOAT, INT, Left, Name, STRING, Type};
use super::waiting::Later;
use super::{Checker, MISFIT};
use crate::library::{BuiltIn, Generic, INSERT, REMOVE};
use crate::scope::{Common, Geometry};

impl Checker<'_, '_> {
    pub(super) fn generic(&mut self, id: usize, of: Generic, args: &[usize]) -> Type {
        match of {
            Generic::Some | Generic::None => self.case_of_an_option(id, of, args),
            Generic::Ok | Generic::Err => self.case_of_a_result(id, of, args),
            Generic::InsertClip | Generic::RemoveClip | Generic::ReplaceClip => {
                self.case_of_an_edit(id, of, args)
            }
            Generic::Raise => self.raised(id, args[0]),
            // Its first argument says over what it goes (LIB-45, FAIL-31, FAIL-32).
            Generic::OrElse | Generic::AndThen => {
                let out = self.types.left(self.line(id), Left::Waits);
                let first = self.typ(args[0]);
                let others = args[1..].iter().map(|&arg| self.typ(arg));
                self.followers.push((first, others.chain([out]).collect()));
                self.taken_apart.push(first);
                self.soon(Later::OverEither {
                    first,
                    of,
                    node: id,
                    out,
                });
                out
            }
            _ => self.with_its_signature(id, (of, BuiltIn::Option), args),
        }
    }

    /// The type of a call over an `Option` or a `Result` is told once that of its first argument is known.
    pub(super) fn over_either(&mut self, of: Generic, node: usize, out: Type) {
        let args = self.args(node);
        let given = self.given(args);
        let (first, _) = given[0];
        let over = match self.types.name(first) {
            Some(Name::Result) => BuiltIn::Result,
            _ => BuiltIn::Option,
        };
        let of = match self.types.is_any(first) && self.unknown(&given) {
            true => ANY,
            false => self.with_its_signature(node, (of, over), args),
        };
        self.becomes(of, out, node);
    }

    pub(super) fn option(&mut self, of: Type) -> Type {
        self.types.made(Name::Option, &[of])
    }

    pub(super) fn a_result(&mut self, value: Type, error: Type) -> Type {
        self.types.made(Name::Result, &[value, error])
    }

    /// The type of an `Error` (FAIL-17).
    pub(super) fn error(&mut self) -> Type {
        self.types.atom(Name::Defined(self.scoped.error))
    }

    /// The one of these two enums over these types; an `Option` has no use for the second.
    fn either(&mut self, over: BuiltIn, value: Type, error: Type) -> Type {
        match over {
            BuiltIn::Result => self.a_result(value, error),
            _ => self.option(value),
        }
    }

    /// `(catch e)` gives a `(Result T Error)` where `e` gives a `T` (FAIL-21), which is no function.
    pub(super) fn catch(&mut self, id: usize, caught: usize) -> Type {
        let value = self.no_function(self.typ(caught), id);
        let error = self.error();
        self.a_result(value, error)
    }

    /// `(raise e)` has the type that its place expects (FAIL-16); behind it stands a text or an `Error` (FAIL-15).
    fn raised(&mut self, id: usize, given: usize) -> Type {
        let of = self.typ(given);
        if self.unknown(&[(of, given)]) {
            return ANY;
        }
        let out = self.types.left(self.line(id), Left::Call);
        self.raised.push(out);
        self.soon(Later::Raised { of, given, out });
        out
    }

    pub(super) fn is_raised(&mut self, of: Type, given: usize, out: Type) {
        let now = self.types.now(of);
        let is_an_error = self.types.name(of) == Some(Name::Defined(self.scoped.error));
        if is_an_error || matches!(now, STRING | ANY) {
            return;
        }
        let (line, _) = self.blamed(given, MISFIT);
        self.report(MISFIT, line);
        self.give_up(&[of, out]);
    }

    /// Beside a number `+` and the like take a number or a vector: a `raise` there, whose type nothing else has fixed,
    /// has the type of the number (FAIL-16). Of the calls that waited these from this one on count, and none of these
    /// types, which an expression in a hole may still fix.
    pub(super) fn raised_beside(&mut self, calls: usize, free: &HashSet<u32>) {
        if self.raised.is_empty() {
            return;
        }
        for k in calls..self.computed.len() {
            let args = self.computed[k].0.args.clone();
            let known = args.iter().find(|&&(of, _)| self.types.is_number(of));
            let Some(&(number, _)) = known else {
                continue;
            };
            for (of, _) in args {
                let is_free = self.types.root(of).is_some_and(|v| free.contains(&v));
                if self.types.is_plain(of) && self.is_of_a_raise(of) && !is_free {
                    self.types.unify(number, of);
                    self.run_waiting();
                }
            }
        }
    }

    /// Whether it is the open type of a `raise`, or, where that may be a raster, of one of its texels.
    fn is_of_a_raise(&self, of: Type) -> bool {
        self.raised.iter().any(|&raised| {
            let is_it = |raised| self.types.now(raised) == self.types.now(of);
            is_it(raised) || self.types.open_texel(raised).is_some_and(is_it)
        })
    }

    /// Where nothing fixes the type of the error in one of the `Result` in these types, it is `Error` (FAIL-29); an
    /// expression in a hole may still fix those in `free`.
    pub(super) fn errors_left_open(
        &mut self,
        types: impl IntoIterator<Item = Type>,
        free: &HashSet<u32>,
    ) {
        let error = self.error();
        for of in self.types.of_errors(types) {
            let is_free = self.types.root(of).is_some_and(|v| free.contains(&v));
            if self.types.is_plain(of) && !is_free {
                self.types.unify(of, error);
            }
        }
    }

    /// `(Ok v)` and `(Err e)`: what the other case holds, something else says (FAIL-27).
    fn case_of_a_result(&mut self, id: usize, of: Generic, args: &[usize]) -> Type {
        let line = self.line(id);
        let given: Vec<Type> = args.iter().map(|&arg| self.typ(arg)).collect();
        let (&[held], &[arg]) = (&given[..], args) else {
            self.report("E-AUFRUF-02", line);
            self.give_up(&given);
            return ANY;
        };
        if self.tree.keyword(arg).is_some() {
            self.report("E-AUFRUF-02", line);
            self.give_up(&given);
            return ANY;
        }
        let other = self.types.left(line, Left::Empty);
        match of {
            Generic::Err => self.a_result(other, held),
            _ => self.a_result(held, other),
        }
    }

    /// `(Insert c)`, `(Remove n)` and `(Replace n c)`, each part of the payload with its type: what the clips of the score
    /// carry, something else may say (SCORE-28).
    fn case_of_an_edit(&mut self, id: usize, of: Generic, args: &[usize]) -> Type {
        let line = self.line(id);
        let given: Vec<Type> = args.iter().map(|&arg| self.typ(arg)).collect();
        if args.len() != of.takes() {
            self.report("E-AUFRUF-02", line);
            self.give_up(&given);
            return self.types.made(Name::Edit, &[ANY]);
        }
        let what = self.types.left(line, Left::Empty);
        let (_, case) = of.case().expect("it is one");
        let wants = self.payload_of_an_edit(case, what);
        for ((want, got), &arg) in wants.into_iter().zip(given).zip(args) {
            self.expect(want, got, arg, MISFIT);
        }
        self.types.made(Name::Edit, &[what])
    }

    /// The types of the payload of this case of an `Edit` of scores whose clips carry this.
    pub(super) fn payload_of_an_edit(&mut self, case: usize, what: Type) -> Vec<Type> {
        let clip = self.types.made(Name::Clip, &[what]);
        match case {
            INSERT => vec![clip],
            REMOVE => vec![INT],
            _ => vec![INT, clip],
        }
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
    fn with_its_signature(
        &mut self,
        id: usize,
        (of, over): (Generic, BuiltIn),
        args: &[usize],
    ) -> Type {
        let line = self.line(id);
        let has_two =
            of.is_of_pairs() || matches!(of, Generic::SortBy | Generic::Oks | Generic::AndThen);
        let has_an_error = over == BuiltIn::Result;
        let variables = [true, has_two, has_an_error].map(|is_there| match is_there {
            true => self.types.left(line, Left::Call),
            false => ANY,
        });
        let wants = self.wanted_by((of, over), variables);
        let in_each: Vec<_> = wants.iter().map(|&want| self.types.open(want)).collect();
        let mut known = variables;
        // Behind the place of an `at` may stand an edge rule that is none.
        let given = self.given(&args[..wants.len()]);
        for (k, (&want, &(got, arg))) in wants.iter().zip(&given).enumerate() {
            let want = match self.types.name(want) {
                Some(Name::List) => self.listed(self.types.args(want)[0], id),
                _ => want,
            };
            // An argument that does not fit says nothing of the variables in its type.
            if !self.expect(want, got, arg, MISFIT) {
                for (known, variable) in known.iter_mut().zip(variables) {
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
        let gives_what_it_gives = matches!(of, Generic::OrElse | Generic::AndThen | Generic::At(_));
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
        self.given_by((of, over), known)
    }

    /// What a call gives that has another number of arguments.
    pub(super) fn of_a_wrong_generic(&mut self, of: Generic, args: &[usize]) -> Type {
        let gives = self.given_by((of, BuiltIn::Option), [ANY; 3]);
        match of != Generic::AndThen && self.unknown(&self.given(args)) {
            true => ANY,
            false => gives,
        }
    }

    /// What these names take, where their type variables stand for `a`, `b` and `e`: in a map `a` is the key and `b` the
    /// value, in every other list `a` is the element, and `e` is that of the error in a `Result`.
    fn wanted_by(&mut self, (of, over): (Generic, BuiltIn), [a, b, e]: [Type; 3]) -> Vec<Type> {
        let types = &mut self.types;
        match of {
            Generic::Some
            | Generic::None
            | Generic::Ok
            | Generic::Err
            | Generic::InsertClip
            | Generic::RemoveClip
            | Generic::ReplaceClip
            | Generic::Raise => {
                unreachable!("a case and a raise stand for themselves")
            }
            Generic::OrElse => vec![self.either(over, a, e), a],
            Generic::AndThen => {
                let gives = self.either(over, b, e);
                vec![self.either(over, a, e), self.types.function(&[a], gives)]
            }
            Generic::Oks => {
                let result = types.made(Name::Result, &[a, b]);
                vec![types.list(result)]
            }
            Generic::First
            | Generic::Last
            | Generic::FirstOrFail
            | Generic::LastOrFail
            | Generic::DropLast => vec![types.list(a)],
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
            Generic::Get | Generic::GetOrFail | Generic::Remove => {
                vec![types.made(Name::Map, &[a, b]), a]
            }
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
    fn given_by(&mut self, (of, over): (Generic, BuiltIn), [a, b, e]: [Type; 3]) -> Type {
        let types = &mut self.types;
        match of {
            Generic::OrElse
            | Generic::AtOrFail
            | Generic::FirstOrFail
            | Generic::LastOrFail
            | Generic::Raise => a,
            Generic::GetOrFail => b,
            Generic::AndThen => self.either(over, b, e),
            Generic::Contains | Generic::IsNone => BOOL,
            Generic::Ok | Generic::Err => types.made(Name::Result, &[a, b]),
            Generic::InsertClip | Generic::RemoveClip | Generic::ReplaceClip => {
                types.made(Name::Edit, &[a])
            }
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
            | Generic::Oks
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
