//! What a device of the kind `OscIn` delivers of a message (`86-devices`, DEVICE-02 to DEVICE-15): the value that
//! an entry gets, and the line of a script that says the same. The run goes on with the value, and the recording
//! holds the line, so that a rehearsal of it gives the same (ZS-10).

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
/// Why the engine does nothing with a message for an entry with a type such as `TouchPoint`.
const UNKNOWN_TYPE: &str = "the engine lacks the type of the entry";

/// How deep a value may lie in others, so that nothing that reads the line is deep.
const DEEPEST: usize = 64;
/// Why there is no value for one that lies deeper.
const TOO_DEEP: &str = "values deeper in one another than the engine reads them";

/// What an entry of a device makes of a message.
pub(crate) enum Heard<'d> {
    /// The entry of this name delivers this value, and the line of a script says so behind its tick.
    Value {
        entry: &'d str,
        value: Value,
        line: String,
    },
    /// It is for the entry, but the engine does nothing with it, for this reason.
    Refused(&'static str),
    /// It is the 0 of a button, and that is no event (DEVICE-15).
    Nothing,
}

/// What the entries make of a message: each that it is for and that its arguments fit (DEVICE-03, DEVICE-12).
pub(crate) fn heard<'d>(
    tree: &Tree<'_>,
    scoped: &Scoped,
    device: &'d Declaration,
    message: &Message,
) -> Vec<Heard<'d>> {
    let has_outputs = device.kind.ports == Ports::Outputs;
    let entries = device.entries.iter().flatten().filter(|_| has_outputs);
    let heard = entries.filter_map(|entry| {
        let own = match entry.at {
            Some(at) => string_of(&tree.text(at)),
            None => format!("/{}", entry.word),
        };
        let behind = message.address.strip_prefix(&own)?;
        let mut arguments = Arguments {
            scoped,
            left: &message.arguments,
        };
        let value = match cases(scoped, entry) {
            Some((names, payloads)) => {
                let case = behind.strip_prefix('/')?;
                let number = names.iter().position(|name| name == case)?;
                arguments.case(case, &payloads[number])
            }
            None if !behind.is_empty() => return None,
            None => match &entry.declared {
                Declared::Untyped => Err(Left::Refused(UNKNOWN_TYPE)),
                Declared::Unit => arguments.happens().map(|()| Value::Unit),
                of => arguments.value(of, 0),
            },
        };
        let value = match value {
            // DEVICE-12.
            Ok(_) if !arguments.left.is_empty() => return None,
            Ok(value) => value,
            Err(Left::NoEvent) => return Some(Heard::Nothing),
            Err(Left::Unfit) => return None,
            Err(Left::Refused(reason)) => return Some(Heard::Refused(reason)),
        };
        let mut line = format!("{} {}", device.name, entry.word);
        if entry.declared != Declared::Unit {
            line.push(' ');
            let mut text = Text {
                scoped,
                out: &mut line,
            };
            if let Err(reason) = text.write(&value, &entry.declared) {
                return Some(Heard::Refused(reason));
            }
        }
        let entry = entry.word.as_str();
        Some(Heard::Value { entry, value, line })
    });
    heard.collect()
}

/// A value of this type as a program writes it, or why the program cannot.
pub(crate) fn written_as(
    value: &Value,
    of: &Declared,
    scoped: &Scoped,
) -> Result<String, &'static str> {
    let mut line = String::new();
    let mut text = Text {
        scoped,
        out: &mut line,
    };
    text.write(value, of)?;
    Ok(line)
}

/// The names and the payloads of the cases, where the events of an entry are those of an enum (DEVICE-04).
fn cases<'s>(scoped: &'s Scoped, entry: &Entry) -> Option<(&'s [String], &'s [Vec<Declared>])> {
    let &Declared::Named(of) = &entry.declared else {
        return None;
    };
    match &scoped.types[of] {
        Defined {
            names,
            parts: Parts::Enum(payloads),
            ..
        } => Some((&names.parts, payloads)),
        _ => None,
    }
}

/// Why no value comes of the arguments.
enum Left {
    /// They do not fit the type (DEVICE-12).
    Unfit,
    NoEvent,
    Refused(&'static str),
}

/// The arguments of a message on their way into a type.
struct Arguments<'a> {
    scoped: &'a Scoped,
    /// Those that nothing has taken yet.
    left: &'a [Argument],
}

