//! Ids, `hash` and `random` (`75-identity`): what the scope, the checker and the tick share of
//! them, and how `hash` mixes its arguments.

use std::fmt;
use std::hash::Hasher;
use std::sync::Arc;

use crate::Value;
use crate::bytes::{In, InBytes, Out, Puts, in_bytes};
use crate::civil::Civil;
use crate::library::Vector;
use crate::scope::Declared;

/// A function of `75-identity`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Maker {
    /// `(random s…)` (RAND-01).
    Random,
    /// `(random2 s…)` and `(random3 s…)`: a vector of so many random numbers (RAND-01).
    RandomVector(usize),
    /// `(new-id s…)` (ID-03).
    NewId,
    /// `(id-of x…)` (ID-04).
    IdOf,
    /// `(event-id e)` (ID-02).
    EventId,
    /// `(hash x…)` (RAND-05).
    Hash,
    /// `(hash-float x…)` (RAND-05).
    HashFloat,
    /// `(StrokeId n)`, which only a line of a script says (SRC-05).
    StrokeId,
}

impl Maker {
    pub(crate) fn of(head: &str) -> Option<Maker> {
        Some(match head {
            "random" => Maker::Random,
            "random2" => Maker::RandomVector(2),
            "random3" => Maker::RandomVector(3),
            "new-id" => Maker::NewId,
            "id-of" => Maker::IdOf,
            "event-id" => Maker::EventId,
            "StrokeId" => Maker::StrokeId,
            "hash" => Maker::Hash,
            "hash-float" => Maker::HashFloat,
            _ => return None,
        })
    }

    /// Whether it takes so many arguments: one event, and of the others as many as one likes, for
    /// what is made of them alone at least one.
    pub(crate) fn takes(self, count: usize) -> bool {
        match self {
            Maker::Random | Maker::RandomVector(_) | Maker::NewId => true,
            Maker::IdOf | Maker::Hash | Maker::HashFloat => count >= 1,
            Maker::EventId | Maker::StrokeId => count == 1,
        }
    }

    /// The type of what it gives.
    pub(crate) fn declared(self) -> Declared {
        match self {
            Maker::Random | Maker::HashFloat => Declared::Float,
            Maker::RandomVector(count) => Declared::Vector(Vector::new(false, count)),
            Maker::NewId | Maker::IdOf | Maker::EventId => Declared::Id,
            Maker::Hash => Declared::Int,
            Maker::StrokeId => Declared::StrokeId,
        }
    }

    /// Whether it gives a random number, or a vector of them.
    pub(crate) fn is_random(self) -> bool {
        matches!(self, Maker::Random | Maker::RandomVector(_))
    }

    /// Whether it depends on the place of its call and on the tick (RAND-07).
    pub(crate) fn reads_its_place(self) -> bool {
        self.is_random() || self == Maker::NewId
    }

    /// With which its calls at one place are numbered: all that are random are of one kind (RAND-02).
    pub(crate) fn numbered_with(self) -> Maker {
        match self.is_random() {
            true => Maker::Random,
            false => self,
        }
    }
}

/// An `Id`, or a `StrokeId`: what it comes from. Two are equal only where all of that is (ID-03 to ID-05); it shows
/// none of it.
///
/// The session of ID-03 is the run, which a restart of the host ends. The island is the first name of
/// the call site (RAND-02).
#[derive(Clone, PartialEq)]
pub struct Id(Arc<Parts>);

#[derive(PartialEq)]
struct Parts {
    /// Of a `new-id`; none of an `id-of` (ID-05).
    made: Option<Made>,
    /// The arguments, each with its type.
    from: Vec<Value>,
}

/// Where and when a `new-id` made an `Id` (ID-03).
#[derive(Clone, Debug, PartialEq, Hash)]
pub(crate) struct Made {
    /// The number of the run.
    pub(crate) run: u64,
    /// The call site.
    pub(crate) site: String,
    /// The number of the tick.
    pub(crate) tick: u64,
    /// The number of the elements of the `for-each` around the call, by their keys and their ranks (EACH-29),
    /// among those that made one in this tick. It does not hold the keys: one of them can be an `Id`, which
    /// would hold the one before it, and so on.
    pub(crate) elements: usize,
}

