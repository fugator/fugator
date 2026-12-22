//! The types, how two become one, and the groups of numbers that have one type.
//!
//! A type is a number, a plain type, a variable that something else fixes, or one made of others,
//! its parts: this one of a table of shapes ([`Types::shapes`]). Every walk over a type goes over
//! the parts and asks for no kind, so a list, a record or an option is a new [`ShapeKind`] with its
//! parts in an order of its own, and the walks stay as they are. As the table may hold one type
//! twice, `==` does not compare types: [`Checker::can_be_one`] does.

use std::collections::{HashMap, HashSet};

use super::Checker;
use crate::scope::Dimensions;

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
    /// One made of others: this one of [`Types::shapes`].
    Made(usize),
    /// A type that is not known yet, or that another stands for: this one of [`Types::vars`].
    Var(usize),
}

/// A type that is not known yet.
#[derive(Clone, Copy)]
pub(super) struct Variable {
    /// What it stands for, once that is known.
    bound: Option<Type>,
    /// The line of the value it is the type of.
    pub(super) line: u32,
    /// A finding touches it: whether another follows where nothing else fixes it, no rule says.
    pub(super) spoiled: bool,
}

/// The variables, and the types that are made of others. Such a type is kept once and named by its
/// number, so that no walk over types is deeper than its own stack.
#[derive(Default)]
pub(super) struct Types {
    pub(super) vars: Vec<Variable>,
    pub(super) shapes: Vec<Shape>,
    /// How many types the walks have visited, to bound them.
    pub(super) visited: usize,
}

/// A type that is made of others.
pub(super) struct Shape {
    pub(super) kind: ShapeKind,
    /// Of a function, the type of the result and then those of the parameters; of a raster, that of
    /// its texels.
    parts: Vec<Type>,
}

/// What a type is that is made of others.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum ShapeKind {
    Function,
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

    pub(super) fn is_function(&self, t: Type) -> bool {
        self.as_function(t).is_some()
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
            {
                self.vars[v].bound = Some(after);
            }
            at = next;
        }
        at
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
                Type::Number(group) => Type::Number(numbers.like(group)),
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
            match (self.types.now(a), self.types.now(b)) {
                (Type::Var(_), _) | (_, Type::Var(_)) => {}
                (Type::Number(g), Type::Number(h)) => {
                    let kinds = (self.numbers.kind(g), self.numbers.kind(h));
                    if matches!(kinds, (Some(x), Some(y)) if x != y) {
                        return false;
                    }
                }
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
        let mut todo = vec![(a, b)];
        let mut met = HashSet::new();
        let mut in_a_raster = false;
        while let Some((a, b)) = todo.pop() {
            self.types.visited += 1;
            if self.types.visited > MOST_VISITED {
                self.unstated(LARGE_TYPES);
                return true;
            }
            let (a, b) = (self.types.now(a), self.types.now(b));
            match (a, b) {
                _ if a == b => {}
                (Type::Var(v), t) | (t, Type::Var(v)) => {
                    // No type holds itself.
                    if self.types.holds(t, v) {
                        return false;
                    }
                    if self.types.vars[v].spoiled {
                        self.types.spoil(t);
                    }
                    self.types.vars[v].bound = Some(t);
                }
                (Type::Number(g), Type::Number(h)) => {
                    if !self.numbers.join(g, h) {
                        self.numbers.strangers |= in_a_raster;
                        return false;
                    }
                }
                (Type::Made(f), Type::Made(g)) => {
                    if !met.insert((f, g)) {
                        continue;
                    }
                    let (f, g) = (&self.types.shapes[f], &self.types.shapes[g]);
                    if f.kind != g.kind || f.parts.len() != g.parts.len() {
                        self.stranger(&[a, b]);
                        return false;
                    }
                    in_a_raster |= matches!(f.kind, ShapeKind::Raster(_));
                    todo.extend(f.parts.iter().copied().zip(g.parts.iter().copied()));
                }
                _ => {
                    self.stranger(&[a, b]);
                    self.numbers.strangers |= in_a_raster;
                    return false;
                }
            }
        }
        true
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Number {
    Int,
    Float,
}

/// Groups of numbers that must have one type (NUM-07, TYPE-01). A group that nothing fixes is of
/// type `Int` in the end (NUM-08).
#[derive(Default)]
pub(super) struct Numbers {
    parent: Vec<usize>,
    fixed: Vec<Option<Number>>,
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

    /// A group of its own that is fixed as this one is.
    fn like(&mut self, group: usize) -> usize {
        let root = self.root(group);
        let new = self.group(self.fixed[root]);
        self.lent[new] = self.lent[root];
        new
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
            (Some(x), Some(y)) if x != y => {
                self.strangers |= self.lent[a] || self.lent[b];
                false
            }
            (x, y) => {
                self.parent[b] = a;
                self.lent[a] |= self.lent[b];
                self.fixed[a] = x.or(y);
                true
            }
        }
    }

    /// Makes a group that nothing fixes `Int`.
    pub(super) fn fix_int(&mut self, group: usize) {
        let root = self.root(group);
        self.fixed[root].get_or_insert(Number::Int);
    }

    pub(super) fn kind(&mut self, group: usize) -> Option<Number> {
        let root = self.root(group);
        self.fixed[root]
    }
}
