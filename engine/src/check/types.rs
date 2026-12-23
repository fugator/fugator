//! The types, how two become one, and the groups of numbers that have one type.
//!
//! A type is a number, a plain type, a variable that something else fixes, or one made of others,
//! its parts: this one of a table of shapes ([`Types::shapes`]). Every walk over a type goes over
//! the parts and asks for no kind, so a list, a record or an option is a new [`ShapeKind`] with its
//! parts in an order of its own, and the walks stay as they are. As the table may hold one type
//! twice, `==` does not compare types: [`Checker::can_be_one`] does.

use std::collections::{HashMap, HashSet};

use super::Checker;
use crate::library::Vector;
use crate::port::Element;
use crate::scope::{Dimensions, NAMES};

/// The type of an expression with a value.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Type {
    /// `Int` or `Float`; which of the two, its group of numbers says.
    Number(usize),
    Bool,
    String,
    Keyword,
    /// The type of an expression before the last of a body (LET-12).
    Unit,
    /// A size of so many dimensions, 0 where they are not known (RASTER-04).
    Size(Dimensions),
    /// The place of a texel, which a delegate of `generate` gets (RASTER-09).
    Place(Dimensions),
    /// A vector (LIB-30).
    Vector {
        of: Vector,
        /// It is a field of a place, such as `p.px`, whose type the model does not know (box
        /// `raster-signatures` of `67-rasters`).
        lent: bool,
    },
    /// A point of show time (TIME-02).
    ShowTime,
    /// A span of show time (TIME-02).
    Duration,
    /// What tells one thing from another (ID-01).
    Id,
    /// The events of a port, of values of this type (PORT-05).
    Events(Element),
    /// A record or an enum of the program: this one of [`crate::scope::Scoped::types`]. Each is a
    /// type of its own (REC-08).
    Defined(usize),
    /// A variable of a type in the definition whose signature has it: one type, whichever
    /// (TYPE-08), this one of [`crate::scope::Scoped::variables`].
    Rigid(usize),
    /// One made of others: this one of [`Types::shapes`].
    Made(usize),
    /// A type that is not known yet, or that another stands for: this one of [`Types::vars`].
    Var(usize),
    /// The type of what nobody knows (`check/unknown.rs`).
    Unknown,
}

/// A type that is not known yet.
#[derive(Clone, Copy)]
pub(super) struct Variable {
    /// What it stands for, once that is known.
    pub(super) bound: Option<Type>,
    /// The line of the value it is the type of.
    pub(super) line: u32,
    /// A finding touches it: whether another follows where nothing else fixes it, no rule says.
    pub(super) spoiled: bool,
    /// It met the unknown type, which fixes nothing in the second reading (`check/unknown.rs`).
    pub(super) met: bool,
    /// It is that of an argument beside one of the unknown type.
    pub(super) beside: bool,
    /// What it stands for came to a parameter through a name (`check/unknown.rs`).
    pub(super) brought: bool,
    /// That nothing fixes it is no finding: it has one already, or it is in what is not checked.
    given_up: bool,
}

/// The variables, and the types that are made of others. Such a type is kept once and named by its
/// number, so that no walk over types is deeper than its own stack.
#[derive(Default)]
pub(super) struct Types {
    pub(super) vars: Vec<Variable>,
    pub(super) shapes: Vec<Shape>,
    /// The functions that met the unknown type (`check/unknown.rs`).
    pub(super) lost: HashSet<usize>,
    /// The collections of which nobody knows whether they are lists or pools
    /// (`check/unknown.rs`).
    pub(super) either: HashSet<usize>,
    /// How many types the walks have visited, to bound them.
    pub(super) visited: usize,
}

/// A type that is made of others.
pub(super) struct Shape {
    pub(super) kind: ShapeKind,
    /// Of a function, the type of the result and then those of the parameters; of a list or a
    /// pool, that of the elements, of a raster, that of its texels, and of an element of a `retain`,
    /// that of its value.
    pub(super) parts: Vec<Type>,
}

