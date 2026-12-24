//! The names of the library (`docs/spec/73-library.md`) that compute with single numbers and
//! `Bool`, the curves of `83-state-operators` among them, and how many arguments each takes. Their
//! types are in `check/operators.rs`, what they give in `compute/library.rs`. `vec2`, `vec3`, `ivec2` and `ivec3` build a vector (LIB-31); its
//! components are fields (LIB-32), and most of the names compute over it per component (LIB-33). What
//! they give over a colour, and what else the library has, is still among the reasons to stop.

use std::rc::Rc;

use crate::Value;
use crate::column::Names;

/// The type of a vector: `Vec2`, `Vec3`, `IVec2` or `IVec3` (LIB-30).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct Vector {
    /// Whether its components are of `Int`, else of `Float`.
    pub(crate) of_int: bool,
    /// How many it has: two or three.
    pub(crate) count: usize,
}

impl Vector {
    /// The names of the directions, in their order.
    pub(crate) const DIRECTIONS: [&str; 3] = ["x", "y", "z"];

    /// What this name builds, where no binding of the program hides it.
    pub(crate) fn of(name: &str) -> Option<Vector> {
        let (of_int, count) = match name {
            "vec2" => (false, 2),
            "vec3" => (false, 3),
            "ivec2" => (true, 2),
            "ivec3" => (true, 3),
            _ => return None,
        };
        Some(Vector { of_int, count })
    }

    /// The type of the vector with these components.
    pub(crate) fn of_these(components: &[Value]) -> Vector {
        Vector {
            of_int: matches!(components[0], Value::Int(_)),
            count: components.len(),
        }
    }

    /// The type of this name (LIB-30).
    pub(crate) fn named(name: &str) -> Option<Vector> {
        let all = [(false, 2), (false, 3), (true, 2), (true, 3)].into_iter();
        let mut all = all.map(|(of_int, count)| Vector { of_int, count });
        all.find(|of| of.name() == name)
    }

    /// The name of the type.
    pub(crate) fn name(self) -> &'static str {
        match (self.of_int, self.count) {
            (false, 2) => "Vec2",
            (false, _) => "Vec3",
            (true, 2) => "IVec2",
            (true, _) => "IVec3",
        }
    }

    /// The names of its fields.
    pub(crate) fn fields(self) -> &'static [&'static str] {
        &Self::DIRECTIONS[..self.count]
    }

    /// The names that its values are held with: they are records of their components (LIB-32).
    pub(crate) fn names(self) -> Rc<Names> {
        Rc::new(Names {
            name: self.name().to_string(),
            parts: self.fields().iter().map(ToString::to_string).collect(),
            of_a_vector: true,
        })
    }
}

/// A name of the library, by the head of its call.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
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
    Lerp,
    /// `ease-in`
    EaseIn,
    /// `ease-out`
    EaseOut,
    /// `ease-in-out`
    EaseInOut,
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
            "lerp" => Head::Lerp,
            "ease-in" => Head::EaseIn,
            "ease-out" => Head::EaseOut,
            "ease-in-out" => Head::EaseInOut,
            _ => return None,
        })
    }

    /// Whether it takes this many arguments: `and` and `or` two or more (LIB-03), the others as
    /// many as their rules write (LIB-11 to LIB-29, STATE-36 to STATE-38). Another number is `E-AUFRUF-01`
    /// (DEFOP-34).
    pub(crate) fn takes(self, count: usize) -> bool {
        match self {
            Head::And | Head::Or => count >= 2,
            Head::Greater | Head::AtMost | Head::AtLeast | Head::Min | Head::Max => count == 2,
            Head::Clamp | Head::Mix | Head::Lerp => count == 3,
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
            | Head::Float
            | Head::EaseIn
            | Head::EaseOut
            | Head::EaseInOut => count == 1,
        }
    }
}