/// No number in it is a NaN (NUM-02), so each `Id` is equal to itself.
impl Eq for Id {}

impl std::hash::Hash for Id {
    fn hash<H: Hasher>(&self, state: &mut H) {
        std::hash::Hash::hash(&(&self.0.made, self.0.from.len()), state);
    }
}

impl Id {
    pub(crate) fn new(made: Option<Made>, from: Vec<Value>) -> Id {
        Id(Arc::new(Parts { made, from }))
    }

    /// The `StrokeId` of this number.
    pub(crate) fn of_a_stroke(number: i32) -> Id {
        Id::new(None, vec![Value::Int(number)])
    }

    /// What it comes from: where and when it was made, and the arguments.
    pub(crate) fn parts(&self) -> (Option<&Made>, &[Value]) {
        (self.0.made.as_ref(), &self.0.from)
    }
}

in_bytes!(Made {
    run,
    site,
    tick,
    elements
});
in_bytes!(Parts { made, from });

/// An `Id` that is made of others holds them, and these others, and so on: each once.
impl InBytes for Id {
    fn puts(&self, out: &mut Out) -> Puts {
        out.once(Arc::as_ptr(&self.0), |out| Parts::puts(&self.0, out))
    }

    fn takes(from: &mut In<'_>) -> Option<Id> {
        from.once(|from| Parts::takes(from).map(|parts| Id(Arc::new(parts))))
    }
}

impl fmt::Debug for Id {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Id")
    }
}

/// `hash` over what is mixed into it word by word (RAND-06).
#[derive(Clone, Copy, Default)]
pub(crate) struct Hash(u32);

impl Hash {
    /// What stands behind an `Int` that `hash` gave.
    pub(crate) fn after(given: i32) -> Hash {
        Hash(given as u32)
    }

    pub(crate) fn word(&mut self, word: u32) {
        self.0 = pcg(self.0 ^ word);
    }

    /// This one with a `Float` behind it.
    pub(crate) fn and_float(mut self, x: f32) -> Hash {
        self.word(word_of(x));
        self
    }

    pub(crate) fn text(&mut self, text: &str) {
        words_of_text(text, &mut |word| self.word(word));
    }

    /// An argument, of one of the types of RAND-05.
    pub(crate) fn value(&mut self, value: &Value) {
        words_of(value, &mut |word| self.word(word));
    }

    /// The `Int` that `hash` gives.
    pub(crate) fn int(self) -> i32 {
        self.0 as i32
    }

    /// The `Float` that `hash-float` gives: the upper 24 bits over 2 to the 24.
    pub(crate) fn float(self) -> f32 {
        (self.0 >> 8) as f32 / (1 << 24) as f32
    }

    pub(crate) fn bits(self) -> u32 {
        self.0
    }
}

/// The words of a text: how many bytes it has, then these, the last word filled up with zeros.
fn words_of_text(text: &str, word: &mut dyn FnMut(u32)) {
    let bytes = text.as_bytes();
    word(bytes.len() as u32);
    for part in bytes.chunks(4) {
        let mut filled = [0; 4];
        filled[..part.len()].copy_from_slice(part);
        word(u32::from_le_bytes(filled));
    }
}

/// The bits of a `Float` where they count: each NaN has the same (NUM-24).
pub(crate) fn bits(x: f32) -> u32 {
    match x.is_nan() {
        true => 0x7fc0_0000,
        false => x.to_bits(),
    }
}

/// The word of a `Float`: 0.0 and -0.0 are equal and mix alike.
pub(crate) fn word_of(x: f32) -> u32 {
    match x == 0.0 {
        true => 0,
        false => bits(x),
    }
}

