//! `defop` (`52-defop`): definitions, signatures and calls (DEFOP-07 to DEFOP-12, DEFOP-34,
//! DEFOP-36, DEFOP-37), and the chain `|>` that is not written as one (DEFOP-31, DEFOP-32).
//!
//! What no rule says stops for [`FN_FINDINGS`]; a default that is no literal and a chain beside a
//! bound head of a rewrite have reasons of their own (#435).

use std::collections::HashSet;
use std::rc::Rc;

use super::{CORE_FORMS, Context, FN_FINDINGS, Frame, Role, Step, Walk, finding};
use crate::check::{LARGE_TYPES, LINE_OF_A_FINDING, NUMBER_OF_FINDINGS};
use crate::leaf::{self, Kind};
use crate::part;
use crate::read::{Bracket, Item};

/// The reason to stop at a chain in a program that may bind the head of a rewrite (LET-11): the
/// engine writes chains out before it knows what is bound where.
const BOUND_HEAD: &str = "chain beside a bound head of a rewrite";

/// A type that a signature of a `defop` names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Declared {
    Int,
    Float,
    Bool,
    String,
    Keyword,
    /// `(List A)`: the type of the elements.
    List(Rc<Declared>),
    /// `(Fn [A] B)` (FN-28): the types of the arguments and that of the result.
    Function(Rc<(Vec<Declared>, Declared)>),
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

/// The options of a `defop` (DEFOP-21) and where its body begins.
struct Options {
    pure: bool,
    gpu: bool,
    bounded: bool,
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
            bounded: false,
            first_of_body: BODY,
        }
    }
}

