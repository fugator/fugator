//! The names of the library (`docs/spec/73-library.md`, `78-math.md`) that compute with numbers, `Bool`, vectors
//! and colours, the curves of `83-state-operators` among them, and how many arguments each takes. Their types
//! are in `check/operators.rs`, what they give in `compute/library.rs`, over all the components of a vector in
//! `compute/components.rs`, and where one is made of several others in `compute/composed.rs`. Beside these it has
//! the names over values of any type of [`Generic`]: an `Option` (LIB-44) with `or-else`, and the functions over
//! lists (LIB-46 to LIB-55).

use std::sync::Arc;

use crate::Value;
use crate::civil::WEEKDAYS;
use crate::column::{Names, Of};
use crate::reading::Edge;

/// The type of a vector: `Vec2`, `Vec3`, `IVec2` or `IVec3` (LIB-30); or one that computes like a vector, of its
/// four channels a `Color` (LIB-43), of its two sides a `Stereo` (STEREO-58).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct Vector {
    /// Whether its components are of `Int`, else of `Float`.
    pub(crate) of_int: bool,
    /// How many it has: two or three, and only a colour four.
    pub(crate) count: usize,
    /// Whether the two are the sides of a sample for two loudspeakers (STEREO-56).
    is_a_sample: bool,
}

impl Vector {
    /// The names of the directions, in their order.
    pub(crate) const DIRECTIONS: [&str; 3] = ["x", "y", "z"];

    /// The channels of a colour, in their order (LIB-42).
    const CHANNELS: [&str; 4] = ["r", "g", "b", "a"];

    /// The sides of a sample, in their order (STEREO-56).
    const SIDES: [&str; 2] = ["left", "right"];

    pub(crate) const COLOR: Vector = Vector::new(false, Self::CHANNELS.len());

    pub(crate) const VEC2: Vector = Vector::new(false, 2);

    pub(crate) const VEC3: Vector = Vector::new(false, 3);

    pub(crate) const STEREO: Vector = Vector {
        is_a_sample: true,
        ..Vector::new(false, Self::SIDES.len())
    };

    /// All of them.
    pub(crate) const ALL: [Vector; 6] = [
        Self::VEC2,
        Self::VEC3,
        Vector::new(true, 2),
        Vector::new(true, 3),
        Self::COLOR,
        Self::STEREO,
    ];

    /// The vector with so many components, of `Int` or of `Float`; the colour with four.
    pub(crate) const fn new(of_int: bool, count: usize) -> Vector {
        Vector {
            of_int,
            count,
            is_a_sample: false,
        }
    }

    pub(crate) fn is_a_color(self) -> bool {
        self == Self::COLOR
    }

    /// Whether it is no colour and no sample: only what computes per component takes these, too.
    pub(crate) fn is_a_vector(self) -> bool {
        !(self.is_a_color() || self.is_a_sample)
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
        Some(Vector::new(of_int, count))
    }

    /// The type of the vector or the colour with these components.
    pub(crate) fn of_these(components: &[Value]) -> Vector {
        Vector::new(matches!(components[0], Value::Int(_)), components.len())
    }

    /// The type of this name (LIB-30, STEREO-56).
    pub(crate) fn named(name: &str) -> Option<Vector> {
        Self::ALL.into_iter().find(|of| of.name() == name)
    }

