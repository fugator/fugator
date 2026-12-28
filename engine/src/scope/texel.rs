//! What a raster and a pool hold (`67-rasters`, `64-collections`): the texel types, and the types of a
//! fixed size.

use std::collections::HashSet;

use super::record::Defined;
use super::{Declared, Scoped, Walk};
use crate::library::Vector;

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

    /// How many they are.
    pub(crate) fn count(self) -> usize {
        match self {
            Dimensions::Zero => 0,
            Dimensions::Two => 2,
            Dimensions::Three => 3,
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
    /// and a type variable stands for any type. None where only one of two definitions with one name says that it does not:
    /// then the repair shows it (TYPE-33).
    pub(crate) fn is_held(&self, by: Holder, of: &Declared) -> Option<bool> {
        let (mut todo, mut unsure, mut met) = (vec![of], Vec::new(), HashSet::new());
        while let Some((of, is_sure)) = todo
            .pop()
            .map(|of| (of, true))
            .or_else(|| unsure.pop().map(|of| (of, false)))
        {
            let into = match is_sure {
                true => &mut todo,
                false => &mut unsure,
            };
            match of {
                Declared::Int | Declared::Float | Declared::Bool | Declared::Untyped => {}
                // Neither the texel types nor what a pool on the CPU holds besides names a `Stereo` (RASTER-90, COLL-73).
                Declared::Vector(of) if *of != Vector::STEREO => {}
                Declared::Id if by != Holder::Raster => {}
                Declared::Unit | Declared::Duration | Declared::ShowTime | Declared::StrokeId
                    if by == Holder::Pool => {}
                Declared::Option(of) if by == Holder::Pool => into.push(of),
                Declared::Result(of) if by == Holder::Pool => into.extend(of.iter()),
                Declared::Named(of) => {
                    if !met.insert(*of) {
                        continue;
                    }
                    let of = &self.types[*of];
                    let has_a_payload = |of: &Defined| {
                        of.is_an_enum() && by != Holder::Pool && of.held().next().is_some()
                    };
                    if of.has_two {
                        let all = self
                            .types
                            .iter()
                            .filter(|all| all.names.name == of.names.name);
                        let all: Vec<&Defined> = all.collect();
                        if all.iter().any(|of| has_a_payload(of)) {
                            return None;
                        }
                        unsure.extend(all.iter().flat_map(|of| of.held()));
                        continue;
                    }
                    if has_a_payload(of) {
                        return is_sure.then_some(false);
                    }
                    into.extend(of.held());
                }
                _ => return is_sure.then_some(false),
            }
        }
        Some(true)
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
            self.is_held(Holder::Raster, &written) != Some(false)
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
