//! What a raster and a pool hold (`67-rasters`, `64-collections`): the texel types, and the types of a
//! fixed size.

use std::collections::HashSet;

use super::{Declared, Scoped, Walk};
use crate::library::BuiltIn;

/// How many dimensions a raster has, or a size or a place in one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) enum Dimensions {
    /// None: a value on the GPU (RASTER-33).
    Zero,
    /// Two (RASTER-04, RASTER-65).
    Two,
    /// Three (RASTER-04).
    Three,
}

impl Dimensions {
    /// Those of the raster whose type has this name (RASTER-82).
    pub(super) fn of(head: &str) -> Option<Dimensions> {
        Some(match head {
            "GpuValue" => Dimensions::Zero,
            "Texture" => Dimensions::Two,
            "Volume" => Dimensions::Three,
            _ => return None,
        })
    }

    /// The name of the type of such a raster.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Dimensions::Zero => "GpuValue",
            Dimensions::Two => "Texture",
            Dimensions::Three => "Volume",
        }
    }

    /// Whether a size of these has sides of its own: not so a value on the GPU, which fits every
    /// raster (RASTER-26).
    pub(crate) fn has_sides(self) -> bool {
        self != Dimensions::Zero
    }
}

/// What holds values of a type.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Holder {
    /// A raster: texel types alone (RASTER-90).
    Raster,
    /// A pool on the GPU: an `Id` too (COLL-15).
    PoolOnTheGpu,
    /// A pool on the CPU: every type of a fixed size (COLL-73).
    Pool,
}

/// Whether a type lies in an `Option` or in a `Result`.
#[derive(Clone, Copy, Default, PartialEq, Eq, Hash)]
struct Inside {
    option: bool,
    result: bool,
}

impl Walk<'_, '_> {
    /// Which operators compute texel by texel, and which type variables stand for the type of a texel.
    pub(super) fn types_of_texels(&mut self) {
        for defop in 0..self.out.defops.len() {
            self.out.defops[defop].is_lifted = self.out.is_lifted(defop);
        }
        let mut of_texels = Vec::new();
        for defop in &self.out.defops {
            for of in defop.types.iter().chain([&defop.result]) {
                of.variables_of_texels(false, &mut of_texels);
            }
        }
        for variable in of_texels {
            self.out.variables[variable].of_texels = true;
        }
    }
}

impl Scoped {
    /// Whether this holds values of the type. A type that holds itself has its finding already (TYPE-11),
    /// and a type variable stands for any type.
    pub(crate) fn is_held(&self, by: Holder, of: &Declared) -> bool {
        self.is_held_in(by, (of, Inside::default()), true)
    }

    /// The same as the model says it of a type that lies in these: it does not look into an `Option` that lies in
    /// another one, nor into such a `Result`.
    pub(crate) fn is_held_for_the_model(
        &self,
        by: Holder,
        of: &Declared,
        inside: Option<BuiltIn>,
    ) -> bool {
        let inside = Inside {
            option: inside == Some(BuiltIn::Option),
            result: inside == Some(BuiltIn::Result),
        };
        self.is_held_in(by, (of, inside), false)
    }

    fn is_held_in(&self, by: Holder, of: (&Declared, Inside), into_nested: bool) -> bool {
        let (mut todo, mut met) = (vec![of], HashSet::new());
        while let Some((of, inside)) = todo.pop() {
            match of {
                Declared::Int
                | Declared::Float
                | Declared::Bool
                | Declared::Vector(_)
                | Declared::Untyped => {}
                Declared::Id if by != Holder::Raster => {}
                Declared::Unit | Declared::Duration | Declared::ShowTime | Declared::StrokeId
                    if by == Holder::Pool => {}
                Declared::Option(_) if inside.option && !into_nested => {}
                Declared::Result(_) if inside.result && !into_nested => {}
                Declared::Option(of) if by == Holder::Pool => {
                    let option = true;
                    todo.push((of, Inside { option, ..inside }));
                }
                Declared::Result(of) if by == Holder::Pool => {
                    let result = true;
                    todo.extend(of.iter().map(|of| (of, Inside { result, ..inside })));
                }
                Declared::Named(of) => {
                    if !met.insert((*of, inside)) {
                        continue;
                    }
                    let of = &self.types[*of];
                    if of.is_an_enum() && by != Holder::Pool && of.held().next().is_some() {
                        return false;
                    }
                    todo.extend(of.held().map(|held| (held, inside)));
                }
                _ => return false,
            }
        }
        true
    }

    /// Whether a call of the definition computes over rasters texel by texel: what it takes and gives are
    /// texel types alone (RASTER-31), of a method where the type of its instance is one (IFACE-36).
    fn is_lifted(&self, defop: usize) -> bool {
        let of = &self.defops[defop];
        let mut types = of.types.iter().chain([&of.result]);
        types.all(|written| {
            let mut written = written.clone();
            // Its first type variable stands for the type of the instance.
            if of.method.is_some() {
                written = written.with(of.variables.start, &Declared::Float);
            }
            self.is_held(Holder::Raster, &written)
        })
    }
}

impl Declared {
    /// The type of its texel, of a value on the GPU.
    pub(crate) fn off_the_gpu(&self) -> &Declared {
        match self {
            Declared::Raster(Dimensions::Zero, of) => of,
            _ => self,
        }
    }

    /// The type variables that stand for the type of a texel in it (RASTER-88).
    fn variables_of_texels(&self, is_behind: bool, found: &mut Vec<usize>) {
        match self {
            Declared::Variable(of) if is_behind => found.push(*of),
            Declared::Raster(_, of) => of.variables_of_texels(true, found),
            Declared::Function(parts) => {
                for part in parts.0.iter().chain([&parts.1]) {
                    part.variables_of_texels(is_behind, found);
                }
            }
            _ => {
                for part in self.args() {
                    part.variables_of_texels(is_behind, found);
                }
            }
        }
    }
}
