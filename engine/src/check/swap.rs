//! The types of the values that cells can hold, as a swap compares them (`69-swap`, SWAP-11).

use std::collections::{HashMap, HashSet};

use super::Checker;
use super::each::SidesOfPools;
use super::types::{Name, Type};
use crate::port::Owner;
use crate::scope::{Declared, Kinds, Role, Scoped, Target};

/// How deep and how large a type may be that the engine writes; a swap stops at a cell of another.
const DEEPEST: usize = 16;
const LARGEST: usize = 256;
/// What stands for a type that nothing fixes, and for one that the checker took as unknown.
const UNKNOWN: &str = "?";
const ANYTHING: &str = "Any";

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
    /// Nothing fixes the type of a part of it, which is written `?`, or `Any` where the checker took it as unknown.
    pub(crate) is_open: bool,
    /// It is deeper or larger than what the engine writes, and so only its beginning stands here.
    pub(crate) is_cut: bool,
    parts: usize,
}

/// What of the state of a program lies on the GPU, as a swap has to know it (SWAP-58).
#[derive(Clone, Debug, Default)]
pub(crate) struct LiesThere {
    /// The `for-each` over a pool there.
    pub(crate) loops: HashSet<usize>,
    /// The forms with state and the expressions of names that give a raster or a `GpuValue`.
    pub(crate) rasters: HashSet<usize>,
    /// The forms with state that give a pool there; one in a cell says itself where it lies.
    pub(crate) pools: HashSet<usize>,
    /// Every pool that the program makes lies there.
    pub(crate) all_pools: bool,
    /// The program makes pools there and on the CPU.
    pub(crate) on_both_sides: bool,
    /// The forms and expressions whose type is a type variable, with its number: what the call puts there says it.
    pub(crate) varied: HashMap<usize, usize>,
    /// The forms and expressions that give a pool of which the text here does not show where it lies.
    pub(crate) open: HashSet<usize>,
}

impl LiesThere {
    /// What another look at the program tells otherwise is not told.
    pub(super) fn agreeing_with(mut self, other: LiesThere) -> LiesThere {
        let sets = [
            (&mut self.rasters, other.rasters),
            (&mut self.pools, other.pools),
        ];
        for (own, others) in sets {
            self.open.extend(own.symmetric_difference(&others));
            own.retain(|node| others.contains(node));
        }
        self.open.extend(other.open);
        self.varied.extend(other.varied);
        self
    }
}