/// What a type is that is made of others.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ShapeKind {
    Function,
    List,
    Pool,
    /// An element of what `retain` gives (FADE-42).
    Retained,
    /// A raster of so many dimensions (RASTER-03).
    Raster(Dimensions),
}

/// How many types the checker visits for one program before the engine stops: types that share
/// their parts can be exponentially large written out.
pub(super) const MOST_VISITED: usize = 1 << 22;

/// The reason to stop at more.
pub(crate) const LARGE_TYPES: &str = "larger types than the engine counts";

impl Types {
    pub(super) fn var(&mut self, line: u32) -> Type {
        self.vars.push(Variable {
            bound: None,
            line,
            spoiled: false,
            met: false,
            beside: false,
            brought: false,
            given_up: false,
        });
        Type::Var(self.vars.len() - 1)
    }

    fn made(&mut self, kind: ShapeKind, parts: Vec<Type>) -> Type {
        self.shapes.push(Shape { kind, parts });
        Type::Made(self.shapes.len() - 1)
    }

    pub(super) fn function(&mut self, params: &[Type], result: Type) -> Type {
        let mut parts = vec![result];
        parts.extend(params);
        self.made(ShapeKind::Function, parts)
    }

    pub(super) fn raster(&mut self, dimensions: Dimensions, texel: Type) -> Type {
        self.made(ShapeKind::Raster(dimensions), vec![texel])
    }

    /// The dimensions of a raster and the type of its texels; none for another type, or where it
    /// is not known yet.
    pub(super) fn as_raster(&self, t: Type) -> Option<(Dimensions, Type)> {
        let Type::Made(shape) = t else {
            return None;
        };
        let Shape { kind, parts } = &self.shapes[shape];
        match (kind, &parts[..]) {
            (ShapeKind::Raster(dimensions), &[texel]) => Some((*dimensions, texel)),
            _ => None,
        }
    }

    /// A list or a pool of elements of this type.
    pub(super) fn collection(&mut self, kind: ShapeKind, element: Type) -> Type {
        self.made(kind, vec![element])
    }

    /// What a `retain` over elements of this type gives (FADE-42).
    pub(super) fn retained(&mut self, element: Type) -> Type {
        let held = self.made(ShapeKind::Retained, vec![element]);
        self.collection(ShapeKind::List, held)
    }

    /// The type of the value in an element of a `retain`; none for another type.
    pub(super) fn as_retained(&self, t: Type) -> Option<Type> {
        let Type::Made(shape) = t else {
            return None;
        };
        let Shape { kind, parts } = &self.shapes[shape];
        (*kind == ShapeKind::Retained).then(|| parts[0])
    }

    pub(super) fn is_function(&self, t: Type) -> bool {
        self.as_function(t).is_some()
    }

    /// Whether a function lies in the type (FN-27).
    pub(super) fn has_function(&mut self, t: Type) -> bool {
        self.reaches_a_function(t, true)
    }

    /// Whether one lies in it that is not in the texels of a raster.
    pub(super) fn has_function_outside_rasters(&mut self, t: Type) -> bool {
        self.reaches_a_function(t, false)
    }

    fn reaches_a_function(&mut self, t: Type, through_rasters: bool) -> bool {
        let (mut todo, mut seen) = (vec![t], HashSet::new());
        while let Some(t) = todo.pop() {
            self.visited += 1;
            if let Type::Made(shape) = self.now(t)
                && seen.insert(shape)
            {
                match self.shapes[shape].kind {
                    ShapeKind::Function => return true,
                    ShapeKind::Raster(_) if !through_rasters => {}
                    _ => todo.extend(&self.shapes[shape].parts),
                }
            }
        }
        false
    }

