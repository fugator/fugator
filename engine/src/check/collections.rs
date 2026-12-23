//! Lists, pools and the operations over collections (`64-collections`): the elements of a list have
//! one type (COLL-05), a collection where an element is expected is `E-TYP-06` (COLL-03), an element
//! where a collection is expected is `E-TYP-07` (COLL-27, COLL-61), a function is no element
//! (FN-27), and what each operation takes and gives.
//!
//! The reason to stop here is [`COLLECTION_FINDINGS`]: what no rule says about them, such as which
//! of the two codes it is where neither of the two values is the one that is expected.

use std::collections::{HashMap, HashSet};

use super::interface::Fresh;
use super::later::{Later, TEXELS};
use super::types::{Number, ShapeKind, Type};
use super::unknown::BESIDE_UNKNOWN;
use super::{
    CODE_OF_A_FINDING, Checker, Given, LINE_OF_A_FINDING, NUMBER_OF_FINDINGS, Node, UNSEEN, within,
};
use crate::Finding;
use crate::collection::Operation;
use crate::scope::{
    self, COLLECTION_FINDINGS, Declared, Dimensions, FN_FINDINGS, GPU_BODIES, Kinds, Parts,
    RASTER_TYPES, Role,
};

/// The reason to stop where a collection can be a `Seq`, and where that counts.
const MAY_BE_A_SEQ: &str = "NR-89";

/// A type on one side of a place where two types meet, and what the checker knows of it.
#[derive(Clone, Copy)]
pub(super) struct Side {
    of: Type,
    /// It has its type of number by itself.
    by_itself: bool,
    /// A rule says that this type is the one expected there, and it does not come from a name.
    expected: bool,
    /// It comes from a name.
    named: bool,
    /// It comes through a call of the value of a name, or through an operation that calls one.
    applied: bool,
}

impl Side {
    /// The type that a signature names, where its type variables may stand for one that comes from
    /// an argument.
    pub(super) fn wanted(of: Type, node: Node) -> Side {
        Side {
            by_itself: !matches!(of, Type::Number(_)) || node.anchor.is_some(),
            ..Side::of(of, node)
        }
    }

    /// The type of this expression.
    pub(super) fn of(of: Type, node: Node) -> Side {
        Side {
            of,
            by_itself: node.anchor.is_some(),
            expected: !(node.named || node.applied),
            named: node.named || node.applied,
            applied: node.applied,
        }
    }

    /// The type of an expression where no rule says that it is the one expected.
    pub(super) fn unordered(self) -> Side {
        Side {
            expected: false,
            ..self
        }
    }
}

