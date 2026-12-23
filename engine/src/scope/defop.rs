//! `defop` (`52-defop`): definitions, signatures and calls (DEFOP-07 to DEFOP-12, DEFOP-34,
//! DEFOP-36, DEFOP-37), and the chain `|>` that is not written as one (DEFOP-31, DEFOP-32).
//!
//! What no rule says stops for [`FN_FINDINGS`]; a default that is no literal and a chain beside a
//! bound head of a rewrite have reasons of their own (#435).

use std::collections::HashSet;
use std::ops::Range;
use std::rc::Rc;

use super::interface::Variable;
use super::{
    CORE_FORMS, Context, FN_FINDINGS, Frame, LETTERS, RECORD_FINDINGS, Role, Step, Walk, finding,
};
use crate::check::{LARGE_TYPES, LINE_OF_A_FINDING, NUMBER_OF_FINDINGS};
use crate::leaf::{self, Initial, Kind};
use crate::module;
use crate::part;
use crate::read::{Bracket, Item};

/// The reason to stop at a chain in a program that may bind the head of a rewrite (LET-11): the
/// engine writes chains out before it knows what is bound where.
const BOUND_HEAD: &str = "chain beside a bound head of a rewrite";

/// A type that a definition names.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Declared {
    Int,
    Float,
    Bool,
    String,
    Keyword,
    /// `(List A)`: the type of the elements.
    List(Rc<Declared>),
    Unit,
    ShowTime,
    Duration,
    Id,
    /// `(Fn [A] B)` (FN-28): the types of the arguments and that of the result.
    Function(Rc<(Vec<Declared>, Declared)>),
    /// A record or an enum: this one of [`super::Scoped::types`].
    Named(usize),
    /// A variable of a type (TYPE-08): this one of [`super::Scoped::variables`].
    Variable(usize),
    /// No type stands there, which has its finding (TYPE-09).
    Untyped,
}

/// How deep the engine reads types in one another; a signature with more it does not
/// read. So no walk over such a type is deep.
const DEEPEST_TYPE: usize = 8;

impl Declared {
    fn of(name: &str) -> Option<Declared> {
        Some(match name {
            "Int" => Declared::Int,
            "Float" => Declared::Float,
            "Bool" => Declared::Bool,
            "String" => Declared::String,
            "Keyword" => Declared::Keyword,
            "Unit" => Declared::Unit,
            "ShowTime" => Declared::ShowTime,
            "Duration" => Declared::Duration,
            "Id" => Declared::Id,
            _ => return None,
        })
    }
}

/// The reason to stop at a default that is no literal. NR-87 asks what else may stand there; a
/// function value may (DEFOP-30), which the engine lacks.
const DEFAULTS: &str = "default that is no literal";

/// Whether a leaf is a literal of a type that a signature names, or a keyword.
fn is_literal(text: &str) -> bool {
    literal_type(text).is_some() || leaf::kind(text) == Kind::Keyword
}

/// The type of a literal.
fn literal_type(text: &str) -> Option<Declared> {
    match leaf::kind(text) {
        Kind::Number if text.contains('.') => Some(Declared::Float),
        Kind::Number => Some(Declared::Int),
        Kind::Bool => Some(Declared::Bool),
        _ => None,
    }
}

/// What the engine reads of a `defop` on the top level.
pub(super) enum Header {
    Read(Defop),
    /// It is not written as its chapter says (DEFOP-01, DEFOP-21, DEFOP-30): `E-FORM-03` in
    /// this line.
    Wrong(u32),
    /// It holds a part the engine lacks.
    Lacks(&'static str),
}

/// The part that a type of this name brings, which the engine lacks.
fn lacking_type(name: &str) -> &'static str {
    match name {
        "Events" => part::of_head("port"),
        "Camera" => part::of_head("camera"),
        "Curve" | "Mesh" | "Canvas" => part::of_head("draw"),
        "Raster" | "Size" => part::of_head("rel"),
        // One of the library, or none at all (TYPE-09), such as a list with a size (TYPE-15) or a
        // `Seq` (COLL-06).
        _ => part::LIBRARY,
    }
}

