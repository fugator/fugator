//! Lists, pools and the operations over collections (`64-collections`): the elements of a list have one
//! type (COLL-05), a function is no element (FN-27), and what each operation takes and gives.

use super::types::{ANY, BOOL, FLOAT, INT, Left, Name, Type};
use super::waiting::Later;
use super::{Checker, MISFIT};
use crate::collection::{Operation, PoolKind};
use crate::library::BuiltIn;
use crate::part::FAULT;
use crate::scope::{Declared, Dimensions, Holder, Parts, Role};

impl Checker<'_, '_> {
    /// A list that is written out.
    pub(super) fn list_of(&mut self, id: usize, items: &[usize]) -> Type {
        let line = self.line(id);
        let element = match items {
            [] => self.types.left(line, Left::Empty),
            _ => self.types.var(line),
        };
        for (item, got, of) in self.as_one(items.iter().copied()) {
            if self.expect(element, of, item, MISFIT) {
                self.soon(Later::Held {
                    got,
                    node: item,
                    element: Some(element),
                });
            }
        }
        self.types.list(element)
    }

    /// These expressions, whose types must be one, each with its type and with what that is where a hole in it has what
    /// the others say (TYPE-34).
    fn as_one(&mut self, items: impl Iterator<Item = usize>) -> Vec<(usize, Type, Type)> {
        let types: Vec<(usize, Type)> = items.map(|item| (item, self.typ(item))).collect();
        let whole = types.iter();
        let whole = whole.fold(ANY, |whole, &(_, of)| self.types.completed(whole, of));
        let types = types.into_iter();
        types
            .map(|(item, got)| (item, got, self.types.completed(got, whole)))
            .collect()
    }

    /// `{k v …}` (DATA-09): its keys have one type, which is that of a key (DATA-08), and its values have one, which
    /// is no function (FN-27).
    pub(super) fn map_of(&mut self, id: usize, items: &[usize]) -> Type {
        let line = self.line(id);
        let [keys, values] = [0, 1].map(|side| {
            let one = match items {
                [] => self.types.left(line, Left::Empty),
                _ => self.types.var(line),
            };
            for (item, got, of) in self.as_one(items.iter().copied().skip(side).step_by(2)) {
                if self.expect(one, of, item, MISFIT) && side == 1 {
                    self.soon(Later::Held {
                        got,
                        node: item,
                        element: Some(one),
                    });
                }
            }
            one
        });
        self.soon(Later::Key { of: keys, node: id });
        self.types.made(Name::Map, &[keys, values])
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
        self.element_into(collection, node, out);
        out
    }

    /// The elements of a collection are of this type.
    pub(super) fn element_into(&mut self, collection: Type, node: usize, out: Type) {
        self.soon(Later::Element {
            collection,
            node,
            out,
        });
    }

    /// The elements of a list, a pool or events; an element where a collection is expected is `E-TYP-07`
    /// (COLL-61).
    pub(super) fn element(&mut self, collection: Type, node: usize, out: Type) {
        let kind = self.types.name(collection);
        if let Some(Name::List | Name::Pool | Name::Events) = kind {
            let element = self.types.args(collection)[0];
            self.becomes(element, out, node);
            return;
        }
        if !self.types.is_any(collection) {
            let (line, _) = self.blamed(node, MISFIT);
            self.unfit(collection, "E-TYP-07", line);
        }
        let mut given_up = vec![out];
        given_up.extend(self.types.args(collection));
        self.give_up(&given_up);
    }