    /// Whether it is a list or a pool, and the type of its elements; none for another type, or
    /// where it is not known yet.
    pub(super) fn as_collection(&self, t: Type) -> Option<(ShapeKind, Type)> {
        let Type::Made(shape) = t else {
            return None;
        };
        let Shape { kind, parts } = &self.shapes[shape];
        match (kind, &parts[..]) {
            (ShapeKind::List | ShapeKind::Pool, &[element]) => Some((*kind, element)),
            _ => None,
        }
    }

    pub(super) fn is_collection(&self, t: Type) -> bool {
        self.as_collection(t).is_some()
    }

    /// What lies in a collection of collections in the end; of another type, itself.
    pub(super) fn innermost(&mut self, t: Type) -> Type {
        let mut at = self.now(t);
        while let Some((_, element)) = self.as_collection(at) {
            self.visited += 1;
            at = self.now(element);
        }
        at
    }

    /// The two types without the collections around both that are of the same kinds.
    pub(super) fn peeled(&mut self, a: Type, b: Type) -> (Type, Type) {
        let (mut a, mut b) = (self.now(a), self.now(b));
        while let (Some((k, x)), Some((l, y))) = (self.as_collection(a), self.as_collection(b))
            && k == l
        {
            self.visited += 1;
            (a, b) = (self.now(x), self.now(y));
        }
        (a, b)
    }

    /// The types of the parameters of a function and that of its result; none for another type,
    /// or where it is not known yet.
    pub(super) fn as_function(&self, t: Type) -> Option<(&[Type], Type)> {
        let Type::Made(shape) = t else {
            return None;
        };
        let Shape { kind, parts } = &self.shapes[shape];
        match (kind, &parts[..]) {
            (ShapeKind::Function, [result, params @ ..]) => Some((params, *result)),
            _ => None,
        }
    }

    /// What a type stands for, as far as it is known: no variable that stands for another.
    pub(super) fn now(&mut self, t: Type) -> Type {
        let mut at = t;
        while let Type::Var(v) = at {
            let Some(next) = self.vars[v].bound else {
                break;
            };
            // Shortens the way for the next time.
            if let Type::Var(w) = next
                && let Some(after) = self.vars[w].bound
                && !self.vars[w].brought
            {
                self.vars[v].bound = Some(after);
            }
            at = next;
        }
        at
    }

    /// As [`Types::now`], without shortening any way.
    pub(super) fn at(&self, t: Type) -> Type {
        let mut at = t;
        while let Type::Var(v) = at
            && let Some(next) = self.vars[v].bound
        {
            at = next;
        }
        at
    }

    /// The types that a type is made of.
    pub(super) fn parts(&self, shape: usize) -> &[Type] {
        &self.shapes[shape].parts
    }

    /// The variables that nothing has fixed and that lie in the type.
    pub(super) fn open(&mut self, t: Type, seen: &mut HashSet<usize>, out: &mut Vec<usize>) {
        let mut todo = vec![t];
        while let Some(t) = todo.pop() {
            self.visited += 1;
            match self.now(t) {
                Type::Var(v) if !out.contains(&v) => out.push(v),
                Type::Made(shape) if seen.insert(shape) => todo.extend(&self.shapes[shape].parts),
                _ => {}
            }
        }
    }

    /// The groups of numbers in the type of which nothing says that they are numbers of a program,
    /// such as that of `(sum [])`.
    pub(super) fn unsettled(
        &mut self,
        numbers: &mut Numbers,
        t: Type,
        seen: &mut HashSet<usize>,
        out: &mut Vec<usize>,
    ) {
        let mut todo = vec![t];
        while let Some(t) = todo.pop() {
            self.visited += 1;
            match self.now(t) {
                Type::Number(group) => {
                    let root = numbers.root(group);
                    if !numbers.settled(root) && !out.contains(&root) {
                        out.push(root);
                    }
                }
                Type::Made(shape) if seen.insert(shape) => todo.extend(&self.shapes[shape].parts),
                _ => {}
            }
        }
    }

