//! `defop` (`52-defop`): the body and the defaults have the types that the signature names, and so
//! have the arguments of a call (DEFOP-01, DEFOP-30, DEFOP-34, TYPE-05); the bare name is a
//! function (FN-16).

use super::collections::Side;
use super::interface::Fresh;
use super::types::{Number, ShapeKind, Type};
use super::{
    CODE_OF_A_FINDING, Checker, Given, LINE_OF_A_FINDING, NUMBER_OF_FINDINGS, Node, UNSEEN, span,
    within,
};
use crate::scope::{Declared, FN_FINDINGS, RASTER_TYPES, Role};

impl<'t> Checker<'t, '_> {
    /// The bare name of a `defop`: a function of the type that its signature names (FN-16).
    pub(super) fn check_bare(&mut self, id: usize, defop: usize) -> Node {
        let of = &self.scoped.defops[defop];
        let fresh = self.fresh(id, defop);
        let mut params = Vec::new();
        for of in &of.types {
            params.push(self.of_signature(of, &fresh));
        }
        let result = self.of_signature(&of.result, &fresh);
        if self.is_beside_a_reader(id) {
            self.hidden.unseen.insert(id);
        }
        self.ask_at_last(id, defop, fresh, true);
        Node {
            given: Given::Typed(self.types.function(&params, result)),
            ..UNSEEN
        }
    }

    /// The leaf of a parameter of a `defop`.
    pub(super) fn check_param(&mut self, id: usize, declared: &Declared) -> Node {
        let line = self.line(id);
        Node {
            names: Some((line, line)),
            outer: id,
            bare: true,
            ..self.declared(declared)
        }
    }

    /// A call of a `defop`: its arguments have the types of the parameters, its value that of the
    /// result.
    pub(super) fn check_call(&mut self, id: usize, defop: usize, args: &[usize]) -> Node {
        let line = self.line(id);
        let of = &self.scoped.defops[defop];
        // A default is checked at the definition (DEFOP-30).
        let defaulted = |k: usize| self.scoped.is_default(k);
        let given: Vec<Node> = args
            .iter()
            .map(|&k| match defaulted(k) {
                true => Node {
                    flawed: false,
                    tainted: false,
                    names: None,
                    outer: usize::MAX,
                    deep: false,
                    chained: false,
                    ..self.known[k]
                },
                false => self.known[k],
            })
            .collect();
        if given.iter().any(|arg| arg.tainted) {
            self.unstated(NUMBER_OF_FINDINGS);
        }
        let lifted = self.lifted(args);
        if lifted.is_some() {
            // Another operator is not lifted and does not take the raster; with which finding, no rule
            // says (RASTER-31). And where the text does not show the raster, the model does not find
            // what the GPU does not compute (GPU-31, GPU-37, GPU-41).
            let shown = |&k: &usize| self.scoped.shown_on_the_gpu(k).is_some();
            let shown = args.iter().any(shown);
            if !of.takes_texels() || !shown && self.scoped.not_lifted[defop] {
                self.unstated(RASTER_TYPES);
            }
        }
        let names = given.iter().fold(None, |all, arg| span(all, arg.names));
        let same_line =
            args.iter().all(|&k| defaulted(k) || self.line(k) == line) && within(names, line);
        let mut fresh = self.fresh(id, defop);
        let mut fits = args.len() == of.params.len();
        let mut hidden = false;
        let mut open = self.open_beside_a_reader(id, defop);
        if fits {
            for ((&arg, &k), declared) in given.iter().zip(args).zip(&of.types) {
                if defaulted(k) {
                    continue;
                }
                if self.check_lifted_argument(arg.given, declared) {
                    continue;
                }
                hidden |= self.meets(id, &mut open, (defop, declared), k);
                self.follows(arg, declared);
                let wanted = self.wanted(declared, &fresh);
                let before = (self.faults.len(), self.torn.len());
                let fitted = self.expected(line, arg, wanted, same_line);
                fresh.take(declared, arg);
                if matches!(declared.innermost(), Declared::Variable(_))
                    && (self.faults.len(), self.torn.len()) != before
                {
                    let of = arg.given.any_type();
                    // The type variable may stand for what an argument has that does not fit; and
                    // whether a function there is a finding of its own (FN-27) where it does not
                    // fit either, no rule says.
                    if !fits || of.is_some_and(|of| self.types.is_function(of)) {
                        self.unstated(NUMBER_OF_FINDINGS);
                    }
                }
                // An argument that a finding touches may still say what the variable stands for;
                // what follows from that, no rule says ([`Checker::stands`]). One that only holds a
                // reader of a port says nothing while the checker does not know the types of ports,
                // and fits.
                let unseen =
                    self.ports.is_none() && !self.scoped.outside.reads.is_empty() && !arg.flawed;
                if let (Declared::Variable(_), Given::Spoiled(Some(of)), Some(wanted), false) = (
                    declared.innermost(),
                    arg.given,
                    wanted.given.any_type(),
                    unseen,
                ) {
                    self.unify(of, wanted);
                }
                let reader = unseen && self.is_from_a_reader(k);
                fits &= fitted || reader && matches!(arg.given, Given::Spoiled(_));
                if !fitted && self.functions.used_again(self.scoped, k) {
                    self.unstated(FN_FINDINGS);
                }
                if !fitted {
                    self.a_function_of_a_form(k, declared);
                }
                if !fitted && matches!(self.scoped.roles[k], Role::Fn { .. }) {
                    // Whether the types of the signature hold in the `fn` before what a `prev` in
                    // it writes, no rule says, and the code hangs on it (PREV-12).
                    if self.functions.holds_a_prev(self.scoped, k) || self.holds_a_unit(k) {
                        self.unstated(CODE_OF_A_FINDING);
                    }
                    // A name from outside that the `fn` gives: whether the parameter of the
                    // signature is one of two uses of it that need two types (TYPE-03), no rule
                    // says.
                    if arg.outer < k {
                        self.unstated(FN_FINDINGS);
                    }
                }
            }
        } else {
            // DEFOP-34, also where the call never runs. Whether an argument of the wrong type is a
            // finding here too, no rule says.
            self.fault("E-AUFRUF-01", line);
            for (&arg, declared) in given.iter().zip(&of.types) {
                let wanted = self.wanted(declared, &fresh).given.any_type();
                let open = match arg.given {
                    Given::Typed(of) => self.types.is_open(of),
                    _ => false,
                };
                if open || !self.alike(arg.given.any_type(), wanted) {
                    self.unstated(NUMBER_OF_FINDINGS);
                }
                if let (Declared::Variable(_), Given::Typed(of), Some(wanted)) =
                    (declared.innermost(), arg.given, wanted)
                {
                    self.unify(of, wanted);
                }
            }
            if given.len() > of.params.len() {
                self.unstated(NUMBER_OF_FINDINGS);
            }
            if !same_line {
                self.unstated(LINE_OF_A_FINDING);
            }
        }
        fresh.types = std::mem::take(&mut fresh.types)
            .into_iter()
            .map(|t| self.type_of_parts(args, t))
            .collect();
        let mut node = self.wanted(&of.result, &fresh);
        if let (Some(lifted), Given::Typed(texel)) = (lifted, node.given) {
            node = Node {
                given: Given::Typed(self.lifted_call(&lifted, texel)),
                ..UNSEEN
            };
        }
        node.flawed = given.iter().any(|arg| arg.flawed);
        node.names = names;
        node.outer = given.iter().fold(usize::MAX, |all, arg| all.min(arg.outer));
        node.chained = given.iter().any(|arg| arg.deep || arg.chained);
        self.hidden.hides |= hidden;
        if !fits || hidden {
            node.given = Given::Spoiled(node.given.any_type());
        }
        self.wait_for_the_rest(id, defop, &open);
        self.ask_at_last(id, defop, fresh, fits);
        node
    }

    /// A `defop`: its body gives the type of the result, its defaults have those of their
    /// parameters.
    pub(super) fn check_defop(&mut self, id: usize, defop: usize) -> Node {
        let nodes = self.tree.nodes();
        let line = nodes[id].line;
        let of = &self.scoped.defops[defop];
        let (&last, before_last) = of.body.split_last().expect("a body has an expression");
        self.unit_before_last(before_last);
        let one_line = self.in_one_line(id);
        let value = self.known[last];
        if value.tainted {
            self.unstated(NUMBER_OF_FINDINGS);
        }
        self.follows(value, &of.result);
        let wanted = self.declared(&of.result);
        if !self.expected(line, value, wanted, one_line) {
            if self.functions.used_again(self.scoped, last) {
                self.unstated(FN_FINDINGS);
            }
            // As at an argument: whether the types of the signature hold in a `fn` before what a
            // `prev` in it writes, no rule says (PREV-12).
            let function = matches!(self.scoped.roles[last], Role::Fn { .. });
            let holds = self.functions.holds_a_prev(self.scoped, last) || self.holds_a_unit(last);
            if function && holds {
                self.unstated(CODE_OF_A_FINDING);
            }
            self.a_function_of_a_form(last, &of.result);
        }
        for (declared, default) in of.types.iter().zip(&of.defaults) {
            if let &Some(default) = default {
                let at = nodes[default].line;
                let wanted = self.declared(declared);
                self.expected(at, self.known[default], wanted, at == line);
            }
        }
        Node {
            names: value.names,
            named: value.named,
            flawed: value.flawed,
            ..UNSEEN
        }
    }

    /// The type that a signature names, with numbers of its own, where its type variables stand for
    /// these types.
    pub(super) fn of_signature(&mut self, declared: &Declared, fresh: &Fresh) -> Type {
        match declared {
            Declared::Int => Type::Number(self.numbers.group(Some(Number::Int))),
            Declared::Float => Type::Number(self.numbers.group(Some(Number::Float))),
            Declared::Bool => Type::Bool,
            Declared::String => Type::String,
            Declared::Keyword => Type::Keyword,
            // At most `DEEPEST_TYPE` in one another, as the functions.
            Declared::List(of) => {
                let element = self.of_signature(of, fresh);
                self.types.collection(ShapeKind::List, element)
            }
            Declared::Unit => Type::Unit,
            Declared::ShowTime => Type::ShowTime,
            Declared::Duration => Type::Duration,
            Declared::Id => Type::Id,
            Declared::Named(of) => Type::Defined(*of),
            Declared::Variable(of) => fresh.of(*of).map_or(Type::Rigid(*of), |(of, _)| of),
            Declared::Untyped => {
                let open = self.types.var(0);
                self.types.spoil(open);
                open
            }
            Declared::Function(of) => {
                let params: Vec<Type> =
                    of.0.iter()
                        .map(|part| self.of_signature(part, fresh))
                        .collect();
                let result = self.of_signature(&of.1, fresh);
                self.types.function(&params, result)
            }
        }
    }

    /// What an expression of the type that a signature names is, as far as it is its own.
    pub(super) fn declared(&mut self, declared: &Declared) -> Node {
        self.wanted(declared, &Fresh::default())
    }

    /// As [`Checker::declared`], where the type variables of the signature stand for these types:
    /// what has the type of one is what the arguments with this type are.
    fn wanted(&mut self, declared: &Declared, fresh: &Fresh) -> Node {
        let innermost = declared.innermost();
        let kind = match innermost {
            Declared::Variable(of) if let Some((_, from)) = fresh.of(*of) => {
                // Only a function fixes it: as the call of the value of a name.
                let from = from.unwrap_or(Node {
                    named: true,
                    applied: true,
                    ..UNSEEN
                });
                let of = self.of_signature(declared, fresh);
                return Node {
                    given: Given::Typed(self.types.now(of)),
                    anchor: from.anchor,
                    pointed: from.pointed,
                    named: from.named,
                    applied: from.applied,
                    chosen: from.named,
                    renewed: from.renewed,
                    ..UNSEEN
                };
            }
            // The definition has the finding (TYPE-09); what follows from it, no rule says.
            Declared::Untyped if innermost == declared => {
                return Node {
                    given: Given::Spoiled(None),
                    ..UNSEEN
                };
            }
            Declared::Int => Some(Number::Int),
            Declared::Float => Some(Number::Float),
            _ => None,
        };
        Node {
            given: Given::Typed(self.of_signature(declared, fresh)),
            anchor: kind,
            pointed: *innermost == Declared::Float,
            ..UNSEEN
        }
    }

    /// An expression where a signature names its type: an argument at its parameter, the body of
    /// a `defop` at its result (TYPE-05). Another type is `E-TYP-09` (TYPE-04). Whether it fits.
    pub(super) fn expected(&mut self, line: u32, of: Node, wanted: Node, same_line: bool) -> bool {
        let before = (self.faults.len(), self.torn.len());
        let fits = match (self.now(of.given), self.now(wanted.given)) {
            (Given::Typed(a), Given::Typed(b)) => {
                self.meet(line, Side::wanted(b, wanted), Side::of(a, of))
            }
            (given, wanted) => {
                self.passed_over = true;
                if !self.alike(given.any_type(), wanted.any_type()) {
                    self.unstated(NUMBER_OF_FINDINGS);
                }
                false
            }
        };
        if (self.faults.len(), self.torn.len()) != before && !same_line {
            self.unstated(LINE_OF_A_FINDING);
        }
        fits
    }

    /// Whether a form that a function is expected of, and that gives something else, is a finding of
    /// its own too (FN-29), no rule says.
    fn a_function_of_a_form(&mut self, given: usize, declared: &Declared) {
        let form = !matches!(
            self.scoped.roles[given],
            Role::Literal
                | Role::Name(_)
                | Role::Operator(_)
                | Role::Apply(_)
                | Role::Call { .. }
                | Role::Bare { .. }
                | Role::Fn { .. }
        );
        if form && matches!(declared, Declared::Function(_)) {
            self.unstated(NUMBER_OF_FINDINGS);
        }
    }

    /// Where a function is expected and a finding stands in the one given, the model may find
    /// its type to differ, too: what follows from a finding, no rule says.
    pub(super) fn follows(&mut self, given: Node, declared: &Declared) {
        if given.flawed && matches!(declared, Declared::Function(_)) {
            self.unstated(NUMBER_OF_FINDINGS);
        }
    }
}
