//! `defop` (`52-defop`): definitions, signatures and calls (DEFOP-01, DEFOP-02, DEFOP-06, DEFOP-10,
//! DEFOP-21, DEFOP-34, DEFOP-36, DEFOP-37, DEFOP-39), and the chain `|>` that is not written as one
//! (DEFOP-31, DEFOP-32).

use std::ops::Range;
use std::slice;
use std::sync::Arc;

use super::definitions::Meaning;
use super::effect::top_of;
use super::interface::Variable;
use super::texel::Dimensions;
use super::{
    CORE_FORMS, Context, Frame, Geometry, Hole, KERN_FORMS, Role, Step, TOP_LEVEL_FORMS, Walk,
    unknown,
};
use crate::check::LARGE_TYPES;
use crate::civil::Civil;
use crate::leaf::{self, Kind};
use crate::library::{INSERT, Input, REMOVE, SOME, Vector};
use crate::module;
use crate::native::{self, DEFNATIVE, Native};
use crate::op::Op;
use crate::part;
use crate::read::Tree;

/// A type that a definition names.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Declared {
    Int,
    Float,
    Bool,
    String,
    Keyword,
    /// `(List A)`: the type of the elements.
    List(Arc<Declared>),
    /// `(Option A)`: the type of what is in a `Some` (LIB-44).
    Option(Arc<Declared>),
    /// `(Result T E)`: the types of what is in an `Ok` and in an `Err` (FAIL-27).
    Result(Arc<[Declared; 2]>),
    /// `(Pair A B)`: the types of its parts (DATA-01).
    Pair(Arc<[Declared; 2]>),
    /// `(Map K V)`: the types of its keys and of its values (DATA-08).
    Map(Arc<[Declared; 2]>),
    Unit,
    ShowTime,
    Duration,
    /// Sound that is played as a whole (FILE-19).
    Audio,
    /// A text that is set (LETTER-08).
    Layout,
    /// What a `Folder` takes (FILE-88): with a picture a `WriteImage`, else a `WriteText`.
    ToWrite {
        is_a_picture: bool,
    },
    /// What an `OscOut` takes (DEVICE-90).
    OscMessage,
    /// A point of the wall clock, a day or a time of day (TIME-21).
    Civil(Civil),
    Id,
    /// `StrokeId` (LIB-58). Its values come from a `Pen` alone, which gives none yet (SRC-05).
    StrokeId,
    /// A vector (LIB-30), a colour (LIB-43) or a sample for two loudspeakers (STEREO-56).
    Vector(Vector),
    /// `(Events A)`: the type of what the events carry (PORT-05).
    Events(Arc<Declared>),
    /// `(GpuValue A)`, `(Texture A)` or `(Volume A)`: the type of the texels (RASTER-82).
    Raster(Dimensions, Arc<Declared>),
    /// `(Curve A)`, `(Mesh A)` or `(Anim A)`: the type of the vertices (DRAW-01, DRAW-16) or of the keys (ANIM-02).
    Geometry(Geometry, Arc<Declared>),
    /// `(Score A)`: the type of what its clips carry (SCORE-02).
    Score(Arc<Declared>),
    /// `(Clip A)`: the types of its fields in their order (SCORE-03).
    Clip(Arc<[Declared; 7]>),
    /// `(Edit A)`: the types of what its cases hold, a number and a clip (SCORE-28).
    Edit(Arc<[Declared; 2]>),
    Camera,
    /// `(Fn [A] B)` (FN-28): the types of the arguments and that of the result.
    Function(Arc<(Vec<Declared>, Declared)>),
    /// A record or an enum: this one of [`super::Scoped::types`].
    Named(usize),
    /// A variable of a type (TYPE-08): this one of [`super::Scoped::variables`].
    Variable(usize),
    /// No type stands there, which has its finding (TYPE-09), or one that nobody knows.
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
            "Id" => Declared::Id,
            _ => return None,
        })
    }

    /// A type of the library, which one of the program of the same name hides (MOD-30).
    fn of_the_library(name: &str) -> Option<Declared> {
        Some(match name {
            "ShowTime" => Declared::ShowTime,
            "Duration" => Declared::Duration,
            "Audio" => Declared::Audio,
            "Layout" => Declared::Layout,
            "WriteText" | "WriteImage" => Declared::ToWrite {
                is_a_picture: name == "WriteImage",
            },
            "OscMessage" => Declared::OscMessage,
            "Camera" => Declared::Camera,
            "StrokeId" => Declared::StrokeId,
            _ if let Some(of) = Civil::named(name) => Declared::Civil(of),
            _ => Declared::Vector(Vector::named(name)?),
        })
    }

    /// The types behind the head of one that is written with others, but for a function.
    pub(crate) fn args(&self) -> &[Declared] {
        match self {
            Declared::List(of)
            | Declared::Option(of)
            | Declared::Events(of)
            | Declared::Raster(_, of)
            | Declared::Geometry(_, of)
            | Declared::Score(of) => slice::from_ref(of),
            Declared::Result(of) | Declared::Pair(of) | Declared::Map(of) | Declared::Edit(of) => {
                &of[..]
            }
            Declared::Clip(of) => &of[..],
            _ => &[],
        }
    }

    /// The type of the clips that carry this.
    pub(crate) fn clip(what: Declared) -> Declared {
        let until = Declared::Option(Arc::new(Declared::Duration));
        let time = Declared::Duration;
        Declared::Clip(Arc::new([
            Declared::Int,
            what,
            time.clone(),
            until,
            time.clone(),
            time.clone(),
            time,
        ]))
    }

    /// The type of the edits of scores whose clips carry this.
    pub(crate) fn edit(what: Declared) -> Declared {
        Declared::Edit(Arc::new([Declared::Int, Declared::clip(what)]))
    }

    /// What the clips carry, where the type is made of that; else the type itself.
    pub(crate) fn carried(&self) -> &Declared {
        match self {
            Declared::Score(of) => of,
            Declared::Clip(of) => &of[1],
            Declared::Edit(of) => of[1].carried(),
            other => other,
        }
    }

    /// What a case of an enum that the language has holds where this is its type: `Some`, `None`, `Ok` or `Err`, or that
    /// of an edit.
    pub(crate) fn held_in(&self, case: usize) -> Option<&[Declared]> {
        Some(match (self, case) {
            (Declared::Option(of), SOME) => slice::from_ref(of),
            (Declared::Option(_), _) => &[],
            (Declared::Result(of), _) => slice::from_ref(&of[case]),
            (Declared::Edit(of), INSERT) => &of[1..],
            (Declared::Edit(of), REMOVE) => &of[..1],
            (Declared::Edit(of), _) => &of[..],
            _ => return None,
        })
    }

    /// The type with what this gives for each of them.
    pub(crate) fn with_args(&self, new: impl Fn(&Declared) -> Declared) -> Declared {
        let one = |of: &Declared| Arc::new(new(of));
        let two = |of: &[Declared; 2]| Arc::new(of.each_ref().map(&new));
        match self {
            Declared::List(of) => Declared::List(one(of)),
            Declared::Option(of) => Declared::Option(one(of)),
            Declared::Events(of) => Declared::Events(one(of)),
            Declared::Raster(raster, of) => Declared::Raster(*raster, one(of)),
            Declared::Geometry(kind, of) => Declared::Geometry(*kind, one(of)),
            Declared::Result(of) => Declared::Result(two(of)),
            Declared::Pair(of) => Declared::Pair(two(of)),
            Declared::Map(of) => Declared::Map(two(of)),
            Declared::Score(of) => Declared::Score(one(of)),
            Declared::Clip(of) => Declared::Clip(Arc::new(of.each_ref().map(&new))),
            Declared::Edit(of) => Declared::Edit(two(of)),
            other => other.clone(),
        }
    }

    /// Whether a function lies anywhere in it.
    pub(crate) fn holds_a_function(&self) -> bool {
        matches!(self, Declared::Function(_)) || self.args().iter().any(Declared::holds_a_function)
    }
}

