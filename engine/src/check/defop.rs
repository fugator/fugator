//! `defop` (`52-defop`): the body and the defaults have the types that the signature names, and so
//! have the arguments of a call (DEFOP-01, DEFOP-30, DEFOP-34, TYPE-05); the bare name is a
//! function (FN-16).

use super::types::{Number, Type};
use super::{
    CODE_OF_A_FINDING, Checker, Given, LINE_OF_A_FINDING, NUMBER_OF_FINDINGS, Node, UNSEEN, span,
    within,
};
use crate::scope::{Declared, FN_FINDINGS, RASTER_TYPES, Role};

impl<'t> Checker<'t, '_> {
    /// The bare name of a `defop`: a function of the type that its signature names (FN-16).
    pub(super) fn check_bare(&mut self, defop: usize) -> Node {
        let of = &self.scoped.defops[defop];
        let mut params = Vec::new();
        for &param in &of.params {
            params.push(self.of_signature(self.signed(param)));
        }
        let result = self.of_signature(&of.result);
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

    /// The type that the signature names for this parameter of a `defop`.
    fn signed(&self, param: usize) -> &'t Declared {
        let Role::Param(declared) = &self.scoped.roles[param] else {
            unreachable!("a parameter of a defop")
        };
        declared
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
        let mut node = self.declared(&of.result);
        if let (Some(lifted), Given::Typed(texel)) = (self.lifted(args), node.given) {
            // Another operator is not lifted and does not take the raster; with which finding, no rule
            // says (RASTER-31). And where the text does not show the raster, the model does not find
            // what the GPU does not compute (GPU-31, GPU-37, GPU-41).
            let shown = args.iter().any(|&k| self.scoped.shown_raster(k).is_some());
            if !of.takes_texels() || !shown && self.scoped.not_lifted[defop] {
                self.unstated(RASTER_TYPES);
            }
            node = Node {
                given: Given::Typed(self.lifted_call(&lifted, texel)),
                ..UNSEEN
            };
        }
        node.flawed = given.iter().any(|arg| arg.flawed);
        node.names = given.iter().fold(None, |all, arg| span(all, arg.names));
        node.outer = given.iter().fold(usize::MAX, |all, arg| all.min(arg.outer));
        node.chained = given.iter().any(|arg| arg.deep || arg.chained);
        let same_line =
            args.iter().all(|&k| defaulted(k) || self.line(k) == line) && within(node.names, line);
        let mut fits = args.len() == of.params.len();
        if fits {
            for ((&arg, &k), &param) in given.iter().zip(args).zip(&of.params) {
                if defaulted(k) {
                    continue;
                }
                let declared = self.signed(param);
                if self.check_lifted_argument(arg.given, declared) {
                    continue;
                }
                self.follows(arg, declared);
                let fitted = self.expected(line, arg, declared, same_line);
                fits &= fitted;
                if !fitted && self.functions.used_again(self.scoped, k) {
                    self.unstated(FN_FINDINGS);
                }
                // Whether a form that a function is expected of is a finding of its own too
                // (FN-29), no rule says.
                let form = !matches!(
                    self.scoped.roles[k],
                    Role::Literal
                        | Role::Name(_)
                        | Role::Operator(_)
                        | Role::Apply(_)
                        | Role::Call { .. }
                        | Role::Bare { .. }
                        | Role::Fn { .. }
                );
                if !fitted && form && matches!(declared, Declared::Function(_)) {
                    self.unstated(NUMBER_OF_FINDINGS);
                }
                if !fitted && matches!(self.scoped.roles[k], Role::Fn { .. }) {
                    // Whether the types of the signature hold in the `fn` before what a `prev` in
                    // it writes, no rule says, and the code hangs on it (PREV-12).
                    if self.functions.holds_a_prev(self.scoped, k) {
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
            for (&arg, &param) in given.iter().zip(&of.params) {
                let wanted = self.declared(self.signed(param)).given.any_type();
                let open = match arg.given {
                    Given::Typed(of) => self.types.is_open(of),
                    _ => false,
                };
                if open || !self.alike(arg.given.any_type(), wanted) {
                    self.unstated(NUMBER_OF_FINDINGS);
                }
            }
            if given.len() > of.params.len() {
                self.unstated(NUMBER_OF_FINDINGS);
            }
            if !same_line {
                self.unstated(LINE_OF_A_FINDING);
            }
        }
        if !fits {
            node.given = Given::Spoiled(node.given.any_type());
        }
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
        if !self.expected(line, value, &of.result, one_line) {
            if self.functions.used_again(self.scoped, last) {
                self.unstated(FN_FINDINGS);
            }
            // As at an argument: whether the types of the signature hold in a `fn` before what a
            // `prev` in it writes, no rule says (PREV-12).
            let function = matches!(self.scoped.roles[last], Role::Fn { .. });
            if function && self.functions.holds_a_prev(self.scoped, last) {
                self.unstated(CODE_OF_A_FINDING);
            }
        }
        for (&param, default) in of.params.iter().zip(&of.defaults) {
            if let &Some(default) = default {
                let at = nodes[default].line;
                self.expected(at, self.known[default], self.signed(param), at == line);
            }
        }
        Node {
            names: value.names,
            named: value.named,
            flawed: value.flawed,
            ..UNSEEN
        }
    }

    /// The type that a signature names, with numbers of its own.
    fn of_signature(&mut self, declared: &Declared) -> Type {
        match declared {
            Declared::Int => Type::Number(self.numbers.group(Some(Number::Int))),
            Declared::Float => Type::Number(self.numbers.group(Some(Number::Float))),
            Declared::Bool => Type::Bool,
            Declared::String => Type::String,
            Declared::Keyword => Type::Keyword,
            // At most `DEEPEST_TYPE` in one another.
            Declared::Function(of) => {
                let params: Vec<Type> = of.0.iter().map(|p| self.of_signature(p)).collect();
                let result = self.of_signature(&of.1);
                self.types.function(&params, result)
            }
        }
    }

    /// What an expression of the type that a signature names is, as far as it is its own.
    fn declared(&mut self, declared: &Declared) -> Node {
        let kind = match declared {
            Declared::Int => Some(Number::Int),
            Declared::Float => Some(Number::Float),
            _ => None,
        };
        Node {
            given: Given::Typed(self.of_signature(declared)),
            anchor: kind,
            pointed: *declared == Declared::Float,
            ..UNSEEN
        }
    }

    /// An expression where a signature names its type: an argument at its parameter, the body of
    /// a `defop` at its result (TYPE-05). Another type is `E-TYP-09` (TYPE-04). Whether it fits.
    fn expected(&mut self, line: u32, of: Node, declared: &Declared, same_line: bool) -> bool {
        let wanted = self.declared(declared);
        let before = (self.faults.len(), self.torn.len());
        let fits = match (self.now(of.given), wanted.given) {
            (Given::Typed(Type::Number(a)), Given::Typed(Type::Number(b))) => {
                self.join(line, a, b, of.anchor.is_some())
            }
            (Given::Typed(a), Given::Typed(b)) => {
                let fits = self.unify(a, b);
                if !fits {
                    self.fault("E-TYP-09", line);
                }
                fits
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

    /// Where a function is expected and a finding stands in the one given, the model may find
    /// its type to differ, too: what follows from a finding, no rule says.
    fn follows(&mut self, given: Node, declared: &Declared) {
        if given.flawed && matches!(declared, Declared::Function(_)) {
            self.unstated(NUMBER_OF_FINDINGS);
        }
    }
}
