//! `Option` with its cases `Some` and `None`, `or-else`, the functions over lists (`73-library`), and `points` and
//! `length-of` of a curve (`85-data`): what the library gives for values of any type.

use super::types::{ANY, BOOL, FLOAT, INT, Left, Name, Type};
use super::waiting::Later;
use super::{Checker, MISFIT};
use crate::library::Generic;
use crate::scope::Geometry;

impl Checker<'_, '_> {
    pub(super) fn generic(&mut self, id: usize, of: Generic, args: &[usize]) -> Type {
        match of {
            Generic::Some | Generic::None => self.case_of_an_option(id, of, args),
            _ => self.with_its_signature(id, of, args),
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

    /// A call with the signature that the library gives this name, whose variable stands for no function
    /// (E-FUNKTION-03). A function over lists or a curve may give anything where nobody knows the type of an
    /// argument.
    fn with_its_signature(&mut self, id: usize, of: Generic, args: &[usize]) -> Type {
        let each = self.types.left(self.line(id), Left::Call);
        let list = self.types.list(each);
        let wants = match of {
            Generic::Some | Generic::None => unreachable!("a case stands for itself"),
            Generic::OrElse => vec![self.option(each), each],
            Generic::First | Generic::Last | Generic::DropLast => vec![list],
            Generic::RemoveWhere | Generic::Find | Generic::FindLast => {
                vec![list, self.types.function(&[each], BOOL)]
            }
            Generic::UpdateWhere => {
                let [test, change] = [BOOL, each].map(|of| self.types.function(&[each], of));
                vec![list, test, change]
            }
            Generic::Flatten => vec![self.types.list(list)],
            Generic::Take | Generic::TakeLast => vec![list, INT],
            Generic::Points | Generic::LengthOf => {
                vec![self.types.made(Name::Geometry(Geometry::Curve), &[each])]
            }
        };
        let mut known = each;
        for (want, &arg) in wants.into_iter().zip(args) {
            // An argument that does not fit says nothing of the variable in its type.
            if !self.expect(want, self.typ(arg), arg, MISFIT) && want != INT {
                known = ANY;
            }
        }
        self.soon(Later::NoFunction {
            of: known,
            node: id,
        });
        let is_any = |&arg: &usize| self.types.is_any(self.typ(arg));
        match of {
            Generic::OrElse => known,
            _ if args.iter().any(is_any) => ANY,
            _ if of.gives_an_option() => self.option(known),
            Generic::LengthOf => FLOAT,
            _ => self.types.list(known),
        }
    }
}