    /// The name of the type.
    pub(crate) fn name(self) -> &'static str {
        match (self.of_int, self.count) {
            _ if self.is_a_sample => "Stereo",
            (false, 2) => "Vec2",
            (false, 4) => "Color",
            (false, _) => "Vec3",
            (true, 2) => "IVec2",
            (true, _) => "IVec3",
        }
    }

    /// The names of its fields.
    pub(crate) fn fields(self) -> &'static [&'static str] {
        match self {
            Self::COLOR => &Self::CHANNELS,
            Self::STEREO => &Self::SIDES,
            _ => &Self::DIRECTIONS[..self.count],
        }
    }

    /// The value of this type with these components.
    pub(crate) fn value(self, components: Vec<Value>) -> Value {
        match self.is_a_sample {
            true => Value::Stereo(components),
            false => Value::Vector(components),
        }
    }

    /// The names that its values are held with: they are records of their components (LIB-32).
    pub(crate) fn names(self) -> Arc<Names> {
        Arc::new(Names {
            name: self.name().to_string(),
            parts: self.fields().iter().map(ToString::to_string).collect(),
            of: Of::Vector,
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
    /// `over`
    Over,
    /// `stereo`
    Stereo,
    /// `pan`
    Pan,
    /// `ease-in`
    EaseIn,
    /// `ease-out`
    EaseOut,
    /// `ease-in-out`
    EaseInOut,
    /// `sin`
    Sin,
    /// `cos`
    Cos,
    /// `tan`
    Tan,
    /// `asin`
    Asin,
    /// `acos`
    Acos,
    /// `atan`
    Atan,
    /// `atan2`
    Atan2,
    /// `exp`
    Exp,
    /// `log`
    Log,
    /// `pow`
    Pow,
    /// `unit-circle`
    UnitCircle,
    /// `angle-of`
    AngleOf,
    /// `rotate`
    Rotate,
    /// `limit-length`
    LimitLength,
    /// `not=`
    NotEqual,
    /// `is-nan`
    IsNan,
    /// `finite?`
    IsFinite,
    /// `finite`
    Finite,
    /// `smoothstep`
    Smoothstep,
    /// `step`
    Step,
    /// `noise2`, `noise3` or `fbm`, and which of its named arguments the call has. They follow the place in
    /// this order.
    Noise {
        /// Which of the three.
        of: Noise,
        /// `:seed`
        seed: bool,
        /// `:octaves`
        octaves: bool,
    },
    /// `turn`
    Turn,
    /// `pose`, and which of the fields its call names. They follow one another in this order.
    Pose {
        /// `:pos`
        pos: bool,
        /// `:rot`
        rot: bool,
        /// `:scale`
        scale: bool,
    },
    /// `place`
    Place,
    /// `compose`
    Compose,
    /// `invert`
    Invert,
    /// `extent`
    Extent,
    /// `project`
    Project {
        /// Whether a `:camera` follows the point and the pose.
        camera: bool,
    },
    /// `fade`
    Fade,
    /// `shift-hue`
    ShiftHue,
    /// `luma`
    Luma,
    /// `gradient-map`
    GradientMap,
}

/// A record that the library brings (POSE-02, POSE-05, POSE-14, LETTER-32).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Spatial {
    /// A turn.
    Quat,
    /// A place, a turn and a size.
    Pose,
    /// Where the ray of `project` meets a plane.
    Hit,
    /// What `draw-text` draws where a `Layout` stands for a collection; no program can write its name.
    Text,
}

impl Spatial {
    /// All of them, in the order of their numbers.
    pub(crate) const ALL: [Spatial; 4] =
        [Spatial::Quat, Spatial::Pose, Spatial::Hit, Spatial::Text];

    /// The one of this name.
    pub(crate) fn named(name: &str) -> Option<Spatial> {
        Self::ALL.into_iter().find(|of| of.name() == name)
    }

    pub(crate) fn name(self) -> &'static str {
        match self {
            Spatial::Quat => "Quat",
            Spatial::Pose => "Pose",
            Spatial::Hit => "Hit",
            Spatial::Text => "OneText{}",
        }
    }

    /// The names that its values are held with.
    pub(crate) fn names(self) -> Arc<Names> {
        let fields: &[&str] = match self {
            Spatial::Quat => &["w", "x", "y", "z"],
            Spatial::Pose => &["pos", "rot", "scale"],
            Spatial::Hit => &["pos", "scale"],
            Spatial::Text => &["text"],
        };
        Arc::new(Names {
            name: self.name().to_string(),
            parts: fields.iter().map(ToString::to_string).collect(),
            of: Of::Named,
        })
    }
}

/// The names of `78-math` that give a noise.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Noise {
    /// `noise2`
    Two,
    /// `noise3`
    Three,
    /// `fbm`, the sum of several
    Sum,
}

impl Noise {
    /// Which of them this name is.
    pub(crate) fn of(name: &str) -> Option<Noise> {
        Some(match name {
            "noise2" => Noise::Two,
            "noise3" => Noise::Three,
            "fbm" => Noise::Sum,
            _ => return None,
        })
    }
}

