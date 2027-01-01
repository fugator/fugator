//! The types, and how two become one (TYPE-02, TYPE-20).
//!
//! A type is a name with the types it is made of ([`Name`]), such as `(List Int)`, or a variable that
//! something else fixes ([`Variable`]). Two types become one by fixing what is open in them, all or
//! nothing: a trail remembers every step, so that an attempt that fails leaves nothing behind
//! (TYPE-20). No walk over types here calls itself without a bound: a program can write types that
//! are deeper than its stack, and types that share their parts are exponentially large written out,
//! so the walks are counted ([`Types::is_large`]).

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use crate::civil::Civil;
use crate::library::Vector;
use crate::scope::{Declared, Dimensions, Geometry};

/// A type: a variable, this one of [`Types::vars`], or this one of [`Types::cons`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Type {
    Var(u32),
    Con(u32),
}

/// The name of a type, without the types it is made of.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Name {
    /// A hole: it fits every type and fixes none (TYPE-06, TYPE-07).
    Any,
    Int,
    Float,
    Bool,
    String,
    Keyword,
    Unit,
    Id,
    /// `StrokeId` (LIB-58).
    StrokeId,
    /// A point of show time, and a span of it (TIME-02).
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
    /// A vector (LIB-30) or a colour (LIB-43).
    Vector(Vector),
    /// A function: the types of its parameters, then that of its result.
    Function,
    List,
    Pool,
    /// What is in a `Some` (LIB-44).
    Option,
    /// What is in an `Ok` and what in an `Err` (FAIL-27).
    Result,
    /// A pair of values of two types (DATA-01).
    Pair,
    /// From keys of a type to values of one (DATA-08).
    Map,
    /// Made of what the clips carry: a score, one of its clips, and a change of it (SCORE-02, SCORE-03, SCORE-28).
    Score,
    Clip,
    Edit,
    /// The events of a port (PORT-05).
    Events,
    /// An element of what `retain` gives (FADE-42): the type of its value.
    Retained,
    /// A record or an enum of the program: this one of [`crate::scope::Scoped::types`]. Each is a type
    /// of its own (REC-08).
    Defined(usize),
    /// A type variable of the signature around: one type, whichever (TYPE-08), this one of
    /// [`crate::scope::Scoped::variables`].
    Rigid(usize),
    /// A size of so many dimensions (RASTER-04), the place of a texel (RASTER-09), and a raster of texels of
    /// a type (RASTER-82): of none a value on the GPU, `(GpuValue T)`, of two a `(Texture T)`, of three a
    /// `(Volume T)`.
    Size(Dimensions),
    Place(Dimensions),
    Raster(Dimensions),
    /// What is made of vertices of a type (DRAW-01, DRAW-16).
    Geometry(Geometry),
    /// A camera (CAM-03), and the place of a stroke that `:fragment` gets (DRAW-65).
    Camera,
    StrokePoint,
    /// A record of rasters, which has no name (DRAW-48): the names of its fields are these of
    /// [`Types::layers`], and it is made of the type of each.
    Layers(usize),
    /// Between two rounds a number of which nothing says yet whether it is an `Int` or a `Float`.
    SomeNumber,
    /// A type that the program does not name yet: it may have any field (TYPE-35).
    New,
    /// A type of the library that the engine does not know, for what a hole may be.
    Unbuilt(&'static str),
}

impl Name {
    /// How a program writes it, without the types that it is made of. One that no program writes stands here by what it
    /// is, and one of the program by its kind: only the program knows its name.
    pub(super) fn word(self) -> &'static str {
        match self {
            Name::Any => "?",
            Name::Int => "Int",
            Name::Float => "Float",
            Name::Bool => "Bool",
            Name::String => "String",
            Name::Keyword => "Keyword",
            Name::Unit => "Unit",
            Name::Id => "Id",
            Name::StrokeId => "StrokeId",
            Name::ShowTime => "ShowTime",
            Name::Duration => "Duration",
            Name::Audio => "Audio",
            Name::Layout => "Layout",
            Name::ToWrite { is_a_picture: true } => "WriteImage",
            Name::ToWrite {
                is_a_picture: false,
            } => "WriteText",
            Name::OscMessage => "OscMessage",
            Name::Civil(of) => of.name(),
            Name::Vector(of) => of.name(),
            Name::Function => "Fn",
            Name::List => "List",
            Name::Pool => "Pool",
            Name::Option => "Option",
            Name::Result => "Result",
            Name::Pair => "Pair",
            Name::Map => "Map",
            Name::Score => "Score",
            Name::Clip => "Clip",
            Name::Edit => "Edit",
            Name::Events => "Events",
            Name::Retained => "Retained",
            Name::Defined(_) => "a type of the program",
            Name::Rigid(_) => "a type variable",
            Name::Size(Dimensions::Three) => "the size of a Volume",
            Name::Size(_) => "the size of a Texture",
            Name::Place(Dimensions::Three) => "a place in a Volume",
            Name::Place(_) => "a place in a Texture",
            Name::Raster(of) => of.name(),
            Name::Geometry(of) => of.name(),
            Name::Camera => "Camera",
            Name::StrokePoint => "StrokePoint",
            Name::Layers(_) => "the rasters of a draw",
            Name::SomeNumber => "a number",
            Name::New => "another type",
            Name::Unbuilt(name) => name,
        }
    }
}

/// A type with a name.
#[derive(Clone, Copy)]
struct Con {
    name: Name,
    /// The place of its first argument in [`Types::args`], and how many it has.
    first: u32,
    count: u32,
}

/// The types that have no arguments and that the checker names itself.
pub(super) const ANY: Type = Type::Con(0);
pub(super) const INT: Type = Type::Con(1);
pub(super) const FLOAT: Type = Type::Con(2);
pub(super) const BOOL: Type = Type::Con(3);
pub(super) const STRING: Type = Type::Con(4);
pub(super) const KEYWORD: Type = Type::Con(5);
pub(super) const UNIT: Type = Type::Con(6);
pub(super) const ID: Type = Type::Con(7);
pub(super) const SHOW_TIME: Type = Type::Con(8);
pub(super) const DURATION: Type = Type::Con(9);
pub(super) const WALL_TIME: Type = Type::Con(10);
pub(super) const DATE: Type = Type::Con(11);
pub(super) const TIME_OF_DAY: Type = Type::Con(12);
pub(super) const AUDIO: Type = Type::Con(13);
pub(super) const LAYOUT: Type = Type::Con(14);

/// Their names, in the order of their numbers.
const FIRST: [Name; 15] = [
    Name::Any,
    Name::Int,
    Name::Float,
    Name::Bool,
    Name::String,
    Name::Keyword,
    Name::Unit,
    Name::Id,
    Name::ShowTime,
    Name::Duration,
    Name::Civil(Civil::WallTime),
    Name::Civil(Civil::Date),
    Name::Civil(Civil::TimeOfDay),
    Name::Audio,
    Name::Layout,
];

/// A type of civil time.
pub(super) fn civil(of: Civil) -> Type {
    match of {
        Civil::WallTime => WALL_TIME,
        Civil::Date => DATE,
        Civil::TimeOfDay => TIME_OF_DAY,
    }
}

/// What leaves a type open where nothing fixes it: at which of them `E-TYP-01` stands, the first kind
/// first (TYPE-29).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Left {
    /// An empty list.
    Empty,
    Call,
    Parameter,
    /// What comes of a type that is not known yet, such as its element: where nothing fixes that one,
    /// it alone is the finding.
    Waits,
}