/// What the types of one definition are read with, and what is found in them.
#[derive(Default)]
pub(super) struct Reading<'a> {
    /// In a signature a name that begins small is a variable of a type (TYPE-08): those it has so
    /// far. None in another definition.
    variables: Option<Vec<&'a str>>,
    /// Where no type stands (TYPE-09, TYPE-14, FN-30).
    wrong: Vec<usize>,
    /// Where a name of a type stands that nobody knows.
    unknown: Option<usize>,
    /// Where a type stands that the model knows and the engine cannot read, and why.
    lacks: Option<(usize, &'static str)>,
    /// What each raster is written to be one of, with the node of its type.
    texels: Vec<(Declared, usize)>,
    /// The same of the vertices of each curve and each mesh, and of the keys of each animation.
    vertices: Vec<(Geometry, Declared, usize)>,
    /// The same of the keys of each map.
    keys: Vec<(Declared, usize)>,
    /// The type of a curve, a mesh or an animation without that of its vertices or keys.
    bare: Vec<(Geometry, usize)>,
}

impl<'a> Reading<'a> {
    /// Whether a name with a capital letter that nobody knows stands in it (TYPE-09).
    pub(super) fn names_an_unknown(&self) -> bool {
        self.unknown.is_some()
    }

    /// Whether the model knows a type here that the engine lacks. That is no reason to stop any more then.
    pub(super) fn drops_what_the_engine_lacks(&mut self) -> bool {
        self.lacks.take().is_some()
    }

