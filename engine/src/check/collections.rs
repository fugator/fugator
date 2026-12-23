//! Lists, pools and the operations over collections (`64-collections`): the elements of a list have one
//! type (COLL-05), a function is no element (FN-27), and what each operation takes and gives.

use super::types::{ANY, BOOL, FLOAT, INT, KEYWORD, Left, Name, Type, UNIT};
use super::waiting::Later;
use std::collections::HashSet;

use super::raster::SIGNATURES;
use super::{Checker, MISFIT};
use crate::collection::{Operation, PoolKind};
use crate::part::FAULT;
use crate::scope::{Declared, Dimensions, Parts};

/// The reason to stop where a pool holds values of a type of which the model does not know whether a texel
/// has it (box `texel-types` of `64-collections`).
const TEXELS: &str = "texel-types";

impl Checker<'_, '_> {
    /// A list that is written out.
    pub(super) fn list_of(&mut self, id: usize, items: &[usize]) -> Type {
        let line = self.line(id);
        let element = match items {
            [] => self.types.left(line, Left::Empty),
            _ => self.types.var(line),
        };
        self.beside.push(items.to_vec());
        for &item in items {
            let got = self.typ(item);
            if self.expect(element, got, item, MISFIT) {
                self.soon(Later::Held {
                    got,
                    node: item,
                    element: Some(element),
                });
            }
        }
        self.types.list(element)
    }

    /// What is an element, or held in a cell, is no function and holds none (FN-27): `E-FUNKTION-02`. The
    /// collection around an element with this finding has elements of any type, so that nothing outside of
    /// it finds the function again.
    pub(super) fn held(&mut self, got: Type, node: usize, element: Option<Type>) {
        if !self.types.has_function(got) {
            return;
        }
        let (line, _) = self.blamed(node, MISFIT);
        self.report("E-FUNKTION-02", line);
        self.give_up(&[got]);
        if let Some(Type::Var(element)) = element {
            self.types.bind(element, ANY);
        }
    }

    /// The element type of a collection, once its type is known.
    pub(super) fn element_type(&mut self, collection: Type, node: usize, line: u32) -> Type {
        let out = self.types.left(line, Left::Waits);
        self.soon(Later::Element {
            collection,
            node,
            out,
        });
        out
    }

    /// The elements of a list, a pool or events; an element where a collection is expected is `E-TYP-07`
    /// (COLL-61).
    pub(super) fn element(&mut self, collection: Type, node: usize, out: Type) {
        // Of a raster an aggregate takes the texels (RASTER-54); what else does not, [`super::sides`] says.
        let kind = self.types.name(collection);
        if let Some(Name::List | Name::Pool | Name::Events | Name::Raster(_)) = kind {
            let element = self.types.args(collection)[0];
            self.becomes(element, out, node);
            return;
        }
        if !self.types.is_any(collection) {
            let (line, _) = self.blamed(node, MISFIT);
            self.report("E-TYP-07", line);
        }
        let mut given_up = vec![out];
        given_up.extend(self.types.args(collection));
        self.give_up(&given_up);
    }

    /// What an operation gives that has the type of its collection; any type where that is none (TYPE-30).
    fn same_type(&mut self, collection: Type, id: usize) -> Type {
        let out = self.types.left(self.line(id), Left::Waits);
        self.soon(Later::Same {
            collection,
            node: id,
            out,
        });
        out
    }

    pub(super) fn same(&mut self, collection: Type, node: usize, out: Type) {
        let is_one = matches!(
            self.types.name(collection),
            Some(Name::List | Name::Pool | Name::Events)
        );
        let of = if is_one || self.types.is_any(collection) {
            collection
        } else {
            ANY
        };
        self.becomes(of, out, node);
    }

