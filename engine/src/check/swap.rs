//! The types of the values that cells can hold, as a swap compares them (`69-swap`, SWAP-11).

use std::collections::HashMap;

use super::Checker;
use super::types::{Name, Type};
use crate::port::Owner;
use crate::scope::{Declared, Role, Scoped, Target};

/// How deep and how large a type may be that the engine writes; a swap stops at a cell of another.
const DEEPEST: usize = 16;
const LARGEST: usize = 256;
/// What stands for a type that is open.
const UNKNOWN: &str = "?";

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
    /// It holds a value on the GPU that is no pool.
    pub(crate) raster: bool,
    /// It holds a type that a hole leaves open, for which a `?` stands.
    pub(crate) is_open: bool,
    /// It is deeper or larger than what the engine writes, and so only its beginning stands here.
    pub(crate) is_cut: bool,
    parts: usize,
}

impl Written {
    /// Whether a hole leaves all of the type open.
    pub(crate) fn is_unknown(&self) -> bool {
        self.text == UNKNOWN
    }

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
            Declared::Audio => self.add("Audio"),
            Declared::ToWrite { is_a_picture } => self.add(match is_a_picture {
                true => "WriteImage",
                false => "WriteText",
            }),
            Declared::OscMessage => self.add("OscMessage"),
            Declared::Civil(of) => self.add(of.name()),
            Declared::Id => self.add("Id"),
            Declared::StrokeId => self.add("StrokeId"),
            Declared::Camera => self.add("Camera"),
            Declared::Vector(of) => self.add(of.name()),
            Declared::Named(of) => {
                self.add(&scoped.types[*of].names.name);
                self.named.push(*of);
            }
            Declared::Variable(of) => {
                self.add(&scoped.variables[*of].name);
                self.variable = true;
            }
            Declared::List(_)
            | Declared::Option(_)
            | Declared::Result(_)
            | Declared::Pair(_)
            | Declared::Map(_)
            | Declared::Raster(..)
            | Declared::Geometry(..)
            | Declared::Events(_)
            | Declared::Function(_)
            | Declared::Untyped => return None,
        }
        Some(())
    }
}

impl Checker<'_, '_> {
    /// For each call of an operator with type variables what they stand for in it, in their order.
    pub(super) fn variables_written(&mut self) -> HashMap<usize, Written> {
        let instances = self.instantiated.iter().map(|(&id, fresh)| {
            let mut variables: Vec<(usize, Type)> = fresh.iter().map(|(&k, &of)| (k, of)).collect();
            variables.sort_unstable_by_key(|&(k, _)| k);
            (id, variables)
        });
        let instances: Vec<(usize, Vec<(usize, Type)>)> = instances.collect();
        let mut out = HashMap::new();
        for (id, variables) in instances {
            let mut written = Written::default();
            let mut variables = variables.into_iter();
            let is_known = variables.all(|(_, of)| self.write(of, 0, &mut written).is_some());
            if is_known && !written.is_open {
                out.insert(id, written);
            }
        }
        out
    }

    /// The type of each expression whose value a cell can hold or a name can have, or which gives an
    /// output its type, by its node; none where it is not known. And the plain ones of those that hold a
    /// value on the GPU that is no pool.
    pub(super) fn held_types(
        &mut self,
    ) -> (HashMap<usize, Written>, HashMap<usize, Option<Declared>>) {
        let bindings = self.scoped.bindings.iter().zip(&self.own);
        let names = bindings.filter_map(|(binding, own)| Some((binding.expression, (*own)?)));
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
        let others = unnamed.map(|(node, _)| node).chain(faded).chain(sent);
        let others = others.map(|node| (node, self.typ(node)));
        let too = self.scoped.roles.iter().filter_map(Role::holds_too);
        let too = too.map(|node| {
            let of = self.typ(node);
            // Of the function of an `added` the type of its keys: the one of its elements the list shows.
            match self.types.is_function(of) {
                true => (node, *self.types.args(of).last().expect("what it gives")),
                false => (node, of),
            }
        });
        // Where a hole leaves the type of a name or of an output open, the start value of a reader says it (SWAP-11).
        let starts = self.starts_of_the_readers();
        let types: Vec<(usize, Type)> = names.chain(others).chain(too).chain(starts).collect();
        let (mut out, mut on_the_gpu) = (HashMap::<usize, Written>::new(), HashMap::new());
        for (node, of) in types {
            if out.get(&node).is_some_and(|before| !before.is_open) {
                continue;
            }
            if self.holds_a_raster(of) {
                on_the_gpu.insert(node, self.types.written_so_far(of));
            }
            let mut written = Written::default();
            if self.write(of, 0, &mut written).is_some() || written.is_cut {
                out.insert(node, written);
            }
        }
        (out, on_the_gpu)
    }

    /// The type of the start value of each reader of a name or of an output of `main`, by what the name stands for or
    /// what is sent first.
    fn starts_of_the_readers(&self) -> Vec<(usize, Type)> {
        let scoped = self.scoped;
        let roles = scoped.roles.iter();
        let looked_at = roles.filter_map(|role| match role {
            Role::Prev {
                target: Target::Name(used),
                start: Some(start),
                ..
            } => {
                let used = &scoped.uses[*used];
                let is_a_path = !self.tree.fields(used.node).is_empty();
                (!is_a_path).then(|| (scoped.bindings[used.binding].expression, *start))
            }
            _ => None,
        });
        let outside = &scoped.outside;
        let read = outside.reads.iter().filter_map(|read| {
            let output = &outside.outputs[read.output?];
            let is_of_main = output.owner == Owner::Main;
            output.first.filter(|_| is_of_main).zip(read.init)
        });
        let nodes = looked_at.chain(read);
        nodes.map(|(node, start)| (node, self.typ(start))).collect()
    }

    fn write(&mut self, of: Type, deep: usize, out: &mut Written) -> Option<()> {
        if deep > DEEPEST || out.parts > LARGEST {
            out.is_cut = true;
            return None;
        }
        let Some(name) = self.types.name(of).filter(|&name| name != Name::Any) else {
            if let Some(texel) = self.types.open_texel(of) {
                return self.write(texel, deep + 1, out);
            }
            out.is_open = true;
            out.add(UNKNOWN);
            return Some(());
        };
        let kind = match name {
            Name::Function => {
                out.function = true;
                "Fn"
            }
            Name::List => "List",
            Name::Pool => "Pool",
            Name::Option => "Option",
            Name::Result => "Result",
            Name::Pair => "Pair",
            Name::Map => "Map",
            Name::Retained => "Retained",
            Name::Geometry(of) => of.name(),
            Name::Raster(of) => {
                out.raster = true;
                of.name()
            }
            // The engine carries no events in a cell.
            _ => return out.plain(self.scoped, &self.types.written(of)?),
        };
        out.add("(");
        out.add(kind);
        for part in self.types.args(of).to_vec() {
            self.write(part, deep + 1, out)?;
        }
        out.add(")");
        Some(())
    }
}