impl Written {
    /// Whether a hole leaves all of the type open.
    pub(crate) fn is_unknown(&self) -> bool {
        self.text == UNKNOWN || self.text == ANYTHING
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
            let is_written = variables.all(|(_, of)| self.write(of, 0, &mut written).is_some());
            if is_written && !written.is_open {
                out.insert(id, written);
            }
        }
        out
    }

    /// The type of each expression whose value a cell can hold or which gives an output its type, by its node, and that of
    /// each name by its leaf: an expression can hold another type than its name has, for a `prev` says that (PREV-07). None
    /// where it holds what the engine carries in no cell.
    pub(super) fn held_types(&mut self) -> HashMap<usize, Written> {
        // The start value alone says the type of a cell (PREV-07), and with it the `prev`.
        let read = self.types_of_the_readers();
        let bindings = self.scoped.bindings.iter().zip(&self.own).enumerate();
        let names = bindings.filter_map(|(k, (binding, own))| {
            let of = read.get(&k).copied().or(*own);
            Some((binding.name, of?))
        });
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
        // Where a hole leaves the type of an output open, the start value of a reader says it (SWAP-11).
        let starts = self.starts_at_the_ports();
        // The events that wait in a `states` (STATES-13).
        let waiting = self.scoped.roles.iter().filter_map(|role| match role {
            Role::States { events, .. } => *events,
            _ => None,
        });
        // What a `readback` looks back at, where that is no name (SWAP-58).
        let looked_at = self.scoped.roles.iter().filter_map(|role| match *role {
            Role::Prev {
                target: Target::Expression(node),
                delay: Some(_),
                ..
            } => Some(node),
            _ => None,
        });
        let waiting = waiting.chain(looked_at).map(|node| (node, self.typ(node)));
        let others = others.chain(too).chain(waiting).chain(starts);
        let types: Vec<(usize, Type)> = names.chain(others).collect();
        let mut out = HashMap::<usize, Written>::new();
        for (node, of) in types {
            if out.get(&node).is_some_and(|before| !before.is_open) {
                continue;
            }
            let mut written = Written::default();
            if self.write(of, 0, &mut written).is_some() || written.is_cut {
                out.insert(node, written);
            }
        }
        out
    }

    /// What of the state of the program lies on the GPU.
    pub(super) fn what_lies_there(&mut self) -> LiesThere {
        // The second check, which knows the types at the ports, looks for no hints and so not for the kinds.
        if self.kinds.is_empty() {
            self.find_kinds();
        }
        let (sides, of_all) = (self.sides_of_pools(), self.side_of_all_pools());
        let mut out = LiesThere {
            all_pools: of_all == Some(Kinds::GPU_POOL),
            on_both_sides: of_all.is_none() && self.makes_a_pool(),
            ..LiesThere::default()
        };
        for (node, role) in self.scoped.roles.iter().enumerate() {
            if let Role::ForEach { pairs, .. } = role {
                let is_there = |&(_, of): &(usize, usize)| {
                    let kind = self.kinds[of].only();
                    kind.or_else(|| self.side_of(of, of_all)) == Some(Kinds::GPU_POOL)
                };
                if pairs.iter().any(is_there) {
                    out.loops.insert(node);
                }
            }
            let is_a_form = matches!(role, Role::Prev { .. } | Role::EveryWhen { .. });
            if is_a_form || role.cells() > 0 {
                self.place(node, self.typ(node), &sides, &mut out);
            }
        }
        for (binding, own) in self.scoped.bindings.iter().zip(&self.own) {
            if let Some(own) = own {
                self.place(binding.expression, *own, &sides, &mut out);
            }
        }
        out
    }

    /// Notes where the value of this type lies that this node gives.
    fn place(&self, node: usize, of: Type, sides: &SidesOfPools, out: &mut LiesThere) {
        match self.types.name(of) {
            Some(Name::Raster(_)) => {
                out.rasters.insert(node);
            }
            Some(Name::Pool) => match sides.at(node) {
                Kinds::GPU_POOL => {
                    out.pools.insert(node);
                }
                Kinds::POOL => {}
                // The text does not say it, and the pools of the program lie apart, or a hole says it of one.
                _ => {
                    out.open.insert(node);
                }
            },
            _ => {
                if let Some(Declared::Variable(variable)) = self.types.written(of) {
                    out.varied.insert(node, variable);
                }
            }
        }
    }

    /// Where the pool here lies, if the type says that it is one and every pool of the program lies there.
    fn side_of(&self, node: usize, of_all: Option<Kinds>) -> Option<Kinds> {
        let of = self.typ(node);
        let is_a_pool = !self.types.is_any(of) && self.types.name(of) == Some(Name::Pool);
        of_all.filter(|_| is_a_pool)
    }

    /// The type of the first `prev` that reads each name whole, by the binding of the name.
    fn types_of_the_readers(&self) -> HashMap<usize, Type> {
        let mut out = HashMap::new();
        for (node, role) in self.scoped.roles.iter().enumerate() {
            if let Role::Prev {
                target: Target::Name(used),
                ..
            } = role
            {
                let used = &self.scoped.uses[*used];
                if self.tree.fields(used.node).is_empty() {
                    out.entry(used.binding).or_insert_with(|| self.typ(node));
                }
            }
        }
        out
    }

    /// The type of the start value of each reader of an output of `main`, by the node that gives the output its type.
    fn starts_at_the_ports(&self) -> Vec<(usize, Type)> {
        let outside = &self.scoped.outside;
        let read = outside.reads.iter().filter_map(|read| {
            let output = &outside.outputs[read.output?];
            let is_of_main = output.owner == Owner::Main;
            output.first.filter(|_| is_of_main).zip(read.init)
        });
        read.map(|(node, start)| (node, self.typ(start))).collect()
    }

    fn write(&mut self, of: Type, deep: usize, out: &mut Written) -> Option<()> {
        if deep > DEEPEST || out.parts > LARGEST {
            out.is_cut = true;
            return None;
        }
        if self.types.is_any(of) {
            out.is_open = true;
            out.add(ANYTHING);
            return Some(());
        }
        let Some(name) = self.types.name(of) else {
            let elements = self.types.open_elements(of);
            if let Some(texel) = self.types.open_texel(of) {
                return self.write(texel, deep + 1, out);
            }
            let Some(elements) = elements else {
                out.is_open = true;
                out.add(UNKNOWN);
                return Some(());
            };
            out.add("(");
            out.add("List");
            self.write(elements, deep + 1, out)?;
            out.add(")");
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
            // Only a `states` carries events in a cell.
            Name::Events => "Events",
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
