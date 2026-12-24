//! `Option` with its cases `Some` and `None`, `or-else` and `flatten` (`73-library`): what the library gives
//! for values of any type.

use super::types::{ANY, Left, Name, Type};
use super::waiting::Later;
use super::{Checker, MISFIT};
use crate::library::Generic;

impl Checker<'_, '_> {
    pub(super) fn generic(&mut self, id: usize, of: Generic, args: &[usize]) -> Type {
        match of {
            Generic::Some | Generic::None => self.case_of_an_option(id, of, args),
            Generic::OrElse => self.or_else(id, args),
            Generic::Flatten => self.flatten(id, args),
        }
    }

    pub(super) fn option(&mut self, of: Type) -> Type {
        self.types.made(Name::Option, &[of])
    }

    /// `(Some x)` is an `(Option T)` where `x` is a `T`, and `(None)` is one of any `T` (LIB-44). Their payload
    /// stands by position like that of every case (ENUM-05).
    fn case_of_an_option(&mut self, id: usize, of: Generic, args: &[usize]) -> Type {
        let line = self.line(id);
        let given: Vec<Type> = args.iter().map(|&arg| self.typ(arg)).collect();
        let has_a_word = args.iter().any(|&arg| self.tree.keyword(arg).is_some());
        let fits = args.len() == of.takes() && !has_a_word;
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

    /// `(or-else o x)`: an `(Option T)` and a `T` give a `T` (LIB-45).
    fn or_else(&mut self, id: usize, args: &[usize]) -> Type {
        let of = self.types.left(self.line(id), Left::Call);
        let option = self.option(of);
        let mut known = of;
        for (want, &arg) in [option, of].into_iter().zip(args) {
            if !self.expect(want, self.typ(arg), arg, MISFIT) {
                known = ANY;
            }
        }
        self.soon(Later::NoFunction {
            of: known,
            node: id,
        });
        known
    }

    /// `(flatten xss)`: a list of lists of `T` gives a list of `T` (LIB-49); of a value whose type nobody knows
    /// it may give anything.
    fn flatten(&mut self, id: usize, args: &[usize]) -> Type {
        let of = self.types.left(self.line(id), Left::Call);
        let lists = self.types.list(of);
        let lists = self.types.list(lists);
        let given = self.typ(args[0]);
        let known = match self.expect(lists, given, args[0], MISFIT) {
            true => of,
            false => ANY,
        };
        self.soon(Later::NoFunction {
            of: known,
            node: id,
        });
        match self.types.is_any(given) {
            true => ANY,
            false => self.types.list(known),
        }
    }
}
