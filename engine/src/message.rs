//! What a device of the kind `OscIn` delivers of a message (`86-devices`, DEVICE-02 to DEVICE-15), as lines of a
//! script: so what comes in while a program plays goes the way that it goes in a rehearsal of the recording,
//! and gives the same (ZS-10).

use crate::Value;
use crate::compute::string_of;
use crate::device::{Declaration, Ports};
use crate::osc::{Argument, Message};
use crate::port::Entry;
use crate::read::Tree;
use crate::scope::{Declared, Defined, Parts, Scoped};
use crate::shown::shown_value;
use crate::unicode::normal;

/// The names of the library that a line writes a value with.
pub(crate) const WORDS: [&str; 7] = ["vec2", "vec3", "ivec2", "ivec3", "rgb", "rgba", "list"];
/// Why there is no line where the program calls something of its own by one of these names.
const HIDDEN: &str = "the program defines a name of the library that the value is written with";

/// How deep a value may lie in others, so that nothing that reads the line is deep.
const DEEPEST: usize = 64;
/// Why there is no line for one that lies deeper.
const TOO_DEEP: &str = "values deeper in one another than the engine reads them";

/// What an entry of a device makes of a message.
pub(crate) enum Heard {
    /// This line of a script, behind its tick, delivers it.
    Line(String),
    /// It is for the entry, but the engine has no line for it, for this reason.
    Unwritten(&'static str),
    /// It is the 0 of a button, and that is no event (DEVICE-15).
    Nothing,
}

/// What the entries make of a message: each that it is for and that its arguments fit (DEVICE-03, DEVICE-12).
pub(crate) fn heard(
    tree: &Tree<'_>,
    scoped: &Scoped,
    device: &Declaration,
    message: &Message,
) -> Vec<Heard> {
    let has_outputs = device.kind.ports == Ports::Outputs;
    let entries = device.entries.iter().flatten().filter(|_| has_outputs);
    let heard = entries.filter_map(|entry| {
        let mut line = Line {
            scoped,
            text: format!("{} {}", device.name, entry.word),
            left: &message.arguments,
        };
        let own = match entry.at {
            Some(at) => string_of(&tree.text(at)),
            None => format!("/{}", entry.word),
        };
        let of = message.address.strip_prefix(&own)?;
        let written = match line.payload(entry) {
            Some((names, payloads)) => {
                let case = of.strip_prefix('/')?;
                let number = names.iter().position(|name| name == case)?;
                line.case(case, &payloads[number])
            }
            None if !of.is_empty() => return None,
            None if entry.declared == Declared::Unit => line.happens(),
            None => {
                line.text.push(' ');
                line.value(&entry.declared, 0)
            }
        };
        match written {
            // DEVICE-12.
            Ok(()) if !line.left.is_empty() => None,
            Ok(()) => Some(Heard::Line(line.text)),
            Err(Unwritten::NoEvent) => Some(Heard::Nothing),
            Err(Unwritten::Unfit) => None,
            Err(Unwritten::For(reason)) => Some(Heard::Unwritten(reason)),
        }
    });
    heard.collect()
}

/// Why no line comes of the arguments.
enum Unwritten {
    /// They do not fit the type (DEVICE-12).
    Unfit,
    NoEvent,
    For(&'static str),
}

/// A line that is being written.
struct Line<'l> {
    scoped: &'l Scoped,
    text: String,
    /// The arguments that nothing has taken yet.
    left: &'l [Argument],
}

impl<'l> Line<'l> {
    /// The names and the payloads of the cases, where the events of an entry are those of an enum (DEVICE-04).
    fn payload(&self, entry: &Entry) -> Option<(&'l [String], &'l [Vec<Declared>])> {
        let &Declared::Named(of) = &entry.declared else {
            return None;
        };
        match &self.scoped.types[of] {
            Defined {
                names,
                parts: Parts::Enum(payloads),
                ..
            } => Some((&names.parts, payloads)),
            _ => None,
        }
    }

    /// An event without a value takes any message but the 0 of a button (DEVICE-14, DEVICE-15).
    fn happens(&mut self) -> Result<(), Unwritten> {
        let is_the_0_of_a_button = match self.left {
            [Argument::Truth(is_true)] => !is_true,
            [one] => number(one) == Some(0.0),
            _ => false,
        };
        self.left = &[];
        match is_the_0_of_a_button {
            true => Err(Unwritten::NoEvent),
            false => Ok(()),
        }
    }

    fn case(&mut self, name: &str, payload: &[Declared]) -> Result<(), Unwritten> {
        if payload.is_empty() {
            self.happens()?;
        }
        self.text += &format!(" ({name}");
        for of in payload {
            self.text.push(' ');
            self.value(of, 1)?;
        }
        self.text.push(')');
        Ok(())
    }