/// Whether a type is that of a raster, as far as it is known.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Shape {
    /// It may be either.
    Open,
    /// One value of the CPU, or a hole.
    One,
    Raster(Dimensions),
}

/// A type that is not known yet.
#[derive(Clone, Copy)]
struct Variable {
    line: u32,
    /// Only `Int` or `Float` may stand for it (NUM-08).
    number: bool,
    /// Only what may be added may stand for it: an element of `sum` or `mean` (COLL-71).
    added: bool,
    /// No function may stand for it: what a calculation gives (LIB-14, LIB-33, SIGN-05).
    valued: bool,
    /// Where something takes the value that computes over texels as over values (RASTER-30): the type of its
    /// texels, for it may be a raster of them or one such value.
    texel: Option<Type>,
    /// With `texel`: it is a value of the CPU or one on the GPU, but no texture and no volume.
    near: bool,
    /// Only a list or events may stand for it, of elements of this type (COLL-74).
    listed: Option<Type>,
    /// The type it stands for, once that is known.
    to: Option<Type>,
    /// The place that fixed it, or fixed that it is a number: this one of [`Types::places`].
    by: Option<u32>,
    /// At a use of a name the type in that of the name of which this one is a copy ([`Types::copied`]).
    of: Option<u32>,
    left: Option<Left>,
    skip: Option<Skip>,
}

/// A shorter way from a variable to one that it stands for: past all between them.
#[derive(Clone, Copy)]
struct Skip {
    to: u32,
    /// What the way there says of the places, without the variable at its end.
    by: Fixed,
    /// It holds as long as this is [`Types::skips`].
    of: u32,
}

/// What a part of the way from a type to what it stands for says of the place that fixed it.
#[derive(Clone, Copy, Default)]
struct Fixed {
    /// The first place that gave the type itself.
    itself: Option<u32>,
    /// The place where the first of what stands for the type learned something. What it knew from the start, no place
    /// gave it.
    first: Option<u32>,
    /// Whether one of them has learned something, or knew it from the start.
    is_known: bool,
}

impl Fixed {
    fn then(self, next: Fixed) -> Fixed {
        Fixed {
            itself: self.itself.or(next.itself),
            first: if self.is_known {
                self.first
            } else {
                next.first
            },
            is_known: self.is_known || next.is_known,
        }
    }
}

/// A place that fixed a type.
#[derive(Clone, Copy, Debug)]
pub(super) struct Place {
    /// The code of a type that does not fit there (TYPE-24).
    pub(super) code: &'static str,
    /// The expression there.
    pub(super) node: usize,
    /// Whether the type is that of the expression, else the one that is expected of it.
    pub(super) given: bool,
    /// Whether it is the whole of that type, not a part of it (TYPE-38).
    pub(super) whole: bool,
    /// The expression that is compared with it there.
    pub(super) beside: Option<usize>,
    /// Whether the place gave the type itself, not only that it is like another one.
    itself: bool,
}

impl Place {
    pub(super) fn new(code: &'static str, node: usize, given: bool, whole: bool) -> Place {
        Place {
            code,
            node,
            given,
            whole,
            beside: None,
            itself: false,
        }
    }

    /// The same where this expression stands beside the one there, and the two must have one type.
    pub(super) fn compared_with(self, beside: Option<usize>) -> Place {
        Place { beside, ..self }
    }
}

/// What a step fixed, with what was there before.
#[derive(Clone, Copy)]
enum Step {
    To(u32, Option<Type>),
    By(u32, Option<u32>),
    Number(u32, bool),
    Added(u32, bool),
    Texel(u32, Option<Type>),
    Listed(u32),
    Near(u32, bool),
    /// A `(GpuValue T)` met a `T`: [`Types::met`] before that.
    Met(u32),
}

impl Step {
    /// The variable of which it fixed something.
    fn variable(self) -> Option<u32> {
        match self {
            Step::To(v, _)
            | Step::By(v, _)
            | Step::Number(v, _)
            | Step::Added(v, _)
            | Step::Texel(v, _)
            | Step::Listed(v)
            | Step::Near(v, _) => Some(v),
            Step::Met(_) => None,
        }
    }
}

/// What is still to be done to make two types one.
enum Join {
    /// These two become one; the place that fixed what they are a part of.
    Both(Type, Type, Option<u32>),
    /// This variable stands for this type, which the texels of the two already have.
    Bind(u32, Type, Option<u32>),
    /// This variable for a list or events becomes this type.
    Elements(u32, Type, Option<u32>),
}

/// How many types the walks visit for one program before the engine stops.
const MOST_VISITED: usize = 1 << 24;

/// How deep a type may be where a walk calls itself.
const DEEPEST: usize = 256;

/// How deep a type may be that is written out as a signature names it.
const DEEPEST_WRITTEN: usize = 16;

/// The reason to stop at more.
pub(crate) const LARGE_TYPES: &str = "larger types than the engine counts";

/// The types of one program.
pub(super) struct Types {
    cons: Vec<Con>,
    args: Vec<Type>,
    vars: Vec<Variable>,
    /// The number of each type without arguments.
    atoms: HashMap<Name, u32>,
    /// The names of the fields that a record of rasters has.
    layers: Vec<Vec<String>>,
    places: Vec<Place>,
    trail: Vec<Step>,
    /// The number of the last time that a `(GpuValue T)` met a `T`, among those that no step took back
    /// (GPU-79); and how often it happened.
    met: u32,
    times: u32,
    /// The variables of which something says what leaves them open.
    left: Vec<u32>,
    /// For each open type what leaves it open ([`Types::left_at`]), of the first of these, and after the first steps of the
    /// trail: so many.
    least: HashMap<u32, (Left, u32)>,
    seen: [usize; 2],
    /// How many types the walks have visited.
    pub(super) visited: usize,
    deep: bool,
    /// The variables that a step fixed, since they were asked for: a check may wait for one.
    pub(super) fixed: Vec<u32>,
    /// What stood for a type stands for a hole now: any check may be ready.
    pub(super) let_go: bool,
    /// Which shorter ways hold: every step that is taken back or changes one on such a way ends them all.
    skips: u32,
    /// Where the trail stood when the last of them came.
    skipped: usize,
    /// The types that met behind the first step of a [`Types::unify`]: their ways may be long.
    long: Vec<Type>,
}

impl Types {
    pub(super) fn new() -> Types {
        let con = |name| Con {
            name,
            first: 0,
            count: 0,
        };
        Types {
            cons: FIRST.into_iter().map(con).collect(),
            args: Vec::new(),
            vars: Vec::new(),
            atoms: (0..).zip(FIRST).map(|(k, name)| (name, k)).collect(),
            layers: Vec::new(),
            places: Vec::new(),
            trail: Vec::new(),
            met: 0,
            times: 0,
            left: Vec::new(),
            least: HashMap::new(),
            seen: [0; 2],
            visited: 0,
            deep: false,
            fixed: Vec::new(),
            let_go: false,
            skips: 0,
            skipped: 0,
            long: Vec::new(),
        }
    }

    /// Whether the types are larger or deeper than the engine counts.
    pub(super) fn is_large(&self) -> bool {
        self.deep || self.visited > MOST_VISITED
    }

