//! Lists, pools and the operations over collections (`64-collections`): the elements of a list have one
//! type (COLL-05), a function is no element (FN-27), and what each operation takes and gives.

use std::rc::Rc;

use super::places::Side;
use super::types::{ANY, BOOL, FLOAT, INT, Left, Name, Type};
use super::waiting::Later;
use super::{Checker, MISFIT};
use crate::collection::Operation;
use crate::scope::{Declared, Dimensions, Holder, Parts, Role};

/// Why a program stops that counts a pool on the GPU where a hole behind the `:domain` of another pool leaves open which
/// of the two it is. What it gives lies there, too (GPU-61), and only a type can say that (#1053).
const OPEN_SIDE: &str = "side of a pool beside a hole";

impl Checker<'_, '_> {
    /// A list that is written out.
    pub(super) fn list_of(&mut self, id: usize, items: &[usize]) -> Type {
        let line = self.line(id);
        let element = match items {
            [] => self.types.left(line, Left::Empty),
            _ => self.types.var(line),
        };
        let among: Rc<[usize]> = items.into();
        for &item in items {
            self.is_one_of(item, element, &among);
        }
        self.types.list(element)
    }

    /// One of the elements that stand together: they have one type (COLL-05), and a function is none (FN-27).
    fn is_one_of(&mut self, item: usize, element: Type, among: &Rc<[usize]>) {
        let got = self.typ(item);
        if self.expect(element, got, item, MISFIT) {
            self.soon(Later::Held {
                got,
                node: item,
                element: Some(element),
                among: Rc::clone(among),
            });
        }
    }

    /// `{k v …}` (DATA-09): its keys have one type, which is that of a key (DATA-08), and its values have one, which
    /// is no function (FN-27).
    pub(super) fn map_of(&mut self, id: usize, items: &[usize]) -> Type {
        let line = self.line(id);
        let [keys, values] = [(); 2].map(|()| match items {
            [] => self.types.left(line, Left::Empty),
            _ => self.types.var(line),
        });
        let side = |k: usize| items.iter().copied().skip(k).step_by(2);
        for key in side(0) {
            self.expect(keys, self.typ(key), key, MISFIT);
        }
        let among: Rc<[usize]> = side(1).collect();
        for &value in among.iter() {
            self.is_one_of(value, values, &among);
        }
        self.soon(Later::Key { of: keys, node: id });
        self.types.made(Name::Map, &[keys, values])
    }

    /// What is an element, or held in a cell, is no function and holds none (FN-27): `E-FUNKTION-02`. The
    /// collection around an element with this finding has elements of any type, so that nothing outside of
    /// it finds the function again. One that is a function only because another one of them (`among`) is has no
    /// finding: that one has it (TYPE-20).
    pub(super) fn held(&mut self, got: Type, node: usize, element: Option<Type>, among: &[usize]) {
        let by = self.types.fixed_by(got);
        let is_by_another = by.is_some_and(|by| among.contains(&by.node));
        if is_by_another || !self.types.has_function(got) {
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
        self.of_any_type.push(out);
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
            self.becomes_with(element, out, node, Side::of_an_element);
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

    /// What an operation gives that has the type of its collection; any type where that is none (TYPE-30). One that
    /// gives something else of events says what (COLL-74).
    fn same_type(&mut self, collection: Type, id: usize, of_events: Option<Type>) -> Type {
        let out = self.types.left(self.line(id), Left::Waits);
        self.soon(Later::Same {
            collection,
            of_events,
            node: id,
            out,
        });
        out
    }

    pub(super) fn same(
        &mut self,
        collection: Type,
        of_events: Option<Type>,
        node: usize,
        out: Type,
    ) {
        let of = match self.types.name(collection) {
            Some(Name::Events) => of_events.unwrap_or(collection),
            Some(Name::List | Name::Pool) => collection,
            _ => ANY,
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
                // COLL-74.
                let element = self.types.var(line);
                let listed = self.listed(element, id);
                self.expect(listed, first, args[0], MISFIT);
                self.types.list(element)
            }
            Operation::Append => {
                let (first, second) = (typ(0), typ(1));
                let into = self.element_type(first, args[0], line);
                let from = self.element_type(second, args[1], line);
                self.expect_a_part(into, from, args[1]);
                let list = self.types.list(into);
                self.same_type(first, id, Some(list))
            }
            Operation::Filter => {
                let (first, delegate) = (typ(0), typ(1));
                let element = self.element_type(first, args[0], line);
                self.takes_and_gives(&[element], BOOL, delegate, args[1]);
                self.same_type(first, id, None)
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
                            among: Rc::default(),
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
        let collection = self.typ(over);
        self.followers.push((collection, vec![out]));
        self.soon(Later::Aggregate {
            of,
            collection,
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
            // Nothing says whether it lies on the GPU.
            return self.becomes(ANY, out, node);
        }
        let is_a_pool = self.types.name(collection) == Some(Name::Pool);
        let side = is_a_pool.then(|| self.pool_on_the_gpu(over));
        if side == Some(None) {
            // It is one of the two, and a hole says which.
            if self.may_run_over_one_on_the_gpu(over) {
                self.leave_open_at(node, OPEN_SIDE);
            }
            return self.holes.push(out);
        }
        let on_the_gpu = self.types.has_sides(collection) || side == Some(Some(true));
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
        on_the_gpu: Option<bool>,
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
                // The type may still come (HOLE-05), and a name whose fault is reported elsewhere says nothing (FIND-12); a call is
                // none, whatever its head is.
                if !self.tree.is_blank(written) && !self.is_a_name_like_a_hole(written) {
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
    /// a finding of its own in a record (GPU-33), on the CPU a few more (COLL-73), in an `Option` or a `Result` too. Where
    /// it may lie on either, only what neither holds is wrong (FIND-02): a value on the GPU counts there as the one in it.
    pub(super) fn fixed_size(&mut self, of: Type, node: usize, on_the_gpu: Option<bool>) {
        let is_held = match on_the_gpu {
            // A `T` that is an `Id` itself has no other finding (GPU-84).
            Some(true) => {
                self.types.name(of) != Some(Name::Id) && self.is_held(Holder::PoolOnTheGpu, of)
            }
            Some(false) => self.is_held_here(of),
            None => {
                let texel = self.types.texel_view(of);
                self.is_held_here(of) || self.is_held_here(texel)
            }
        };
        if !is_held {
            let (line, _) = self.blamed(node, MISFIT);
            self.report(MISFIT, line);
        }
    }

    /// Whether a pool on the CPU holds it.
    fn is_held_here(&mut self, of: Type) -> bool {
        let held = self.types.behind_what_is_pooled(of);
        held.into_iter().all(|of| self.is_held(Holder::Pool, of))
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
            let number = match self.types.name(of) {
                Some(Name::Defined(number)) => number,
                // A record with an `Int` as its number (SCORE-03).
                Some(Name::Clip) => {
                    todo.push(INT);
                    todo.extend(self.types.args(of));
                    continue;
                }
                _ => continue,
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
}