/// `pi` and `tau`, the `Float` nearest to these numbers (MATH-07, MATH-08).
pub(crate) fn constant(name: &str) -> Option<f32> {
    match name {
        "pi" => Some(std::f32::consts::PI),
        "tau" => Some(std::f32::consts::TAU),
        _ => None,
    }
}

impl Head {
    /// What this name calls, where no binding of the program hides it; for one with named arguments, which its
    /// call must say, none ([`Noise`]).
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
            "over" => Head::Over,
            "stereo" => Head::Stereo,
            "pan" => Head::Pan,
            "ease-in" => Head::EaseIn,
            "ease-out" => Head::EaseOut,
            "ease-in-out" => Head::EaseInOut,
            "sin" => Head::Sin,
            "cos" => Head::Cos,
            "tan" => Head::Tan,
            "asin" => Head::Asin,
            "acos" => Head::Acos,
            "atan" => Head::Atan,
            "atan2" => Head::Atan2,
            "exp" => Head::Exp,
            "log" => Head::Log,
            "pow" => Head::Pow,
            "unit-circle" => Head::UnitCircle,
            "angle-of" => Head::AngleOf,
            "rotate" => Head::Rotate,
            "limit-length" => Head::LimitLength,
            "not=" => Head::NotEqual,
            "is-nan" => Head::IsNan,
            "finite?" => Head::IsFinite,
            "finite" => Head::Finite,
            "smoothstep" => Head::Smoothstep,
            "step" => Head::Step,
            "fade" => Head::Fade,
            "shift-hue" => Head::ShiftHue,
            "luma" => Head::Luma,
            "gradient-map" => Head::GradientMap,
            "turn" => Head::Turn,
            "place" => Head::Place,
            "compose" => Head::Compose,
            "invert" => Head::Invert,
            "extent" => Head::Extent,
            _ => return None,
        })
    }

    /// Whether it takes this many arguments: `and` and `or` two or more (LIB-03), `gradient-map` a number and
    /// two colours or more (MATH-47), the others as many as their rules write (LIB-11 to LIB-41, POSE-01 to POSE-15,
    /// STEREO-47, STEREO-57, DRAW-05, MATH-09 to MATH-46, STATE-36 to STATE-38, FINITE-01 to FINITE-03). Another number is `E-AUFRUF-01` (DEFOP-34).
    pub(crate) fn takes(self, count: usize) -> bool {
        match self {
            Head::And | Head::Or => count >= 2,
            Head::Greater | Head::AtMost | Head::AtLeast | Head::Min | Head::Max => count == 2,
            Head::Dot | Head::Cross | Head::Distance | Head::Over => count == 2,
            Head::Stereo | Head::Pan => count == 2,
            Head::Atan2 | Head::Pow | Head::Rotate | Head::LimitLength => count == 2,
            Head::NotEqual | Head::Step | Head::Fade | Head::ShiftHue => count == 2,
            Head::Turn | Head::Place | Head::Compose | Head::Finite => count == 2,
            Head::Clamp | Head::Mix | Head::Lerp | Head::Rgb | Head::Smoothstep => count == 3,
            Head::GradientMap => count >= 3,
            Head::Noise { seed, octaves, .. } => {
                count == 1 + usize::from(seed) + usize::from(octaves)
            }
            Head::Pose { pos, rot, scale } => {
                count == usize::from(pos) + usize::from(rot) + usize::from(scale)
            }
            Head::Project { camera } => count == 2 + usize::from(camera),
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
            | Head::Normalize
            | Head::Sin
            | Head::Cos
            | Head::Tan
            | Head::Asin
            | Head::Acos
            | Head::Atan
            | Head::Exp
            | Head::Log
            | Head::UnitCircle
            | Head::AngleOf
            | Head::Invert
            | Head::Extent
            | Head::IsNan
            | Head::IsFinite
            | Head::Luma => count == 1,
        }
    }

    /// Whether the CPU gives its exact result, rounded once (NUM-20). A device only comes near to that (AN-03).
    pub(crate) fn is_rounded_once(self) -> bool {
        matches!(
            self,
            Head::Sin
                | Head::Cos
                | Head::Tan
                | Head::Asin
                | Head::Acos
                | Head::Atan
                | Head::Atan2
                | Head::Exp
                | Head::Log
                | Head::Pow
        )
    }

    /// Whether what it gives is made of what other names and operators give (`compute/composed.rs`).
    pub(crate) fn is_composed(self) -> bool {
        matches!(
            self,
            Head::UnitCircle
                | Head::AngleOf
                | Head::Rotate
                | Head::LimitLength
                | Head::NotEqual
                | Head::IsNan
                | Head::IsFinite
                | Head::Finite
                | Head::Smoothstep
                | Head::Step
                | Head::Noise { .. }
                | Head::Fade
                | Head::ShiftHue
                | Head::Luma
                | Head::GradientMap
                | Head::Turn
                | Head::Pose { .. }
                | Head::Place
                | Head::Compose
                | Head::Invert
                | Head::Project { .. }
        )
    }

    /// Whether it computes over a vector component by component (LIB-33), and does not take it as one.
    pub(crate) fn is_per_component(self) -> bool {
        !self.is_composed()
            && !matches!(
                self,
                Head::Dot
                    | Head::Cross
                    | Head::Length
                    | Head::Distance
                    | Head::Normalize
                    | Head::Rgb
                    | Head::Rgba
                    | Head::Over
                    | Head::Stereo
                    | Head::Pan
                    | Head::Extent
            )
    }
}