    pub(super) fn var(&mut self, line: u32) -> Type {
        self.vars.push(Variable {
            line,
            number: false,
            added: false,
            valued: false,
            texel: None,
            near: false,
            listed: None,
            to: None,
            by: None,
            of: None,
            left: None,
            skip: None,
        });
        Type::Var(self.vars.len() as u32 - 1)
    }

    /// One for which only `Int` or `Float` may stand.
    pub(super) fn number(&mut self, line: u32) -> Type {
        let of = self.var(line);
        self.vars.last_mut().expect("just made").number = true;
        of
    }

    /// One for which only what may be added may stand.
    pub(super) fn added(&mut self, line: u32) -> Type {
        let of = self.var(line);
        self.vars.last_mut().expect("just made").added = true;
        of
    }

    /// One for which only a list of these elements or events may stand (COLL-74).
    pub(super) fn listed(&mut self, line: u32, element: Type) -> Type {
        let of = self.var(line);
        self.vars.last_mut().expect("just made").listed = Some(element);
        of
    }

    /// One of which it is known what leaves it open.
    pub(super) fn left(&mut self, line: u32, left: Left) -> Type {
        let of = self.var(line);
        self.vars.last_mut().expect("just made").left = Some(left);
        self.left.push(self.vars.len() as u32 - 1);
        of
    }

    /// What a calculation gives, which waits for the types of its arguments: no function.
    pub(super) fn valued(&mut self, line: u32) -> Type {
        let of = self.left(line, Left::Waits);
        self.vars.last_mut().expect("just made").valued = true;
        of
    }

    /// One value of the CPU or a raster of such texels; with `near` no texture and no volume (GPU-79).
    pub(super) fn one_or_raster(&mut self, line: u32, texel: Type, near: bool) -> Type {
        let of = self.var(line);
        let new = self.vars.last_mut().expect("just made");
        (new.texel, new.near) = (Some(texel), near);
        of
    }

    /// One that waits for what a call gives which a raster may lift: a value of this type or a raster of them.
    pub(super) fn maybe_lifted(&mut self, line: u32, texel: Type) -> Type {
        let of = self.left(line, Left::Waits);
        self.vars.last_mut().expect("just made").texel = Some(texel);
        of
    }

    /// One that waits for whether a value of this type lies on the GPU.
    pub(super) fn near(&mut self, line: u32, texel: Type) -> Type {
        let of = self.maybe_lifted(line, texel);
        self.vars.last_mut().expect("just made").near = true;
        of
    }

    pub(super) fn raster(&mut self, of: Dimensions, texel: Type) -> Type {
        self.made(Name::Raster(of), &[texel])
    }

    /// A type without arguments.
    pub(super) fn atom(&mut self, name: Name) -> Type {
        let next = self.cons.len() as u32;
        let number = *self.atoms.entry(name).or_insert(next);
        if number == next {
            self.cons.push(Con {
                name,
                first: 0,
                count: 0,
            });
        }
        Type::Con(number)
    }

    pub(super) fn made(&mut self, name: Name, args: &[Type]) -> Type {
        self.cons.push(Con {
            name,
            first: self.args.len() as u32,
            count: args.len() as u32,
        });
        self.args.extend(args);
        Type::Con(self.cons.len() as u32 - 1)
    }

    pub(super) fn function(&mut self, params: &[Type], result: Type) -> Type {
        let mut args = params.to_vec();
        args.push(result);
        self.made(Name::Function, &args)
    }

    pub(super) fn list(&mut self, element: Type) -> Type {
        self.made(Name::List, &[element])
    }

    /// The type of a record of rasters with these fields, each with the type of its texels.
    pub(super) fn record_of_rasters(&mut self, fields: &[(String, Type)]) -> Type {
        let names: Vec<String> = fields.iter().map(|(name, _)| name.clone()).collect();
        let known = self.layers.iter().position(|of| *of == names);
        let number = known.unwrap_or(self.layers.len());
        if known.is_none() {
            self.layers.push(names);
        }
        let texels = fields.iter();
        let rasters = texels.map(|&(_, texel)| self.raster(Dimensions::Two, texel));
        let rasters: Vec<Type> = rasters.collect();
        self.made(Name::Layers(number), &rasters)
    }

    /// The fields of a record of rasters, each with the type of its raster.
    pub(super) fn layers(&self, t: Type) -> Option<impl Iterator<Item = (&str, Type)>> {
        let Some(Name::Layers(number)) = self.name(t) else {
            return None;
        };
        let names = self.layers[number].iter().map(String::as_str);
        Some(names.zip(self.args(t).iter().copied()))
    }

    /// What a type stands for, as far as it is known.
    pub(super) fn now(&self, t: Type) -> Type {
        let mut at = t;
        while let Type::Var(v) = at
            && let Some(next) = self.vars[v as usize].to
        {
            at = self.skip(v).map_or(next, |skip| Type::Var(skip.to));
            #[cfg(test)]
            FOLLOWED.set(FOLLOWED.get() + 1);
        }
        at
    }

    fn skip(&self, v: u32) -> Option<Skip> {
        let skip = self.vars[v as usize].skip;
        skip.filter(|skip| skip.of == self.skips)
    }

    /// Makes the way from here to what the type stands for a short one, for this type and each on the
    /// way: a long list makes a chain of all its elements.
    pub(super) fn shorten(&mut self, t: Type) {
        let next = |t: Type| match t {
            Type::Var(v) => match self.skip(v) {
                Some(skip) => Some(Type::Var(skip.to)),
                None => self.vars[v as usize].to,
            },
            Type::Con(_) => None,
        };
        // Most ways are short ones already.
        if next(t).and_then(next).is_none() {
            return;
        }
        let mut way = Vec::new();
        let mut at = t;
        while let Type::Var(v) = at {
            way.push(v);
            match (self.skip(v), self.vars[v as usize].to) {
                (Some(skip), _) => at = Type::Var(skip.to),
                (None, Some(next)) => at = next,
                (None, None) => break,
            }
        }
        let Some(to) = way.pop().filter(|_| way.len() > 1) else {
            return;
        };
        let mut by = Fixed::default();
        for v in way.into_iter().rev() {
            by = self
                .skip(v)
                .map_or(self.fixed_there(v), |skip| skip.by)
                .then(by);
            let of = self.skips;
            self.vars[v as usize].skip = Some(Skip { to, by, of });
        }
        self.skipped = self.trail.len();
    }

    /// The steps from here on change: no shorter way that knows one of them holds any more.
    fn end_skips(&mut self, mark: usize) {
        if self.skipped > mark {
            self.skips += 1;
            self.skipped = 0;
        }
    }

    /// The type that it stands for, where nothing has fixed it.
    pub(super) fn root(&self, t: Type) -> Option<u32> {
        match self.now(t) {
            Type::Var(v) => Some(v),
            Type::Con(_) => None,
        }
    }

    /// The last of the open types that stood for this one; none where it was known from the start.
    pub(super) fn last_open(&self, t: Type) -> Option<u32> {
        let Type::Var(mut v) = t else {
            return None;
        };
        loop {
            match (self.skip(v), self.vars[v as usize].to) {
                (Some(skip), _) => v = skip.to,
                (None, Some(Type::Var(next))) => v = next,
                _ => return Some(v),
            }
        }
    }

    /// What this variable alone says of the place that fixed it.
    fn fixed_there(&self, v: u32) -> Fixed {
        let of = &self.vars[v as usize];
        Fixed {
            itself: of.by.filter(|&by| self.places[by as usize].itself),
            first: of.by,
            is_known: of.by.is_some() || self.is_one(v) || of.texel.is_some(),
        }
    }