    /// Writes the value of this type that the next arguments give (DEVICE-11), so deep in others.
    fn value(&mut self, of: &Declared, depth: usize) -> Result<(), Unwritten> {
        if depth > DEEPEST {
            return Err(Unwritten::For(TOO_DEEP));
        }
        match of {
            Declared::Vector(vector) if vector.is_a_color() => self.color(),
            Declared::Vector(vector) => {
                let of = if vector.of_int {
                    Declared::Int
                } else {
                    Declared::Float
                };
                let name = vector.name().to_lowercase();
                self.of_the_library(&name)?;
                self.text += &format!("({name}");
                for _ in 0..vector.count {
                    self.text.push(' ');
                    self.value(&of, depth + 1)?;
                }
                self.text.push(')');
                Ok(())
            }
            Declared::Named(of) => {
                let Defined { names, parts, .. } = &self.scoped.types[*of];
                let Parts::Record(types) = parts else {
                    return Err(Unwritten::Unfit);
                };
                self.text += &format!("({}", names.name);
                for (field, of) in names.parts.iter().zip(types) {
                    self.text += &format!(" :{field} ");
                    self.value(of, depth + 1)?;
                }
                self.text.push(')');
                Ok(())
            }
            Declared::List(of) => self.list(of, depth),
            one => {
                let (argument, left) = self.left.split_first().ok_or(Unwritten::Unfit)?;
                self.left = left;
                let text = written(argument, one).ok_or(Unwritten::Unfit)?;
                self.text += &text;
                Ok(())
            }
        }
    }

    /// A list goes on until nothing is left.
    fn list(&mut self, of: &Declared, depth: usize) -> Result<(), Unwritten> {
        if self.left.is_empty() {
            self.of_the_library("list")?;
            self.text += &format!("(list {})", self.name(of));
            return Ok(());
        }
        let mut between = '[';
        while !self.left.is_empty() {
            let before = self.left.len();
            self.text.push(between);
            self.value(of, depth + 1)?;
            if self.left.len() == before {
                return Err(Unwritten::Unfit);
            }
            between = ' ';
        }
        self.text.push(']');
        Ok(())
    }

    /// A colour holds its channels multiplied with its opacity (RASTER-53), and `rgba` multiplies what it gets.
    /// So an opaque one is written with `rgb`, and any other as its opacity alone less the channels taken from an
    /// opaque black: each number comes out to the bit, as what else is added or taken away is -0.0.
    fn color(&mut self) -> Result<(), Unwritten> {
        let (channels, left) = self.left.split_at_checked(4).ok_or(Unwritten::Unfit)?;
        self.left = left;
        let mut texts = Vec::new();
        for channel in channels {
            texts.push(written(channel, &Declared::Float).ok_or(Unwritten::Unfit)?);
        }
        self.of_the_library("rgb")?;
        self.of_the_library("rgba")?;
        let opaque = format!("(rgb {})", texts[..3].join(" "));
        self.text += &match texts[3].as_str() {
            "1.0" => opaque,
            a => {
                let none = if a.starts_with('-') { "0.0" } else { "-0.0" };
                let alone = format!("(rgba {none} {none} {none} {a})");
                format!("(- {alone} (- (rgb -0.0 -0.0 -0.0) {opaque}))")
            }
        };
        Ok(())
    }

    /// Whether this name still means what the library calls by it.
    fn of_the_library(&self, name: &str) -> Result<(), Unwritten> {
        match self.scoped.hides.contains(&name) {
            true => Err(Unwritten::For(HIDDEN)),
            false => Ok(()),
        }
    }

    /// The name of a type that a message can have.
    fn name(&self, of: &Declared) -> String {
        match of {
            Declared::Int => "Int".to_string(),
            Declared::Float => "Float".to_string(),
            Declared::Bool => "Bool".to_string(),
            Declared::String => "String".to_string(),
            Declared::Vector(vector) => vector.name().to_string(),
            Declared::Named(of) => self.scoped.types[*of].names.name.clone(),
            Declared::List(of) => format!("(List {})", self.name(of)),
            _ => unreachable!("the checker lets no other type into a list of an entry (DEVICE-08)"),
        }
    }
}

/// An argument as a value of a type that takes one (DEVICE-13), as a program writes it.
fn written(argument: &Argument, of: &Declared) -> Option<String> {
    Some(match (of, argument) {
        (Declared::Int, Argument::Whole(n)) => i32::try_from(*n).ok()?.to_string(),
        (Declared::Float, _) => {
            let nearest = number(argument)? as f32;
            let digits = nearest.is_finite().then(|| nearest.to_string())?;
            match digits.contains('.') {
                true => digits,
                false => digits + ".0",
            }
        }
        (Declared::Bool, Argument::Truth(is_true)) => is_true.to_string(),
        (Declared::Bool, _) => match number(argument)? {
            0.0 => "false".to_string(),
            1.0 => "true".to_string(),
            _ => return None,
        },
        // DEVICE-61.
        (Declared::String, Argument::Text(text)) => {
            shown_value(&Value::String(normal::composed(text).into_owned()))
        }
        _ => return None,
    })
}

fn number(argument: &Argument) -> Option<f64> {
    match argument {
        Argument::Whole(n) => Some(*n as f64),
        Argument::Single(x) => Some(f64::from(*x)),
        Argument::Double(x) => Some(*x),
        Argument::Text(_) | Argument::Truth(_) | Argument::Other => None,
    }
}