    /// Of a signature that has these variables from the start.
    pub(super) fn signature(variables: impl IntoIterator<Item = &'a str>) -> Reading<'a> {
        Reading {
            variables: Some(variables.into_iter().collect()),
            ..Reading::default()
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
    /// The leaves of the options.
    words: Vec<usize>,
}

/// Where the body of a `defop` without options begins: after its head, name, parameters, `->` and
/// type.
const BODY: usize = 5;

/// A parameter as it is written: the leaf of its name, its type, its keyword and its default.
pub(crate) struct Parameter {
    name: usize,
    pub(crate) of: usize,
    pub(crate) keyword: Option<usize>,
    default: Option<usize>,
}

/// A `defop` on the top level that is written as one: parameters with the types of [`Declared`], the named
/// ones after the positional ones (DEFOP-22, DEFOP-23), such a result, at most `:pure` and `:where`, and a
/// body (DEFOP-01). Or a method, as its interface declares it or as an instance defines it (IFACE-06).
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
    pub(crate) named: Vec<String>,
    /// For each parameter, what stands for a missing argument (DEFOP-30, DEFOP-33).
    pub(crate) defaults: Vec<Option<usize>>,
    pub(crate) types: Vec<Declared>,
    pub(crate) result: Declared,
    pub(crate) body: Vec<usize>,
    /// The checker gives its body types. It does not look at an option that the model does not know, nor at a method in
    /// an instance of what is no interface of the program.
    pub(crate) is_typed: bool,
    /// It stands in an instance of an interface whose name is like a hole, or two methods there have its name: nothing
    /// says what its parameters are and what it gives (FIND-12, TYPE-33).
    pub(crate) fits_anything: bool,
    /// The parameters of a method in an instance of which the interface says nothing: each is like a hole. And whether it
    /// says nothing of what the method gives (IFACE-41).
    pub(crate) holes: Vec<usize>,
    pub(crate) gives_anything: bool,
    /// It promises to be pure (PURE-16).
    pub(super) pure: bool,
    /// It is a method of an instance: it reads nothing and has no state (PURE-22).
    pub(crate) free: bool,
    /// It is an own sign: this operator, for the types of its parameters (SIGN-01), also where only the repair shows for
    /// which types that is (FIND-12).
    pub(crate) sign: Option<Op>,
    /// State arises in it or in what it calls (DEFOP-19).
    pub(crate) stateful: bool,
    /// A cell arises in its own body, or the bit of a context that a call there reads (DEFOP-18).
    pub(super) has_cells: bool,
    /// It reads `(entered?)` in the context of its call (DEFOP-17).
    pub(crate) reads: bool,
    /// The circle of calls and bare names it lies on, if it is recursive (PURE-25).
    pub(crate) circle: Option<usize>,
    /// Its calls count for the depth (PURE-31): it lies on such a circle, or on one through a method,
    /// which leads to that of each instance.
    pub(crate) is_counted: bool,
    /// A call of it that stands in a branch, which may rest.
    pub(super) resting: Option<usize>,
    /// A call of it computes over rasters texel by texel (RASTER-31, IFACE-36).
    pub(crate) is_lifted: bool,
}

impl Defop {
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
            is_typed: true,
            fits_anything: false,
            holes: Vec::new(),
            gives_anything: false,
            pure: false,
            free: false,
            sign: None,
            stateful: false,
            has_cells: false,
            reads: false,
            circle: None,
            is_counted: false,
            resting: None,
            is_lifted: false,
        }
    }

    /// How many parameters stand by their position (DEFOP-22).
    pub(crate) fn positional(&self) -> usize {
        self.params.len() - self.named.len()
    }

    /// The parameter that this keyword names.
    pub(crate) fn number_of(&self, word: &str) -> Option<usize> {
        let named = self.named.iter().position(|name| name == word)?;
        Some(self.positional() + named)
    }

    /// The number of the parameter that the argument with this number among those of a call goes to, also where they do
    /// not fit the parameters: then there may be none.
    pub(crate) fn takes(&self, tree: &Tree<'_>, args: &[usize], arg: usize) -> Option<usize> {
        match arg.checked_sub(self.positional()) {
            None => Some(arg),
            Some(named) if named % 2 == 1 => self.number_of(tree.keyword(args[arg - 1])?),
            Some(_) => None,
        }
    }
}

/// The types that belong to no library (`54-types`).
const OF_THE_CORE: [&str; 7] = ["Int", "Float", "Bool", "String", "Keyword", "Unit", "Id"];

impl Tree<'_> {
    /// Whether a `_` stands at this node.
    pub(crate) fn is_blank(&self, node: usize) -> bool {
        let text = self.leaf(node);
        text.is_some_and(|text| leaf::kind(text) == Kind::Blank)
    }

    /// Whether a leaf may be the name of a definition or of a parameter, which `_` stands for too.
    pub(crate) fn is_name_or_blank(&self, node: usize) -> bool {
        self.leaf(node)
            .is_some_and(|text| matches!(leaf::kind(text), Kind::Name | Kind::Blank))
    }

    /// Whether a form has the head, the name, the parameters, the type and the body of a `defop` (DEFOP-01,
    /// DEFOP-36, DEFOP-37), whatever its options are: each parameter is a keyword or begins as `(name Type …)`
    /// does.
    pub(crate) fn is_a_defop(&self, children: &[usize]) -> bool {
        let is_parameter = |&entry: &usize| {
            let named = self.call_of(entry).filter(|of| of.len() > 1);
            self.keyword(entry).is_some() || named.is_some_and(|of| self.is_name_or_blank(of[0]))
        };
        children.len() > BODY
            && self.is_name_or_blank(children[1])
            && self.leaf(children[3]) == Some("->")
            && self
                .square(children[2])
                .is_some_and(|of| of.iter().all(is_parameter))
    }

    /// The parameters of a `defop`: `(p Type)`, or its keyword and `(p Type :default value)`, whose name
    /// and keyword are one (TYPE-12). None where they are not written so.
    pub(crate) fn parameters(&self, vector: usize) -> Option<Vec<Parameter>> {
        let mut entries = self.square(vector)?.iter();
        let mut parameters = Vec::new();
        while let Some(&entry) = entries.next() {
            let keyword = self.keyword(entry).map(|_| entry);
            let written = match keyword {
                Some(_) => *entries.next()?,
                None => entry,
            };
            let (name, of, default) = match *self.call_of(written)? {
                [name, of] => (name, of, None),
                [name, of, word, default]
                    if keyword.is_some() && self.leaf(word) == Some(":default") =>
                {
                    (name, of, Some(default))
                }
                _ => return None,
            };
            if let Some(word) = self.keyword(entry) {
                // With the prefix of a module too, which MOD-24 reports.
                let word = match self.nodes()[name].prefix() {
                    Some(_) => word.split_once('/').map(|(_, name)| name),
                    None => word.strip_prefix(':'),
                };
                if word != self.leaf(name).map(module::written) {
                    return None;
                }
            }
            parameters.push(Parameter {
                name,
                of,
                keyword,
                default,
            });
        }
        Some(parameters)
    }
}