    /// The place that fixed a type, where one did: the one that gave the type itself, else the one where the first of
    /// what stands for it, or for its texels, learned something.
    fn fixed_at(&self, t: Type) -> Option<u32> {
        let (mut at, mut by) = (t, Fixed::default());
        while let Type::Var(v) = at
            && by.itself.is_none()
        {
            if let Some(skip) = self.skip(v) {
                by = by.then(skip.by);
                at = Type::Var(skip.to);
                continue;
            }
            by = by.then(self.fixed_there(v));
            let of = &self.vars[v as usize];
            match of.to.or(of.texel) {
                Some(next) => at = next,
                None => break,
            }
        }
        by.itself.or(by.first)
    }

    /// Whether a name of which this open type is a use, or one of which that is a use, and so on, has any type: a finding
    /// took it (TYPE-36).
    pub(super) fn is_of_any_name(&self, v: u32) -> bool {
        let of_it = |&v: &u32| self.vars[v as usize].of;
        std::iter::successors(of_it(&v), of_it).any(|v| self.is_any(Type::Var(v)))
    }

    /// This type as it was made, then that in the type of the name of which it is a use, and so on.
    pub(super) fn names_behind(&self, t: Type) -> Vec<Type> {
        let of_it = |t: &Type| match *t {
            Type::Var(v) => self.vars[v as usize].of.map(Type::Var),
            Type::Con(_) => None,
        };
        std::iter::successors(Some(t), of_it).collect()
    }

    /// The types of the names of which this open type is a use, one name after the other.
    pub(super) fn copied_from(&self, v: u32) -> Vec<Type> {
        let of_it = |&v: &u32| self.vars[v as usize].of;
        let names = std::iter::successors(of_it(&v), of_it);
        names.map(|v| self.now(Type::Var(v))).collect()
    }

    /// Whether a type says anything yet: of one that does not, a place knows only which other type it is (TYPE-32).
    pub(super) fn is_known(&self, t: Type) -> bool {
        match self.now(t) {
            Type::Con(_) => true,
            Type::Var(v) => self.is_one(v) || self.vars[v as usize].texel.is_some(),
        }
    }

    pub(super) fn fixed_by(&self, t: Type) -> Option<Place> {
        self.fixed_at(t).map(|by| self.places[by as usize])
    }

    /// The same of a type that turns out to be another one, where what it knew from the start is only that it may be a
    /// raster or one value.
    pub(super) fn fixed_by_or_like(&self, t: Type) -> Option<Place> {
        self.fixed_by(t).or_else(|| {
            let (mut at, mut by) = (t, Fixed::default());
            while let Type::Var(v) = at {
                let of = &self.vars[v as usize];
                by = by.then(Fixed {
                    is_known: of.by.is_some() || self.is_one(v),
                    ..self.fixed_there(v)
                });
                match of.to.or(of.texel) {
                    Some(next) => at = next,
                    None => break,
                }
            }
            by.first.map(|by| self.places[by as usize])
        })
    }

    /// The name of a type, where it is known.
    pub(super) fn name(&self, t: Type) -> Option<Name> {
        match self.now(t) {
            Type::Con(k) => Some(self.cons[k as usize].name),
            Type::Var(_) => None,
        }
    }

    /// The types it is made of, where it is known.
    pub(super) fn args(&self, t: Type) -> &[Type] {
        match self.now(t) {
            Type::Con(k) => {
                let Con { first, count, .. } = self.cons[k as usize];
                &self.args[first as usize..(first + count) as usize]
            }
            Type::Var(_) => &[],
        }
    }

    /// What an `Option` or a `Result` holds in the end, of another type itself.
    pub(super) fn behind_the_built_in(&self, t: Type) -> Vec<Type> {
        self.behind(t, false)
    }

    /// The same for a value in a pool on the CPU, of a `Clip` or an `Edit` what it carries (COLL-73).
    pub(super) fn behind_what_is_pooled(&self, t: Type) -> Vec<Type> {
        self.behind(t, true)
    }

    fn behind(&self, t: Type, into_clips: bool) -> Vec<Type> {
        let (mut behind, mut todo, mut met) = (Vec::new(), vec![t], HashSet::new());
        while let Some(t) = todo.pop() {
            let t = self.now(t);
            match self.name(t) {
                _ if !met.insert(t) => {}
                Some(Name::Option | Name::Result) => todo.extend(self.args(t)),
                Some(Name::Clip | Name::Edit) if into_clips => todo.extend(self.args(t)),
                _ => behind.push(t),
            }
        }
        behind
    }

    /// The type of the error of each `Result` in these types.
    pub(super) fn of_errors(&mut self, types: impl IntoIterator<Item = Type>) -> Vec<Type> {
        let mut todo: Vec<Type> = types.into_iter().collect();
        let (mut errors, mut met) = (Vec::new(), HashSet::new());
        while let Some(t) = todo.pop() {
            let t = self.now(t);
            if !met.insert(t) {
                continue;
            }
            self.visited += 1;
            if self.name(t) == Some(Name::Result) {
                errors.push(self.args(t)[1]);
            }
            todo.extend(self.args(t));
        }
        errors
    }

    /// Whether it is a hole.
    pub(super) fn is_any(&self, t: Type) -> bool {
        self.now(t) == ANY
    }

    /// Whether it is the type of a raster.
    pub(super) fn shape(&self, t: Type) -> Shape {
        match self.now(t) {
            Type::Var(v) if self.is_one(v) => Shape::One,
            Type::Var(_) => Shape::Open,
            of => match self.name(of) {
                Some(Name::Raster(of)) => Shape::Raster(of),
                _ => Shape::One,
            },
        }
    }

    /// Whether only one value may stand for it, no raster of them: a number, what is added, a list or events.
    fn is_one(&self, v: u32) -> bool {
        let of = &self.vars[v as usize];
        of.number || of.added || of.listed.is_some()
    }

    /// Whether it is a texture or a volume.
    pub(super) fn has_sides(&self, t: Type) -> bool {
        matches!(self.shape(t), Shape::Raster(of) if of.has_sides())
    }

    /// The type of the texels of a raster.
    pub(super) fn texel_of(&self, t: Type) -> Option<Type> {
        let is_one = matches!(self.shape(t), Shape::Raster(_));
        is_one.then(|| self.args(t)[0])
    }

    /// Where a type is open that may be a raster, the type of its texels.
    pub(super) fn open_texel(&self, t: Type) -> Option<Type> {
        match self.now(t) {
            Type::Var(v) => self.vars[v as usize].texel,
            Type::Con(_) => None,
        }
    }

    /// Where only a list or events may stand for an open type, the type of their elements.
    pub(super) fn open_elements(&self, t: Type) -> Option<Type> {
        match self.now(t) {
            Type::Var(v) => self.vars[v as usize].listed,
            Type::Con(_) => None,
        }
    }

    /// The type that something sees of a value which computes over texels as over values: of a raster that of
    /// its texels, of any other value its own (RASTER-30). Where the type is open, it may still be either.
    pub(super) fn texel_view(&mut self, t: Type) -> Type {
        match self.now(t) {
            Type::Var(v) if !self.is_one(v) => match self.vars[v as usize].texel {
                Some(texel) => texel,
                None => {
                    let texel = self.var(self.vars[v as usize].line);
                    self.vars.last_mut().expect("just made").of = self.vars[v as usize].of;
                    self.vars[v as usize].texel = Some(texel);
                    self.step(Step::Texel(v, None));
                    texel
                }
            },
            _ => self.texel_of(t).unwrap_or(t),
        }
    }