impl Checker<'_, '_> {
    /// The code of a value of the type `got` where the type `wanted` is expected.
    pub(super) fn misfit_code(&mut self, wanted: Type, got: Type) -> &'static str {
        let (wanted, got) = (self.types.now(wanted), self.types.now(got));
        match (
            self.types.is_collection(wanted),
            self.types.is_collection(got),
        ) {
            (false, true) => "E-TYP-06",
            (true, false) => "E-TYP-07",
            _ => "E-TYP-09",
        }
    }

    /// A value of one type where another is expected: whether the two become one. Where they do
    /// not, that is a finding, with the code of the two types as they stand there.
    pub(super) fn meet(&mut self, line: u32, wanted: Side, got: Side) -> bool {
        let (a, b) = self.types.peeled(wanted.of, got.of);
        if let (Type::Number(g), Type::Number(h)) = (a, b) {
            return self.join(line, g, h, wanted.by_itself && got.by_itself);
        }
        let Some((x, y)) = self.clash(a, b) else {
            return true;
        };
        let code = self.misfit_code(wanted.of, got.of);
        self.fault_on(&[x, y], code, line);
        // What the call of a value gives has its type only after this in the model, which then does
        // not say that one of the two is a collection (COLL-03).
        if code != "E-TYP-09" && (!wanted.expected || got.applied) {
            self.unstated(COLLECTION_FINDINGS);
        }
        // Where a name gives an element its type, the model gives the finding at the name, with
        // the code of what stands there.
        if code == "E-TYP-09"
            && self.types.is_collection(x) != self.types.is_collection(y)
            && (wanted.named || got.named)
        {
            self.unstated(COLLECTION_FINDINGS);
        }
        // Where a call gives the elements their type, the model does not always see that they
        // differ.
        if code == "E-TYP-09"
            && self.types.is_collection(wanted.of)
            && (wanted.applied || got.applied)
        {
            self.unstated(COLLECTION_FINDINGS);
        }
        self.beside_a_unit(x, y);
        self.inside(a, b, (x, y), wanted.by_itself && got.by_itself);
        // Whether an empty list beside the finding needs a type of its own, no rule says.
        self.types.spoil(a);
        self.types.spoil(b);
        false
    }

    /// Where two types differ and one is `Unit`: a value that nothing else gives a type has that one
    /// by where it stands (LET-12), and whether it is there that it has the wrong type or here, no
    /// rule says.
    pub(super) fn beside_a_unit(&mut self, a: Type, b: Type) {
        if !self.units.is_empty() && [a, b].contains(&Type::Unit) {
            self.unstated(CODE_OF_A_FINDING);
        }
    }

    /// Where two types differ in a part of them: whether that has the code of the whole, no rule
    /// says where one of the parts is a collection and the other is none, and whether it is one of
    /// two uses of a name, none where two numbers differ.
    pub(super) fn inside(&mut self, a: Type, b: Type, parts: (Type, Type), by_itself: bool) {
        if parts == (a, b) {
            return;
        }
        if self.types.is_collection(parts.0) != self.types.is_collection(parts.1) {
            self.unstated(COLLECTION_FINDINGS);
        }
        if matches!(parts, (Type::Number(_), Type::Number(_))) && !by_itself {
            self.unstated(NUMBER_OF_FINDINGS);
        }
    }

    /// An expression where a rule names the type: whether it has it.
    fn takes(&mut self, line: u32, wanted: Type, of: Node) -> bool {
        let of_a_number = match wanted {
            Type::Number(group) => self.numbers.kind(group).or(Some(Number::Int)),
            _ => Some(Number::Int),
        };
        let wanted = Node {
            given: Given::Typed(wanted),
            anchor: of_a_number,
            ..UNSEEN
        };
        self.takes_as(line, wanted, of)
    }

    /// An expression that says how many elements or steps there are: an `Int`. One on the GPU has its
    /// finding (GPU-27).
    fn takes_a_count(&mut self, line: u32, int: Type, count: usize, of: Node) {
        let on_the_gpu = self.scoped.shown_on_the_gpu(count).is_some();
        if !(on_the_gpu && self.scoped.is_on_top(count)) {
            self.takes(line, int, of);
            return;
        }
        // The model has the type of what an `any` or an `all` gives from its signature although it lies
        // on the GPU, and finds that it is no `Int` as well; no rule says so.
        let of = of.given.any_type().map(|of| self.types.now(of));
        let texel = of.and_then(|of| self.types.as_raster(of));
        let texel = texel.map(|(_, texel)| self.types.now(texel));
        if texel == Some(Type::Bool) && self.gives_a_type {
            self.unstated(RASTER_TYPES);
        }
    }

    /// An expression where another says which type is expected: whether it has it.
    fn takes_as(&mut self, line: u32, wanted: Node, of: Node) -> bool {
        match (self.now(wanted.given), self.now(of.given)) {
            (Given::Typed(t), Given::Typed(u)) => {
                self.meet(line, Side::of(t, wanted), Side::of(u, of))
            }
            (t, u) => {
                self.passed_over = true;
                self.meet_flawed(t, u);
                if !self.alike(t.any_type(), u.any_type()) {
                    self.unstated(NUMBER_OF_FINDINGS);
                }
                false
            }
        }
    }

    /// What holds of a form because it holds of these parts of it.
    pub(super) fn over(&mut self, parts: &[usize]) -> Node {
        let mut node = UNSEEN;
        for &k in parts {
            let part = self.known[k];
            node.take(part);
            node.chained |= part.deep;
            if part.tainted {
                self.unstated(NUMBER_OF_FINDINGS);
            }
        }
        node
    }

    /// Takes over what holds of the type of this part, as the form has its type from there.
    pub(super) fn typed_as(node: &mut Node, part: Node) {
        node.anchor = node.anchor.or(part.anchor);
        node.pointed |= part.pointed;
        node.named |= part.named;
        node.applied |= part.applied;
        node.chosen = node.named;
    }

    /// Whether these parts and the names in them stand in this line.
    fn in_the_line(&self, line: u32, parts: &[usize], node: Node) -> bool {
        parts.iter().all(|&k| self.line(k) == line) && within(node.names, line)
    }

    /// A list that is written out (COLL-05).
    pub(super) fn check_list(&mut self, id: usize, items: &[usize]) -> Node {
        let line = self.line(id);
        let before = (self.faults.len(), self.torn.len());
        let mut node = self.over(items);
        let element = self.types.var(line);
        self.empty |= items.is_empty();
        let mut typed = true;
        let mut functions = false;
        // What the elements so far say of the type, and the types of those with a finding.
        let (mut so_far, mut others) = (UNSEEN, Vec::new());
        for &k in items {
            let item = self.known[k];
            if let Given::Typed(of) = self.now(item.given) {
                functions |= self.types.is_function(of);
                // Which of two elements has the type that is expected, no rule says.
                let wanted = Side::of(element, so_far).unordered();
                let at = self.line(k);
                let fits = self.meet(at, wanted, Side::of(of, item));
                // Whether the elements behind one without a type are still compared, no rule says.
                if !fits && !others.is_empty() {
                    self.unstated(NUMBER_OF_FINDINGS);
                }
                typed &= fits;
            } else {
                typed = false;
                self.passed_over = true;
                others.push(item.given.any_type());
                if item.given.any_type().is_none() {
                    self.types.give_up(element);
                }
            }
            Self::typed_as(&mut so_far, item);
            if k != items[0] {
                self.beside(items[0], k, false);
            }
        }
        // What an element with a finding would say of the type beside an unknown one, no rule says.
        if !others.is_empty() && self.met_unknown(element) {
            self.unstated(NUMBER_OF_FINDINGS);
        }
        for &other in &others {
            if !self.alike(Some(element), other) || !self.alike(others[0], other) {
                self.unstated(NUMBER_OF_FINDINGS);
            } else if let Some(other) = other {
                // What the list is compared with later is compared with this one, too.
                self.unify(element, other);
            }
        }
        Self::typed_as(&mut node, so_far);
        node.chosen = false;
        // Whether a function in the list is a finding (FN-27) beside another one, no rule says.
        if functions && !typed {
            self.unstated(NUMBER_OF_FINDINGS);
        }
        let element = self.type_of_parts(items, element);
        let list = self.types.collection(ShapeKind::List, element);
        if (self.faults.len(), self.torn.len()) != before {
            // Which of the elements an unknown one says nothing of any more, no rule says.
            if items.iter().any(|&k| self.is_unknown(k)) {
                self.unstated(BESIDE_UNKNOWN);
            }
            self.types.spoil(element);
            if !self.in_the_line(line, items, node) {
                self.unstated(LINE_OF_A_FINDING);
            }
        }
        node.given = match typed {
            true => Given::Typed(list),
            false => Given::Spoiled(Some(list)),
        };
        if typed {
            self.no_function(node.given, node.named, "E-FUNKTION-02", line);
        }
        node
    }

    /// The empty list of a type that is written (COLL-60).
    pub(super) fn check_empty(&mut self, declared: &Declared) -> Node {
        let element = self.of_signature(declared, &Fresh::default());
        let innermost = self.types.innermost(element);
        let anchor = match innermost {
            Type::Number(group) => self.numbers.kind(group),
            _ => None,
        };
        Node {
            given: Given::Typed(self.types.collection(ShapeKind::List, element)),
            anchor,
            pointed: anchor == Some(Number::Float),
            ..UNSEEN
        }
    }

    /// A pool of a type that is written (COLL-14, COLL-15).
    pub(super) fn check_pool(
        &mut self,
        id: usize,
        of: &Declared,
        capacity: Option<usize>,
        init: Option<usize>,
    ) -> Node {
        let line = self.line(id);
        if capacity.is_none() {
            self.found("E-AUFRUF-01", line);
        }
        let before = (self.faults.len(), self.torn.len());
        let parts: Vec<usize> = init.into_iter().chain(capacity).collect();
        let node = self.over(&parts);
        let element = self.of_signature(of, &Fresh::default());
        self.later.push(Later::Fixed { of: element, line });
        let int = Type::Number(self.numbers.group(Some(Number::Int)));
        if let Some(capacity) = capacity {
            self.takes(line, int, self.known[capacity]);
        }
        if let Some(init) = init {
            let place = Given::Typed(int);
            self.delegate(id, &[place], Given::Typed(element), init, &[]);
        }
        let innermost = self.types.innermost(element);
        let anchor = match innermost {
            Type::Number(group) => self.numbers.kind(group),
            _ => None,
        };
        let has_type = |&k: &usize| matches!(self.known[k].given, Given::Typed(_));
        let sound = (self.faults.len(), self.torn.len()) == before && parts.iter().all(has_type);
        let pool = self.types.collection(ShapeKind::Pool, element);
        let node = Node {
            given: match sound {
                true => Given::Typed(pool),
                false => Given::Spoiled(Some(pool)),
            },
            anchor,
            pointed: anchor == Some(Number::Float),
            ..node
        };
        match sound {
            true if capacity.is_none() => self.one_line(node, line, &parts),
            true => node,
            false => self.with_a_finding(node, line, &parts),
        }
    }

    /// What the elements of this expression are, a collection. It waits where the type of the
    /// expression is not known yet.
    fn element(&mut self, line: u32, of: Node) -> Node {
        self.element_of(line, line, of)
    }

    /// The same, for a name in the line `named`.
    pub(super) fn element_of(&mut self, line: u32, named: u32, of: Node) -> Node {
        let given = match self.now(of.given) {
            Given::Typed(collection @ Type::Var(_)) => {
                let element = self.types.var(named);
                self.later.push(Later::Element {
                    collection,
                    element,
                    line,
                });
                Given::Typed(element)
            }
            Given::Typed(Type::Unknown) => Given::Typed(Type::Unknown),
            Given::Typed(t) => match self.types.as_collection(t) {
                Some((_, element)) => Given::Typed(element),
                None => {
                    self.over_a_raster(t);
                    self.fault_on(&[t], "E-TYP-07", line);
                    self.apart += 1;
                    Given::Spoiled(None)
                }
            },
            given => {
                self.passed_over = true;
                let of = given.any_type().filter(|t| !matches!(t, Type::Var(_)));
                let element = of.map(|t| self.types.as_collection(t));
                if element == Some(None) {
                    self.unstated(NUMBER_OF_FINDINGS);
                }
                Given::Spoiled(element.flatten().map(|(_, element)| element))
            }
        };
        Node { given, ..of }
    }

    /// The function `k` that an operation calls: whether it takes values of these types and gives
    /// one of this.
    fn delegate(&mut self, id: usize, params: &[Given], result: Given, k: usize, others: &[Node]) {
        let line = self.line(id);
        let of = self.known[k];
        // Whether a function with a finding in another line has one here, too, no rule says.
        if of.flawed && self.breaks.last() != Some(&0) {
            self.unstated(LINE_OF_A_FINDING);
        }
        let Given::Typed(got) = self.now(of.given) else {
            self.passed_over = true;
            let function = of.given.any_type().is_none_or(|t| {
                let t = self.types.now(t);
                matches!(t, Type::Var(_)) || self.types.is_function(t)
            });
            if !function {
                self.unstated(NUMBER_OF_FINDINGS);
            }
            return;
        };
        let mut got = got;
        if !self.scoped.is_on_top(id) {
            let number = self.gives_a_texel(got, result);
            if number != got {
                self.texel_loops.push(id);
            }
            got = number;
        }
        self.delegate_flawed(params, result, got);
        let mut missing = Vec::new();
        let mut likely = Vec::new();
        let mut parts = Vec::new();
        for given in params.iter().copied().chain([result]) {
            likely.push(given.any_type().unwrap_or_else(|| self.types.var(line)));
            parts.push(match given {
                Given::Typed(t) => t,
                _ => {
                    missing.push(self.types.var(line));
                    missing[missing.len() - 1]
                }
            });
        }
        let function = self.types.is_function(got);
        // Whether a form with branches or a context that gives something else is a finding of its own
        // too, where a function is expected of it (FN-29), no rule says.
        let mut last = k;
        while let Role::Body { body, .. } = &self.scoped.roles[last] {
            last = *body.last().expect("a body has an expression");
        }
        let is_form = matches!(
            self.scoped.roles[last],
            Role::If { .. }
                | Role::Match { .. }
                | Role::Fade { .. }
                | Role::EveryWhen { .. }
                | Role::ResetWhen { .. }
        );
        if is_form && !function {
            self.unstated(NUMBER_OF_FINDINGS);
        }
        if !missing.is_empty() && function {
            // Beside another finding, whether that of a function is one that follows from it, no
            // rule says.
            let (result, params) = likely.split_last().expect("it has a result");
            // Nor whether what the function does with a parameter that takes its type from there, or
            // what it gives, is one more.
            let of = self.types.as_function(got);
            let of = of.map(|(taken, gives)| taken.iter().copied().chain([gives]).collect());
            let of: Vec<Type> = of.unwrap_or_default();
            for (taken, given) in of.into_iter().zip(params.iter().chain([result])) {
                let given = self.types.now(*given);
                if !matches!(given, Type::Var(_) | Type::Number(_)) && self.is_waited_for(taken) {
                    self.unstated(NUMBER_OF_FINDINGS);
                }
            }
            let wanted = self.types.function(params, *result);
            let mut made = HashMap::new();
            let wanted = self.types.copy(&mut self.numbers, wanted, &mut made);
            let got = self.types.copy(&mut self.numbers, got, &mut made);
            if !self.unify(wanted, got) {
                self.unstated(NUMBER_OF_FINDINGS);
            }
        }
        let (result, params) = parts.split_last().expect("it has a result");
        let wanted = self.types.function(params, *result);
        let Some((x, y)) = self.clash(wanted, got) else {
            for t in missing {
                self.types.give_up(t);
            }
            return;
        };
        let code = self.misfit_code(wanted, got);
        self.fault_on(&[x, y], code, line);
        self.beside_a_unit(x, y);
        // Whether a collection beside an element, as what the function takes or gives, has the code
        // of the two (COLL-03) or that of the functions, no rule says.
        if function && self.types.is_collection(x) != self.types.is_collection(y) {
            self.unstated(COLLECTION_FINDINGS);
        }
        // Nor where more than one of its types differ, of which one has another code; and what the
        // function does with a function that it does not expect can have a finding of its own.
        if let (Some((wanted, wants)), Some((got, gives))) =
            (self.types.as_function(wanted), self.types.as_function(got))
            && wanted.len() == got.len()
        {
            let (wanted, got) = (wanted.to_vec(), got.to_vec());
            let pairs = wanted.into_iter().zip(got).chain([(wants, gives)]);
            for (wanted, got) in pairs {
                let Some((x, y)) = self.clash(wanted, got) else {
                    continue;
                };
                if self.types.is_collection(x) != self.types.is_collection(y) {
                    self.unstated(COLLECTION_FINDINGS);
                }
                if self.types.is_function(x) || self.types.is_function(y) {
                    self.unstated(NUMBER_OF_FINDINGS);
                }
            }
        }
        // Whether a function that it gives where none is expected is also a finding of the form that
        // stands there (FN-29), no rule says.
        let gives = self.types.as_function(got).map(|(_, result)| result);
        if gives.is_some_and(|result| self.types.is_function(result)) {
            self.unstated(NUMBER_OF_FINDINGS);
        }
        if function {
            // Two numbers of two types: where one of them is that of a name, two uses of it may
            // need two types (TYPE-03).
            let loose = |other: &Node| other.anchor.is_none() && other.names.is_some();
            let by_themselves = !others.iter().any(loose) && of.outer >= id;
            self.inside(wanted, got, (x, y), by_themselves);
            // As at an argument of a call of a `defop`.
            if self.functions.used_again(self.scoped, k) {
                self.unstated(FN_FINDINGS);
            }
            if matches!(self.scoped.roles[k], Role::Fn { .. }) {
                if self.functions.holds_a_prev(self.scoped, k) || self.holds_a_unit(k) {
                    self.unstated(CODE_OF_A_FINDING);
                }
                if of.outer < k {
                    self.unstated(FN_FINDINGS);
                }
            }
        }
        if of.flawed {
            self.unstated(NUMBER_OF_FINDINGS);
        }
        self.types.spoil(wanted);
        self.types.spoil(got);
    }

    /// A call of an operation over collections (COLL-01).
    pub(super) fn check_operation(
        &mut self,
        id: usize,
        of: Operation,
        args: &[usize],
        options: &[(usize, usize)],
    ) -> Node {
        let line = self.line(id);
        let before = (self.faults.len(), self.torn.len(), self.findings.len());
        let mut parts = args.to_vec();
        parts.extend(options.iter().map(|&(_, value)| value));
        if of.is_aggregate()
            && let Some(node) = self.check_aggregate(id, of, args, options)
        {
            return node;
        }
        let mut node = self.over(&parts);
        let given = |word: &&'static str| {
            let of_the_word = |&&(k, _): &&(usize, usize)| self.tree.leaf(k) == Some(*word);
            options.iter().find(of_the_word).map(|&(_, value)| value)
        };
        let given: Vec<Option<usize>> = of.options().iter().map(given).collect();
        let option = given.first().copied().flatten();
        let unknown = options.len() > given.iter().flatten().count();
        if of == Operation::Sum {
            self.sum_or_else(args, options);
        }
        let extra = of.is_aggregate() && args.len() == 2;
        if extra && self.with_a_delegate(line, args, unknown) {
            // It may be nothing it goes over all the same (COLL-49).
            if option.is_none() && of.needs_else() {
                self.found("E-SAMMLUNG-01", line);
            }
            node.given = Given::Spoiled(None);
            return self.one_line(node, line, &parts);
        }
        let missing = of.needs_all() && given.contains(&None);
        let fits = args.len() == of.takes() && !unknown && !missing;
        if !fits && !extra {
            self.fault("E-AUFRUF-01", line);
        }
        // What the option is missing for: a value over an empty collection (COLL-49), an end
        // (COLL-42).
        if option.is_none() && of == Operation::IterateUntil {
            self.found("E-SCHLEIFE-01", line);
        }
        if option.is_none()
            && of.needs_else()
            && let Some(&collection) = args.first()
        {
            match self.now(self.known[collection].given) {
                Given::Typed(of) => self.later.push(Later::Else {
                    of,
                    shown: false,
                    line,
                }),
                _ => self.unstated(COLLECTION_FINDINGS),
            }
        }
        let faults = self.faults.len();
        let mut gives = self.operation(id, of, args, &given, &mut node);
        // Over a pool on the GPU its value lies there, too (GPU-61, RASTER-33).
        if of.is_aggregate() && self.is_a_pool_of_the_gpu(args.first().copied()) {
            gives = gives.map(|of| self.types.raster(Dimensions::Zero, of));
            self.gives_a_type |= !self.scoped.main(self.tree).contains(&id);
        }
        // What `filter` gives, it goes over; the others here have a type of their own.
        let own = matches!(
            of,
            Operation::Range
                | Operation::Bounded
                | Operation::Filter
                | Operation::Count
                | Operation::Any
                | Operation::All
        );
        // Whether an argument of the wrong type is a finding beside the wrong number of them, no
        // rule says.
        if !fits {
            if self.faults.len() > faults || self.torn.len() > before.1 {
                self.unstated(NUMBER_OF_FINDINGS);
            }
            // Nor what is found on an argument that has no place.
            if parts.iter().any(|&k| self.known[k].flawed) {
                self.unstated(NUMBER_OF_FINDINGS);
            }
            // Nor whether a function where the value to start with stands is what the call gives.
            let first = args.first().and_then(|&k| self.known[k].given.any_type());
            if first.is_some_and(|of| self.types.is_function(of)) {
                self.unstated(NUMBER_OF_FINDINGS);
            }
        }
        let has_type = |&k: &usize| matches!(self.known[k].given, Given::Typed(_));
        let sound = fits
            && self.scoped.half_read != Some(id)
            && (self.faults.len(), self.torn.len()) == (before.0, before.1)
            && parts.iter().all(has_type);
        node.given = match gives {
            Some(t) if sound && own => Given::Typed(t),
            Some(t) if sound => Given::Typed(self.type_of_parts(&parts, t)),
            t => Given::Spoiled(t),
        };
        let after = (self.faults.len(), self.torn.len(), self.findings.len());
        if after != before {
            return self.with_a_finding(node, line, &parts);
        }
        node
    }

    /// Whether this is a pool that lies on the GPU, by its type or, where that comes later, by the
    /// text.
    fn is_a_pool_of_the_gpu(&mut self, over: Option<usize>) -> bool {
        over.is_some_and(|over| {
            let shown = self.scoped.kinds.get(over).and_then(|of| of.if_any());
            match self.known[over].given.any_type() {
                Some(of) if matches!(self.types.now(of), Type::Var(_)) => {
                    shown == Some(Kinds::GPU_POOL)
                }
                _ => self.is_a_pool(over) && self.lies_on_the_gpu(over) == Some(true),
            }
        })
    }

    /// Stops at a `sum` with an `:else` that it does not take and whose value is no number: whether
    /// that it does not fit the elements is a finding too, no rule says.
    fn sum_or_else(&mut self, args: &[usize], options: &[(usize, usize)]) {
        for &(word, value) in options {
            if self.leaf(word) == Some(":else")
                && !args.is_empty()
                && !matches!(
                    self.now(self.known[value].given),
                    Given::Typed(Type::Number(_))
                )
            {
                self.unstated(NUMBER_OF_FINDINGS);
            }
        }
    }

    /// An operation over these arguments and options that has a finding.
    fn with_a_finding(&mut self, node: Node, line: u32, parts: &[usize]) -> Node {
        // What the call of a value gives has its type only after the elements were looked at in
        // the model, which then says nothing where they do not fit.
        let by_a_call = |&k: &usize| match self.scoped.roles[k] {
            // A cell has its type from its start value.
            Role::Prev {
                start: Some(start), ..
            } => self.known[start].applied,
            _ => self.known[k].applied,
        };
        if parts.iter().take(2).any(by_a_call) {
            self.unstated(COLLECTION_FINDINGS);
        }
        for &k in parts {
            if let Some(t) = self.known[k].given.any_type() {
                self.types.spoil(t);
            }
        }
        self.one_line(node, line, parts)
    }

    /// In which line a finding stands where the call spans several, no rule says.
    pub(super) fn one_line(&mut self, node: Node, line: u32, parts: &[usize]) -> Node {
        if !self.in_the_line(line, parts, node) {
            self.unstated(LINE_OF_A_FINDING);
        }
        node
    }

    pub(super) fn found(&mut self, code: &str, line: u32) {
        self.findings.push(Finding {
            code: code.to_string(),
            line,
        });
    }

    /// An aggregate with something after its collection: a function is `E-SAMMLUNG-07` (COLL-46,
    /// COLL-47), anything else one argument too many (DEFOP-34). Whether it is a `fn` that is
    /// written there; the model reads neither argument then.
    pub(super) fn with_a_delegate(&mut self, line: u32, args: &[usize], unknown: bool) -> bool {
        let last = args[1];
        if matches!(self.scoped.roles[last], Role::Fn { .. }) {
            // Beside a finding in one of them, or an option it does not take, no rule says what is
            // found. And a finding there may still come, or a function from outside have its type
            // only from there, unless all of it is plain.
            let flawed = args.iter().any(|&k| self.known[k].flawed);
            let plain = (args[0]..self.scoped.ends[last]).all(|k| self.plain(k) || k == last);
            if unknown || flawed || !plain {
                self.unstated(COLLECTION_FINDINGS);
            }
            self.fault("E-SAMMLUNG-07", line);
            for &k in args {
                match &self.scoped.roles[k] {
                    // The name has its type where it is bound.
                    Role::Name(_) => continue,
                    Role::List(items) if items.is_empty() => {}
                    // Such a list in it may be one whose type nothing fixes, or may fix that of a
                    // name from outside.
                    _ if self.empty => self.unstated(NUMBER_OF_FINDINGS),
                    _ => {}
                }
                if let Some(t) = self.known[k].given.any_type() {
                    self.types.give_up(t);
                }
            }
            return true;
        }
        match self.now(self.known[last].given) {
            Given::Typed(of) => self.later.push(Later::Delegate { of, line }),
            _ => self.unstated(NUMBER_OF_FINDINGS),
        }
        false
    }

    /// Whether nothing is found at this node but by the types of what stands in it, which are known.
    fn plain(&mut self, id: usize) -> bool {
        match self.scoped.roles[id] {
            Role::Other
            | Role::Literal
            | Role::Arg
            | Role::Operator(_)
            | Role::If { .. }
            | Role::List(_)
            | Role::Empty(_) => true,
            Role::Pool { capacity, init, .. } => capacity.is_some() && init.is_none(),
            Role::Name(_) => {
                let of = self.known[id].given.any_type();
                !of.is_some_and(|t| self.types.has_function(t))
            }
            _ => false,
        }
    }

    /// The types an operation takes, and the one it gives, or would give where an argument has a
    /// finding. An argument may be missing: what is there gives it the same type then.
    fn operation(
        &mut self,
        id: usize,
        of: Operation,
        args: &[usize],
        options: &[Option<usize>],
        node: &mut Node,
    ) -> Option<Type> {
        let line = self.line(id);
        let arg = |checker: &Self, k: usize| args.get(k).map(|&k| checker.known[k]);
        let (a, b, c) = (arg(self, 0), arg(self, 1), arg(self, 2));
        let option_at = options.first().copied().flatten();
        let option = option_at.map(|k| self.known[k]);
        let int = Type::Number(self.numbers.group(Some(Number::Int)));
        match of {
            Operation::Range => {
                let option = option_at.zip(option);
                for (k, of) in args.first().copied().zip(a).into_iter().chain(option) {
                    self.takes_a_count(line, int, k, of);
                }
                node.anchor = Some(Number::Int);
                Some(self.types.collection(ShapeKind::List, int))
            }
            Operation::Bounded => {
                if let Some(b) = b {
                    self.takes_a_count(line, int, args[1], b);
                }
                let a = a?;
                Self::typed_as(node, a);
                let element = self.types.var(line);
                let list = self.types.collection(ShapeKind::List, element);
                if !self.takes(line, list, a) {
                    self.types.give_up(element);
                }
                a.given.any_type()
            }
            Operation::Append => {
                let a = a?;
                Self::typed_as(node, a);
                let x = self.element(line, a);
                if let Some(b) = b {
                    Self::typed_as(node, b);
                    let y = self.element(line, b);
                    self.takes_as(line, x, y);
                }
                a.given.any_type()
            }
            Operation::Filter => {
                let a = a?;
                Self::typed_as(node, a);
                let element = self.element(line, a).given;
                if b.is_some() {
                    self.delegate(id, &[element], Given::Typed(Type::Bool), args[1], &[a]);
                }
                a.given.any_type()
            }
            Operation::Retain => {
                let Some(a) = a else {
                    // Whether its value has a type without a list, no rule says.
                    self.unstated(NUMBER_OF_FINDINGS);
                    return None;
                };
                Self::typed_as(node, a);
                // A pool is no list, and what has no type yet is one (FADE-42).
                let no_list = match self.now(a.given) {
                    Given::Typed(t) => match self.types.as_collection(t) {
                        Some((ShapeKind::Pool, _)) => true,
                        _ => matches!(t, Type::Var(_)),
                    },
                    _ => false,
                };
                if no_list {
                    let element = self.types.var(line);
                    let list = self.types.collection(ShapeKind::List, element);
                    if !self.takes(line, list, a) {
                        self.types.give_up(element);
                    }
                }
                let element = self.element(line, a).given;
                if let Some(Some(key)) = options.first() {
                    let of = self.types.var(line);
                    self.delegate(id, &[element], Given::Typed(of), *key, &[a]);
                    // FN-27, FADE-48.
                    let given = Given::Typed(of);
                    self.no_function(given, a.named, "E-FUNKTION-03", line);
                    self.later.push(Later::Key { of, line });
                }
                if let Some(Some(time)) = options.get(1) {
                    let float = Type::Number(self.numbers.group(Some(Number::Float)));
                    self.takes(self.line(*time), float, self.known[*time]);
                }
                self.no_function(element, a.named, "E-FUNKTION-03", line);
                let element = element.any_type()?;
                Some(self.types.retained(element))
            }
            Operation::Fold => {
                let a = self.brought(a?);
                Self::typed_as(node, a);
                let start = a.given.any_type();
                let Some(b) = b else {
                    return start;
                };
                node.named |= b.named;
                // What it gives has its type through the call of its function.
                node.applied |= a.named || b.applied || self.is_open(a);
                let element = self.element(line, b).given;
                if c.is_none() {
                    return start;
                }
                self.delegate(id, &[a.given, element], a.given, args[2], &[a, b]);
                node.anchor = self.kind_of(start);
                start
            }
            Operation::Iterate | Operation::IterateAll | Operation::IterateUntil => {
                let a = self.brought(a?);
                Self::typed_as(node, a);
                node.applied |= a.named || self.is_open(a);
                let index = Given::Typed(int);
                let alone = a.given.any_type().map(|start| match of {
                    Operation::IterateAll => self.types.collection(ShapeKind::List, start),
                    _ => start,
                });
                let complete = c.is_some();
                if of == Operation::IterateUntil {
                    if b.is_some() {
                        self.delegate(id, &[a.given, index], a.given, args[1], &[a]);
                    }
                    if complete {
                        let state = match a.given {
                            Given::Typed(of) => Given::Typed(self.type_of_parts(&args[..2], of)),
                            given => given,
                        };
                        let ends = self.ends_with(args[2]);
                        self.delegate(id, &[state], ends, args[2], &[a]);
                    }
                } else {
                    if let Some(b) = b {
                        self.takes_a_count(line, int, args[1], b);
                    }
                    if complete {
                        self.delegate(id, &[a.given, index], a.given, args[2], &[a]);
                    }
                }
                if let Some((k, option)) = option_at.zip(option) {
                    self.takes_a_count(line, int, k, option);
                }
                if !complete {
                    return alone;
                }
                let start = a.given.any_type();
                node.anchor = self.kind_of(start);
                let start = start?;
                if of == Operation::IterateAll {
                    self.later.push(Later::Stages { of: start });
                    return Some(self.types.collection(ShapeKind::List, start));
                }
                Some(start)
            }
            Operation::Count => {
                if let Some(a) = a {
                    self.element(line, a);
                }
                node.anchor = Some(Number::Int);
                Some(int)
            }
            Operation::Any | Operation::All => {
                if let Some(a) = a {
                    let element = self.element(line, a);
                    self.takes(line, Type::Bool, element);
                }
                Some(Type::Bool)
            }
            Operation::Sum | Operation::Mean | Operation::MinOf | Operation::MaxOf => {
                let a = a?;
                Self::typed_as(node, a);
                let element = self.element(line, a);
                // Over values on the GPU a sum in a GPU body is one, too.
                if of == Operation::Sum
                    && !self.scoped.is_on_top(id)
                    && let Given::Typed(texel) = self.now(element.given)
                    && let Some((Dimensions::Zero, number)) = self.types.as_raster(texel)
                    && matches!(self.types.now(number), Type::Number(_))
                {
                    return Some(texel);
                }
                let given_up = match element.given.any_type().map(|t| self.types.now(t)) {
                    Some(Type::Var(v)) => self.types.is_given_up(v),
                    _ => false,
                };
                let group = self.numbers.unsettled();
                let number = Type::Number(group);
                let of = element.given.any_type();
                let unknown = of.is_some_and(|of| self.met_unknown(of));
                let fits = self.takes(line, number, element);
                // Which number it is, nothing has to say where the elements may be unknown.
                if !fits || unknown {
                    self.numbers.settle(group);
                }
                if let Some(option) = option {
                    if fits {
                        // Beside a collection without a type, the model expects none here.
                        if !self.takes_as(line, element, option) && given_up {
                            self.unstated(NUMBER_OF_FINDINGS);
                        }
                    } else {
                        // What is expected beside a collection with a finding, no rule says.
                        self.passed_over = true;
                        self.unstated(NUMBER_OF_FINDINGS);
                    }
                    Self::typed_as(node, option);
                }
                // The model takes any number for the elements of what the call of a value gives.
                node.anchor = node.anchor.filter(|_| !a.applied);
                match element.given {
                    // Beside a finding it is some number, whatever the elements are.
                    Given::Spoiled(Some(Type::Unknown)) => Some(number),
                    given => given.any_type().or(Some(number)),
                }
            }
        }
    }

    /// The type that the condition of an `iterate-until` is expected to give: a `Bool`. One on the GPU
    /// has its finding (GPU-27, GPU-47).
    fn ends_with(&mut self, condition: usize) -> Given {
        let last = match &self.scoped.roles[condition] {
            Role::Fn { body, .. } => body.last().copied(),
            _ => None,
        };
        let shown = last.filter(|&last| self.scoped.shown_on_the_gpu(last).is_some());
        let Some(last) = shown.filter(|&last| self.scoped.is_on_top(last)) else {
            return Given::Typed(Type::Bool);
        };
        let given = self.known[last].given;
        // The model may see that it is a number, and find that too.
        let texel = given.any_type().map(|of| {
            let of = self.types.now(of);
            let texel = self.types.as_raster(of).map_or(of, |(_, texel)| texel);
            self.types.now(texel)
        });
        if texel != Some(Type::Bool) {
            self.unstated(RASTER_TYPES);
        }
        given
    }

    /// Whether something else has to fix the type of this expression, or a part of it.
    pub(super) fn is_open(&mut self, of: Node) -> bool {
        let of = of.given.any_type();
        of.is_some_and(|t| self.types.is_open(t))
    }

    /// The type of number that this type has by now.
    fn kind_of(&mut self, of: Option<Type>) -> Option<Number> {
        match self.types.innermost(of?) {
            Type::Number(group) => self.numbers.kind(group),
            _ => None,
        }
    }

    /// What is found by the kind of a collection at the operations, once each `for-each` has its
    /// type.
    pub(super) fn operations_by_kind(&mut self) {
        let scoped = self.scoped;
        // Whether an `append` stands there whose target is a `Seq`, and one where it may be.
        let (mut found, mut open) = (false, false);
        for (id, role) in scoped.roles.iter().enumerate() {
            match role {
                Role::Pool { kind, .. } if kind.on_the_gpu => self.elements_on_the_gpu(id, true),
                Role::ForEach { pairs, .. } if self.is_a_pool_of_the_gpu(Some(pairs[0].1)) => {
                    self.elements_on_the_gpu(id, false);
                }
                _ => {}
            }
            let Role::Operation { of, args, .. } = role else {
                continue;
            };
            if *of == Operation::Append && args.len() > 1 {
                let kinds = self.kinds()[args[0]];
                if kinds.only() == Some(Kinds::SEQ) {
                    found = true;
                    let line = self.line(id);
                    self.found("E-SAMMLUNG-08", line);
                    self.with_a_finding(self.known[id], line, args);
                } else if kinds.holds(Kinds::SEQ) && kinds.holds(Kinds::UNSURE) {
                    self.unstated(COLLECTION_FINDINGS);
                } else if kinds.holds(Kinds::SEQ) || kinds.is_open() && self.has_a_seq() {
                    open = true;
                    let reason = self.may_be_a_seq(args[0]);
                    self.stops_later(reason);
                }
            }
            // GPU-34: the kind that the text shows.
            if *of == Operation::Fold
                && let &[_, over, _] = &args[..]
                && self.kinds()[over].only() == Some(Kinds::GPU_POOL)
            {
                let line = self.line(id);
                self.found("E-GPU-09", line);
            }
            // What an aggregate gives over a pool that its type showed too late, or that may lie on
            // either side, no rule says.
            if of.is_aggregate()
                && let Some(&over) = args.first()
                && let Some(of) = self.known[over].given.any_type()
                && let of = self.types.now(of)
                && let Some((ShapeKind::Pool, _)) = self.types.as_collection(of)
                && self.lies_on_the_gpu(over) != Some(false)
                && !self.known[id]
                    .given
                    .any_type()
                    .is_some_and(|of| self.is_raster(of))
            {
                self.unstated(RASTER_TYPES);
            }
            // Where the text does not show that an aggregate goes over a collection or a raster, the
            // model gives no finding on the function after it.
            if of.is_aggregate()
                && args.len() == 2
                && matches!(scoped.roles[args[1]], Role::Fn { .. })
                && self.kinds()[args[0]].only().is_none()
                && self.scoped.shown_raster(args[0]).is_none()
            {
                self.unstated(COLLECTION_FINDINGS);
            }
        }
        // A `Seq` as the target is `E-SAMMLUNG-08` (COLL-65); whether another that can be one is,
        // the question NR-89 asks. Beside an open one the model does not always find the first.
        if found && open {
            self.unstated(COLLECTION_FINDINGS);
        }
    }

    /// The elements of a pool on the GPU: a field with an `Id` in one that is made here is `E-GPU-08`
    /// (GPU-33), also in a record in a field. An `Id` itself and a `Unit` are no texels, and which code
    /// that has, no rule says (box `texel-types`); nor what holds where a `for-each` gives them.
    fn elements_on_the_gpu(&mut self, id: usize, made: bool) {
        let given = self.known[id].given.any_type();
        let of = given.map(|of| self.types.now(of));
        let Some((ShapeKind::Pool, element)) = of.and_then(|of| self.types.as_collection(of))
        else {
            return;
        };
        let element = self.types.now(element);
        let (mut ids, mut units) = (element == Type::Id, element == Type::Unit);
        let is_one = ids;
        let mut todo: Vec<usize> = match element {
            Type::Defined(of) => vec![of],
            _ => Vec::new(),
        };
        let mut seen: HashSet<usize> = todo.iter().copied().collect();
        while let Some(of) = todo.pop() {
            let Parts::Record(fields) = &self.scoped.types[of].parts else {
                continue;
            };
            for field in fields {
                match field {
                    Declared::Id => ids = true,
                    Declared::Unit => units = true,
                    Declared::Named(of) if seen.insert(*of) => todo.push(*of),
                    _ => {}
                }
            }
        }
        match made {
            true if ids && !is_one => {
                let line = self.line(id);
                self.found("E-GPU-08", line);
            }
            false if ids || units => self.unstated(GPU_BODIES),
            _ => {}
        }
        if units || is_one {
            self.open.get_or_insert(TEXELS);
        }
    }

    /// The reason to stop where this collection may be a `Seq` and that counts. Over what lies on the
    /// GPU that hangs on types that the model does not always know.
    pub(super) fn may_be_a_seq(&mut self, collection: usize) -> &'static str {
        let of = self.known[collection].given.any_type();
        let element = of.map(|of| self.types.innermost(of));
        match element.is_some_and(|of| self.is_raster(of) || self.of_rasters(of)) {
            true => RASTER_TYPES,
            false => MAY_BE_A_SEQ,
        }
    }

    /// Which calls of an aggregate give a `Float`.
    pub(super) fn aggregates(&mut self) {
        let scoped = self.scoped;
        for (id, role) in scoped.roles.iter().enumerate() {
            if let Role::Operation { of, .. } = role
                && of.is_aggregate()
            {
                let of = self.known[id].given.any_type();
                // Over a raster it gives a value on the GPU of the type of its texels.
                let of = of.map(|of| self.types.now(of));
                let of = of.map(|of| self.types.as_raster(of).map_or(of, |(_, texel)| texel));
                self.floats[id] = self.kind_of(of) == Some(Number::Float);
            }
        }
    }

    /// The `sum` that give a `Float` which the model does not always know for one: in a GPU body, or
    /// over what stands in the fields of a place. Over nothing it gives the 0 of an `Int` there (box
    /// `raster-signatures`), and the rules that of a `Float` (COLL-50).
    pub(super) fn sums_on_the_gpu(&mut self) -> HashSet<usize> {
        let scoped = self.scoped;
        let mut sums = Vec::new();
        for (id, role) in scoped.roles.iter().enumerate() {
            if let Role::Operation {
                of: Operation::Sum, ..
            } = role
                && self.floats[id]
            {
                sums.push(id);
            }
        }
        let mut unsure = HashSet::new();
        for body in &scoped.gpu_bodies {
            unsure.extend(scoped.of_those_in(&sums, body.node));
        }
        for id in sums {
            // The type of what a pool holds it knows, wherever the pool lies.
            let Role::Operation { args, .. } = &scoped.roles[id] else {
                continue;
            };
            let over = args.first().and_then(|&k| self.known[k].given.any_type());
            if over.is_some_and(|of| self.is_raster(of) || self.of_rasters(of)) {
                unsure.insert(id);
            }
        }
        unsure
    }

    /// The kinds each expression can have, as far as the text shows them.
    pub(super) fn kinds(&mut self) -> &[Kinds] {
        // The model does not always know the type of what lies on the GPU, nor that of a field of a
        // place.
        let mut on_the_gpu = HashSet::new();
        if self.kinds.is_none() && !self.places.is_empty() {
            for role in &self.scoped.roles {
                if let Role::ForEach { body, .. } = role
                    && let Some(&last) = body.last()
                    && let Some(of) = self.known[last].given.any_type()
                    && (self.is_raster(of) || self.of_rasters(of))
                {
                    on_the_gpu.insert(last);
                }
            }
        }
        let (known, types) = (&self.known, &self.types);
        let has_a_value = |k: usize| match known[k].given {
            _ if on_the_gpu.contains(&k) => None,
            Given::Typed(Type::Unit) => Some(false),
            Given::Typed(Type::Unknown) => None,
            Given::Typed(Type::Var(v)) if types.is_given_up(v) => None,
            Given::Typed(_) => Some(true),
            _ => None,
        };
        self.kinds
            .get_or_insert_with(|| scope::kinds(self.tree, self.scoped, has_a_value))
    }
}