impl<'t, 'a> Walk<'t, 'a> {
    /// A call of a `defop` (DEFOP-02).
    pub(super) fn call(&mut self, node: usize, defop: usize, children: &[usize], context: Context) {
        let written = &children[1..];
        let (args, walked, fits) = match self.arguments(defop, written) {
            Some((args, walked)) => (args, walked, true),
            None => {
                let of = &self.out.defops[defop];
                let is_no_word = |&&k: &&usize| self.keyword(k).is_none();
                let args: Vec<usize> = match of.named.is_empty() {
                    true => written.to_vec(),
                    false => written.iter().filter(is_no_word).copied().collect(),
                };
                (args.clone(), args, false)
            }
        };
        self.name_of_defop(node, context);
        if context.rests {
            self.out.defops[defop].resting.get_or_insert(node);
        }
        self.out.roles[node] = Role::Call {
            defop,
            args,
            fits,
            branch: context.branch,
            reader: context.reader,
        };
        self.children(node, &walked, context);
    }

    /// The arguments of a call of a `defop` in the order of the parameters, and those that are written, in
    /// the order of the text (DEFOP-24, DEFOP-25, DEFOP-33). None where they do not fit (DEFOP-34).
    fn arguments(&self, defop: usize, written: &[usize]) -> Option<(Vec<usize>, Vec<usize>)> {
        let of = &self.out.defops[defop];
        if of.named.is_empty() {
            let fits = written.len() == of.params.len();
            return fits.then(|| (written.to_vec(), written.to_vec()));
        }
        let positional = of.positional();
        if written.len() < positional {
            return None;
        }
        let mut slots: Vec<Option<usize>> = vec![None; of.params.len()];
        let mut walked = written[..positional].to_vec();
        for (slot, &arg) in slots.iter_mut().zip(&walked) {
            *slot = Some(arg);
        }
        for pair in written[positional..].chunks(2) {
            let &[word, value] = pair else {
                return None;
            };
            let k = of.number_of(self.keyword(word)?)?;
            if slots[k].replace(value).is_some() {
                return None;
            }
            walked.push(value);
        }
        let slots = slots.into_iter().zip(&of.defaults);
        let args = slots.map(|(slot, &default)| slot.or(default));
        Some((args.collect::<Option<Vec<_>>>()?, walked))
    }

    /// A definition of an operator, a type or an interface, an instance or a `derive` that the walk meets.
    /// Beside the top level it is none (DEFOP-06, REC-12), and one that is not written as its chapter says
    /// has its findings; nothing in either is read.
    pub(super) fn definition(&mut self, node: usize) {
        if self.tree.tops().binary_search(&node).is_err() {
            return match self.tree.head(node) {
                Some("instance" | "derive") => {
                    self.broken(node, "E-FORM-04", &[], Context::default());
                }
                _ => {
                    self.found("E-FORM-04", self.line(node));
                    self.unread_definition(node);
                }
            };
        }
        if let Some(lines) = self.wrong.remove(&node) {
            for line in lines {
                self.found("E-FORM-03", line);
            }
            return self.apart(node, &[], Context::default());
        }
        if matches!(self.out.roles[node], Role::Defop(_)) {
            self.operator(node);
        }
        let methods = self.methods.remove(&node).unwrap_or_default();
        self.steps
            .extend(methods.into_iter().rev().map(Step::Method));
    }

    /// The defaults and the body of a `defop`, or the body of a method of an instance, which see the
    /// parameters; a default sees them only to be told that it may not (DEFOP-39).
    pub(super) fn operator(&mut self, node: usize) {
        let Role::Defop(index) = self.out.roles[node] else {
            unreachable!("an operator that is read")
        };
        let defop = &self.out.defops[index];
        let mut params: Vec<usize> = defop.params.clone();
        let body = defop.body.clone();
        let defaults: Vec<usize> = defop.defaults.iter().copied().flatten().collect();
        // Of one with an option that nobody knows the model reads neither (box `options`).
        let is_read = defop.is_typed;
        for &param in &params {
            self.out.roles[param] = Role::Param;
            self.out.order.push(param);
        }
        // In the order of the text, in which a named one can stand before one that is not.
        params.sort_unstable();
        let frame = self.frames.len();
        let names = self.parameters(node, &params, node, frame);
        self.frames.push(Frame { ready: 0, names });
        self.steps.push(Step::Exit(frame));
        self.steps.push(Step::Leave(node));
        for &expression in body.iter().rev() {
            self.steps.push(Step::Enter(expression, Context::default()));
        }
        self.steps.push(Step::Ready(frame, usize::MAX));
        for &default in defaults.iter().rev().filter(|_| is_read) {
            self.steps.push(Step::Enter(default, Context::default()));
        }
    }