    /// The type of a value as a GPU body sees it, which does not tell one of the CPU and one on the GPU apart
    /// (GPU-79).
    pub(super) fn off_the_gpu(&self, t: Type) -> Type {
        match self.shape(t) {
            Shape::Raster(Dimensions::Zero) => self.now(self.args(t)[0]),
            _ => self.now(t),
        }
    }

    /// The same of a type with others in it: each value on the GPU in it counts as its texel.
    pub(super) fn in_a_gpu_body(&mut self, t: Type) -> Type {
        let whole = self.off_the_gpu(t);
        let Type::Con(of) = whole else {
            return whole;
        };
        let name = self.cons[of as usize].name;
        let args = self.args(whole).to_vec();
        let inside: Vec<Type> = args.iter().map(|&of| self.in_a_gpu_body(of)).collect();
        match inside == args {
            true => whole,
            false => self.made(name, &inside),
        }
    }

    /// How often a `(GpuValue T)` has met a `T`: another number after a step in which one did.
    pub(super) fn met(&self) -> u32 {
        self.met
    }

    /// Whether nothing has fixed it.
    pub(super) fn is_open(&self, t: Type) -> bool {
        matches!(self.now(t), Type::Var(_))
    }

    /// Whether nothing has fixed it, not even that it is a number.
    pub(super) fn is_plain(&self, t: Type) -> bool {
        matches!(self.now(t), Type::Var(v) if !self.vars[v as usize].number)
    }

    /// The vector whose type it is, if it is one.
    pub(super) fn vector(&self, t: Type) -> Option<Vector> {
        match self.name(t) {
            Some(Name::Vector(of)) => Some(of),
            _ => None,
        }
    }

    /// Whether it is a number, whichever.
    pub(super) fn is_number(&self, t: Type) -> bool {
        match self.now(t) {
            Type::Var(v) => self.vars[v as usize].number,
            of => of == INT || of == FLOAT,
        }
    }

    pub(super) fn is_function(&self, t: Type) -> bool {
        self.name(t) == Some(Name::Function)
    }

    /// Whether it is a list or a pool.
    pub(super) fn is_collection(&self, t: Type) -> bool {
        matches!(self.name(t), Some(Name::List | Name::Pool))
    }

    /// The same or events, also where it is open and its texels are one, or a place may take a raster of them.
    pub(super) fn is_many(&self, t: Type) -> bool {
        let mut at = t;
        while self.open_elements(at).is_none()
            && let Some(texel) = self.open_texel(at)
        {
            at = texel;
        }
        self.open_elements(at).is_some()
            || self.is_collection(at)
            || self.name(at) == Some(Name::Events)
    }

    /// Whether what is made of others here may stand where only what may be added does (COLL-71).
    fn is_added(&self, t: Type) -> bool {
        match self.name(t) {
            Some(Name::Vector(of)) => of != Vector::STEREO,
            name => matches!(name, Some(Name::Int | Name::Float | Name::Any)),
        }
    }

    /// Goes over a type and what it is made of, from the left, until this says that it is found. What the texels
    /// are of one that may be a raster counts as a part of it, and what the elements are of one that may be a list or
    /// events.
    fn find(&mut self, t: Type, mut found: impl FnMut(&Types, Type) -> bool) -> bool {
        let mut todo = vec![t];
        while let Some(t) = todo.pop() {
            self.visited += 1;
            if self.is_large() {
                return false;
            }
            self.shorten(t);
            let t = self.now(t);
            if found(self, t) {
                return true;
            }
            todo.extend(self.args(t).iter().rev());
            todo.extend(self.open_elements(t));
            todo.extend(self.open_texel(t));
        }
        false
    }

    /// The variables in a type that nothing has fixed, from the left.
    pub(super) fn open(&mut self, t: Type) -> Vec<u32> {
        let mut open = Vec::new();
        self.find(t, |_, t| {
            if let Type::Var(v) = t {
                open.push(v);
            }
            false
        });
        open
    }

    /// Those of them that may be something else than a number.
    pub(super) fn open_but_numbers(&mut self, t: Type) -> Vec<u32> {
        let mut open = self.open(t);
        open.retain(|&v| self.is_plain(Type::Var(v)));
        open
    }

    /// Those of them that may be a raster.
    pub(super) fn open_rasters(&mut self, t: Type) -> Vec<u32> {
        let mut open = self.open(t);
        open.retain(|&v| self.vars[v as usize].texel.is_some());
        open
    }

    /// Whether this open one may be a value of the CPU or one on the GPU, but no texture and no volume (GPU-79).
    pub(super) fn is_near(&self, v: u32) -> bool {
        self.vars[v as usize].near
    }

    /// Whether anything ever took a value that may be a raster.
    pub(super) fn has_texels(&self) -> bool {
        self.vars.iter().any(|of| of.texel.is_some())
    }

    /// The first of them, where there is one.
    pub(super) fn first_open(&mut self, t: Type) -> Option<u32> {
        let mut first = None;
        self.find(t, |_, t| {
            if let Type::Var(v) = t {
                first = Some(v);
            }
            first.is_some()
        });
        first
    }

    /// Whether something in it is open.
    pub(super) fn has_open(&mut self, t: Type) -> bool {
        self.first_open(t).is_some()
    }

    /// Whether a function lies in it (FN-27).
    pub(super) fn has_function(&mut self, t: Type) -> bool {
        let mut todo = vec![t];
        while let Some(t) = todo.pop() {
            self.visited += 1;
            if self.is_large() || self.is_function(t) {
                return !self.is_large();
            }
            todo.extend(self.args(t));
        }
        false
    }

    /// Whether a type variable of a signature lies in it (TYPE-08).
    pub(super) fn has_variable(&mut self, t: Type) -> bool {
        self.find(t, |types, t| matches!(types.name(t), Some(Name::Rigid(_))))
    }

    /// Whether events are the type or stand in it.
    pub(super) fn has_events(&mut self, t: Type) -> bool {
        self.find(t, |types, t| types.name(t) == Some(Name::Events))
    }

    /// Whether a hole lies in it.
    pub(super) fn has_any(&mut self, t: Type) -> bool {
        self.find(t, |types, t| types.is_any(t))
    }

    /// Whether a hole lies in it, or something of which nothing is known.
    pub(super) fn has_hole(&mut self, t: Type) -> bool {
        self.find(t, |types, t| {
            types.is_any(t) || types.is_open(t) && types.open_texel(t).is_none()
        })
    }

    /// The type as a signature names it, if it can; one that is deeper than any that is written in one
    /// is none.
    pub(super) fn written(&self, t: Type) -> Option<Declared> {
        self.written_in(t, 0, false)
    }

    /// The type as [`Types::written`] says it, with [`Declared::Untyped`] for what a hole leaves open in it.
    pub(super) fn written_so_far(&self, t: Type) -> Option<Declared> {
        self.written_in(t, 0, true)
    }

    /// Whether a type is too deep to be written.
    pub(super) fn is_too_deep(&self, t: Type) -> bool {
        self.is_deeper(t, DEEPEST_WRITTEN)
    }

    fn is_deeper(&self, t: Type, than: usize) -> bool {
        let deeper = |&of: &Type| than == 0 || self.is_deeper(of, than - 1);
        self.args(t).iter().any(deeper)
    }