    /// A call of an operation (COLL-01).
    pub(super) fn operation(
        &mut self,
        id: usize,
        of: Operation,
        args: &[usize],
        options: &[(usize, usize)],
    ) -> Type {
        let line = self.line(id);
        let given = |word: &str| {
            let of_the_word = |&&(k, _): &&(usize, usize)| self.tree.leaf(k) == Some(word);
            options.iter().find(of_the_word).map(|&(_, value)| value)
        };
        let words = of.options();
        let named: Vec<Option<usize>> = words.iter().map(|word| given(word)).collect();
        // What the text shows: a value over an empty collection (COLL-49), an end (COLL-42), and no
        // delegate (COLL-46).
        if of.needs_else() && named[0].is_none() && !args.is_empty() {
            self.over_a_collection
                .push(("E-SAMMLUNG-01", args[0], line));
        }
        if of == Operation::IterateUntil && named[0].is_none() {
            self.found_there("E-SCHLEIFE-01", line);
        }
        let more = of.is_aggregate() && args.len() == of.takes() + 1;
        let is_known = named.iter().flatten().count() == options.len();
        let lacks = of.needs_all() && named.contains(&None);
        let fits = is_known && !lacks && (args.len() == of.takes() || more);
        if !fits {
            self.miscalled(id, &[]);
        }
        if !fits || more {
            self.unplaced.extend(args);
            self.unplaced
                .extend(options.iter().map(|&(_, value)| value));
            if more {
                match self.tree.head(args[1]) {
                    // Also one that is not written as its chapter says.
                    Some("fn") => self
                        .over_a_collection
                        .push(("E-SAMMLUNG-07", args[0], line)),
                    _ => self.soon(Later::Delegate {
                        of: self.typ(args[1]),
                        node: id,
                    }),
                }
            }
            return self.of_a_wrong_call(of);
        }
        let option = named.first().copied().flatten();
        self.fitting(id, of, args, option, &named)
    }

    /// What an operation gives whatever its arguments are (TYPE-30).
    pub(super) fn of_a_wrong_call(&mut self, of: Operation) -> Type {
        match of {
            Operation::Count => INT,
            Operation::Any | Operation::All => BOOL,
            Operation::Range => self.types.list(INT),
            Operation::Retain => {
                let element = self.types.made(Name::Retained, &[ANY]);
                self.types.list(element)
            }
            _ => ANY,
        }
    }

    /// An aggregate with one argument more: a function there is a delegate, `E-SAMMLUNG-07` (COLL-47), else
    /// the call has one too many.
    pub(super) fn may_be_a_delegate(&mut self, of: Type, node: usize) {
        match self.types.is_function(of) {
            true => self.report("E-SAMMLUNG-07", self.line(node)),
            false => self.miscalled(node, self.args(node)),
        }
    }

    /// The findings on aggregates that are ones only over a collection, which the text or its type shows:
    /// `E-SAMMLUNG-07` with a `fn` behind it (COLL-46), `E-SAMMLUNG-01` without a value over an empty one
    /// (COLL-49).
    pub(super) fn aggregates_over_a_collection(&mut self) {
        let of = std::mem::take(&mut self.over_a_collection);
        let mut lines = HashSet::new();
        let mut again = of
            .iter()
            .filter(|&&(code, _, line)| code == "E-SAMMLUNG-07" && !lines.insert(line));
        if again.next().is_some() {
            // One for a line (TYPE-21), but the model gives one for each.
            self.unstated.get_or_insert(FAULT);
        }
        for (code, of, line) in of {
            let typ = self.typ(of);
            let is_one = match self.types.is_any(typ) {
                true => self.types.is_raster(typ),
                false => matches!(
                    self.types.name(typ),
                    Some(Name::List | Name::Pool | Name::Raster(_))
                ),
            };
            let is_shown = || match self.scoped.shown_on_the_gpu(of) {
                Some(dimensions) => dimensions != Dimensions::Zero,
                None => self.kinds[of].only().is_some(),
            };
            match is_one || is_shown() {
                true => self.found_there(code, line),
                false => self.leave_open(SIGNATURES),
            }
        }
    }