/// What the types of one definition are read with.
#[derive(Default)]
pub(super) struct Reading<'a> {
    /// In a signature a name that begins small is a variable of a type (TYPE-08): those it has so
    /// far. None in another definition.
    variables: Option<Vec<&'a str>>,
    /// Where no type stands (TYPE-09, TYPE-14, FN-30).
    pub(super) wrong: Vec<usize>,
}

impl<'a> Reading<'a> {
    /// Of a signature that has these variables from the start.
    pub(super) fn signature(variables: impl IntoIterator<Item = &'a str>) -> Reading<'a> {
        Reading {
            variables: Some(variables.into_iter().collect()),
            wrong: Vec::new(),
        }
    }

    pub(super) fn variables(&self) -> &[&'a str] {
        self.variables.as_deref().unwrap_or(&[])
    }
}

/// The options of a `defop` (DEFOP-21) and where its body begins.
struct Options {
    pure: bool,
    gpu: bool,
    /// What stands behind `:where`.
    bounds: Option<usize>,
    first_of_body: usize,
}

/// Where the body of a `defop` without options begins: after its head, name, parameters, `->` and
/// type.
const BODY: usize = 5;

impl Default for Options {
    fn default() -> Options {
        Options {
            pure: false,
            gpu: false,
            bounds: None,
            first_of_body: BODY,
        }
    }
}

/// A `defop` on the top level, as far as the engine reads it: parameters with the types of
/// [`Declared`], the named ones after the positional ones (DEFOP-22, DEFOP-23), such a result,
/// at most `:pure` and `:where`, and a body (DEFOP-01). Or a method, as its interface declares it
/// or as an instance defines it (IFACE-06).
#[derive(Debug)]
pub(crate) struct Defop {
    pub(crate) node: usize,
    /// It is only declared, without a body: this method of this interface. A call takes the one of
    /// an instance (IFACE-11).
    pub(crate) method: Option<(usize, usize)>,
    /// The variables of the types of its signature, of [`super::Scoped::variables`].
    pub(crate) variables: Range<usize>,
    /// The leaf of each parameter.
    pub(crate) params: Vec<usize>,
    /// The keyword of each named parameter, which are the last of the parameters.
    pub(super) named: Vec<String>,
    /// For each parameter, the literal that stands for a missing argument (DEFOP-30, DEFOP-33).
    pub(crate) defaults: Vec<Option<usize>>,
    pub(crate) types: Vec<Declared>,
    pub(crate) result: Declared,
    pub(crate) body: Vec<usize>,
    /// It promises to be pure (PURE-16).
    pub(super) pure: bool,
    /// It is a method of an instance: it reads nothing and has no state (PURE-22).
    pub(crate) free: bool,
    /// State arises in it or in what it calls (DEFOP-19).
    pub(crate) stateful: bool,
    /// It reads `(entered?)` in the context of its call (DEFOP-17).
    pub(crate) reads: bool,
    /// It does so otherwise than through the bare name of an operator that reads it.
    pub(super) reads_itself: bool,
    /// The circle of calls and bare names it lies on, if it is recursive (PURE-25).
    pub(crate) circle: Option<usize>,
    /// A cell arises in its own body (DEFOP-19).
    pub(super) cells: bool,
    /// A place that names it stands in a branch of an `if`, which may rest.
    pub(super) rests: bool,
}

impl Defop {
    /// It reads `(entered?)` only through the bare name of an operator that does, which reads where
    /// it stands (FN-16). Of such an operator the model finds nothing, and no rule says that.
    pub(crate) fn reads_by_a_name(&self) -> bool {
        self.reads && !self.reads_itself
    }