    /// Whether it is a `defop` with an option that the model does not know (box `options`): it reads neither the
    /// names of its parameters nor its body.
    pub(super) fn has_an_option_nobody_knows(&self, form: usize) -> bool {
        let is_untyped =
            matches!(self.out.roles[form], Role::Defop(k) if !self.out.defops[k].is_typed);
        // Not a method of an instance.
        is_untyped && self.tree.parent(form).is_none()
    }

    /// Reads a `defop` on the top level: its name holds everywhere, before the walk begins.
    pub(super) fn define_defop(&mut self, top: usize, children: &[usize]) {
        let lines = self.wrong_lines(top, children);
        if !lines.is_empty() {
            self.wrong.insert(top, lines);
            return;
        }
        let options = self.options(children);
        let parameters = self.tree.parameters(children[2]).expect("it is read");
        let (positional, named): (Vec<Parameter>, Vec<Parameter>) =
            parameters.into_iter().partition(|of| of.keyword.is_none());
        let words = named.iter().filter_map(|of| self.keyword(of.keyword?));
        let words: Vec<String> = words.map(str::to_string).collect();
        let parameters: Vec<Parameter> = positional.into_iter().chain(named).collect();
        let mut reading = Reading::signature([]);
        // What the model does not know of the options keeps it from the signature (box `options`).
        let is_typed = !options.gpu;
        let (types, result) = match is_typed {
            true => {
                let types = parameters
                    .iter()
                    .map(|of| self.declared(of.of, 0, &mut reading));
                let types: Vec<Declared> = types.collect();
                (types, self.declared(children[4], 0, &mut reading))
            }
            false => {
                self.open_at(top, OPTIONS);
                (vec![Declared::Untyped; parameters.len()], Declared::Untyped)
            }
        };
        self.read_types(&reading);
        let variables = self.bounds(top, options.bounds, reading.variables());
        for of in &parameters {
            if let Some(default) = of.default {
                self.out.defaults.insert(default);
                self.out.stand_ins.insert(of.name, default);
            }
        }
        self.out.roles[top] = Role::Defop(self.out.defops.len());
        self.out.defops.push(Defop {
            variables,
            named: words,
            defaults: parameters.iter().map(|of| of.default).collect(),
            body: match is_typed {
                true => children[options.first_of_body..].to_vec(),
                false => Vec::new(),
            },
            is_typed,
            pure: options.pure,
            sign: match self.definitions.signs.contains_key(&top) {
                true => self.leaf(children[1]).and_then(Op::of_a_sign),
                false => None,
            },
            ..Defop::new(
                top,
                parameters.iter().map(|of| of.name).collect(),
                types,
                result,
            )
        });
    }

    /// The variables of the types of a signature, with what `:where` says they need (IFACE-03).
    fn bounds(&mut self, top: usize, bounds: Option<usize>, variables: &[&str]) -> Range<usize> {
        let first = self.out.variables.len();
        let variables = variables.iter().map(|name| Variable::new(name, top, true));
        self.out.variables.extend(variables);
        for (interface, variable) in bounds.and_then(|k| self.tree.bounds(k)).unwrap_or_default() {
            let mut of = self.out.variables[first..].iter();
            // One that no type of the signature brings stands in one that cannot be read (IFACE-17).
            if let Some(of) = of.position(|of| of.name == variable) {
                self.needs(first + of, interface);
            }
        }
        first..self.out.variables.len()
    }

    /// Whether the node stands in a declaration whose head the program defines, such as the name of a record or a
    /// case (REC-15).
    fn is_in_a_declaration_of_its_own(&self, node: usize) -> bool {
        let top = top_of(self.tree, node);
        let head = self.tree.head(top);
        head.is_some_and(|head| self.definitions.meanings.contains_key(head))
            && unknown::declares(self.tree, top)
    }

    /// The findings on the types of a definition (TYPE-09), and whether it names one that nobody knows.
    pub(super) fn read_types(&mut self, reading: &Reading<'a>) {
        // What the declaration of a record or a case means, no rule says, and nothing of its types either (REC-15).
        let is_looked_at = |node: usize| !self.is_in_a_declaration_of_its_own(node);
        let [texels, keys] = [&reading.texels, &reading.keys].map(|of| {
            let of = of.iter().filter(|(_, node)| is_looked_at(*node));
            of.cloned().collect::<Vec<(Declared, usize)>>()
        });
        let vertices = reading.vertices.iter();
        let vertices: Vec<(Geometry, Declared, usize)> = vertices
            .filter(|(_, _, node)| is_looked_at(*node))
            .cloned()
            .collect();
        let is_typed =
            |node: usize| !self.untyped.iter().any(|of| of.contains(&node)) && is_looked_at(node);
        let bare = reading.bare.iter().copied();
        let bare: Vec<(Geometry, usize)> = bare.filter(|&(_, node)| is_typed(node)).collect();
        let wrong = reading.wrong.iter().copied();
        let wrong: Vec<usize> = wrong.filter(|&node| is_typed(node)).collect();
        self.out.texels.extend(texels);
        self.out.vertices.extend(vertices);
        self.out.keys.extend(keys);
        for (of, node) in bare {
            self.of_a_type(of.finding(), self.line(node)); // DRAW-02, DRAW-18, ANIM-04
        }
        for node in wrong {
            self.of_a_type("E-TYP-03", self.line(node));
        }
        if let Some(node) = reading.unknown {
            self.open_at(node, part::LIBRARY);
        }
        if let Some((node, part)) = reading.lacks {
            self.unstated_at(node, part);
        }
    }

