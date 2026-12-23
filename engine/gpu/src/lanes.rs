//! Values of one type, one for each lane, as they go to the GPU and come back.

/// The type of the values in a lane.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Int,
    Float,
    Bool,
}

/// The values of one type, one for each lane.
#[derive(Clone, Debug)]
pub enum Lanes {
    Int(Vec<i32>),
    Float(Vec<f32>),
    Bool(Vec<bool>),
}

impl Lanes {
    pub fn kind(&self) -> Kind {
        match self {
            Lanes::Int(_) => Kind::Int,
            Lanes::Float(_) => Kind::Float,
            Lanes::Bool(_) => Kind::Bool,
        }
    }

    pub fn len(&self) -> usize {
        match self {
            Lanes::Int(values) => values.len(),
            Lanes::Float(values) => values.len(),
            Lanes::Bool(values) => values.len(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// The 32 bits of each lane. A `Bool` is 1 or 0, since WGSL lets no `bool` into a buffer.
    pub fn bits(&self) -> Vec<u32> {
        match self {
            Lanes::Int(values) => values.iter().map(|&x| x.cast_unsigned()).collect(),
            Lanes::Float(values) => values.iter().map(|x| x.to_bits()).collect(),
            Lanes::Bool(values) => values.iter().map(|&x| u32::from(x)).collect(),
        }
    }

    /// The lanes these bits are, as values of this type.
    pub(crate) fn from_bits(kind: Kind, bits: impl Iterator<Item = u32>) -> Lanes {
        match kind {
            Kind::Int => Lanes::Int(bits.map(u32::cast_signed).collect()),
            Kind::Float => Lanes::Float(bits.map(f32::from_bits).collect()),
            Kind::Bool => Lanes::Bool(bits.map(|x| x != 0).collect()),
        }
    }
}