/// A name of the library that takes values of any type: its signature has a type variable.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Generic {
    /// `(Some x)` and `(None)`, the cases of `(Option T)` (LIB-44).
    Some,
    None,
    /// `(Ok v)` and `(Err e)`, the cases of `(Result T E)` (FAIL-27).
    Ok,
    Err,
    /// `(raise e)` (FAIL-14).
    Raise,
    /// `(or-else o x)`, over an `Option` or a `Result` (LIB-45, FAIL-31).
    OrElse,
    /// `(and-then r f)`, over an `Option` or a `Result` (FAIL-32).
    AndThen,
    /// `(oks xs)` (FAIL-30).
    Oks,
    /// `(first xs)` and `(last xs)` (LIB-46).
    First,
    Last,
    /// `(first! xs)`, `(last! xs)` and `(get! m k)` (FAIL-33).
    FirstOrFail,
    LastOrFail,
    GetOrFail,
    /// `(remove-where xs p)` (LIB-47).
    RemoveWhere,
    /// `(update-where xs p f)` (LIB-48).
    UpdateWhere,
    /// `(flatten xss)` (LIB-49).
    Flatten,
    /// `(take xs n)` and `(take-last xs n)` (LIB-50, LIB-51).
    Take,
    TakeLast,
    /// `(drop-last xs)` (LIB-52, LIB-53).
    DropLast,
    /// `(find xs p)` and `(find-last xs p)` (LIB-54, LIB-55).
    Find,
    FindLast,
    /// `(pair a b)` (DATA-02).
    Pair,
    /// `(get m k)` (DATA-12).
    Get,
    /// `(entries m)`, `(keys m)` and `(values m)` (DATA-13, DATA-17, DATA-18).
    Entries,
    Keys,
    Values,
    /// `(put m k v)` and `(remove m k)` (DATA-41, DATA-42).
    Put,
    Remove,
    /// `(from-entries ps)` (DATA-43).
    FromEntries,
    /// `(group-by xs f)` (DATA-15).
    GroupBy,
    /// `(points c)` and `(length-of c)` of a curve (DATA-39, DATA-40).
    Points,
    LengthOf,
    /// `(sort-by xs f)` and `(sort xs)` (DATA-20, DATA-23).
    SortBy,
    Sort,
    /// `(reverse xs)` and `(drop xs n)` (DATA-24, DATA-25).
    Reverse,
    Drop,
    /// `(at xs i)` (DATA-26), and with the rule for a place that is not there (DATA-27). A rule that `at` does not
    /// have (DATA-29) stands behind the two arguments.
    At(Option<Edge>),
    /// `(at! xs i)` (DATA-30).
    AtOrFail,
    /// `(set-at xs i x)` (DATA-31, DATA-32).
    SetAt,
    /// `(contains? xs x)` and `(distinct xs)` (DATA-34, DATA-35).
    Contains,
    Distinct,
    /// `(is-none o)` (DATA-33).
    IsNone,
    /// `(Insert c)`, `(Remove n)` and `(Replace n c)`, the cases of `(Edit A)` (SCORE-28).
    InsertClip,
    RemoveClip,
    ReplaceClip,
}

