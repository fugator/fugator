//! The names of the library (`docs/spec/73-library.md`) that compute with single numbers and
//! `Bool`, and how many arguments each takes. Their types are in `check/library.rs`, what they
//! give in `compute/library.rs`. A vector, a colour, a list or an `Option` is no value the engine
//! has, so what these names give per component (LIB-33) is still among the reasons to stop.

/// A name of the library, by the head of its call.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Head {
    /// `and`
    And,
    /// `or`
    Or,
    /// `>`
    Greater,
    /// `<=`
    AtMost,
    /// `>=`
    AtLeast,
    /// `min`
    Min,
    /// `max`
    Max,
    /// `clamp`
    Clamp,
    /// `abs`
    Abs,
    /// `sqrt`
    Sqrt,
    /// `floor`
    Floor,
    /// `ceil`
    Ceil,
    /// `round`
    Round,
    /// `fract`
    Fract,
    /// `floor-int`
    FloorInt,
    /// `ceil-int`
    CeilInt,
    /// `round-int`
    RoundInt,
    /// `int`
    Int,
    /// `float`
    Float,
    /// `mix`
    Mix,
}

impl Head {
    /// What this name calls, where no binding of the program hides it.
    pub(crate) fn of(name: &str) -> Option<Head> {
        Some(match name {
            "and" => Head::And,
            "or" => Head::Or,
            ">" => Head::Greater,
            "<=" => Head::AtMost,
            ">=" => Head::AtLeast,
            "min" => Head::Min,
            "max" => Head::Max,
            "clamp" => Head::Clamp,
            "abs" => Head::Abs,
            "sqrt" => Head::Sqrt,
            "floor" => Head::Floor,
            "ceil" => Head::Ceil,
            "round" => Head::Round,
            "fract" => Head::Fract,
            "floor-int" => Head::FloorInt,
            "ceil-int" => Head::CeilInt,
            "round-int" => Head::RoundInt,
            "int" => Head::Int,
            "float" => Head::Float,
            "mix" => Head::Mix,
            _ => return None,
        })
    }

    /// Whether it takes this many arguments: `and` and `or` two or more (LIB-03), the others as
    /// many as their rules write (LIB-11 to LIB-29). Another number is `E-AUFRUF-01`
    /// (DEFOP-34).
    pub(crate) fn takes(self, count: usize) -> bool {
        match self {
            Head::And | Head::Or => count >= 2,
            Head::Greater | Head::AtMost | Head::AtLeast | Head::Min | Head::Max => count == 2,
            Head::Clamp | Head::Mix => count == 3,
            Head::Abs
            | Head::Sqrt
            | Head::Floor
            | Head::Ceil
            | Head::Round
            | Head::Fract
            | Head::FloorInt
            | Head::CeilInt
            | Head::RoundInt
            | Head::Int
            | Head::Float => count == 1,
        }
    }
}