    /// The types that must be known before it is which collection this is: none for a number, and none for what
    /// may be a raster of values that are no collection.
    pub(super) fn open_kind(&self, of: Type) -> Vec<u32> {
        let (mut open, mut at) = (Vec::new(), of);
        while let Some(v) = self.types.root(at) {
            if self.types.is_number(at) {
                return Vec::new();
            }
            open.push(v);
            match self.types.open_texel(at) {
                Some(texel) => at = texel,
                None => return open,
            }
        }
        let is_one = matches!(
            self.types.name(at),
            Some(Name::List | Name::Pool | Name::Events | Name::Any)
        );
        if is_one { open } else { Vec::new() }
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

    /// What the text of an operation lacks, whatever the types are: a value over an empty collection (COLL-49) or an end
    /// (COLL-42).
    pub(super) fn what_operations_lack(&mut self) {
        let scoped = self.scoped;
        for (id, role) in scoped.roles.iter().enumerate() {
            let Role::Operation { of, args, options } = role else {
                continue;
            };
            let has = |word| {
                options
                    .iter()
                    .any(|&(k, _)| self.tree.leaf(k) == Some(word))
            };
            if of.needs_else() && !args.is_empty() && !has(of.options()[0]) {
                self.found_there("E-SAMMLUNG-01", self.line(id));
            }
            if *of == Operation::IterateUntil && !has(of.options()[0]) {
                self.found_there("E-SCHLEIFE-01", self.line(id));
            }
        }
    }

    /// A call of an operation (COLL-01).
    pub(super) fn operation(
        &mut self,
        id: usize,
        of: Operation,
        args: &[usize],
        options: &[(usize, usize)],
    ) -> Type {
        let given = |word: &str| {
            let of_the_word = |&&(k, _): &&(usize, usize)| self.tree.leaf(k) == Some(word);
            options.iter().find(of_the_word).map(|&(_, value)| value)
        };
        let words = of.options();
        let named: Vec<Option<usize>> = words.iter().map(|word| given(word)).collect();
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
                self.soon(Later::Delegate {
                    of: self.typ(args[1]),
                    node: id,
                });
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
                self.is_a_count(args[0]);
                self.are_steps(option);
                self.types.list(INT)
            }
            Operation::Bounded => {
                let first = typ(0);
                self.is_a_count(args[1]);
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
                let (start, delegate) = (typ(0), typ(2));
                self.is_a_count(args[1]);
                self.takes_and_gives(&[start, INT], start, delegate, args[2]);
                self.are_steps(option);
                match of {
                    Operation::IterateAll => {
                        // A function is no element of a list (FN-27).
                        let stage = self.types.var(line);
                        self.types.unify(stage, start);
                        self.soon(Later::Held {
                            got: start,
                            node: args[0],
                            element: Some(stage),
                        });
                        self.types.list(stage)
                    }
                    _ => start,
                }
            }
            Operation::IterateUntil => {
                let (start, step, done) = (typ(0), typ(1), typ(2));
                self.takes_and_gives(&[start, INT], start, step, args[1]);
                // A condition on the GPU GPU-27 names.
                let is_done = self.types.one_or_raster(line, BOOL, false);
                self.takes_and_gives(&[start], is_done, done, args[2]);
                self.are_steps(option);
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

    /// A count is an `Int`; one that lies on the GPU GPU-27 names.
    fn is_a_count(&mut self, node: usize) {
        let of = self.types.texel_view(self.typ(node));
        self.expect(INT, of, node, MISFIT);
    }

    /// So is what stands behind `:max`.
    fn are_steps(&mut self, option: Option<usize>) {
        if let Some(value) = option {
            self.is_a_count(value);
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
        let element = self.types.left(line, Left::Waits);
        self.soon(Later::Aggregated {
            collection,
            node: over,
            out: element,
        });
        let want = match of {
            Operation::Count => return self.given_by_an_aggregate(INT, id, over),
            Operation::Any | Operation::All => BOOL,
            Operation::Sum | Operation::Mean => self.types.added(line), // COLL-71
            _ => self.types.number(line),
        };
        let fits = self.expect(want, element, over, MISFIT);
        if want == BOOL {
            return self.given_by_an_aggregate(BOOL, id, over);
        }
        self.option_is(element, option);
        let of = if fits { element } else { ANY }; // TYPE-30
        self.given_by_an_aggregate(of, id, over)
    }

    /// The texels of a raster, once it is known that this is one, else the elements.
    pub(super) fn aggregated(&mut self, collection: Type, node: usize, out: Type) {
        match self.types.texel_of(collection) {
            Some(texel) if self.types.has_sides(collection) => self.becomes(texel, out, node),
            _ => self.soon(Later::Element {
                collection,
                node,
                out,
            }),
        }
    }

    fn given_by_an_aggregate(&mut self, of: Type, node: usize, over: usize) -> Type {
        let out = self.types.near(self.line(node), of);
        self.soon(Later::Aggregate {
            of,
            collection: self.typ(over),
            over,
            node,
            out,
        });
        out
    }

    pub(super) fn is_aggregated(
        &mut self,
        of: Type,
        collection: Type,
        over: usize,
        node: usize,
        out: Type,
    ) {
        if self.types.is_any(collection) {
            // It may be on the GPU: what takes the value may say so.
            self.at_end.push(Later::GivenUp(out));
            return;
        }
        let on_the_gpu = self.types.has_sides(collection)
            || self.types.name(collection) == Some(Name::Pool) && self.is_on_the_gpu(over);
        let of = match on_the_gpu {
            true => self.types.raster(Dimensions::Zero, of),
            false => of,
        };
        self.becomes(of, out, node);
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
        on_the_gpu: bool,
    ) -> Type {
        let written = self.args(id)[0];
        let element = match of {
            Some(of) => {
                let element = self.declared(of);
                self.soon(Later::FixedSize {
                    of: element,
                    node: written,
                    on_the_gpu,
                });
                element
            }
            None => {
                // The type may still come (HOLE-05).
                if !self.scoped.is_a_written_hole(self.tree, written) {
                    self.report("E-TYP-03", self.line(written));
                }
                ANY
            }
        };
        self.option_is(INT, Some(capacity));
        if let Some(init) = init {
            self.takes_and_gives(&[INT], element, self.typ(init), init);
        }
        self.types.made(Name::Pool, &[element])
    }

    /// A pool holds values of a fixed size (COLL-15): on the GPU those that a texel can be, and an `Id`, which has
    /// a finding of its own in a record (GPU-33), on the CPU a few more (COLL-73), in an `Option` too.
    pub(super) fn fixed_size(&mut self, of: Type, node: usize, on_the_gpu: bool) {
        let by = match on_the_gpu {
            true => Holder::PoolOnTheGpu,
            false => Holder::Pool,
        };
        let name = self.types.name(of);
        let inside = match name {
            Some(Name::Option) if !on_the_gpu => Some(BuiltIn::Option),
            Some(Name::Result) if !on_the_gpu => Some(BuiltIn::Result),
            _ => return self.fits_in(by, of, None, node),
        };
        for held in self.types.args(of).to_vec() {
            match self.types.is_open(held) || self.types.name(held) == name {
                true => self.fixed_size_of_the_held(held),
                false => self.fits_in(by, held, inside, node),
            }
        }
    }

    /// Whether this holds values of a type, which may lie in one of those.
    fn fits_in(&mut self, by: Holder, held: Type, inside: Option<BuiltIn>, node: usize) {
        // A `T` that is an `Id` itself has no other finding (GPU-84).
        let is_an_id = by == Holder::PoolOnTheGpu && self.types.name(held) == Some(Name::Id);
        if is_an_id || !self.is_held(by, held) {
            let written = self.types.written(held).filter(|_| !is_an_id);
            let for_the_model = |of| (self.scoped).is_held_for_the_model(by, &of, inside);
            if written.is_some_and(for_the_model) {
                self.unstated.get_or_insert(FAULT);
                return;
            }
            let (line, _) = self.blamed(node, MISFIT);
            self.report(MISFIT, line);
        }
    }

    /// The same of what an `Option` or a `Result` in a pool on the CPU holds, where it lies in another one or was not
    /// known: there the model does not look.
    pub(super) fn fixed_size_of_the_held(&mut self, of: Type) {
        for of in self.types.behind_the_built_in(of) {
            if self.types.is_open(of) {
                self.soon(Later::FixedSizeOfTheHeld { of });
            } else if !self.is_held(Holder::Pool, of) {
                self.unstated.get_or_insert(FAULT);
            }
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

    /// The side on which a pool of this kind lies.
    pub(super) fn lies_there(kind: PoolKind) -> crate::scope::Kinds {
        match kind.on_the_gpu {
            true => crate::scope::Kinds::GPU_POOL,
            false => crate::scope::Kinds::POOL,
        }
    }
}