    /// A type as a definition writes it: one of the plain ones, a record or an enum of the program,
    /// `(List A)` or `(Fn [A …] B)` (FN-28).
    pub(super) fn declared(
        &self,
        node: usize,
        depth: usize,
        reading: &mut Reading<'a>,
    ) -> Declared {
        if depth > DEEPEST_TYPE {
            reading.lacks.get_or_insert((node, LARGE_TYPES));
            return Declared::Untyped;
        }
        if let Some(name) = self.name(node) {
            return self.named_type(node, name, reading);
        }
        let written = self.call_of(node).and_then(|children| {
            let (&head, args) = children.split_first()?;
            Some((self.name(head)?, args))
        });
        match written {
            // `(x/T Int)` is no type (FAIL-42).
            Some((head, _))
                if self.definitions.holes.contains_key(head) && !module::is_prefixed(head) =>
            {
                Declared::Untyped
            }
            Some(("List", &[of])) if !self.definitions.types.contains_key("List") => {
                Declared::List(Arc::new(self.declared(of, depth + 1, reading)))
            }
            Some(("Option", &[of])) if !self.definitions.types.contains_key("Option") => {
                Declared::Option(Arc::new(self.declared(of, depth + 1, reading)))
            }
            Some(("Events", &[of])) if !self.definitions.types.contains_key("Events") => {
                Declared::Events(Arc::new(self.declared(of, depth + 1, reading)))
            }
            Some(("Result", args @ ([_] | [_, _])))
                if !self.definitions.types.contains_key("Result") =>
            {
                // `(Result T)` means `(Result T Error)` (FAIL-27).
                let error = Declared::Named(self.out.error);
                let mut parts = args.iter().map(|&of| self.declared(of, depth + 1, reading));
                let value = parts.next().expect("one at least");
                Declared::Result(Arc::new([value, parts.next().unwrap_or(error)]))
            }
            Some((head @ ("Pair" | "Map"), &[first, second]))
                if !self.definitions.types.contains_key(head) =>
            {
                let parts = [first, second].map(|of| self.declared(of, depth + 1, reading));
                if head == "Pair" {
                    return Declared::Pair(Arc::new(parts));
                }
                reading.keys.push((parts[0].clone(), node));
                Declared::Map(Arc::new(parts))
            }
            Some((head @ ("Score" | "Clip" | "Edit"), &[of]))
                if !self.definitions.types.contains_key(head) =>
            {
                let what = self.declared(of, depth + 1, reading);
                match head {
                    "Score" => Declared::Score(Arc::new(what)),
                    "Clip" => Declared::clip(what),
                    _ => Declared::edit(what),
                }
            }
            Some((head, &[of]))
                if let Some(raster) = Dimensions::of(head)
                    && !self.definitions.types.contains_key(head) =>
            {
                let texel = self.declared(of, depth + 1, reading);
                reading.texels.push((texel.clone(), node));
                Declared::Raster(raster, Arc::new(texel))
            }
            Some((head, args @ ([] | [_])))
                if let Some(geometry) = Geometry::of(head)
                    && !self.definitions.types.contains_key(head) =>
            {
                let Some(&of) = args.first() else {
                    reading.bare.push((geometry, node));
                    return Declared::Untyped;
                };
                let vertex = self.declared(of, depth + 1, reading);
                reading.vertices.push((geometry, vertex.clone(), node));
                Declared::Geometry(geometry, Arc::new(vertex))
            }
            Some(("Fn", &[arguments, result])) if self.square(arguments).is_some() => {
                let entries = self.square(arguments).expect("a vector").iter();
                let arguments = entries.map(|&k| self.declared(k, depth + 1, reading));
                let arguments = arguments.collect();
                let result = self.declared(result, depth + 1, reading);
                Declared::Function(Arc::new((arguments, result)))
            }
            Some((head, _)) if self.may_be_a_type(node, head, reading) => Declared::Untyped,
            // The type of an entry of a declaration may still be open.
            None if self.is_a_hole(node) && self.in_a_declaration(node) => Declared::Untyped,
            _ => {
                reading.wrong.push(node);
                Declared::Untyped
            }
        }
    }

    /// The type that a name alone means.
    fn named_type(&self, node: usize, name: &'a str, reading: &mut Reading<'a>) -> Declared {
        // What stands behind a prefix that names no module of the program, MOD-23 or MOD-46 reports.
        if module::is_prefixed(name) || self.definitions.holes.contains_key(name) {
            return Declared::Untyped;
        }
        if let Some(plain) = Declared::of(name) {
            return plain;
        }
        // TYPE-08: in a signature a small name is a variable of a type.
        if leaf::begins_small(name)
            && let Some(variables) = &mut reading.variables
        {
            let known = variables.iter().position(|of| *of == name);
            let number = known.unwrap_or(variables.len());
            if known.is_none() {
                variables.push(name);
            }
            return Declared::Variable(self.out.variables.len() + number);
        }
        if let Some(&of) = self.definitions.types.get(name) {
            return Declared::Named(of);
        }
        if name == "Weekday" {
            return Declared::Named(self.out.weekday);
        }
        if name == "Error" {
            return Declared::Named(self.out.error);
        }
        if let Some(of) = Declared::of_the_library(name) {
            return of;
        }
        if let Some(of) = self.record_of_the_library(name) {
            return Declared::Named(of);
        }
        if let Some(of) = Input::named(name) {
            return Declared::Named(self.out.input(of));
        }
        if let Some(geometry) = Geometry::of(name) {
            reading.bare.push((geometry, node));
            return Declared::Untyped;
        }
        if leaf::begins_with_a_capital(name) && !["Op", "Seq", "Result"].contains(&name) {
            reading.unknown.get_or_insert(node);
        } else {
            reading.wrong.push(node);
        }
        Declared::Untyped
    }