    fn written_in(&self, t: Type, depth: usize, so_far: bool) -> Option<Declared> {
        if depth > DEEPEST_WRITTEN {
            return None;
        }
        let part = |k: usize| self.written_in(self.args(t)[k], depth + 1, so_far);
        Some(match self.name(t).unwrap_or(Name::Any) {
            Name::Any | Name::New if so_far => Declared::Untyped,
            Name::Int => Declared::Int,
            Name::Float => Declared::Float,
            Name::Bool => Declared::Bool,
            Name::String => Declared::String,
            Name::Keyword => Declared::Keyword,
            Name::Unit => Declared::Unit,
            Name::Id => Declared::Id,
            Name::StrokeId => Declared::StrokeId,
            Name::ShowTime => Declared::ShowTime,
            Name::Duration => Declared::Duration,
            Name::Audio => Declared::Audio,
            Name::Layout => Declared::Layout,
            Name::ToWrite { is_a_picture } => Declared::ToWrite { is_a_picture },
            Name::OscMessage => Declared::OscMessage,
            Name::Civil(of) => Declared::Civil(of),
            Name::Vector(of) => Declared::Vector(of),
            Name::Events => Declared::Events(Arc::new(part(0)?)),
            Name::Defined(of) => Declared::Named(of),
            Name::Rigid(of) => Declared::Variable(of),
            Name::List => Declared::List(Arc::new(part(0)?)),
            Name::Option => Declared::Option(Arc::new(part(0)?)),
            Name::Result => Declared::Result(Arc::new([part(0)?, part(1)?])),
            Name::Pair => Declared::Pair(Arc::new([part(0)?, part(1)?])),
            Name::Map => Declared::Map(Arc::new([part(0)?, part(1)?])),
            Name::Score => Declared::Score(Arc::new(part(0)?)),
            Name::Clip => Declared::clip(part(0)?),
            Name::Edit => Declared::edit(part(0)?),
            Name::Raster(of) => Declared::Raster(of, Arc::new(part(0)?)),
            Name::Geometry(of) => Declared::Geometry(of, Arc::new(part(0)?)),
            Name::Camera => Declared::Camera,
            Name::Function => {
                let last = self.args(t).len() - 1;
                let params: Option<Vec<Declared>> = (0..last).map(part).collect();
                Declared::Function(Arc::new((params?, part(last)?)))
            }
            _ => return None,
        })
    }

    fn occurs(&mut self, v: Type, t: Type) -> bool {
        self.find(t, |_, t| t == v)
    }

    fn step(&mut self, step: Step) {
        match step {
            Step::To(v, _)
            | Step::Number(v, false)
            | Step::Added(v, false)
            | Step::Texel(v, _)
            | Step::Listed(v) => self.fixed.push(v),
            Step::By(..) | Step::Number(..) | Step::Added(..) | Step::Near(..) | Step::Met(_) => {}
        }
        self.trail.push(step);
    }

    /// Lets a variable stand for a type, whatever it was.
    pub(super) fn bind(&mut self, v: u32, to: Type) {
        let before = self.vars[v as usize].to.replace(to);
        if before.is_some() {
            self.end_skips(0);
            self.looks_anew(0);
        }
        self.step(Step::To(v, before));
    }

    /// Where the trail stands.
    pub(super) fn mark(&self) -> usize {
        self.trail.len()
    }

    /// Takes back every step since then.
    pub(super) fn undo(&mut self, mark: usize) {
        self.end_skips(mark);
        self.looks_anew(mark);
        while self.trail.len() > mark {
            let step = self.trail.pop().expect("it is longer");
            // What waits for a type hears of no step that is taken back.
            if let Step::To(v, _)
            | Step::Number(v, false)
            | Step::Added(v, false)
            | Step::Texel(v, _)
            | Step::Listed(v) = step
                && self.fixed.last() == Some(&v)
            {
                self.fixed.pop();
            }
            match step {
                Step::To(v, before) => self.vars[v as usize].to = before,
                Step::By(v, before) => self.vars[v as usize].by = before,
                Step::Number(v, before) => self.vars[v as usize].number = before,
                Step::Added(v, before) => self.vars[v as usize].added = before,
                Step::Texel(v, before) => self.vars[v as usize].texel = before,
                Step::Listed(v) => self.vars[v as usize].listed = None,
                Step::Near(v, before) => self.vars[v as usize].near = before,
                Step::Met(before) => self.met = before,
            }
        }
    }

    /// Makes two types one, all or nothing; whether they are.
    pub(super) fn unify(&mut self, a: Type, b: Type) -> bool {
        self.unify_with(a, b, true)
    }

    /// The same, where what meets a hole stays open: a use there fixes nothing (TYPE-06).
    pub(super) fn unify_without_holes(&mut self, a: Type, b: Type) -> bool {
        self.unify_with(a, b, false)
    }

    /// Whether two types would become one. Nothing changes.
    pub(super) fn fits(&mut self, a: Type, b: Type) -> bool {
        let mark = self.mark();
        let fit = self.unify(a, b);
        self.undo(mark);
        fit
    }

    fn unify_with(&mut self, a: Type, b: Type, holes: bool) -> bool {
        // Shortened behind a step, a way would hold only until the step is undone.
        for of in std::mem::take(&mut self.long) {
            self.shorten(of);
        }
        let mark = self.mark();
        let mut todo = vec![Join::Both(a, b, None)];
        while let Some(join) = todo.pop() {
            self.visited += 1;
            if self.is_large() {
                break;
            }
            let fits = match join {
                Join::Both(a, b, by) => {
                    if self.trail.len() == mark {
                        self.shorten(a);
                        self.shorten(b);
                    } else {
                        self.long.extend([a, b]);
                    }
                    self.join(a, b, by, holes, &mut todo)
                }
                Join::Bind(v, to, by) => self.stands_for(v, to, by),
                Join::Elements(v, to, by) => self.join_elements(v, to, by, &mut todo),
            };
            if !fits {
                self.undo(mark);
                return false;
            }
        }
        true
    }

