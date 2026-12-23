//! The types, and how two become one (TYPE-02, TYPE-20).
//!
//! A type is a name with the types it is made of ([`Name`]), such as `(List Int)`, or a variable that
//! something else fixes ([`Variable`]). Two types become one by fixing what is open in them, all or
//! nothing: a trail remembers every step, so that an attempt that fails leaves nothing behind
//! (TYPE-20). No walk over types here calls itself without a bound: a program can write types that
//! are deeper than its stack, and types that share their parts are exponentially large written out,
//! so the walks are counted ([`Types::is_large`]).

use std::collections::HashMap;
use std::rc::Rc;

use crate::library::Vector;
use crate::scope::{Declared, Dimensions};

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
    /// The hole that a raster is while no rule gives its form a signature (box `raster-signatures` of
    /// `67-rasters`).
    AnyRaster,
    Int,
    Float,
    Bool,
    String,
    Keyword,
    Unit,
    Id,
    /// A point of show time, and a span of it (TIME-02).
    ShowTime,
    Duration,
    /// A vector (LIB-30).
    Vector(Vector),
    /// A function: the types of its parameters, then that of its result.
    Function,
    List,
    Pool,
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
    /// A size of so many dimensions (RASTER-04), the place of a texel (RASTER-09) and a raster of texels
    /// of a type (RASTER-03), where the engine looks at them itself ([`super::raster`]).
    Size(Dimensions),
    Place(Dimensions),
    Raster(Dimensions),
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
pub(super) const RASTER: Type = Type::Con(1);
pub(super) const INT: Type = Type::Con(2);
pub(super) const FLOAT: Type = Type::Con(3);
pub(super) const BOOL: Type = Type::Con(4);
pub(super) const STRING: Type = Type::Con(5);
pub(super) const KEYWORD: Type = Type::Con(6);
pub(super) const UNIT: Type = Type::Con(7);
pub(super) const ID: Type = Type::Con(8);
pub(super) const SHOW_TIME: Type = Type::Con(9);
pub(super) const DURATION: Type = Type::Con(10);

/// Their names, in the order of their numbers.
const FIRST: [Name; 11] = [
    Name::Any,
    Name::AnyRaster,
    Name::Int,
    Name::Float,
    Name::Bool,
    Name::String,
    Name::Keyword,
    Name::Unit,
    Name::Id,
    Name::ShowTime,
    Name::Duration,
];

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

/// A type that is not known yet.
#[derive(Clone, Copy)]
struct Variable {
    line: u32,
    /// Only `Int` or `Float` may stand for it (NUM-08).
    number: bool,
    /// Only what may be added may stand for it: an element of `sum` or `mean` (COLL-71).
    added: bool,
    /// The type it stands for, once that is known.
    to: Option<Type>,
    /// The place that fixed it, or fixed that it is a number: this one of [`Types::places`].
    by: Option<u32>,
    left: Option<Left>,
    skip: Option<Skip>,
}

/// A shorter way from a variable to one that it stands for: past all between them.
#[derive(Clone, Copy)]
struct Skip {
    to: u32,
    /// The last place on the way there, without that of the variable at its end.
    by: Option<u32>,
    /// It holds as long as this is [`Types::skips`].
    of: u32,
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
}

/// What a step fixed, with what was there before.
#[derive(Clone, Copy)]
enum Step {
    To(u32, Option<Type>),
    By(u32, Option<u32>),
    Number(u32, bool),
    Added(u32, bool),
}

impl Step {
    fn variable(self) -> u32 {
        match self {
            Step::To(v, _) | Step::By(v, _) | Step::Number(v, _) | Step::Added(v, _) => v,
        }
    }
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
    places: Vec<Place>,
    trail: Vec<Step>,
    /// The variables of which something says what leaves them open.
    left: Vec<u32>,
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
            places: Vec::new(),
            trail: Vec::new(),
            left: Vec::new(),
            visited: 0,
            deep: false,
            fixed: Vec::new(),
            let_go: false,
            skips: 0,
            skipped: 0,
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
            to: None,
            by: None,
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