    /// Whether a call with this head at the place of a type is one that the library may know; otherwise no
    /// type stands there (TYPE-09, TYPE-14).
    fn may_be_a_type(&self, node: usize, head: &str, reading: &mut Reading<'a>) -> bool {
        let is_defined = self.definitions.types.contains_key(head)
            || ["Weekday", "Error"].contains(&head)
            || Input::named(head).is_some();
        if is_defined || ["Op", "Seq", "Fn", "List"].contains(&head) || Declared::of(head).is_some()
        {
            return false;
        }
        // FAIL-28.
        if head == "Result" {
            return false;
        }
        let may_be_one = leaf::begins_with_a_capital(head);
        if may_be_one {
            reading.unknown.get_or_insert(node);
        }
        may_be_one
    }

    /// The lines of the findings on a `defop` that is not written as one (DEFOP-01, DEFOP-21, IFACE-06,
    /// IFACE-17, NATIVE-22); none where it is. What stands wrong in its options is found at the option.
    pub(super) fn wrong_lines(&self, node: usize, children: &[usize]) -> Vec<u32> {
        let form = vec![self.line(node)];
        if !self.tree.is_a_defop(children) {
            return form;
        }
        if let Some(line) = self.wrong_option(children) {
            return vec![line];
        }
        let Some(parameters) = self.tree.parameters(children[2]) else {
            return form;
        };
        if let Some(options) = native::options(self.tree, children)
            && let Err(wrong) = Native::read(self.tree, options)
        {
            return vec![wrong.map_or(form[0], |option| self.line(option))];
        }
        let Some(bounds) = self.options(children).bounds else {
            return Vec::new();
        };
        let Some(bounds) = self.tree.bounds(bounds) else {
            return form;
        };
        let types = parameters.iter().map(|of| of.of).chain([children[4]]);
        let named: Vec<&str> = types.flat_map(|of| self.names_within(of)).collect();
        let unbound = bounds.iter().filter(|(_, name)| !named.contains(name));
        unbound.map(|_| form[0]).collect()
    }

