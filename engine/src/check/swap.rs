//! The types of the values that cells can hold, as a swap compares them (`69-swap`, SWAP-11).

use std::collections::{HashMap, HashSet};

use super::Checker;
use super::types::{ShapeKind, Type};
use crate::scope::{Declared, Role, Scoped};

/// How deep and how large a type may be that the engine writes; a swap stops at a cell of another.
const DEEPEST: usize = 16;
const LARGEST: usize = 256;

/// A type written out: two versions of a program share no numbers of definitions and variables.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Written {
    pub(crate) text: String,
    /// The records and enums it names, of [`Scoped::types`].
    pub(crate) named: Vec<usize>,
    /// It holds a function.
    pub(crate) function: bool,
    /// It holds a variable of the operator around it.
    pub(crate) variable: bool,
    parts: usize,
}

impl Written {
    fn add(&mut self, word: &str) {
        if !self.text.is_empty() && !self.text.ends_with('(') && word != ")" {
            self.text.push(' ');
        }
        self.text.push_str(word);
        self.parts += 1;
    }

    /// Writes a plain type; none where it holds others.
    fn plain(&mut self, scoped: &Scoped, of: &Declared) -> Option<()> {
        match of {
            Declared::Int => self.add("Int"),
            Declared::Float => self.add("Float"),
            Declared::Bool => self.add("Bool"),
            Declared::String => self.add("String"),
            Declared::Keyword => self.add("Keyword"),
            Declared::Unit => self.add("Unit"),
            Declared::ShowTime => self.add("ShowTime"),
            Declared::Duration => self.add("Duration"),
            Declared::Id => self.add("Id"),
            Declared::Named(of) => {
                self.add(&scoped.types[*of].names.name);
                self.named.push(*of);
            }
            Declared::Variable(of) => {
                self.add(&scoped.variables[*of].name);
                self.variable = true;
            }
            Declared::List(_) | Declared::Function(_) | Declared::Untyped => return None,
        }
        Some(())
    }

    /// The types that the variables of an operator stand for in a call of it, each in its order; none
    /// where one is too large.
    pub(crate) fn of_all(scoped: &Scoped, types: &[Declared]) -> Option<Written> {
        let mut out = Written::default();
        for of in types {
            out.declared(scoped, of, 0)?;
        }
        Some(out)
    }

    fn declared(&mut self, scoped: &Scoped, of: &Declared, deep: usize) -> Option<()> {
        if deep > DEEPEST || self.parts > LARGEST {
            return None;
        }
        match of {
            Declared::List(element) => {
                self.add("(");
                self.add("List");
                self.declared(scoped, element, deep + 1)?;
                self.add(")");
                Some(())
            }
            plain => self.plain(scoped, plain),
        }
    }
}

impl Checker<'_, '_> {
    /// The type of each expression whose value a cell can hold or a name can have, or which gives an
    /// output its type, by its node; none where it is not known. And those of them that lie on the GPU.
    pub(super) fn held(&mut self) -> (HashMap<usize, Written>, HashSet<usize>) {
        let bindings = self.scoped.bindings.iter().map(|of| of.expression);
        let roles = self.scoped.roles.iter().enumerate();
        let unnamed = roles.filter(|(_, role)| {
            matches!(role, Role::Prev { .. } | Role::EveryWhen { .. }) || role.cells() > 0
        });
        // The enum whose cases an `xfade` keeps.
        let roles = self.scoped.roles.iter();
        let faded = roles.filter_map(|role| match role {
            Role::Fade {
                value,
                time: Some(_),
                ..
            } => Some(*value),
            _ => None,
        });
        let outputs = self.scoped.outside.outputs.iter();
        let sent = outputs.filter_map(|output| output.first);
        let nodes: Vec<usize> = bindings
            .chain(unnamed.map(|(node, _)| node))
            .chain(faded)
            .chain(sent)
            .collect();
        let (mut out, mut on_the_gpu) = (HashMap::new(), HashSet::new());
        for node in nodes {
            let mut written = Written::default();
            if self.holds_a_raster(node) {
                on_the_gpu.insert(node);
            }
            if let Some(of) = self.known[node].given.any_type()
                && self.write(of, 0, &mut written).is_some()
            {
                out.insert(node, written);
            }
        }
        (out, on_the_gpu)
    }

    /// Whether what this expression gives is a raster or another value on the GPU, or a collection of
    /// such.
    fn holds_a_raster(&mut self, node: usize) -> bool {
        self.known[node].given.any_type().is_some_and(|of| {
            let innermost = self.types.innermost(of);
            self.types.as_raster(innermost).is_some()
        })
    }

    fn write(&mut self, of: Type, deep: usize, out: &mut Written) -> Option<()> {
        if deep > DEEPEST || out.parts > LARGEST {
            return None;
        }
        let of = self.types.now(of);
        let Type::Made(shape) = of else {
            // The engine carries no events in a cell.
            let of = self.as_declared(of)?;
            return out.plain(self.scoped, &of);
        };
        let kind = match self.types.shapes[shape].kind {
            ShapeKind::Function => {
                out.function = true;
                "Fn"
            }
            ShapeKind::List => "List",
            ShapeKind::Pool => "Pool",
            ShapeKind::Retained => "Retained",
            // No swap takes a value on the GPU over ([`Checked::held_on_the_gpu`]).
            ShapeKind::Raster(_) => return None,
        };
        out.add("(");
        out.add(kind);
        for part in self.types.parts(shape).to_vec() {
            self.write(part, deep + 1, out)?;
        }
        out.add(")");
        Some(())
    }
}
