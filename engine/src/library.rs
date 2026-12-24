//! The names of the library (`docs/spec/73-library.md`) that compute with numbers, `Bool`, vectors and
//! colours, the curves of `83-state-operators` among them, and how many arguments each takes. Their types
//! are in `check/operators.rs`, what they give in `compute/library.rs` and, over all the components of a
//! vector, in `compute/components.rs`. Beside these it has the names over values of any type of
//! [`Generic`]: an `Option` (LIB-44) with `or-else`, and `flatten`. What the other names give over a list is
//! still among the reasons to stop.

use std::rc::Rc;

use crate::Value;
use crate::column::Names;

/// The type of a vector: `Vec2`, `Vec3`, `IVec2` or `IVec3` (LIB-30); or `Color`, which computes like a
/// vector of its four channels (LIB-43).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct Vector {
    /// Whether its components are of `Int`, else of `Float`.
    pub(crate) of_int: bool,
    /// How many it has: two or three, and only a colour four.
    pub(crate) count: usize,
}

impl Vector {
    /// The names of the directions, in their order.
    pub(crate) const DIRECTIONS: [&str; 3] = ["x", "y", "z"];

    /// The channels of a colour, in their order (LIB-42).
    const CHANNELS: [&str; 4] = ["r", "g", "b", "a"];

    pub(crate) const COLOR: Vector = Vector {
        of_int: false,
        count: Self::CHANNELS.len(),
    };

    pub(crate) const VEC3: Vector = Vector {
        of_int: false,
        count: 3,
    };

    /// Whether it is no vector but a colour: only what computes per component takes both.
    pub(crate) fn is_a_color(self) -> bool {
        self == Self::COLOR
    }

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
        let all = [(false, 2), (false, 3), (false, 4), (true, 2), (true, 3)].into_iter();
        let mut all = all.map(|(of_int, count)| Vector { of_int, count });
        all.find(|of| of.name() == name)
    }

    /// The name of the type.
    pub(crate) fn name(self) -> &'static str {
        match (self.of_int, self.count) {
            (false, 2) => "Vec2",
            (false, 4) => "Color",
            (false, _) => "Vec3",
            (true, 2) => "IVec2",
            (true, _) => "IVec3",
        }
    }

    /// The names of its fields.
    pub(crate) fn fields(self) -> &'static [&'static str] {
        match self.is_a_color() {
            true => &Self::CHANNELS,
            false => &Self::DIRECTIONS[..self.count],
        }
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
    /// `lerp`
    Lerp,
    /// `dot`
    Dot,
    /// `cross`
    Cross,
    /// `length`
    Length,
    /// `distance`
    Distance,
    /// `normalize`
    Normalize,
    /// `rgb`
    Rgb,
    /// `rgba`
    Rgba,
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
            "dot" => Head::Dot,
            "cross" => Head::Cross,
            "length" => Head::Length,
            "distance" => Head::Distance,
            "normalize" => Head::Normalize,
            "rgb" => Head::Rgb,
            "rgba" => Head::Rgba,
            "ease-in" => Head::EaseIn,
            "ease-out" => Head::EaseOut,
            "ease-in-out" => Head::EaseInOut,
            _ => return None,
        })
    }

    /// Whether it takes this many arguments: `and` and `or` two or more (LIB-03), the others as
    /// many as their rules write (LIB-11 to LIB-41, POSE-01, STATE-36 to STATE-38). Another number is `E-AUFRUF-01`
    /// (DEFOP-34).
    pub(crate) fn takes(self, count: usize) -> bool {
        match self {
            Head::And | Head::Or => count >= 2,
            Head::Greater | Head::AtMost | Head::AtLeast | Head::Min | Head::Max => count == 2,
            Head::Dot | Head::Cross | Head::Distance => count == 2,
            Head::Clamp | Head::Mix | Head::Lerp | Head::Rgb => count == 3,
            Head::Rgba => count == 4,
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
            | Head::EaseInOut
            | Head::Length
            | Head::Normalize => count == 1,
        }
    }

    /// Whether it computes over a vector component by component (LIB-33), and does not take it as one.
    pub(crate) fn is_per_component(self) -> bool {
        !matches!(
            self,
            Head::Dot
                | Head::Cross
                | Head::Length
                | Head::Distance
                | Head::Normalize
                | Head::Rgb
                | Head::Rgba
        )
    }
}

/// A name of the library that takes values of any type: its signature has a type variable.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Generic {
    /// `(Some x)` and `(None)`, the cases of `(Option T)` (LIB-44).
    Some,
    None,
    /// `(or-else o x)` (LIB-45).
    OrElse,
    /// `(flatten xss)` (LIB-49).
    Flatten,
}

/// The number of the case `Some` of an `Option`, and that of `None`.
pub(crate) const SOME: usize = 0;
pub(crate) const NONE: usize = 1;

impl Generic {
    /// What this name calls, where nothing of the program hides it.
    pub(crate) fn of(name: &str) -> Option<Generic> {
        Some(match name {
            "Some" => Generic::Some,
            "None" => Generic::None,
            "or-else" => Generic::OrElse,
            "flatten" => Generic::Flatten,
            _ => return None,
        })
    }

    /// The number of the case that it builds.
    pub(crate) fn case(self) -> Option<usize> {
        match self {
            Generic::Some => Some(SOME),
            Generic::None => Some(NONE),
            Generic::OrElse | Generic::Flatten => None,
        }
    }

    /// How many arguments it takes.
    pub(crate) fn takes(self) -> usize {
        match self {
            Generic::None => 0,
            Generic::Some | Generic::Flatten => 1,
            Generic::OrElse => 2,
        }
    }
}

/// The names that the values of an `Option` are held with, the cases in the order of their numbers.
pub(crate) fn names_of_an_option() -> Names {
    Names {
        name: "Option".to_string(),
        parts: vec!["Some".to_string(), "None".to_string()],
        of_a_vector: false,
    }
}