    /// The names that stand in a written type, however deep.
    pub(super) fn names_within(&self, node: usize) -> impl Iterator<Item = &'a str> {
        let nodes = node..self.tree.end(node);
        nodes.filter_map(|k| self.leaf(k))
    }

    /// The keywords before the body: every one is an option, and after `:where` stands what it takes.
    fn options(&self, children: &[usize]) -> Options {
        let mut options = Options {
            pure: false,
            gpu: false,
            bounds: None,
            first_of_body: BODY,
            words: Vec::new(),
        };
        while let Some(&k) = children.get(options.first_of_body)
            && let Some(word) = self.keyword(k)
        {
            options.words.push(k);
            options.pure |= word == ":pure";
            options.gpu |= word == ":gpu";
            options.first_of_body += 1;
            if word == ":where" {
                let value = children.get(options.first_of_body).copied();
                options.bounds = options.bounds.or(value);
                options.first_of_body += 1;
            }
        }
        options
    }

    /// The line of an option that is none, of one that stands there twice, or of the last one where no body
    /// follows (DEFOP-21).
    fn wrong_option(&self, children: &[usize]) -> Option<u32> {
        let Options {
            words,
            first_of_body,
            ..
        } = self.options(children);
        let text = |k: usize| self.leaf(k).expect("a keyword");
        let is_known = |&&k: &&usize| [":pure", ":gpu", ":where"].contains(&text(k));
        let unknown = words.iter().find(|k| !is_known(k));
        let mut before = Vec::new();
        let twice = words.iter().find(|&&k| {
            let is_there = before.contains(&text(k));
            before.push(text(k));
            is_there
        });
        let last = words.last().filter(|_| first_of_body >= children.len());
        let wrong = unknown.or(twice).or(last);
        wrong.map(|&k| self.line(k))
    }

    /// The bare name of a `defop` is a function value (FN-16); what a field path on it means, its type says.
    pub(super) fn bare_name(&mut self, node: usize, defop: usize, context: Context) {
        self.out.roles[node] = Role::Bare {
            defop,
            branch: context.branch,
            reader: context.reader,
        };
        self.out.order.push(node);
        self.name_of_defop(node, context);
    }

    /// A call of a name that a definition gives, or that name as a value.
    pub(super) fn meant(
        &mut self,
        node: usize,
        meaning: Meaning,
        children: &[usize],
        context: Context,
    ) {
        self.out.defined.push(node);
        let word = children.first().copied().unwrap_or(node);
        let name = module::without_fields(self.leaf(word).expect("a name"));
        let has_two = self.definitions.holes.get(name).copied();
        let has_two = has_two.or(self.is_brought_twice(word).then_some(true));
        if let Some(has_two) = has_two {
            self.out.of_holes.insert(node, has_two);
        }
        match (meaning, children) {
            (Meaning::Operator(of), []) => self.bare_name(node, of, context),
            (Meaning::Operator(of), _) => self.call(node, of, children, context),
            (Meaning::Builder(_), []) => {
                self.out.roles[node] = Role::BareBuilder;
                self.out.order.push(node);
            }
            (Meaning::Builder(builder), _) => self.build(node, builder, &children[1..], context),
            (
                Meaning::Hole
                | Meaning::HoleOfAMethod
                | Meaning::Unbuilt
                | Meaning::UnbuiltCase
                | Meaning::Unread,
                _,
            ) => {
                let place = self.place(node);
                self.out.effects.of_holes.push((place, word));
                let args = children.get(1..).unwrap_or(&[]).to_vec();
                self.children(node, &args, context);
                let of = match meaning {
                    Meaning::Unbuilt => Hole::Builder,
                    Meaning::UnbuiltCase => Hole::Case,
                    Meaning::Unread => Hole::Defop,
                    Meaning::HoleOfAMethod => Hole::Method,
                    _ => Hole::Anything,
                };
                self.out.roles[node] = Role::Hole { args, of };
            }
        }
    }

    /// Whether this is the bare name of a type or of what builds a value, which nothing around it binds.
    pub(super) fn is_a_bare_builder(&self, node: usize) -> bool {
        let name = self
            .leaf(node)
            .filter(|name| leaf::kind(name) == Kind::Name);
        let Some(name) = name.filter(|name| !self.is_hidden_here(node, name)) else {
            return false;
        };
        match self.defined(node, name) {
            Some(meaning) => matches!(
                meaning,
                Meaning::Builder(_) | Meaning::Unbuilt | Meaning::UnbuiltCase
            ),
            None => super::is_built_by_the_library(name) || OF_THE_CORE.contains(&name),
        }
    }

    /// A chain `|>`. One that is written as DEFOP-31 shows it is noted: the calls it stands for take its place before
    /// the walk begins anew. Of any other the value and what the steps hold are read, but nothing in a step that binds
    /// names (FIND-10).
    pub(super) fn chain(&mut self, node: usize, context: Context) {
        if self
            .tree
            .is_a_chain(node, |head| self.is_a_form_in_a_chain(head))
        {
            self.out.chains.push(node);
            return self.apart(node, &[], context);
        }
        let parts = self.expressions_in_chain(node, context);
        self.found("E-FORM-03", self.line(node));
        self.apart_in(node, &parts);
    }

    /// Whether the language means a form with this head of a step, and not a name of the program: a core form is never
    /// bound, the head of a rewrite may be (LET-10, LET-11), and `defnative`.
    fn is_a_form_in_a_chain(&self, head: &str) -> bool {
        let is_bound = || {
            self.definitions.meanings.contains_key(head)
                || self.sight.get(head).is_some_and(|of| !of.is_empty())
        };
        (head == DEFNATIVE || KERN_FORMS.contains(&head))
            && (CORE_FORMS.contains(&head) || !is_bound())
    }

    /// The value and what the steps hold, also in a step that is a chain itself. What binds names or defines something is
    /// no step of one, and nobody says what stands in it.
    fn expressions_in_chain(&mut self, node: usize, context: Context) -> Vec<(usize, Context)> {
        let tree = self.tree;
        let mut parts = Vec::new();
        // Each with whether it is a step, and no value.
        let mut todo = vec![(node, true)];
        while let Some((node, is_a_step)) = todo.pop() {
            // A call without a name is an expression of its own, also here.
            let call = tree
                .call_of(node)
                .filter(|call| is_a_step && tree.leaf(call[0]).is_some());
            // `for-each` is a form, too, which only may be a stage of a chain.
            let is_a_form = |head: &str| head == "for-each" || self.is_a_form_in_a_chain(head);
            let form = |head: usize| self.leaf(head).filter(|of| is_a_form(of));
            match call.map(|call| (form(call[0]), call)) {
                Some((Some(head), _))
                    if BINDING.contains(&head)
                        || TOP_LEVEL_FORMS.contains(&head)
                        || head == DEFNATIVE => {}
                Some((Some("|>"), call)) => {
                    // One alone may be the value or a step.
                    let first = if call.len() > 2 { 2 } else { 1 };
                    todo.extend(call[first..].iter().rev().map(|&step| (step, true)));
                    todo.extend(call[1..first].iter().map(|&value| (value, false)));
                }
                Some((Some("cond"), _)) => {
                    let inside = self.expressions_in_cond(node).into_iter();
                    parts.extend(inside.map(|of| (of, context)));
                }
                // What stands behind the first part of an `if` is a branch, also here (ENTER-02).
                Some((Some("if"), [_, condition, branches @ ..])) => {
                    parts.push((*condition, context));
                    let each = branches.iter();
                    parts.extend(each.map(|&of| (of, self.branch_of(node, of, context))));
                }
                Some((_, call)) => parts.extend(call[1..].iter().map(|&of| (of, context))),
                None => parts.push((node, context)),
            }
        }
        parts
    }
}

/// The forms that bind names in an expression.
const BINDING: [&str; 5] = ["let", "fn", "for-each", "match", "xfade"];

/// The box of the model at an option of a `defop` that it does not know.
const OPTIONS: &str = "options";