/// The number of the case `Some` of an `Option`, and that of `None`.
pub(crate) const SOME: usize = 0;
pub(crate) const NONE: usize = 1;

/// The number of the case `Ok` of a `Result`, and that of `Err`. They are those of an `Option`: who asks whether something is
/// held, and what, need not ask which of the two it is.
pub(crate) const OK: usize = SOME;
pub(crate) const ERR: usize = NONE;

/// The numbers of the cases of an `Edit`.
pub(crate) const INSERT: usize = 0;
pub(crate) const REMOVE: usize = 1;
pub(crate) const REPLACE: usize = 2;

/// An enum that is built in, of which only the cases are the same for every type in it (LIB-44, FAIL-27, SCORE-28).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum BuiltIn {
    /// `(Option T)`
    Option,
    /// `(Result T E)`
    Result,
    /// `(Edit A)`
    Edit,
}

impl Generic {
    /// What this name calls, where nothing of the program hides it.
    pub(crate) fn of(name: &str) -> Option<Generic> {
        Some(match name {
            "Some" => Generic::Some,
            "None" => Generic::None,
            "Ok" => Generic::Ok,
            "Err" => Generic::Err,
            "raise" => Generic::Raise,
            "or-else" => Generic::OrElse,
            "and-then" => Generic::AndThen,
            "oks" => Generic::Oks,
            "first" => Generic::First,
            "last" => Generic::Last,
            "first!" => Generic::FirstOrFail,
            "last!" => Generic::LastOrFail,
            "get!" => Generic::GetOrFail,
            "remove-where" => Generic::RemoveWhere,
            "update-where" => Generic::UpdateWhere,
            "flatten" => Generic::Flatten,
            "take" => Generic::Take,
            "take-last" => Generic::TakeLast,
            "drop-last" => Generic::DropLast,
            "find" => Generic::Find,
            "find-last" => Generic::FindLast,
            "pair" => Generic::Pair,
            "get" => Generic::Get,
            "entries" => Generic::Entries,
            "keys" => Generic::Keys,
            "values" => Generic::Values,
            "put" => Generic::Put,
            "remove" => Generic::Remove,
            "from-entries" => Generic::FromEntries,
            "group-by" => Generic::GroupBy,
            "points" => Generic::Points,
            "length-of" => Generic::LengthOf,
            "sort-by" => Generic::SortBy,
            "sort" => Generic::Sort,
            "reverse" => Generic::Reverse,
            "drop" => Generic::Drop,
            "at" => Generic::At(None),
            "at!" => Generic::AtOrFail,
            "set-at" => Generic::SetAt,
            "contains?" => Generic::Contains,
            "distinct" => Generic::Distinct,
            "is-none" => Generic::IsNone,
            "Insert" => Generic::InsertClip,
            "Remove" => Generic::RemoveClip,
            "Replace" => Generic::ReplaceClip,
            _ => return None,
        })
    }

    /// The enum of the case that it builds, and the number of that.
    pub(crate) fn case(self) -> Option<(BuiltIn, usize)> {
        Some(match self {
            Generic::Some => (BuiltIn::Option, SOME),
            Generic::None => (BuiltIn::Option, NONE),
            Generic::Ok => (BuiltIn::Result, OK),
            Generic::Err => (BuiltIn::Result, ERR),
            Generic::InsertClip => (BuiltIn::Edit, INSERT),
            Generic::RemoveClip => (BuiltIn::Edit, REMOVE),
            Generic::ReplaceClip => (BuiltIn::Edit, REPLACE),
            _ => return None,
        })
    }