    /// One of which it is known what leaves it open.
    pub(super) fn left(&mut self, line: u32, left: Left) -> Type {
        let of = self.var(line);
        self.vars.last_mut().expect("just made").left = Some(left);
        self.left.push(self.vars.len() as u32 - 1);
        of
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

    /// What a type stands for, as far as it is known.
    pub(super) fn now(&self, t: Type) -> Type {
        let mut at = t;
        while let Type::Var(v) = at
            && let Some(next) = self.vars[v as usize].to
        {
            at = self.skip(v).map_or(next, |skip| Type::Var(skip.to));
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
        let mut by = None;
        for v in way.into_iter().rev() {
            by = by.or(self
                .skip(v)
                .map_or(self.vars[v as usize].by, |skip| skip.by));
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

    /// The place that fixed a type, where one did: the last on the way to what it stands for.
    fn fixed_at(&self, t: Type) -> Option<u32> {
        let (mut at, mut by) = (t, None);
        while let Type::Var(v) = at {
            if let Some(skip) = self.skip(v) {
                by = skip.by.or(by);
                at = Type::Var(skip.to);
                continue;
            }
            let of = &self.vars[v as usize];
            by = of.by.or(by);
            match of.to {
                Some(next) => at = next,
                None => break,
            }
        }
        by
    }

    pub(super) fn fixed_by(&self, t: Type) -> Option<Place> {
        self.fixed_at(t).map(|by| self.places[by as usize])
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

    /// Whether it is a hole.
    pub(super) fn is_any(&self, t: Type) -> bool {
        matches!(self.name(t), Some(Name::Any | Name::AnyRaster))
    }

    /// Whether it is the type of a raster.
    pub(super) fn is_raster(&self, t: Type) -> bool {
        matches!(self.name(t), Some(Name::AnyRaster | Name::Raster(_)))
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

    /// Whether what is made of others here may stand where only what may be added does (COLL-71).
    fn is_added(&self, t: Type) -> bool {
        matches!(
            self.name(t),
            Some(Name::Int | Name::Float | Name::Any | Name::AnyRaster | Name::Vector(_))
        )
    }

    /// Goes over a type and what it is made of, from the left, until this says that it is found.
    fn find(&mut self, t: Type, mut found: impl FnMut(&Types, Type) -> bool) -> bool {
        let mut todo = vec![t];
        while let Some(t) = todo.pop() {
            self.visited += 1;
            if self.is_large() {
                return false;
            }
            let t = self.now(t);
            if found(self, t) {
                return true;
            }
            todo.extend(self.args(t).iter().rev());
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

    /// Whether something in it is open.
    pub(super) fn has_open(&mut self, t: Type) -> bool {
        self.find(t, |_, t| matches!(t, Type::Var(_)))
    }

    /// Whether a function lies in it (FN-27).
    pub(super) fn has_function(&mut self, t: Type) -> bool {
        self.find(t, |types, t| types.is_function(t))
    }

    /// Whether a hole lies in it that is none of a raster.
    pub(super) fn has_hole(&mut self, t: Type) -> bool {
        self.find(t, |types, t| types.is_any(t))
    }

    /// Whether a raster lies in it.
    pub(super) fn holds_a_raster(&mut self, t: Type) -> bool {
        self.find(t, |types, t| types.is_raster(t))
    }

    /// The type as a signature names it, if it can; one that is deeper than any that is written in one
    /// is none.
    pub(super) fn written(&self, t: Type) -> Option<Declared> {
        self.written_in(t, 0)
    }

    fn written_in(&self, t: Type, depth: usize) -> Option<Declared> {
        if depth > DEEPEST_WRITTEN {
            return None;
        }
        let part = |k: usize| self.written_in(self.args(t)[k], depth + 1);
        Some(match self.name(t)? {
            Name::Int => Declared::Int,
            Name::Float => Declared::Float,
            Name::Bool => Declared::Bool,
            Name::String => Declared::String,
            Name::Keyword => Declared::Keyword,
            Name::Unit => Declared::Unit,
            Name::Id => Declared::Id,
            Name::ShowTime => Declared::ShowTime,
            Name::Duration => Declared::Duration,
            Name::Vector(of) => Declared::Vector(of),
            Name::Events => Declared::Events(Rc::new(part(0)?)),
            Name::Defined(of) => Declared::Named(of),
            Name::Rigid(of) => Declared::Variable(of),
            Name::List => Declared::List(Rc::new(part(0)?)),
            Name::Function => {
                let last = self.args(t).len() - 1;
                let params: Option<Vec<Declared>> = (0..last).map(part).collect();
                Declared::Function(Rc::new((params?, part(last)?)))
            }
            _ => return None,
        })
    }

    fn occurs(&mut self, v: Type, t: Type) -> bool {
        self.find(t, |_, t| t == v)
    }

    fn step(&mut self, step: Step) {
        match step {
            Step::To(v, _) | Step::Number(v, false) => self.fixed.push(v),
            Step::By(..) | Step::Number(..) | Step::Added(..) => {}
        }
        self.trail.push(step);
    }

    /// Lets a variable stand for a type, whatever it was.
    pub(super) fn bind(&mut self, v: u32, to: Type) {
        let before = self.vars[v as usize].to.replace(to);
        if before.is_some() {
            self.end_skips(0);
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
        while self.trail.len() > mark {
            let step = self.trail.pop().expect("it is longer");
            // What waits for a type hears of no step that is taken back.
            if let Step::To(v, _) | Step::Number(v, false) = step
                && self.fixed.last() == Some(&v)
            {
                self.fixed.pop();
            }
            match step {
                Step::To(v, before) => self.vars[v as usize].to = before,
                Step::By(v, before) => self.vars[v as usize].by = before,
                Step::Number(v, before) => self.vars[v as usize].number = before,
                Step::Added(v, before) => self.vars[v as usize].added = before,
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
        let mark = self.mark();
        let mut todo = vec![(a, b)];
        while let Some((a, b)) = todo.pop() {
            self.visited += 1;
            if self.is_large() {
                break;
            }
            if self.trail.len() == mark {
                self.shorten(a);
                self.shorten(b);
            }
            let by = self.fixed_at(a).or(self.fixed_at(b));
            let (mut a, mut b) = (self.now(a), self.now(b));
            if a == b || !holes && (self.is_any(a) || self.is_any(b)) {
                continue;
            }
            if matches!((a, b), (Type::Con(_), Type::Var(_))) {
                (a, b) = (b, a);
            }
            let Type::Var(v) = a else {
                if self.is_any(a) || self.is_any(b) {
                    // What meets a hole nothing else fixes.
                    let open = self.open(if self.is_any(a) { b } else { a });
                    todo.extend(open.into_iter().rev().map(|v| (Type::Var(v), ANY)));
                    continue;
                }
                if self.name(a) != self.name(b) || self.args(a).len() != self.args(b).len() {
                    self.undo(mark);
                    return false;
                }
                let pairs = self.args(a).iter().zip(self.args(b)).rev();
                todo.extend(pairs.map(|(&a, &b)| (a, b)));
                continue;
            };
            let of = self.vars[v as usize];
            let refused = match b {
                Type::Var(w) => {
                    let other = self.vars[w as usize];
                    // A step also where it changes nothing: this place, too, said what the variable is.
                    if of.number {
                        self.vars[w as usize].number = true;
                        self.step(Step::Number(w, other.number));
                    }
                    if of.added {
                        self.vars[w as usize].added = true;
                        self.step(Step::Added(w, other.added));
                    }
                    false
                }
                Type::Con(_) => {
                    let number = b == INT || b == FLOAT || self.is_any(b);
                    of.number && !number || of.added && !self.is_added(b) || self.occurs(a, b)
                }
            };
            if refused {
                self.undo(mark);
                return false;
            }
            self.bind(v, b);
            if of.by.is_none() && by.is_some() {
                self.vars[v as usize].by = by;
                self.step(Step::By(v, None));
            }
        }
        true
    }

    /// Says of every variable that the steps since then fixed that this place did. Those that were in the
    /// type of the expression there are `given`.
    pub(super) fn fixed_here(
        &mut self,
        mark: usize,
        code: &'static str,
        node: usize,
        given: &[u32],
    ) {
        self.end_skips(mark);
        for k in mark..self.trail.len() {
            let v = self.trail[k].variable();
            self.places.push(Place {
                code,
                node,
                given: given.contains(&v),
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
            let v = self.trail[k].variable();
            if self.vars[v as usize].by == Some(by) {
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
            Type::Var(v) => *copies.entry(v).or_insert_with(|| {
                let Variable {
                    line,
                    number,
                    added,
                    ..
                } = self.vars[v as usize];
                let of = self.var(line);
                let new = self.vars.last_mut().expect("just made");
                (new.number, new.added) = (number, added);
                of
            }),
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

    /// The type for another round, with a hole for what is open in it.
    pub(super) fn closed(&mut self, t: Type) -> Type {
        self.closed_in(t, 0)
    }

    fn closed_in(&mut self, t: Type, depth: usize) -> Type {
        self.visited += 1;
        self.deep |= depth > DEEPEST;
        match self.now(t) {
            _ if self.is_large() => ANY,
            Type::Var(_) => ANY,
            t => self.with_args(t, |types, arg| types.closed_in(arg, depth + 1)),
        }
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

    /// For each open type what leaves it open, the first of the first kind with its line (TYPE-29).
    pub(super) fn left_open(&mut self) -> HashMap<u32, (Left, u32)> {
        self.visited += self.left.len();
        let mut first = HashMap::new();
        for &v in &self.left {
            let Variable { left, line, .. } = self.vars[v as usize];
            if let (Type::Var(root), Some(left)) = (self.now(Type::Var(v)), left) {
                let first = first.entry(root).or_insert((left, line));
                *first = (*first).min((left, line));
            }
        }
        first
    }
}