/// The words of an argument, of one of the types of RAND-05.
pub(crate) fn words_of(value: &Value, word: &mut dyn FnMut(u32)) {
    match value {
        Value::Int(x) => word(*x as u32),
        Value::Float(x) => word(word_of(*x)),
        Value::Bool(x) => word((*x).into()),
        Value::String(text) | Value::Keyword(text) => words_of_text(text, word),
        Value::ShowTime(units) => {
            for k in 0..4 {
                word((units >> (32 * k)) as u32);
            }
        }
        Value::Duration(units) => {
            for k in 0..2 {
                word((units >> (32 * k)) as u32);
            }
        }
        // TIME-48.
        Value::Civil(Civil::Date, days) => word(*days as u32),
        Value::Civil(Civil::WallTime | Civil::TimeOfDay, micros) => {
            for k in 0..2 {
                word((micros >> (32 * k)) as u32);
            }
        }
        // A vector is its components, one after the other.
        Value::Vector(components) => components.iter().for_each(|of| words_of(of, word)),
        Value::Unit
        | Value::Stereo(_)
        | Value::Id(_)
        | Value::Events(_)
        | Value::List(_)
        | Value::Pair(_)
        | Value::Map(_)
        | Value::Pool { .. }
        | Value::Record { .. }
        | Value::Case { .. }
        | Value::Size(_)
        | Value::Audio(_)
        | Value::Layout(_)
        | Value::ToWrite { .. }
        | Value::OscMessage { .. }
        | Value::Medium(_)
        | Value::Raster { .. }
        | Value::Layers(_)
        | Value::Curve(_)
        | Value::Mesh(_)
        | Value::Anim(_)
        | Value::Score { .. } => {
            unreachable!("the checker passes only types that hash mixes")
        }
    }
}

fn pcg(word: u32) -> u32 {
    let s = word.wrapping_mul(747_796_405).wrapping_add(2_891_336_453);
    let t = ((s >> ((s >> 28) + 4)) ^ s).wrapping_mul(277_803_737);
    (t >> 22) ^ t
}

#[cfg(test)]
mod tests {
    use super::*;

    /// RAND-06: every word goes in, in its order, and a text is not its bytes alone.
    #[test]
    fn each_word_counts() {
        let of = |values: &[Value]| {
            let mut hash = Hash::default();
            values.iter().for_each(|value| hash.value(value));
            hash.bits()
        };
        let text = |text: &str| Value::String(text.to_string());
        let all = [
            of(&[]),
            of(&[Value::Int(0)]),
            of(&[Value::Int(0), Value::Int(0)]),
            of(&[Value::Int(1), Value::Int(2)]),
            of(&[Value::Int(2), Value::Int(1)]),
            of(&[text(""), Value::Int(1)]),
            of(&[text("a")]),
            of(&[text("a\0")]),
            of(&[text("abcd")]),
            of(&[text("abcde")]),
            of(&[Value::ShowTime(1 << 100)]),
            of(&[Value::Duration(1 << 40)]),
        ];
        for (k, a) in all.iter().enumerate() {
            assert!(all[k + 1..].iter().all(|b| a != b), "{k}");
        }
        assert_eq!(of(&[Value::Float(0.0)]), of(&[Value::Float(-0.0)]));
    }

    /// RAND-05: from 0 to below 1.
    #[test]
    fn a_float_lies_below_one() {
        for bits in [0, 1, 255, 256, u32::MAX, u32::MAX - 256] {
            assert!((0.0..1.0).contains(&Hash(bits).float()));
        }
    }

    /// ID-03 to ID-05: an `Id` is equal only to one of the same parts of the same types.
    #[test]
    fn an_id_is_what_it_comes_from() {
        let made = |run, tick, elements| {
            Some(Made {
                run,
                site: "/main#0".to_string(),
                tick,
                elements,
            })
        };
        let ids = [
            Id::new(None, vec![Value::Int(1)]),
            Id::new(None, vec![Value::Float(1.0)]),
            Id::new(None, vec![Value::Int(1), Value::Int(1)]),
            Id::new(made(0, 0, 0), vec![Value::Int(1)]),
            Id::new(made(0, 1, 0), vec![Value::Int(1)]),
            Id::new(made(1, 0, 0), vec![Value::Int(1)]),
            Id::new(made(0, 0, 1), vec![Value::Int(1)]),
        ];
        for (k, a) in ids.iter().enumerate() {
            for (l, b) in ids.iter().enumerate() {
                assert_eq!(a == b, k == l);
            }
        }
    }
}