    /// The name of the operator, where it can fail at its arguments (FAIL-36); that is what its error says (FAIL-18).
    pub(crate) fn that_fails(self) -> Option<&'static str> {
        Some(match self {
            Generic::FirstOrFail => "first!",
            Generic::LastOrFail => "last!",
            Generic::GetOrFail => "get!",
            Generic::AtOrFail => "at!",
            _ => return None,
        })
    }

    /// The name that gives an `Option` where this one gives what is in it, or fails (FAIL-33, DATA-30).
    pub(crate) fn that_never_fails(self) -> Generic {
        match self {
            Generic::FirstOrFail => Generic::First,
            Generic::LastOrFail => Generic::Last,
            Generic::GetOrFail => Generic::Get,
            Generic::AtOrFail => Generic::At(None),
            other => other,
        }
    }

    /// How many arguments it takes.
    pub(crate) fn takes(self) -> usize {
        match self {
            Generic::None => 0,
            Generic::Some
            | Generic::Ok
            | Generic::Err
            | Generic::Raise
            | Generic::Oks
            | Generic::First
            | Generic::Last
            | Generic::FirstOrFail
            | Generic::LastOrFail
            | Generic::Flatten
            | Generic::DropLast
            | Generic::Entries
            | Generic::Keys
            | Generic::Values
            | Generic::FromEntries
            | Generic::Points
            | Generic::LengthOf
            | Generic::Sort
            | Generic::Reverse
            | Generic::Distinct
            | Generic::InsertClip
            | Generic::RemoveClip
            | Generic::IsNone => 1,
            Generic::OrElse
            | Generic::AndThen
            | Generic::GetOrFail
            | Generic::RemoveWhere
            | Generic::Take
            | Generic::TakeLast
            | Generic::Find
            | Generic::FindLast
            | Generic::Pair
            | Generic::Get
            | Generic::Remove
            | Generic::GroupBy
            | Generic::SortBy
            | Generic::Drop
            | Generic::At(_)
            | Generic::AtOrFail
            | Generic::ReplaceClip
            | Generic::Contains => 2,
            Generic::UpdateWhere | Generic::Put | Generic::SetAt => 3,
        }
    }

    /// Whether it is one over pairs or maps (`85-data`).
    pub(crate) fn is_of_pairs(self) -> bool {
        matches!(
            self,
            Generic::Pair
                | Generic::Get
                | Generic::GetOrFail
                | Generic::Entries
                | Generic::Keys
                | Generic::Values
                | Generic::Put
                | Generic::Remove
                | Generic::FromEntries
                | Generic::GroupBy
        )
    }

    /// Whether no rule says what it does with events as this argument, as each name of `85-data` where it takes no list
    /// (COLL-74).
    pub(crate) fn takes_no_events(self, place: usize) -> bool {
        let is_of_data = self.is_of_pairs()
            || self.makes_a_collection()
            || matches!(
                self,
                Generic::At(_)
                    | Generic::AtOrFail
                    | Generic::FirstOrFail
                    | Generic::LastOrFail
                    | Generic::Contains
                    | Generic::IsNone
                    | Generic::Oks
            );
        let begins_with_a_list = !matches!(
            self,
            Generic::Pair
                | Generic::Get
                | Generic::GetOrFail
                | Generic::Entries
                | Generic::Keys
                | Generic::Values
                | Generic::Put
                | Generic::Remove
                | Generic::IsNone
        );
        is_of_data && !(begins_with_a_list && place == 0)
    }

    /// Whether it makes a collection to the rules of a GPU body, as `drop` does and `take` does not (GPU-29, TEXT-05).
    pub(crate) fn makes_a_collection(self) -> bool {
        matches!(
            self,
            Generic::Entries
                | Generic::Keys
                | Generic::Values
                | Generic::Put
                | Generic::Remove
                | Generic::FromEntries
                | Generic::GroupBy
                | Generic::SortBy
                | Generic::Sort
                | Generic::Reverse
                | Generic::Drop
                | Generic::SetAt
                | Generic::Distinct
        )
    }

    /// Whether it goes over a collection or the vertices of a curve (INCR-17): `first`, `last` and `at` take one
    /// element, `get` one entry.
    pub(crate) fn goes_over_a_collection(self) -> bool {
        self.makes_a_collection()
            || matches!(
                self,
                Generic::RemoveWhere
                    | Generic::UpdateWhere
                    | Generic::Flatten
                    | Generic::Take
                    | Generic::TakeLast
                    | Generic::DropLast
                    | Generic::Find
                    | Generic::FindLast
                    | Generic::Points
                    | Generic::LengthOf
                    | Generic::Contains
                    | Generic::Oks
            )
    }

    /// Whether it calls a function with each element of its list.
    pub(crate) fn has_delegate(self) -> bool {
        matches!(
            self,
            Generic::RemoveWhere
                | Generic::UpdateWhere
                | Generic::Find
                | Generic::FindLast
                | Generic::GroupBy
                | Generic::SortBy
        )
    }
}