impl Arguments<'_> {
    /// An event without a value takes any message but the 0 of a button (DEVICE-14, DEVICE-15).
    fn happens(&mut self) -> Result<(), Left> {
        let is_the_0_of_a_button = match self.left {
            [Argument::Truth(is_true)] => !is_true,
            [one] => number(one) == Some(0.0),
            _ => false,
        };
        self.left = &[];
        match is_the_0_of_a_button {
            true => Err(Left::NoEvent),
            false => Ok(()),
        }
    }

    fn case(&mut self, name: &str, payload: &[Declared]) -> Result<Value, Left> {
        if payload.is_empty() {
            self.happens()?;
        }
        let payload = payload.iter().map(|of| self.value(of, 1));
        Ok(Value::Case {
            payload: payload.collect::<Result<_, _>>()?,
            name: name.to_string(),
        })
    }

    /// The value of this type that the next arguments give (DEVICE-11), so deep in others.
    fn value(&mut self, of: &Declared, depth: usize) -> Result<Value, Left> {
        if depth > DEEPEST {
            return Err(Left::Refused(TOO_DEEP));
        }
        match of {
            Declared::Vector(vector) => {
                let of = match vector.of_int {
                    true => Declared::Int,
                    false => Declared::Float,
                };
                let numbers = (0..vector.count).map(|_| self.one(&of));
                Ok(Value::Vector(numbers.collect::<Result<_, _>>()?))
            }
            Declared::Named(of) => {
                let Defined { names, parts, .. } = &self.scoped.types[*of];
                let Parts::Record(types) = parts else {
                    return Err(Left::Unfit);
                };
                let fields = names.parts.iter().zip(types);
                let fields =
                    fields.map(|(field, of)| Ok((field.clone(), self.value(of, depth + 1)?)));
                Ok(Value::Record {
                    fields: fields.collect::<Result<_, _>>()?,
                    name: names.name.clone(),
                })
            }
            // A list goes on until nothing is left.
            Declared::List(of) => {
                let mut values = Vec::new();
                while !self.left.is_empty() {
                    let before = self.left.len();
                    values.push(self.value(of, depth + 1)?);
                    if self.left.len() == before {
                        return Err(Left::Unfit);
                    }
                }
                Ok(Value::List(values))
            }
            one => self.one(one),
        }
    }

    /// The value that the next argument gives a type that takes one (DEVICE-13).
    fn one(&mut self, of: &Declared) -> Result<Value, Left> {
        let (argument, left) = self.left.split_first().ok_or(Left::Unfit)?;
        self.left = left;
        let value = match (of, argument) {
            (Declared::Int, Argument::Whole(n)) => i32::try_from(*n).ok().map(Value::Int),
            (Declared::Float, _) => {
                let nearest = number(argument).map(|x| x as f32);
                nearest.filter(|x| x.is_finite()).map(Value::Float)
            }
            (Declared::Bool, Argument::Truth(is_true)) => Some(Value::Bool(*is_true)),
            (Declared::Bool, _) => match number(argument) {
                Some(0.0) => Some(Value::Bool(false)),
                Some(1.0) => Some(Value::Bool(true)),
                _ => None,
            },
            // DEVICE-61.
            (Declared::String, Argument::Text(text)) => {
                Some(Value::String(normal::composed(text).into_owned()))
            }
            _ => None,
        };
        value.ok_or(Left::Unfit)
    }
}

/// A value as a program writes it, on its way into a line.
struct Text<'t> {
    scoped: &'t Scoped,
    out: &'t mut String,
}

impl Text<'_> {
    /// Writes a value of this type, or says why the program cannot.
    fn write(&mut self, value: &Value, of: &Declared) -> Result<(), &'static str> {
        match (value, of) {
            (Value::Vector(channels), Declared::Vector(vector)) if vector.is_a_color() => {
                self.color(channels)
            }
            (Value::Vector(numbers), Declared::Vector(vector)) => {
                let name = vector.name().to_lowercase();
                self.of_the_library(&name)?;
                *self.out += &format!("({name}");
                numbers.iter().for_each(|number| {
                    self.out.push(' ');
                    self.out.push_str(&written(number));
                });
                self.out.push(')');
                Ok(())
            }
            (Value::Record { fields, .. }, Declared::Named(of)) => {
                let Defined { names, parts, .. } = &self.scoped.types[*of];
                let Parts::Record(types) = parts else {
                    unreachable!("a record has the type of one")
                };
                *self.out += &format!("({}", names.name);
                for ((field, value), of) in fields.iter().zip(types) {
                    *self.out += &format!(" :{field} ");
                    self.write(value, of)?;
                }
                self.out.push(')');
                Ok(())
            }
            (Value::Case { name, payload }, Declared::Named(of)) => {
                let Defined { names, parts, .. } = &self.scoped.types[*of];
                let number = names.parts.iter().position(|part| part == name);
                let (Parts::Enum(payloads), Some(number)) = (parts, number) else {
                    unreachable!("a case has the type of its enum")
                };
                *self.out += &format!("({name}");
                for (value, of) in payload.iter().zip(&payloads[number]) {
                    self.out.push(' ');
                    self.write(value, of)?;
                }
                self.out.push(')');
                Ok(())
            }
            (Value::List(values), Declared::List(of)) if values.is_empty() => {
                self.of_the_library("list")?;
                *self.out += &format!("(list {})", self.name(of));
                Ok(())
            }
            (Value::List(values), Declared::List(of)) => {
                let mut between = '[';
                for value in values {
                    self.out.push(between);
                    self.write(value, of)?;
                    between = ' ';
                }
                self.out.push(']');
                Ok(())
            }
            (one, _) => {
                self.out.push_str(&written(one));
                Ok(())
            }
        }
    }

    /// A colour holds its channels multiplied with its opacity (RASTER-53), and `rgba` multiplies what it gets.
    /// So an opaque one is written with `rgb`, and any other as its opacity alone less the channels taken from an
    /// opaque black: each number comes out to the bit, as what else is added or taken away is -0.0.
    fn color(&mut self, channels: &[Value]) -> Result<(), &'static str> {
        self.of_the_library("rgb")?;
        self.of_the_library("rgba")?;
        let texts: Vec<String> = channels.iter().map(written).collect();
        let opaque = format!("(rgb {})", texts[..3].join(" "));
        *self.out += &match texts[3].as_str() {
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
    fn of_the_library(&self, name: &str) -> Result<(), &'static str> {
        match self.scoped.hides.contains(&name) {
            true => Err(HIDDEN),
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

/// A number, a truth value or a text as a program writes it.
pub(crate) fn written(of: &Value) -> String {
    match of {
        Value::Float(x) => {
            let digits = x.to_string();
            match digits.contains('.') {
                true => digits,
                false => digits + ".0",
            }
        }
        _ => shown_value(of),
    }
}

fn number(argument: &Argument) -> Option<f64> {
    match argument {
        Argument::Whole(n) => Some(*n as f64),
        Argument::Single(x) => Some(f64::from(*x)),
        Argument::Double(x) => Some(*x),
        Argument::Text(_) | Argument::Truth(_) | Argument::Other => None,
    }
}