    /// A call whose arguments and options fit in number.
    fn fitting(
        &mut self,
        id: usize,
        of: Operation,
        args: &[usize],
        option: Option<usize>,
        named: &[Option<usize>],
    ) -> Type {
        let line = self.line(id);
        let typ = |k: usize| self.typ(args[k]);
        match of {
            Operation::Range => {
                self.expect(INT, typ(0), args[0], MISFIT);
                self.option_is(INT, option);
                self.types.list(INT)
            }
            Operation::Bounded => {
                let first = typ(0);
                self.expect(INT, typ(1), args[1], MISFIT);
                let element = self.types.var(line);
                let list = self.types.list(element);
                self.expect(list, first, args[0], MISFIT);
                self.same_type(first, id)
            }
            Operation::Append => {
                let (first, second) = (typ(0), typ(1));
                let into = self.element_type(first, args[0], line);
                let from = self.element_type(second, args[1], line);
                self.expect(into, from, args[1], MISFIT);
                self.same_type(first, id)
            }
            Operation::Filter => {
                let (first, delegate) = (typ(0), typ(1));
                let element = self.element_type(first, args[0], line);
                self.takes_and_gives(&[element], BOOL, delegate, args[1]);
                self.same_type(first, id)
            }
            Operation::Fold => {
                let (start, over, delegate) = (typ(0), typ(1), typ(2));
                let element = self.element_type(over, args[1], line);
                self.takes_and_gives(&[start, element], start, delegate, args[2]);
                start
            }
            Operation::Iterate | Operation::IterateAll => {
                let (start, count, delegate) = (typ(0), typ(1), typ(2));
                self.expect(INT, count, args[1], MISFIT);
                self.takes_and_gives(&[start, INT], start, delegate, args[2]);
                self.option_is(INT, option);
                match of {
                    Operation::IterateAll => self.types.list(start),
                    _ => start,
                }
            }
            Operation::IterateUntil => {
                let (start, step, done) = (typ(0), typ(1), typ(2));
                self.takes_and_gives(&[start, INT], start, step, args[1]);
                self.takes_and_gives(&[start], BOOL, done, args[2]);
                self.option_is(INT, option);
                start
            }
            Operation::Retain => self.retained(id, args[0], named),
            Operation::Sum
            | Operation::Count
            | Operation::Any
            | Operation::All
            | Operation::Mean
            | Operation::MinOf
            | Operation::MaxOf => self.aggregate(id, of, args[0], option),
        }
    }

    /// The value of an option, where the call names it, has this type.
    fn option_is(&mut self, want: Type, option: Option<usize>) {
        if let Some(value) = option {
            self.expect(want, self.typ(value), value, MISFIT);
        }
    }

    /// The function that an operation calls takes values of these types and gives one of this.
    fn takes_and_gives(&mut self, params: &[Type], result: Type, got: Type, node: usize) {
        let want = self.types.function(params, result);
        self.expect(want, got, node, MISFIT);
    }

    /// An aggregate over one collection.
    fn aggregate(&mut self, id: usize, of: Operation, over: usize, option: Option<usize>) -> Type {
        let line = self.line(id);
        let collection = self.typ(over);
        let element = self.element_type(collection, over, line);
        let want = match of {
            Operation::Count => return INT,
            Operation::Any | Operation::All => BOOL,
            Operation::Sum | Operation::Mean => self.types.added(line), // COLL-71
            _ => self.types.number(line),
        };
        let fits = self.expect(want, element, over, MISFIT);
        if want == BOOL {
            return BOOL;
        }
        self.option_is(element, option);
        match fits {
            true => element,
            false => ANY, // TYPE-30
        }
    }

    /// `(retain xs :key f :for t)` holds the elements of a list that are missing for some time more
    /// (FADE-41): each has its value, whether it is there, and its weight.
    fn retained(&mut self, id: usize, over: usize, named: &[Option<usize>]) -> Type {
        let line = self.line(id);
        let (element, key) = (
            self.types.left(line, Left::Call),
            self.types.left(line, Left::Call),
        );
        let (mut known, mut key_known) = (element, key);
        let list = self.types.list(element);
        if !self.expect(list, self.typ(over), over, MISFIT) {
            known = ANY;
        }
        let function = self.types.function(&[element], key);
        // In the order of the text.
        let wanted = [(function, named[0]), (FLOAT, named[1])];
        let mut wanted = wanted.map(|(want, value)| (want, value.expect("it needs both")));
        wanted.sort_by_key(|&(_, value)| value);
        for (want, value) in wanted {
            if !self.expect(want, self.typ(value), value, MISFIT) && want == function {
                (known, key_known) = (ANY, ANY);
            }
        }
        for of in [known, key_known] {
            self.soon(Later::NoFunction { of, node: id });
        }
        self.soon(Later::Key { of: key, node: id });
        let element = self.types.made(Name::Retained, &[known]);
        self.types.list(element)
    }