/// A function of the library over clips and scores (SCORE-04 to SCORE-36).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum OverScores {
    /// `(clip x at …)`: a clip that no score holds yet.
    Clip,
    /// `(score cs)`: the score of the clips in a list.
    Score,
    /// `(clips s)`: the list of its clips.
    Clips,
    /// `(score-at s k)`: the clip that holds at a time.
    At,
    /// `(play s k f :else x)`: what the function gives for the clips that hold.
    Play,
    /// `(record s k x …)`: the score with this value from a time on.
    Record,
    /// `(edit s es)`: the score after these edits.
    Edit,
}

impl OverScores {
    /// What this name calls, where nothing of the program hides it.
    pub(crate) fn named(name: &str) -> Option<OverScores> {
        Some(match name {
            "clip" => OverScores::Clip,
            "score" => OverScores::Score,
            "clips" => OverScores::Clips,
            "score-at" => OverScores::At,
            "play" => OverScores::Play,
            "record" => OverScores::Record,
            "edit" => OverScores::Edit,
            _ => return None,
        })
    }

    /// How many arguments it takes by their place.
    pub(crate) fn takes(self) -> usize {
        match self {
            OverScores::Score | OverScores::Clips => 1,
            OverScores::Clip | OverScores::At | OverScores::Edit => 2,
            OverScores::Play | OverScores::Record => 3,
        }
    }

    /// The keywords behind which others may stand; a `play` needs its own.
    pub(crate) fn words(self) -> &'static [&'static str] {
        match self {
            OverScores::Clip => &[":until", ":from", ":fade-in", ":fade-out"],
            OverScores::Play => &[":else"],
            OverScores::Record => &[":from"],
            _ => &[],
        }
    }

    /// Whether it goes over all the clips (SCORE-39).
    pub(crate) fn goes_over_all(self) -> bool {
        matches!(
            self,
            OverScores::Score | OverScores::Clips | OverScores::Edit
        )
    }
}

/// The names that the days of the week are held with (TIME-26).
pub(crate) fn names_of_a_weekday() -> Names {
    Names {
        name: "Weekday".to_string(),
        parts: WEEKDAYS.map(String::from).to_vec(),
        of: Of::Named,
    }
}

/// The enum of the module `input` that has a case of this name, and the number of the case.
pub(crate) fn case_of_an_input(name: &str) -> Option<(Input, usize)> {
    let mut enums = Input::ALL.into_iter().filter(|of| of.is_an_enum());
    enums.find_map(|of| {
        let case = of.parts().iter().position(|case| *case == name)?;
        Some((of, case))
    })
}

/// A type of the module `input` of the library, for what a device tells of or takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Input {
    /// A key of a piano that goes down or up, a case for each (DEVICE-38).
    NoteEvent,
    /// A knob at another place (DEVICE-39).
    ControlChange,
    /// A finger (DEVICE-39).
    TouchPoint,
    /// A person that a tracker sees (TRACK-02).
    Body,
    /// Where a clock from outside is, and how fast it goes on from there (TC-03).
    ClockReading,
    /// Where a pen is and how it stands there (SRC-04).
    PenSample,
    /// A piece of what a pen draws (SRC-04).
    PenStroke,
    /// What a pen delivers (SRC-04).
    PenEvent,
}

impl Input {
    /// All of them, in the order of their numbers.
    pub(crate) const ALL: [Input; 8] = [
        Input::NoteEvent,
        Input::ControlChange,
        Input::TouchPoint,
        Input::Body,
        Input::ClockReading,
        Input::PenSample,
        Input::PenStroke,
        Input::PenEvent,
    ];

    /// The one of this name.
    pub(crate) fn named(name: &str) -> Option<Input> {
        Self::ALL.into_iter().find(|of| of.name() == name)
    }