    /// Makes two types one but for what is still `todo` then. Nothing where they differ.
    fn join(
        &mut self,
        a: Type,
        b: Type,
        by: Option<u32>,
        holes: bool,
        todo: &mut Vec<Join>,
    ) -> bool {
        let mut of_them = [a, b].into_iter().filter(|&of| self.is_known(of));
        let by = of_them.find_map(|of| self.fixed_at(of)).or(by);
        let (mut a, mut b) = (self.now(a), self.now(b));
        if a == b || !holes && (a == ANY || b == ANY) {
            return true;
        }
        for (one, other) in [(a, b), (b, a)] {
            let is_there = self.shape(one) == Shape::Raster(Dimensions::Zero);
            let is_another = match self.shape(other) {
                Shape::Open | Shape::Raster(Dimensions::Zero) => false,
                Shape::One | Shape::Raster(_) => other != ANY,
            };
            if is_there && is_another {
                self.step(Step::Met(self.met));
                self.times += 1;
                self.met = self.times;
                todo.push(Join::Both(self.args(one)[0], other, by));
                return true;
            }
        }
        // The variable first; of two the one that a raster could be.
        if let Type::Var(w) = b {
            let is_better = match a {
                Type::Con(_) => true,
                Type::Var(v) => self.vars[w as usize]
                    .texel
                    .is_some_and(|texel| self.is_one(v) || self.now(texel) == a),
            };
            if is_better {
                (a, b) = (b, a);
            }
        }
        let Type::Var(v) = a else {
            if a == ANY || b == ANY {
                // What meets a hole nothing else fixes.
                let open = self.open(if a == ANY { b } else { a });
                let open = open.into_iter().rev();
                todo.extend(open.map(|v| Join::Both(Type::Var(v), ANY, None)));
                return true;
            }
            if self.name(a) != self.name(b) || self.args(a).len() != self.args(b).len() {
                return false;
            }
            let pairs = self.args(a).iter().zip(self.args(b)).rev();
            todo.extend(pairs.map(|(&a, &b)| Join::Both(a, b, None)));
            return true;
        };
        if self.occurs(a, b) {
            return false; // No type contains itself, also where the texels of the two would meet first.
        }
        if let Type::Var(w) = b
            && self.vars[w as usize].listed.is_some()
            && (self.vars[v as usize].number || self.vars[v as usize].added)
        {
            return false; // A number is no list.
        }
        if let Type::Var(w) = b
            && self.vars[v as usize].number
        {
            // A step also where it changes nothing: this place, too, said what the variable is.
            let before = std::mem::replace(&mut self.vars[w as usize].number, true);
            self.step(Step::Number(w, before));
            if !before {
                self.fixed.push(w);
            }
        }
        todo.push(Join::Bind(v, b, by));
        if self.vars[v as usize].listed.is_some() {
            todo.push(Join::Elements(v, b, by));
        }
        match self.vars[v as usize].texel {
            Some(texel) if self.now(texel) != b => self.join_texels(v, texel, b, by, todo),
            _ => true,
        }
    }

    /// A variable for a value that may be a raster becomes this type: their texels have one type, and what may be
    /// no texture and no volume becomes none.
    fn join_texels(
        &mut self,
        v: u32,
        texel: Type,
        to: Type,
        by: Option<u32>,
        todo: &mut Vec<Join>,
    ) -> bool {
        let near = self.vars[v as usize].near;
        let other = match to {
            Type::Var(w) if !self.is_one(w) => {
                if near {
                    let before = std::mem::replace(&mut self.vars[w as usize].near, true);
                    self.step(Step::Near(w, before));
                }
                let other = self.vars[w as usize].texel;
                match other {
                    Some(other) => other,
                    None if self.occurs(to, texel) => return false,
                    None => {
                        self.vars[w as usize].texel = Some(texel);
                        self.step(Step::Texel(w, None));
                        texel
                    }
                }
            }
            _ if near && self.has_sides(to) => return false,
            _ => self.texel_of(to).unwrap_or(to),
        };
        todo.push(Join::Both(texel, other, by));
        true
    }

    /// A variable for a list or events becomes this type: their elements have one type (COLL-74).
    fn join_elements(&mut self, v: u32, to: Type, by: Option<u32>, todo: &mut Vec<Join>) -> bool {
        let of = &self.vars[v as usize];
        let (element, added) = (of.listed.expect("it has some"), of.added);
        let other = match to {
            Type::Var(w) => {
                let other = self.vars[w as usize].listed;
                let Some(other) = other else {
                    let fits = !added && !self.is_one(w) && !self.occurs(to, element);
                    if fits {
                        self.vars[w as usize].listed = Some(element);
                        self.step(Step::Listed(w));
                    }
                    return fits;
                };
                other
            }
            ANY => return true,
            _ => match self.name(to) {
                Some(Name::List | Name::Events) => self.args(to)[0],
                _ => return false,
            },
        };
        todo.push(Join::Both(element, other, by));
        true
    }

    /// Lets a variable stand for another type, if one like that may.
    fn stands_for(&mut self, v: u32, to: Type, by: Option<u32>) -> bool {
        let of = self.vars[v as usize];
        if let Type::Var(w) = to
            && of.added
        {
            let before = std::mem::replace(&mut self.vars[w as usize].added, true);
            self.step(Step::Added(w, before));
        }
        let is_refused = match to {
            Type::Var(_) => false,
            Type::Con(_) => {
                let is_a_number = to == INT || to == FLOAT || to == ANY;
                of.number && !is_a_number
                    || of.added && !self.is_added(to)
                    || of.valued && self.is_function(to)
            }
        };
        if is_refused {
            return false;
        }
        self.bind(v, to);
        if self.vars[v as usize].by.is_none() && by.is_some() {
            self.vars[v as usize].by = by;
            self.step(Step::By(v, None));
        }
        true
    }

    /// Says of every variable that learned something in the steps since then that it did here, in an expression as
    /// `place` says it. One of these, which `knew` as much, learned nothing where it is only like another one now.
    pub(super) fn fixed_here(
        &mut self,
        mark: usize,
        knew: &HashSet<u32>,
        place: impl Fn(u32) -> Place,
    ) {
        self.end_skips(mark);
        for k in mark..self.trail.len() {
            let Some(v) = self.trail[k].variable() else {
                continue;
            };
            let to = self.vars[v as usize].to;
            if knew.contains(&v) && matches!(to, Some(Type::Var(_))) {
                continue;
            }
            self.places.push(Place {
                itself: matches!(to, Some(Type::Con(_))),
                ..place(v)
            });
            self.vars[v as usize].by = Some(self.places.len() as u32 - 1);
        }
    }

    /// What the place that fixed this type fixed nothing else fixes: it is a hole from now on.
    pub(super) fn let_go(&mut self, t: Type) {
        let Some(by) = self.fixed_at(t) else {
            return;
        };
        self.let_go = true;
        self.visited += self.trail.len();
        for k in 0..self.trail.len() {
            if let Some(v) = self.trail[k].variable()
                && self.vars[v as usize].by == Some(by)
            {
                self.bind(v, ANY);
            }
        }
    }

    /// A type for one use of a name: what is open in it is open there for itself until the uses meet
    /// (TYPE-02).
    pub(super) fn copied(&mut self, t: Type) -> Type {
        let mut copies = HashMap::new();
        self.copied_in(t, &mut copies, 0)
    }

    fn copied_in(&mut self, t: Type, copies: &mut HashMap<u32, Type>, depth: usize) -> Type {
        self.visited += 1;
        self.deep |= depth > DEEPEST;
        if self.is_large() {
            return ANY;
        }
        match self.now(t) {
            Type::Var(v) => {
                if let Some(&copy) = copies.get(&v) {
                    return copy;
                }
                let of = self.vars[v as usize];
                let copy = self.var(of.line);
                let new = self.vars.last_mut().expect("just made");
                (new.number, new.added, new.near) = (of.number, of.added, of.near);
                (new.valued, new.of) = (of.valued, Some(v));
                copies.insert(v, copy);
                let Type::Var(new) = copy else {
                    unreachable!("just made")
                };
                if let Some(texel) = of.texel {
                    let texel = self.copied_in(texel, copies, depth + 1);
                    self.vars[new as usize].texel = Some(texel);
                }
                if let Some(element) = of.listed {
                    let element = self.copied_in(element, copies, depth + 1);
                    self.vars[new as usize].listed = Some(element);
                }
                copy
            }
            t @ Type::Con(_) => {
                self.with_args(t, |types, arg| types.copied_in(arg, copies, depth + 1))
            }
        }
    }