    /// One without a body, all of whose parameters stand by their position.
    pub(super) fn new(
        node: usize,
        params: Vec<usize>,
        types: Vec<Declared>,
        result: Declared,
    ) -> Defop {
        Defop {
            node,
            method: None,
            variables: 0..0,
            named: Vec::new(),
            defaults: vec![None; params.len()],
            params,
            types,
            result,
            body: Vec::new(),
            pure: false,
            free: false,
            stateful: false,
            reads: false,
            reads_itself: false,
            circle: None,
            cells: false,
            rests: false,
        }
    }
}

impl Defop {
    /// Whether a call can lift it over a raster: what it takes and gives are texels (RASTER-31).
    pub(crate) fn takes_texels(&self) -> bool {
        let mut types = self.types.iter().chain([&self.result]);
        types.all(|of| matches!(of, Declared::Int | Declared::Float | Declared::Bool))
    }
}

impl<'t, 'a> Walk<'t, 'a> {
    /// A call of a `defop` (DEFOP-02).
    pub(super) fn call(
        &mut self,
        node: usize,
        defop: usize,
        children: &[usize],
        context: Context,
    ) -> Result<(), &'static str> {
        let written = children[1..].to_vec();
        let (args, walked) = if self.out.defops[defop].named.is_empty() {
            (written.clone(), written)
        } else {
            match self.arguments(defop, &written) {
                Some(found) => found,
                None => return self.unfitting(node, defop, &written),
            }
        };
        self.name_of_defop(node, context);
        self.out.defops[defop].rests |= context.rests;
        self.out.roles[node] = Role::Call {
            defop,
            args,
            branch: context.branch,
            reader: context.reader,
        };
        self.children(node, &walked, context);
        Ok(())
    }

    /// The arguments of a call of a `defop` with named parameters, in the order of the
    /// parameters, and those that are written, in the order of the text (DEFOP-24, DEFOP-25,
    /// DEFOP-33). None where they do not fit (DEFOP-34).
    fn arguments(&self, defop: usize, written: &[usize]) -> Option<(Vec<usize>, Vec<usize>)> {
        let of = &self.out.defops[defop];
        let positional = of.params.len() - of.named.len();
        if written.len() < positional {
            return None;
        }
        let mut slots: Vec<Option<usize>> = vec![None; of.params.len()];
        let mut walked = written[..positional].to_vec();
        for (slot, &arg) in slots.iter_mut().zip(&walked) {
            *slot = Some(arg);
        }
        let mut pairs = written[positional..].chunks(2);
        pairs.try_for_each(|pair| {
            let &[word, value] = pair else {
                return None;
            };
            let word = self.leaf(word)?;
            let k = positional + of.named.iter().position(|n| n == word)?;
            if slots[k].replace(value).is_some() {
                return None;
            }
            walked.push(value);
            Some(())
        })?;
        let slots = slots.into_iter().zip(&of.defaults);
        let args = slots.map(|(slot, &default)| slot.or(default));
        Some((args.collect::<Option<Vec<_>>>()?, walked))
    }