    /// The record of this name.
    pub(crate) fn record(name: &str) -> Option<Input> {
        Self::named(name).filter(|of| !of.is_an_enum())
    }

    fn is_an_enum(self) -> bool {
        matches!(self, Input::NoteEvent | Input::PenEvent)
    }

    fn name(self) -> &'static str {
        match self {
            Input::NoteEvent => "NoteEvent",
            Input::ControlChange => "ControlChange",
            Input::TouchPoint => "TouchPoint",
            Input::Body => "Body",
            Input::ClockReading => "ClockReading",
            Input::PenSample => "PenSample",
            Input::PenStroke => "PenStroke",
            Input::PenEvent => "PenEvent",
        }
    }

    /// The names that its values are held with.
    pub(crate) fn names(self) -> Names {
        names_of(self.name(), self.parts())
    }

    /// Its fields or its cases, in the order of their numbers.
    fn parts(self) -> &'static [&'static str] {
        match self {
            Input::NoteEvent => &["NoteOn", "NoteOff"],
            Input::ControlChange => &["number", "value"],
            Input::TouchPoint => &["id", "pos"],
            Input::Body => &["id", "pos", "head", "hand-left", "hand-right"],
            Input::ClockReading => &["at", "speed"],
            Input::PenSample => &["pos", "pressure", "tilt"],
            Input::PenStroke => &["id", "curve", "width"],
            Input::PenEvent => &["Committed"],
        }
    }
}

/// A record of what stands in a model file (MODEL-08 to MODEL-11).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Figured {
    /// All of it.
    Model,
    Joint,
    Motion,
    /// The triangles of one material.
    Part,
    /// A corner of the skin.
    Corner,
}

impl Figured {
    /// All of them, in the order of their numbers.
    pub(crate) const ALL: [Figured; 5] = [
        Figured::Model,
        Figured::Joint,
        Figured::Motion,
        Figured::Part,
        Figured::Corner,
    ];

    /// The one of this name.
    pub(crate) fn named(name: &str) -> Option<Figured> {
        Self::ALL.into_iter().find(|of| of.name() == name)
    }

    fn name(self) -> &'static str {
        match self {
            Figured::Model => "Model",
            Figured::Joint => "Joint",
            Figured::Motion => "Motion",
            Figured::Part => "Part",
            Figured::Corner => "Corner",
        }
    }

    /// The names that its values are held with.
    pub(crate) fn names(self) -> Names {
        let parts: &[&str] = match self {
            Figured::Model => &["joints", "motions", "parts", "images"],
            Figured::Joint => &["name", "parent", "rest"],
            Figured::Motion => &["name", "step", "poses"],
            Figured::Part => &["mesh", "bind", "color", "image"],
            Figured::Corner => &[
                "pos", "normal", "uv", "j0", "j1", "j2", "j3", "w0", "w1", "w2", "w3",
            ],
        };
        names_of(self.name(), parts)
    }
}

/// The names that the values of an `Option` are held with, the cases in the order of their numbers.
pub(crate) fn names_of_an_option() -> Names {
    names_of("Option", &["Some", "None"])
}

/// The same of a `Result`.
pub(crate) fn names_of_a_result() -> Names {
    names_of("Result", &["Ok", "Err"])
}

/// The same of an `Edit`.
pub(crate) fn names_of_an_edit() -> Names {
    names_of("Edit", &["Insert", "Remove", "Replace"])
}

/// The fields of a `Clip` in their order (SCORE-03).
pub(crate) const FIELDS_OF_A_CLIP: [&str; 7] =
    ["nr", "what", "at", "until", "from", "fade-in", "fade-out"];

/// The names that a `Clip` is held with.
pub(crate) fn names_of_a_clip() -> Names {
    names_of("Clip", &FIELDS_OF_A_CLIP)
}

/// The names that an `Error` is held with (FAIL-17).
pub(crate) fn names_of_an_error() -> Names {
    names_of("Error", &["text", "unfinished"])
}

fn names_of(name: &str, parts: &[&str]) -> Names {
    Names {
        name: name.to_string(),
        parts: parts.iter().map(ToString::to_string).collect(),
        of: Of::Named,
    }
}