    /// The type with other arguments; itself where they are the same.
    fn with_args(&mut self, t: Type, mut other: impl FnMut(&mut Types, Type) -> Type) -> Type {
        let args = self.args(t).to_vec();
        let new: Vec<Type> = args.iter().map(|&arg| other(self, arg)).collect();
        if new == args {
            return t;
        }
        let name = self.name(t).expect("it has arguments");
        self.made(name, &new)
    }

    /// The type of this name, of which nothing else is known.
    pub(super) fn with_nothing_known(&mut self, t: Type) -> Type {
        self.with_args(t, |_, _| ANY)
    }

    /// The type with these for its type variables.
    pub(super) fn substituted(&mut self, t: Type, fresh: &HashMap<usize, Type>) -> Type {
        // Of a signature, whose types are not deep.
        match self.name(t) {
            Some(Name::Rigid(variable)) => fresh.get(&variable).copied().unwrap_or(t),
            None => t,
            Some(_) => {
                let t = self.now(t);
                self.with_args(t, |types, arg| types.substituted(arg, fresh))
            }
        }
    }

    /// The type for another round, with a hole for what is open in it, and [`Name::SomeNumber`] for an open number.
    pub(super) fn closed(&mut self, t: Type) -> Type {
        self.closed_in(t, 0)
    }

    /// What an earlier round found, with an open number for each that was one ([`Types::closed`]).
    pub(super) fn reopened(&mut self, t: Type, line: u32) -> Type {
        match self.name(t) {
            Some(Name::SomeNumber) => self.number(line),
            _ => self.with_args(t, |types, arg| types.reopened(arg, line)),
        }
    }

    /// The type with something open for each part that nobody knows, which it adds to `fresh`.
    pub(super) fn opened(&mut self, t: Type, line: u32, fresh: &mut Vec<Type>) -> Type {
        self.opened_in(t, line, fresh, 0)
    }

    fn opened_in(&mut self, t: Type, line: u32, fresh: &mut Vec<Type>, depth: usize) -> Type {
        self.visited += 1;
        self.deep |= depth > DEEPEST;
        if self.is_large() {
            return ANY;
        }
        match self.now(t) {
            ANY => {
                let open = self.var(line);
                fresh.push(open);
                open
            }
            t @ Type::Var(_) => t,
            t @ Type::Con(_) => {
                self.with_args(t, |types, arg| types.opened_in(arg, line, fresh, depth + 1))
            }
        }
    }

    fn closed_in(&mut self, t: Type, depth: usize) -> Type {
        self.visited += 1;
        self.deep |= depth > DEEPEST;
        match self.now(t) {
            _ if self.is_large() => ANY,
            of @ Type::Var(_) if self.is_number(of) => self.atom(Name::SomeNumber),
            Type::Var(_) => ANY,
            t => self.with_args(t, |types, arg| types.closed_in(arg, depth + 1)),
        }
    }

    /// Whether a hole lies in it.
    pub(super) fn holds_any(&mut self, t: Type) -> bool {
        let mut todo = vec![t];
        while let Some(t) = todo.pop() {
            self.visited += 1;
            if self.is_large() || self.is_any(t) {
                return !self.is_large();
            }
            todo.extend(self.args(t));
        }
        false
    }

    /// Whether two types without anything open in them are the same.
    pub(super) fn are_same(&mut self, a: Type, b: Type) -> bool {
        let mut todo = vec![(a, b)];
        while let Some((a, b)) = todo.pop() {
            self.visited += 1;
            let (a, b) = (self.now(a), self.now(b));
            if a == b {
                continue;
            }
            if self.name(a) != self.name(b) || self.args(a).len() != self.args(b).len() {
                return false;
            }
            todo.extend(
                self.args(a)
                    .iter()
                    .copied()
                    .zip(self.args(b).iter().copied()),
            );
        }
        true
    }

    pub(super) fn line(&self, v: u32) -> u32 {
        self.vars[v as usize].line
    }

    /// What leaves this open type open, the first of the first kind with its line (TYPE-29).
    pub(super) fn left_at(&mut self, root: u32) -> Option<(Left, u32)> {
        let [left, steps] = self.seen;
        let bound = self.trail[steps..].iter().filter_map(|step| match step {
            Step::To(v, _) => Some((*v, self.least.remove(v)?)),
            _ => None,
        });
        let mut more: Vec<_> = bound.collect();
        more.extend(self.left[left..].iter().filter_map(|&v| {
            let Variable { left, line, .. } = self.vars[v as usize];
            Some((v, (left?, line)))
        }));
        self.visited += more.len();
        for (v, of) in more {
            if let Type::Var(root) = self.now(Type::Var(v)) {
                let first = self.least.entry(root).or_insert(of);
                *first = (*first).min(of);
            }
        }
        self.seen = [self.left.len(), self.trail.len()];
        self.least.get(&root).copied()
    }

    /// The steps from here on change: what leaves a type open is to be looked for again.
    fn looks_anew(&mut self, mark: usize) {
        if self.seen[1] > mark {
            self.least.clear();
            self.seen = [0; 2];
        }
    }
}

#[cfg(test)]
thread_local! {
    /// How many steps were followed from variables to what they stand for.
    static FOLLOWED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// All uses of a named function have one type: with each of them the others look again at what they wait for, and the way
/// there does not become longer with their number.
#[test]
fn uses_of_one_function_are_no_long_way_apart() {
    let steps = |uses: usize| {
        let picture = "(mean (generate (pixels 2 2) (fn [p] (f p.uv 1.0))) :else 0.0)";
        let text = format!(
            "(let [f (fn [u k] (* u.x k))] (+ 0.0 {}))",
            picture.repeat(uses)
        );
        FOLLOWED.set(0);
        let outcome = crate::run(
            &crate::Program::new(&text),
            &crate::Recording::of_block(&text, 1),
        );
        assert!(matches!(outcome, crate::Outcome::Values { .. }));
        FOLLOWED.get()
    };
    let [few, many] = [40, 160].map(steps);
    // Each use and each other one: the number is one of its square.
    assert!(many < 20 * few, "{few}, {many}");
}

/// What leaves a type open stands in a table that follows the steps: after any of them, also after some that were taken back,
/// it says the same as a look at all variables does.
#[test]
fn what_leaves_a_type_open_follows_each_step() {
    let mut types = Types::new();
    let kinds = [Left::Empty, Left::Call, Left::Parameter, Left::Waits];
    let (mut marks, mut asked, mut number) = (Vec::new(), 0, 7_u64);
    let mut any = |below: usize| {
        number = number
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        (number >> 33) as usize % below
    };
    for _ in 0..4000 {
        let count = types.vars.len();
        let one = |k: usize| Type::Var(k as u32);
        match any(12) {
            0..3 => _ = types.left(any(50) as u32, kinds[any(4)]),
            3 => _ = types.var(any(50) as u32),
            _ if count < 2 => {}
            4..8 => _ = types.unify(one(any(count)), one(any(count))),
            8 => {
                let list = types.list(one(any(count)));
                types.unify(one(any(count)), list);
            }
            9 => marks.push(types.mark()),
            10 => _ = marks.pop().map(|mark| types.undo(mark)),
            _ => {
                let root = types.root(one(any(count)));
                let Some(root) = root else { continue };
                let all = types.left.iter().filter_map(|&v| {
                    let of = types.vars[v as usize];
                    (types.now(Type::Var(v)) == Type::Var(root)).then_some((of.left?, of.line))
                });
                let first = all.min();
                assert_eq!(types.left_at(root), first);
                asked += 1;
            }
        }
    }
    assert!(asked > 100, "{asked}");
}