    /// DEFOP-34: `E-AUFRUF-01` where the arguments do not fit the parameters. What else such a
    /// call has, no rule says, so the engine gives this only for a form on the top level whose
    /// values are literals of the types of their parameters.
    fn unfitting(
        &mut self,
        node: usize,
        defop: usize,
        written: &[usize],
    ) -> Result<(), &'static str> {
        let of = &self.out.defops[defop];
        let line = self.line(node);
        let positional = of.params.len() - of.named.len();
        let fits = |param: usize, arg: usize| {
            let value = self.leaf(arg).and_then(literal_type);
            value.is_some_and(|value| of.types.get(param) == Some(&value))
        };
        // Whether what a type variable stands for is a finding of its own there, no rule says.
        let mut plain = of.variables.is_empty()
            && self.tree.tops().binary_search(&node).is_ok()
            && written.iter().all(|&k| self.tree.nodes()[k].line == line);
        let (first, rest) = written.split_at(positional.min(written.len()));
        plain &= first.iter().enumerate().all(|(k, &arg)| fits(k, arg));
        for pair in rest.chunks(2) {
            let word = self.leaf(pair[0]);
            let keyword = word.is_some_and(|text| leaf::kind(text) == Kind::Keyword);
            plain &= match *pair {
                // A keyword and the value of its parameter, which has some literal type where
                // there is no such parameter.
                [_, value] if keyword => match of.named.iter().position(|n| Some(&**n) == word) {
                    Some(k) => fits(positional + k, value),
                    None => self.leaf(value).is_some_and(is_literal),
                },
                [_] => keyword || word.is_some_and(is_literal),
                _ => false,
            };
        }
        if !plain {
            return Err(FN_FINDINGS);
        }
        self.out.roles[node] = Role::Broken;
        self.out.order.push(node);
        self.out.findings.push(finding("E-AUFRUF-01", line));
        Ok(())
    }

    /// A `defop` the walk meets. On the top level it has its place in [`super::Scoped::defops`] already,
    /// or the engine does not read it.
    pub(super) fn definition(&mut self, node: usize) -> Result<(), &'static str> {
        if !matches!(self.out.roles[node], Role::Defop(_)) {
            // DEFOP-06: nothing in it is read, and it defines no name.
            if self.tree.tops().binary_search(&node).is_err() {
                self.broken(node, "E-FORM-04");
                return Ok(());
            }
            return match self.unread.get(&node) {
                Some(&Header::Wrong(line)) => {
                    self.out.roles[node] = Role::Broken;
                    self.out.order.push(node);
                    self.out.findings.push(finding("E-FORM-03", line));
                    self.conditions_unread(node);
                    Ok(())
                }
                Some(&Header::Lacks(part)) => Err(part),
                _ => unreachable!("define met every form on the top level"),
            };
        }
        self.operator(node);
        Ok(())
    }

    /// The body of a `defop` or of a method of an instance, with its parameters in sight.
    pub(super) fn operator(&mut self, node: usize) {
        let Role::Defop(index) = self.out.roles[node] else {
            unreachable!("an operator that is read")
        };
        let defop = &self.out.defops[index];
        let (params, types, body) = (
            defop.params.clone(),
            defop.types.clone(),
            defop.body.clone(),
        );
        for (&param, declared) in params.iter().zip(&types) {
            self.out.roles[param] = Role::Param(declared.clone());
            self.out.order.push(param);
        }
        self.sequence(node, &params, &body);
        // A default is a literal; it is checked at the definition (DEFOP-30).
        let defaults = self.out.defops[index].defaults.clone();
        for default in defaults.into_iter().flatten() {
            self.out.roles[default] = Role::Literal;
            self.out.order.push(default);
        }
    }

    /// Enters the body of a form on the top level, which sees these names.
    pub(super) fn sequence(&mut self, node: usize, names: &[usize], body: &[usize]) {
        let frame = self.frames.len();
        let names = self.parameters(node, names, frame);
        self.frames.push(Frame {
            ready: usize::MAX,
            in_body: false,
            names,
        });
        self.steps.push(Step::Exit(frame));
        self.steps.push(Step::Leave(node));
        for &expression in body.iter().rev() {
            self.steps.push(Step::Enter(expression, Context::default()));
        }
    }

    /// The definitions of operators on the top level, in the order of the text: `defop`, the
    /// methods of interfaces and those of instances. Their names hold everywhere, before the walk
    /// begins.
    pub(super) fn define(&mut self) {
        let mut derives = false;
        for &top in self.tree.tops() {
            let Some(children @ [head, items @ ..]) = self.call_of(top) else {
                continue;
            };
            match self.leaf(*head) {
                Some("defop") => self.define_defop(top, children),
                Some("definterface") => self.define_methods(top),
                Some("instance") => self.define_instance(top, items),
                Some("derive") => {
                    derives = true;
                    self.define_derive(top, items);
                }
                _ => {}
            }
        }
        self.derived();
        // LET-11: a program may give the name another meaning. What a `derive` is then, no rule
        // says.
        if derives && self.defined.contains_key("derive") {
            self.unstated(RECORD_FINDINGS);
        }
    }

    fn define_defop(&mut self, top: usize, children: &[usize]) {
        let mut reading = Reading::signature([]);
        let header = self.header(top, children, &mut reading);
        let name = children.get(1).and_then(|&k| self.leaf(k));
        // What a call of its name means.
        let meaning = match header {
            Header::Read(defop) => {
                for &node in &reading.wrong {
                    self.at_the_definition("E-TYP-03", node, top);
                }
                let defaults = defop.defaults.iter().flatten();
                self.out.defaults.extend(defaults);
                self.out.defops.push(defop);
                self.out.roles[top] = Role::Defop(self.out.defops.len() - 1);
                self.bounds(top, children, reading.variables())
                    .map(|()| self.out.defops.len() - 1)
            }
            Header::Wrong(line) => {
                self.out.unread.insert(top);
                // Whether a name twice among its parameters is a finding too (DEFOP-10), no
                // rule says.
                if self.twice_a_parameter(children) {
                    self.unstated(FN_FINDINGS);
                }
                // Nor whether a `:where` that is written wrong too is another one (IFACE-06).
                let mut wheres = children.windows(2);
                if wheres.any(|pair| {
                    self.leaf(pair[0]) == Some(":where") && self.needs(pair[1], &[]).is_none()
                }) {
                    self.unstated(RECORD_FINDINGS);
                }
                self.unread.insert(top, Header::Wrong(line));
                // No rule says what a call of it is.
                Err(FN_FINDINGS)
            }
            Header::Lacks(part) => {
                self.unread.insert(top, Header::Lacks(part));
                Err(part)
            }
        };
        // _ defines no name (DEFOP-37).
        if name.is_some_and(|text| leaf::kind(text) == Kind::Name) {
            self.name_operator(children[1], top, meaning, false);
        }
    }

    /// The variables of the types of a signature that is read, with what `:where` says they need
    /// (IFACE-03).
    fn bounds(
        &mut self,
        top: usize,
        children: &[usize],
        variables: &[&str],
    ) -> Result<(), &'static str> {
        let options = self.options(top, children);
        let bounds = options.ok().and_then(|options| options.bounds);
        let (mut bounded, mut read) = (true, Ok(()));
        let mut needs = vec![Vec::new(); variables.len()];
        if let Some(bounds) = bounds {
            match self.needs(bounds, variables) {
                Some(of) => {
                    for (interface, variable) in of.needs {
                        needs[variable].push(interface);
                    }
                    if let Some(part) = of.lacks {
                        self.out.boxed.get_or_insert(part);
                        read = Err(part);
                    }
                    if let Some(why) = of.unsure {
                        self.unstated(why);
                        read = Err(why);
                    }
                }
                None => {
                    bounded = false;
                    self.at_the_definition("E-FORM-03", bounds, top);
                }
            }
        }
        // The types of the signature name them, whatever is read of the bounds.
        let first = self.out.variables.len();
        self.out.variables.extend(
            needs
                .into_iter()
                .zip(variables)
                .map(|(needs, name)| Variable {
                    name: name.to_string(),
                    definition: top,
                    needs,
                    bounded,
                }),
        );
        let end = self.out.variables.len();
        let defop = self.out.defops.last_mut().expect("it is read");
        defop.variables = first..end;
        read
    }

    /// Gives an operator its name, that of a `defop` or a method (IFACE-10): `form` is its
    /// definition, and `meaning` what a call of the name takes.
    pub(super) fn name_operator(
        &mut self,
        leaf: usize,
        form: usize,
        meaning: Result<usize, &'static str>,
        is_method: bool,
    ) {
        let name = self.leaf(leaf).expect("a name");
        let line = self.line(form);
        let named = self.line(leaf);
        // LET-10: a core form keeps its meaning, so no call means this operator.
        let core = CORE_FORMS.contains(&name);
        if core {
            if meaning.is_err() {
                self.unstated(FN_FINDINGS);
            }
            self.out.findings.push(finding("E-NAME-04", named));
        }
        // DEFOP-12: at the definition, also where the name stands in the next line.
        let initial = leaf::initial(name);
        if initial == Initial::Unsaid {
            self.unstated(LETTERS);
        }
        if initial != Initial::Small || name.starts_with("def") {
            // Whether a form that is written wrong has this finding too, no rule says.
            if self.unread.contains_key(&form) {
                self.unstated(FN_FINDINGS);
            }
            if is_method && line != named {
                self.unstated(LINE_OF_A_FINDING);
            }
            self.out.findings.push(finding("E-NAME-04", line));
        }
        if core {
            // Two definitions of such a name (DEFOP-11, IFACE-13).
            if !self.core_names.insert(name) {
                self.unstated(FN_FINDINGS);
            }
            return;
        }
        let (before, methods) = self.namings.entry(name).or_default();
        *methods |= is_method;
        *before += 1;
        // DEFOP-11 speaks of two `defop`, IFACE-13 of one and a method.
        if *before > 2 && *methods {
            self.out.unstated.get_or_insert(RECORD_FINDINGS);
        }
        match self.defined.get_mut(name) {
            None => {
                self.defined.insert(name, meaning);
            }
            // DEFOP-11: at the later definition. Which one a call means, no rule says.
            Some(first) => {
                let unread = first.is_err() || meaning.is_err();
                *first = Err(FN_FINDINGS);
                if line != named {
                    self.unstated(LINE_OF_A_FINDING);
                }
                if unread {
                    self.unstated(FN_FINDINGS);
                }
                self.out.findings.push(finding("E-NAME-02", line));
            }
        }
    }

    /// Whether two parameters of a `defop` that is written wrong have one name.
    fn twice_a_parameter(&self, children: &[usize]) -> bool {
        let Some(Item::Seq {
            bracket: Bracket::Square,
            children: entries,
        }) = children.get(2).map(|&k| &self.tree.nodes()[k].item)
        else {
            return false;
        };
        let mut names = HashSet::new();
        entries.iter().any(|&entry| {
            let Item::Seq { children, .. } = &self.tree.nodes()[entry].item else {
                return false;
            };
            let name = children.first().and_then(|&k| self.leaf(k));
            name.is_some_and(|text| leaf::kind(text) == Kind::Name && !names.insert(text))
        })
    }

    /// A type as a definition writes it: one of the plain ones, a record or an enum of the program,
    /// `(List A)` or `(Fn [A …] B)` (FN-28); else the part that the engine lacks.
    pub(super) fn declared(
        &self,
        node: usize,
        depth: usize,
        reading: &mut Reading<'a>,
    ) -> Result<Declared, &'static str> {
        let named = match self.tree.nodes()[node].item {
            Item::Leaf(name) if leaf::kind(name) == Kind::Name => Some(name),
            _ => None,
        };
        // The model does not write out a `|>` that stands for a type (DEFOP-31).
        if self.tree.nodes()[node].chain().is_some() {
            return Err(part::FAULT);
        }
        // A type whose prefix names no module of the program: MOD-23 reports it, or MOD-46 its `use`,
        // or only the library knows it.
        if named.is_some_and(module::is_prefixed) {
            return Ok(Declared::Untyped);
        }
        let initial = named.map(leaf::initial);
        if initial == Some(Initial::Unsaid) {
            return Err(LETTERS);
        }
        // TYPE-08: in a signature a small name is a variable of a type.
        if let Some(name) = named
            && initial == Some(Initial::Small)
            && let Some(variables) = &mut reading.variables
        {
            let known = variables.iter().position(|of| *of == name);
            let number = known.unwrap_or(variables.len());
            if known.is_none() {
                variables.push(name);
            }
            return Ok(Declared::Variable(self.out.variables.len() + number));
        }
        let no_type = |reading: &mut Reading<'a>| {
            reading.wrong.push(node);
            Ok(Declared::Untyped)
        };
        let children = match &self.tree.nodes()[node].item {
            Item::Leaf(name) => {
                return match (self.types.get(name), Declared::of(name)) {
                    (Some(&of), _) => Ok(Declared::Named(of?)),
                    (None, Some(plain)) => Ok(plain),
                    _ if initial != Some(Initial::Capital) || *name == "Op" => no_type(reading),
                    _ => Err(lacking_type(name)),
                };
            }
            Item::Seq {
                bracket: Bracket::Round,
                children,
            } => children,
            Item::Seq { .. } => return no_type(reading),
        };
        let head = children.first().and_then(|&k| self.leaf(k)).unwrap_or("");
        if let ("List", &[_, of]) = (head, children.as_slice()) {
            if depth >= DEEPEST_TYPE {
                return Err(LARGE_TYPES);
            }
            let of = self.declared(of, depth + 1, reading)?;
            return Ok(Declared::List(Rc::new(of)));
        }
        if head != "Fn" {
            let known = self.types.contains_key(head) || Declared::of(head).is_some();
            return match leaf::initial(head) {
                Initial::Unsaid => Err(LETTERS),
                Initial::Capital if !known && head != "Op" => Err(lacking_type(head)),
                _ => no_type(reading),
            };
        }
        let &[_, arguments, result] = children.as_slice() else {
            return no_type(reading);
        };
        let Item::Seq {
            bracket: Bracket::Square,
            children: entries,
        } = &self.tree.nodes()[arguments].item
        else {
            return no_type(reading);
        };
        if depth >= DEEPEST_TYPE {
            return Err(LARGE_TYPES);
        }
        let mut arguments = Vec::new();
        for &entry in entries {
            arguments.push(self.declared(entry, depth + 1, reading)?);
        }
        let result = self.declared(result, depth + 1, reading)?;
        Ok(Declared::Function(Rc::new((arguments, result))))
    }

    /// `(defop name [(p Type) …] -> Type [:pure] body…)` (DEFOP-01, DEFOP-21).
    fn header(&self, node: usize, children: &[usize], reading: &mut Reading<'a>) -> Header {
        match self.options(node, children) {
            Ok(options) => self.signature(node, children, options, reading),
            // An option is wrong. Where the rest of the form is wrong too, in another line, no
            // rule says which of the two lines the finding names.
            Err(line) => match self.signature(node, children, Options::default(), reading) {
                Header::Wrong(other) if other != line => Header::Lacks(FN_FINDINGS),
                _ => Header::Wrong(line),
            },
        }
    }

    /// DEFOP-21: every keyword before the body is an option, and after `:where` its vector. Else
    /// the line of the one that is none, stands there twice or has no body behind it.
    fn options(&self, node: usize, children: &[usize]) -> Result<Options, u32> {
        let (mut pure, mut gpu, mut bounded) = (false, false, false);
        let mut bounds = None;
        let mut first_of_body = BODY;
        let mut last = self.line(node);
        while let Some(&k) = children.get(first_of_body) {
            let Some(word) = self.leaf(k).filter(|w| leaf::kind(w) == Kind::Keyword) else {
                break;
            };
            last = self.tree.nodes()[k].line;
            let seen = match word {
                ":pure" => &mut pure,
                ":gpu" => &mut gpu,
                ":where" => &mut bounded,
                _ => return Err(last),
            };
            if std::mem::replace(seen, true) {
                return Err(last);
            }
            if word == ":where" {
                bounds = children.get(first_of_body + 1).copied();
            }
            first_of_body += 1 + usize::from(word == ":where");
        }
        if first_of_body > BODY && first_of_body >= children.len() {
            return Err(last);
        }
        Ok(Options {
            pure,
            gpu,
            bounds,
            first_of_body,
        })
    }

    /// The form of a `defop` with these options, and where in it no type stands.
    fn signature(
        &self,
        node: usize,
        children: &[usize],
        options: Options,
        reading: &mut Reading<'a>,
    ) -> Header {
        let form = self.line(node);
        let Options {
            pure,
            gpu,
            first_of_body,
            ..
        } = options;
        let &[_, name, vector, arrow, result, ..] = children else {
            return Header::Wrong(form);
        };
        let Item::Seq {
            bracket: Bracket::Square,
            children: entries,
        } = &self.tree.nodes()[vector].item
        else {
            return Header::Wrong(form);
        };
        let named_name = self
            .leaf(name)
            .is_some_and(|text| matches!(leaf::kind(text), Kind::Name | Kind::Blank));
        if !named_name || self.leaf(arrow) != Some("->") || first_of_body >= children.len() {
            return Header::Wrong(form);
        }
        let (mut params, mut named, mut written) = (Vec::new(), Vec::new(), Vec::new());
        let mut keyword = None;
        for &entry in entries {
            if let Some(word) = self.leaf(entry) {
                if leaf::kind(word) != Kind::Keyword || keyword.is_some() {
                    return Header::Wrong(form);
                }
                keyword = Some(word);
                continue;
            }
            let Item::Seq {
                bracket: Bracket::Round,
                children,
            } = &self.tree.nodes()[entry].item
            else {
                return Header::Wrong(form);
            };
            let (param, declared, default) = match *children.as_slice() {
                [param, declared] => (param, declared, None),
                [param, declared, word, default]
                    if keyword.is_some() && self.leaf(word) == Some(":default") =>
                {
                    (param, declared, Some(default))
                }
                _ => return Header::Wrong(form),
            };
            let blank_or_name = self
                .leaf(param)
                .is_some_and(|text| matches!(leaf::kind(text), Kind::Name | Kind::Blank));
            if !blank_or_name {
                return Header::Wrong(form);
            }
            match keyword.take() {
                // TYPE-12: the keyword and the name are one.
                Some(word) if word.strip_prefix(':') != self.leaf(param) => {
                    return Header::Wrong(form);
                }
                Some(word) => named.push(word.to_string()),
                // No rule says where a positional parameter after a named one stands.
                None if !named.is_empty() => return Header::Lacks(FN_FINDINGS),
                None => {}
            }
            params.push(param);
            written.push((declared, default));
        }
        if keyword.is_some() {
            return Header::Wrong(form);
        }
        if gpu {
            return Header::Lacks(part::of_head("readback"));
        }
        let result = match self.declared(result, 0, reading) {
            Ok(result) => result,
            Err(part) => return Header::Lacks(part),
        };
        let (mut types, mut defaults) = (Vec::new(), Vec::new());
        for (declared, default) in written {
            match self.declared(declared, 0, reading) {
                Ok(of) => types.push(of),
                Err(part) => return Header::Lacks(part),
            }
            if let Some(default) = default {
                match self.leaf(default).map(leaf::kind) {
                    Some(
                        Kind::Name | Kind::FieldPath | Kind::Blank | Kind::NoNumber | Kind::Unsure,
                    ) => {
                        return Header::Lacks(DEFAULTS);
                    }
                    Some(_) => {}
                    None => return Header::Lacks(DEFAULTS),
                }
            }
            defaults.push(default);
        }
        Header::Read(Defop {
            named,
            defaults,
            body: children[first_of_body..].to_vec(),
            pure,
            ..Defop::new(node, params, types, result)
        })
    }

    /// The bare name of a `defop` is a function value (FN-16).
    pub(super) fn bare_name(
        &mut self,
        node: usize,
        name: &str,
        text: &str,
        context: Context,
    ) -> Result<(), &'static str> {
        // No rule says what a field path on the name of a `defop` means.
        if name != text {
            return Err(FN_FINDINGS);
        }
        let defop = self.defined[name]?;
        // What a named parameter is for a function value, no rule says.
        if !self.out.defops[defop].named.is_empty() {
            return Err(FN_FINDINGS);
        }
        self.out.roles[node] = Role::Bare {
            defop,
            branch: context.branch,
            reader: context.reader,
        };
        self.out.order.push(node);
        self.name_of_defop(node, context);
        self.out.defops[defop].rests |= context.rests;
        Ok(())
    }

    /// A chain `|>` that is not written as one. What is written as DEFOP-31 shows it stands
    /// written out already (DEFOP-32), unless a program may bind a head of a chain.
    pub(super) fn broken_chain(&mut self, node: usize) -> Result<(), &'static str> {
        if self.tree.bindable() {
            return Err(BOUND_HEAD);
        }
        let line = self.line(node);
        let mut inside = node + 1..self.out.ends[node];
        // At which line, where the chain stands in several, no rule says.
        if inside.any(|k| self.tree.nodes()[k].line != line) {
            self.unstated(LINE_OF_A_FINDING);
        }
        // What follows from it inside another form, no rule says.
        if self.tree.tops().binary_search(&node).is_err() {
            self.unstated(NUMBER_OF_FINDINGS);
        }
        self.broken(node, "E-FORM-03");
        Ok(())
    }
}