/// A `defop` on the top level, as far as the engine reads it: parameters with the types of
/// [`Declared`], the named ones after the positional ones (DEFOP-22, DEFOP-23), such a result,
/// at most `:pure`, and a body (DEFOP-01).
#[derive(Debug)]
pub(crate) struct Defop {
    pub(crate) node: usize,
    /// The leaf of each parameter.
    pub(crate) params: Vec<usize>,
    /// The keyword of each named parameter, which are the last of the parameters.
    pub(super) named: Vec<String>,
    /// For each parameter, the literal that stands for a missing argument (DEFOP-30, DEFOP-33).
    pub(crate) defaults: Vec<Option<usize>>,
    types: Vec<Declared>,
    pub(crate) result: Declared,
    pub(crate) body: Vec<usize>,
    /// It promises to be pure (PURE-16).
    pub(super) pure: bool,
    /// State arises in it or in what it calls (DEFOP-19).
    pub(crate) stateful: bool,
    /// It reads `(entered?)` in the context of its call (DEFOP-17).
    pub(crate) reads: bool,
    /// It reads there through a call too, not only through a bare name (FN-16).
    pub(super) reads_in_a_call: bool,
    /// The circle of calls and bare names it lies on, if it is recursive (PURE-25).
    pub(crate) circle: Option<usize>,
    /// A cell arises in its own body (DEFOP-19).
    pub(super) cells: bool,
    /// A place that names it stands in a branch of an `if`, which may rest.
    pub(super) rests: bool,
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
        if !self.starts.is_empty() || !self.fns.is_empty() {
            self.name_of_defop(node, context);
        }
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
        let mut plain = self.tree.tops().binary_search(&node).is_ok()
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
        let Role::Defop(index) = self.out.roles[node] else {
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
                    Ok(())
                }
                Some(&Header::Lacks(part)) => Err(part),
                _ => unreachable!("define met every form on the top level"),
            };
        };
        let defop = &self.out.defops[index];
        let (params, types, body) = (
            defop.params.clone(),
            defop.types.clone(),
            defop.body.clone(),
        );
        let frame = self.frames.len();
        for (&param, declared) in params.iter().zip(&types) {
            self.out.roles[param] = Role::Param(declared.clone());
            self.out.order.push(param);
        }
        let names = self.parameters(node, &params, frame);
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
        // A default is a literal; it is checked at the definition (DEFOP-30).
        let defaults = self.out.defops[index].defaults.clone();
        for default in defaults.into_iter().flatten() {
            self.out.roles[default] = Role::Literal;
            self.out.order.push(default);
        }
        Ok(())
    }

    /// The `defop` on the top level: their names hold everywhere, before the walk begins.
    pub(super) fn define(&mut self) {
        let tree = self.tree;
        for &top in tree.tops() {
            let Item::Seq {
                bracket: Bracket::Round,
                children,
            } = &tree.nodes()[top].item
            else {
                continue;
            };
            if children.first().and_then(|&k| self.leaf(k)) != Some("defop") {
                continue;
            }
            let header = self.header(top, children);
            let name = children.get(1).and_then(|&k| self.leaf(k));
            let name = name.filter(|text| matches!(leaf::kind(text), Kind::Name | Kind::Blank));
            // What a call of its name means.
            let meaning = match header {
                Header::Read(defop) => {
                    let defaults = defop.defaults.iter().flatten();
                    self.out.defaults.extend(defaults);
                    self.out.defops.push(defop);
                    self.out.roles[top] = Role::Defop(self.out.defops.len() - 1);
                    Ok(self.out.defops.len() - 1)
                }
                Header::Wrong(line) => {
                    self.out.unread.insert(top);
                    // Whether a name twice among its parameters is a finding too (DEFOP-10), no
                    // rule says.
                    if self.twice_a_parameter(children) {
                        self.unstated(FN_FINDINGS);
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
            let Some(name) = name.filter(|text| leaf::kind(text) == Kind::Name) else {
                continue;
            };
            let line = self.line(top);
            let named = self.line(children[1]);
            // LET-10: a core form keeps its meaning, so no call means this `defop`.
            let core = CORE_FORMS.contains(&name);
            if core {
                if meaning.is_err() {
                    self.unstated(FN_FINDINGS);
                }
                self.out.findings.push(finding("E-NAME-04", named));
            }
            // DEFOP-12: at the definition, also where the name stands in the next line.
            let small = name.starts_with(|c: char| c.is_ascii_lowercase());
            if !small || name.starts_with("def") {
                // Whether a form that is written wrong has this finding too, no rule says.
                if self.unread.contains_key(&top) {
                    self.unstated(FN_FINDINGS);
                }
                self.out.findings.push(finding("E-NAME-04", line));
            }
            if core {
                continue;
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

    /// A type as a signature writes it: one of the plain ones, `(List A)` or `(Fn [A …] B)`
    /// (FN-28).
    pub(super) fn declared(&self, node: usize, depth: usize) -> Option<Declared> {
        let children = match &self.tree.nodes()[node].item {
            Item::Leaf(name) => return Declared::of(name),
            Item::Seq {
                bracket: Bracket::Round,
                children,
            } => children,
            Item::Seq { .. } => return None,
        };
        if let &[head, of] = children.as_slice()
            && self.leaf(head) == Some("List")
            && depth < DEEPEST_TYPE
        {
            return Some(Declared::List(Rc::new(self.declared(of, depth + 1)?)));
        }
        let &[head, arguments, result] = children.as_slice() else {
            return None;
        };
        let Item::Seq {
            bracket: Bracket::Square,
            children: entries,
        } = &self.tree.nodes()[arguments].item
        else {
            return None;
        };
        if self.leaf(head) != Some("Fn") || depth >= DEEPEST_TYPE {
            return None;
        }
        let arguments = entries.iter().map(|&k| self.declared(k, depth + 1));
        let arguments = arguments.collect::<Option<Vec<_>>>()?;
        let result = self.declared(result, depth + 1)?;
        Some(Declared::Function(Rc::new((arguments, result))))
    }

    /// `(defop name [(p Type) …] -> Type [:pure] body…)` (DEFOP-01, DEFOP-21).
    fn header(&self, node: usize, children: &[usize]) -> Header {
        match self.options(node, children) {
            Ok(options) => self.signature(node, children, options),
            // An option is wrong. Where the rest of the form is wrong too, in another line, no
            // rule says which of the two lines the finding names.
            Err(line) => match self.signature(node, children, Options::default()) {
                Header::Wrong(other) if other != line => Header::Lacks(FN_FINDINGS),
                _ => Header::Wrong(line),
            },
        }
    }

    /// DEFOP-21: every keyword before the body is an option, and after `:where` its vector. Else
    /// the line of the one that is none, stands there twice or has no body behind it.
    fn options(&self, node: usize, children: &[usize]) -> Result<Options, u32> {
        let (mut pure, mut gpu, mut bounded) = (false, false, false);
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
            first_of_body += 1 + usize::from(word == ":where");
        }
        if first_of_body > BODY && first_of_body >= children.len() {
            return Err(last);
        }
        Ok(Options {
            pure,
            gpu,
            bounded,
            first_of_body,
        })
    }

    /// The form of a `defop` with these options.
    fn signature(&self, node: usize, children: &[usize], options: Options) -> Header {
        let form = self.line(node);
        let Options {
            pure,
            gpu,
            bounded,
            first_of_body,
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
        if bounded {
            return Header::Lacks(part::of_head("definterface"));
        }
        let Some(result) = self.declared(result, 0) else {
            return Header::Lacks(self.lacking_type(result));
        };
        let (mut types, mut defaults) = (Vec::new(), Vec::new());
        for (declared, default) in written {
            let Some(of) = self.declared(declared, 0) else {
                return Header::Lacks(self.lacking_type(declared));
            };
            types.push(of);
            if let Some(default) = default {
                match self.leaf(default).map(leaf::kind) {
                    Some(
                        Kind::Name | Kind::FieldPath | Kind::Blank | Kind::NoNumber | Kind::Beyond,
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
            node,
            params,
            named,
            defaults,
            types,
            result,
            body: children[first_of_body..].to_vec(),
            pure,
            stateful: false,
            reads: false,
            reads_in_a_call: false,
            circle: None,
            cells: false,
            rests: false,
        })
    }

    /// The part that a type brings which [`Walk::declared`] does not read: the first one in it.
    pub(super) fn lacking_type(&self, node: usize) -> &'static str {
        let mut todo = vec![(node, 0)];
        while let Some((node, depth)) = todo.pop() {
            let children = match &self.tree.nodes()[node].item {
                Item::Leaf(name) if Declared::of(name).is_some() => continue,
                Item::Leaf(name) => return Self::part_of_type(name),
                Item::Seq { children, .. } => children,
            };
            let head = children.first().and_then(|&k| self.leaf(k)).unwrap_or("");
            if let ("List", &[_, of]) = (head, children.as_slice())
                && depth < DEEPEST_TYPE
            {
                todo.push((of, depth + 1));
                continue;
            }
            if head != "Fn" {
                return Self::part_of_type(head);
            }
            if depth >= DEEPEST_TYPE {
                return LARGE_TYPES;
            }
            let &[_, arguments, result] = children.as_slice() else {
                break;
            };
            let Item::Seq {
                bracket: Bracket::Square,
                children: entries,
            } = &self.tree.nodes()[arguments].item
            else {
                break;
            };
            let parts = entries.iter().chain([&result]).rev();
            todo.extend(parts.map(|&part| (part, depth + 1)));
        }
        // Not written as a type (TYPE-09).
        Self::part_of_type("")
    }

    fn part_of_type(name: &str) -> &'static str {
        match name {
            "Range" | "Array" | "Map" | "Set" | "Pool" => part::LIBRARY,
            "Vec2" | "Vec3" | "Vec4" | "IVec2" | "IVec3" | "Color" => part::LIBRARY,
            "Unit" | "Events" => part::of_head("send"),
            "Time" | "ShowTime" | "Duration" => part::of_head("now"),
            "Id" => part::of_head("new-id"),
            "Camera" => part::of_head("camera"),
            "Curve" | "Mesh" | "Canvas" => part::of_head("draw"),
            "Raster" | "Size" => part::of_head("rel"),
            // A variable of a type, which interfaces bound.
            name if name.len() == 1 => part::of_head("definterface"),
            // A record, or no type at all (TYPE-09), such as a list with a size (TYPE-15) or a
            // `Seq` (COLL-06).
            _ => part::of_head("defrecord"),
        }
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