    /// Says of every open variable of the type that it is no finding that nothing fixes it.
    pub(super) fn give_up(&mut self, t: Type) {
        let mut open = Vec::new();
        self.open(t, &mut HashSet::new(), &mut open);
        for v in open {
            self.vars[v].given_up = true;
        }
    }

    pub(super) fn is_given_up(&self, variable: usize) -> bool {
        self.vars[variable].given_up
    }

    /// Marks every open variable of the type as touched by a finding.
    pub(super) fn spoil(&mut self, t: Type) {
        let mut open = Vec::new();
        self.open(t, &mut HashSet::new(), &mut open);
        for v in open {
            self.vars[v].spoiled = true;
        }
    }

    /// Whether something that nothing has fixed lies in the type.
    pub(super) fn is_open(&mut self, t: Type) -> bool {
        let mut open = Vec::new();
        self.open(t, &mut HashSet::new(), &mut open);
        !open.is_empty()
    }

    /// Whether the variable lies in the type.
    fn holds(&mut self, t: Type, variable: usize) -> bool {
        let mut open = Vec::new();
        self.open(t, &mut HashSet::new(), &mut open);
        open.contains(&variable)
    }

    /// The same type with variables and numbers of its own.
    pub(super) fn copy(
        &mut self,
        numbers: &mut Numbers,
        t: Type,
        made: &mut HashMap<Type, Type>,
    ) -> Type {
        // Each type after its parts.
        let mut todo = vec![(t, false)];
        while let Some((t, ready)) = todo.pop() {
            self.visited += 1;
            let at = self.now(t);
            if made.contains_key(&at) || self.visited > MOST_VISITED {
                continue;
            }
            let new = match at {
                Type::Var(v) => self.var(self.vars[v].line),
                Type::Number(group) => Type::Number(numbers.another(group)),
                Type::Made(shape) => {
                    let mut parts = self.shapes[shape].parts.clone();
                    if !ready {
                        todo.push((at, true));
                        todo.extend(parts.iter().map(|&part| (part, false)));
                        continue;
                    }
                    for part in &mut parts {
                        let new = made.get(&self.now(*part));
                        *part = new.copied().unwrap_or(*part);
                    }
                    self.made(self.shapes[shape].kind, parts)
                }
                plain => plain,
            };
            made.insert(at, new);
        }
        let at = self.now(t);
        made.get(&at).copied().unwrap_or(at)
    }
}

impl Checker<'_, '_> {
    /// Whether two types can be one, as far as they are fixed by now. It fixes nothing. Two types
    /// are never compared with `==`: one made of others is a number of the table, and two numbers
    /// can be one type.
    pub(super) fn can_be_one(&mut self, a: Type, b: Type) -> bool {
        let mut todo = vec![(a, b)];
        let mut met = HashSet::new();
        while let Some((a, b)) = todo.pop() {
            self.types.visited += 1;
            if self.types.visited > MOST_VISITED {
                self.unstated(LARGE_TYPES);
                return true;
            }
            match (self.seen(a), self.seen(b)) {
                (Type::Var(_) | Type::Unknown, _) | (_, Type::Var(_) | Type::Unknown) => {}
                (Type::Number(g), Type::Number(h)) => {
                    let kinds = (self.numbers.kind(g), self.numbers.kind(h));
                    if matches!(kinds, (Some(x), Some(y)) if x != y) {
                        return false;
                    }
                }
                (Type::Vector { of: v, .. }, Type::Vector { of: w, .. }) if v == w => {}
                (Type::Made(f), Type::Made(g)) => {
                    if f == g || !met.insert((f, g)) {
                        continue;
                    }
                    let (f, g) = (&self.types.shapes[f], &self.types.shapes[g]);
                    if f.kind != g.kind || f.parts.len() != g.parts.len() {
                        return false;
                    }
                    todo.extend(f.parts.iter().copied().zip(g.parts.iter().copied()));
                }
                (a, b) if a != b => return false,
                _ => {}
            }
        }
        true
    }