    /// A pool (COLL-14): its options, and values of a fixed size (COLL-15).
    pub(super) fn pool(
        &mut self,
        id: usize,
        of: Option<&Declared>,
        capacity: usize,
        init: Option<usize>,
    ) -> Type {
        let written = self.args(id)[0];
        let element = match of {
            Some(of) => {
                let element = self.declared(of);
                self.soon(Later::FixedSize {
                    of: element,
                    node: written,
                });
                element
            }
            None => {
                self.report("E-TYP-03", self.line(written));
                ANY
            }
        };
        self.option_is(INT, Some(capacity));
        if let Some(init) = init {
            self.takes_and_gives(&[INT], element, self.typ(init), init);
        }
        self.types.made(Name::Pool, &[element])
    }

    /// A pool holds no collection and no function, also not in a field or a payload; which other types a
    /// texel can have, the model does not know.
    pub(super) fn fixed_size(&mut self, of: Type, node: usize) {
        let has_none = |types: &Checker<'_, '_>, of: Type| {
            matches!(
                types.types.name(of),
                Some(Name::List | Name::Pool | Name::Events | Name::Function)
            )
        };
        if self.holds(of, true, has_none) {
            let (line, _) = self.blamed(node, MISFIT);
            self.report(MISFIT, line);
            return;
        }
        let is_no_texel = |checker: &Checker<'_, '_>, of: Type| match checker.types.name(of) {
            Some(Name::Defined(of)) => matches!(checker.scoped.types[of].parts, Parts::Enum(_)),
            Some(
                Name::Int
                | Name::Float
                | Name::Bool
                | Name::Id
                | Name::Unit
                | Name::Any
                | Name::AnyRaster,
            )
            | None => false,
            Some(_) => true,
        };
        if self.holds(of, false, is_no_texel) {
            self.leave_open(TEXELS);
        }
    }

    /// Whether this holds for a type, or for one of the types that a value of it holds, in the fields of
    /// records and in the payloads of enums.
    pub(super) fn holds(
        &mut self,
        of: Type,
        into_enums: bool,
        found: impl Fn(&Checker<'_, '_>, Type) -> bool,
    ) -> bool {
        let (mut todo, mut met) = (vec![of], Vec::new());
        while let Some(of) = todo.pop() {
            if found(self, of) {
                return true;
            }
            let Some(Name::Defined(number)) = self.types.name(of) else {
                continue;
            };
            let is_enum = matches!(self.scoped.types[number].parts, Parts::Enum(_));
            if !met.contains(&number) && (into_enums || !is_enum) {
                met.push(number);
                todo.extend(self.parts_of(of).unwrap_or_default());
            }
        }
        false
    }

    /// A finding that comes for each place in a line.
    pub(super) fn found_there(&mut self, code: &'static str, line: u32) {
        self.there.push((line, code));
    }

    /// Whether the value of an option is a word of the call and no value.
    pub(super) fn is_a_word(&self, node: usize) -> bool {
        self.typ(node) == KEYWORD
    }

    pub(super) fn gives_nothing(&self, of: Type) -> bool {
        self.types.now(of) == UNIT
    }

    /// The side on which a pool of this kind lies.
    pub(super) fn lies_there(kind: PoolKind) -> crate::scope::Kinds {
        match kind.on_the_gpu {
            true => crate::scope::Kinds::GPU_POOL,
            false => crate::scope::Kinds::POOL,
        }
    }
}