    /// Makes two types one. Whether they could be one; where not, the finding is the caller's.
    pub(super) fn unify(&mut self, a: Type, b: Type) -> bool {
        self.clash(a, b).is_none()
    }

    /// Makes two types one. Where they cannot be one, the two parts of them that differ.
    pub(super) fn clash(&mut self, a: Type, b: Type) -> Option<(Type, Type)> {
        let mut todo = vec![(a, b)];
        let mut met = HashSet::new();
        let mut in_a_raster = false;
        while let Some((a, b)) = todo.pop() {
            self.types.visited += 1;
            if self.types.visited > MOST_VISITED {
                self.unstated(LARGE_TYPES);
                return None;
            }
            self.brought_beside_unknown(a, b);
            let (a, b) = (self.seen(a), self.seen(b));
            match (a, b) {
                _ if a == b => {}
                (Type::Vector { of: v, .. }, Type::Vector { of: w, .. }) if v == w => {
                    self.lends_a_vector = true;
                }
                (Type::Unknown, t) | (t, Type::Unknown) => self.meet_unknown(t),
                (Type::Var(v), t) | (t, Type::Var(v)) => {
                    // No type holds itself.
                    if self.types.holds(t, v) {
                        return Some((a, b));
                    }
                    if self.types.vars[v].spoiled {
                        // Something without a type gave it: what the one beside it is then
                        // expected to be, depends on the order of the two.
                        self.passed_over |= !matches!(t, Type::Var(_));
                        self.types.spoil(t);
                    }
                    if self.types.vars[v].met {
                        self.meet_unknown(t);
                    }
                    if self.types.vars[v].beside
                        && let Type::Var(w) = t
                    {
                        self.types.vars[w].beside = true;
                    }
                    if self.types.vars[v].given_up {
                        self.types.give_up(t);
                    }
                    self.types.vars[v].bound = Some(t);
                }
                (Type::Number(g), Type::Number(h)) => {
                    if !self.numbers.join(g, h) {
                        self.numbers.strangers |= in_a_raster;
                        return Some((a, b));
                    }
                }
                (Type::Made(f), Type::Made(g)) => {
                    if !met.insert((f, g)) {
                        continue;
                    }
                    self.kind_beside_unknown(f, g);
                    let (f, g) = (&self.types.shapes[f], &self.types.shapes[g]);
                    if f.kind != g.kind || f.parts.len() != g.parts.len() {
                        self.stranger(&[a, b]);
                        return Some((a, b));
                    }
                    in_a_raster |= matches!(f.kind, ShapeKind::Raster(_));
                    let pairs = f.parts.iter().copied().zip(g.parts.iter().copied());
                    // The parts that meet the unknown type come first: a type that meets another
                    // one too, as that of a parameter which a function gives back, is unknown then.
                    let (first, others): (Vec<_>, Vec<_>) = pairs
                        .collect::<Vec<_>>()
                        .into_iter()
                        .partition(|&(a, b)| [a, b].iter().any(|&t| self.seen(t) == Type::Unknown));
                    todo.extend(others.into_iter().chain(first));
                }
                // Two definitions of one name (REC-14): whether a value of the one is one of the
                // other, no rule says.
                (Type::Defined(f), Type::Defined(g))
                    if self.scoped.types[f].names.name == self.scoped.types[g].names.name =>
                {
                    self.unstated(NAMES);
                    return None;
                }
                _ => {
                    self.stranger(&[a, b]);
                    self.numbers.strangers |= in_a_raster;
                    return Some((a, b));
                }
            }
        }
        None
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Number {
    Int,
    Float,
    /// It met the unknown type (`check/unknown.rs`).
    Unknown,
}

/// Groups of numbers that must have one type (NUM-07, TYPE-01). A group that nothing fixes is of
/// type `Int` in the end (NUM-08).
#[derive(Default)]
pub(super) struct Numbers {
    parent: Vec<usize>,
    pub(super) fixed: Vec<Option<Number>>,
    /// Whether a number of the program is in the group, or a type is named for it. A group with
    /// none is `E-TYP-01` in the end (TYPE-13).
    settled: Vec<bool>,
    /// Those that began with none.
    unsettled: Vec<usize>,
    /// Whether the number in a field of a place is in the group: the model does not know its type
    /// (box `raster-signatures` of `67-rasters`).
    lent: Vec<bool>,
    /// Such a group and another one are of two types.
    pub(super) strangers: bool,
}

impl Numbers {
    pub(super) fn group(&mut self, fixed: Option<Number>) -> usize {
        self.parent.push(self.parent.len());
        self.fixed.push(fixed);
        self.lent.push(false);
        self.settled.push(true);
        self.parent.len() - 1
    }

    /// A group of the number in a field of a place.
    pub(super) fn lent(&mut self, kind: Number) -> usize {
        let group = self.group(Some(kind));
        self.lent[group] = true;
        group
    }

    pub(super) fn is_lent(&mut self, group: usize) -> bool {
        let root = self.root(group);
        self.lent[root]
    }

    /// A group of which only is known that it is of numbers, such as those of an empty list.
    pub(super) fn unsettled(&mut self) -> usize {
        let group = self.group(None);
        self.settled[group] = false;
        self.unsettled.push(group);
        group
    }

    /// A group of its own like this one, without shortening any way.
    fn another(&mut self, group: usize) -> usize {
        let root = self.peek(group);
        let new = self.group(self.fixed[root]);
        self.settled[new] = self.settled[root];
        self.lent[new] = self.lent[root];
        new
    }

    pub(super) fn settled(&mut self, group: usize) -> bool {
        let root = self.root(group);
        self.settled[root] || self.fixed[root].is_some()
    }

    /// That nothing fixes the group is no finding: there is one already.
    pub(super) fn settle(&mut self, group: usize) {
        let root = self.root(group);
        self.settled[root] = true;
    }

    pub(super) fn any_unsettled(&self) -> bool {
        !self.unsettled.is_empty()
    }

    /// Whether nothing has settled one of them since.
    pub(super) fn any_left_unsettled(&mut self) -> bool {
        let groups = self.unsettled.clone();
        groups.into_iter().any(|group| !self.settled(group))
    }

    pub(super) fn root(&mut self, mut group: usize) -> usize {
        while self.parent[group] != group {
            self.parent[group] = self.parent[self.parent[group]];
            group = self.parent[group];
        }
        group
    }

    /// Makes two groups one, unless one is `Int` and the other `Float`.
    pub(super) fn join(&mut self, a: usize, b: usize) -> bool {
        let (a, b) = (self.root(a), self.root(b));
        match (self.fixed[a], self.fixed[b]) {
            (Some(x), Some(y)) if x != y && ![x, y].contains(&Number::Unknown) => {
                self.strangers |= self.lent[a] || self.lent[b];
                false
            }
            (x, y) => {
                self.parent[b] = a;
                self.lent[a] |= self.lent[b];
                self.fixed[a] = x.or(y);
                self.settled[a] |= self.settled[b];
                true
            }
        }
    }

    /// Makes a group that nothing fixes `Int`.
    pub(super) fn fix_int(&mut self, group: usize) {
        let root = self.root(group);
        self.fixed[root].get_or_insert(Number::Int);
    }

    /// As [`Numbers::root`], without shortening any way.
    fn peek(&self, mut group: usize) -> usize {
        while self.parent[group] != group {
            group = self.parent[group];
        }
        group
    }

    pub(super) fn kind(&mut self, group: usize) -> Option<Number> {
        let root = self.root(group);
        self.fixed[root]
    }
}
