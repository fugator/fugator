//! What a device of the kind `OscIn` delivers of a message (`86-devices`, DEVICE-02 to DEVICE-15), and a `Serial` of a
//! line of words (DEVICE-06, DEVICE-07): the value that an entry gets, and the line of a script that says the same. The
//! run goes on with the value, and the recording holds the line, so that a rehearsal of it gives the same (ZS-10).

use std::borrow::Cow;

use crate::Value;
use crate::civil::{self, Civil, Told};
use crate::device::{Declaration, PEN, PICTURE, Ports};
use crate::identity::Id;
use crate::kept::fitted;
use crate::leaf::string_of;
use crate::library::{Input, Vector};
use crate::module::{self, Modules, Readers};
use crate::osc::{Argument, Message};
use crate::pen::Piece;
use crate::play::Holds;
use crate::port::Entry;
use crate::read::Tree;
use crate::scope::{Declared, Defined, Parts, Scoped};
use crate::session::Version;
use crate::shown::shown_value;
use crate::source::Written;
use crate::stored::Stored;
use crate::time;
use crate::touch;
use crate::unicode::normal;
use crate::zone::{self, Zone};

/// The names of the library that a line writes a value with, beside those of the days of the week.
pub(crate) const WORDS: [&str; 9] = [
    "vec2",
    "vec3",
    "ivec2",
    "ivec3",
    "rgb",
    "rgba",
    "list",
    "wall-time",
    "seconds",
];
/// Why there is no line where the program calls something of its own by such a name.
const HIDDEN: &str = "the program defines a name of the library that the value is written with";
/// Why there is no line for a value with a record or a case that neither the last module of the text sees, in whose text the
/// line stands, nor the one where the device stands (ADR-0186), or that the first one means something else by. What
/// performs has a last one that sees all that a module does not keep to itself, if it has a name
/// ([`crate::project::Project::performing`]).
const UNSEEN: &str = "no line can name a type of the value, as a third module keeps it :private or the last one means something \
                      else by its name";
/// Why the engine does nothing with a message for an entry whose type it does not know.
const UNKNOWN_TYPE: &str = "the engine lacks the type of the entry";

/// Why the engine does nothing with a point of the wall clock before a line says in which time zone the computer
/// stands: only with it can a program name the point (TIME-33).
pub(crate) const NO_ZONE: &str =
    "no line has set the clock, and with it the time zone of the computer";
/// Why there is no line for a point of the wall clock beyond the years that a leaf can write (TIME-28).
const FAR_AWAY: &str = "a point of the wall clock on a day that no program can write";
/// Why there is no line for a value whose type has no word that an expression gives.
const NO_WORD: &str = "a value that no expression gives";

/// How deep a value may lie in others, so that nothing that reads the line is deep.
const DEEPEST: usize = 64;
/// Why there is no value for one that lies deeper.
const TOO_DEEP: &str = "values deeper in one another than the engine reads them";

/// What an entry of a device makes of a message, or of a word.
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

/// What the entries make of a message: each that it is for and that its arguments fit (DEVICE-03, DEVICE-12). The
/// computer is in this time zone, as far as that is known.
pub(crate) fn heard<'d>(
    version: &Version<'_>,
    device: &'d Declaration,
    message: &Message,
    zone: Option<&Zone>,
) -> Vec<Heard<'d>> {
    let (tree, scoped) = (&version.tree, &version.scoped);
    let has_outputs = device.kind.ports == Ports::Outputs;
    let entries = device.entries.iter().flatten().filter(|_| has_outputs);
    let heard = entries.filter_map(|entry| {
        let own = match entry.at {
            Some(at) => string_of(&tree.text(at)),
            None => format!("/{}", entry.word),
        };
        let behind = message.address.strip_prefix(&own)?;
        let mut arguments = Arguments::of(scoped, zone, &message.arguments);
        let value = match cases(scoped, entry) {
            Some((names, payloads)) => {
                let case = behind.strip_prefix('/')?;
                let number = (names.iter()).position(|name| module::written(name) == case)?;
                arguments.case(&names[number], &payloads[number])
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
            Ok(_) if arguments.needs_a_zone => return Some(Heard::Refused(NO_ZONE)),
            Ok(value) => value,
            Err(Left::NoEvent) => return Some(Heard::Nothing),
            Err(Left::Unfit) => return None,
            Err(Left::Refused(reason)) => return Some(Heard::Refused(reason)),
        };
        Some(match told(version, device, entry, &value, zone) {
            Ok(line) => Heard::Value {
                entry: &entry.word,
                value,
                line,
            },
            Err(reason) => Heard::Refused(reason),
        })
    });
    heard.collect()
}

/// The line of a script that says behind its tick what an entry of a device delivers, or why there is none.
fn told(
    version: &Version<'_>,
    device: &Declaration,
    entry: &Entry,
    value: &Value,
    zone: Option<&Zone>,
) -> Result<String, &'static str> {
    let line = format!("{} {}", device.name, entry.word);
    if entry.declared == Declared::Unit {
        return Ok(line);
    }
    let value = written_as(value, (device.node, &entry.declared), version, zone)?;
    Ok(format!("{line} {value}"))
}

/// The line of a script that says what is held at the device of this name (DEVICE-28, DEVICE-32).
pub(crate) fn held(version: &Version<'_>, device: &str, holds: &Holds) -> String {
    let hides = |name: &str| version.modules.hides.contains(name);
    let (all, of, one): (Vec<String>, _, _) = match holds {
        Holds::Keys(keys) => {
            let keys = keys.iter().map(|key| Value::String(key.clone()));
            let keys = keys.map(|key| shown_value(&key));
            (keys.collect(), "String", r#""""#.to_string())
        }
        Holds::Fingers(fingers) => {
            let fingers = fingers.iter().map(|(id, at)| touch::point(*id, *at));
            (fingers.collect(), "TouchPoint", touch::point(0, [0.0; 2]))
        }
    };
    // Of `[]` alone a script does not know what it is a list of.
    let all = match all.is_empty() {
        false => format!("[{}]", all.join(" ")),
        true if hides("list") || hides(of) => format!("(if true [] [{one}])"),
        true => format!("(list {of})"),
    };
    format!("{device} held {all}")
}

/// What this `Pen` delivers of a piece of a stroke (SRC-04), and the line of a script that says the same.
pub(crate) fn drawn(
    version: &Version<'_>,
    device: &Declaration,
    piece: &Piece,
) -> Result<(Value, String), &'static str> {
    let types = &version.scoped.types;
    let of = |of: Input| version.scoped.input(of);
    let record = |of: usize, values: Vec<Value>| {
        let names = &types[of].names;
        Value::Record {
            name: names.name.clone(),
            fields: names.parts.iter().cloned().zip(values).collect(),
        }
    };
    let vector = |of: [f32; 2]| Value::Vector(of.map(Value::Float).to_vec());
    let vertices = piece.vertices.iter().map(|of| {
        let values = vec![vector(of.at), Value::Float(of.pressure), vector(of.tilt)];
        record(version.scoped.input(Input::PenSample), values)
    });
    let values = vec![
        Value::Id(Id::of_a_stroke(piece.stroke)),
        Value::Curve(vertices.collect()),
        Value::Float(piece.width),
    ];
    let event = of(Input::PenEvent);
    let value = Value::Case {
        name: types[event].names.parts[0].clone(),
        payload: vec![record(of(Input::PenStroke), values)],
    };
    let says = written_as(
        &value,
        (device.node, &Declared::Named(event)),
        version,
        None,
    )?;
    Ok((value, format!("{} {PEN} {says}", device.name)))
}

/// The line of a script that lets a picture of this size come from the camera of this name: a transparent one.
pub(crate) fn seen(
    version: &Version<'_>,
    device: &str,
    [width, height]: [u32; 2],
) -> Result<String, &'static str> {
    let hides = |name: &&str| version.modules.hides.contains(*name);
    match ["generate", "pixels", "rgba"].iter().any(hides) {
        true => Err(HIDDEN),
        false => Ok(format!(
            "{device} {PICTURE} (generate (pixels {width} {height}) (fn [p] (rgba 0.0 0.0 0.0 0.0)))"
        )),
    }
}

/// The words of a line from a serial port (DEVICE-06).
pub(crate) fn words(line: &str) -> impl Iterator<Item = &str> {
    line.split([',', ';', '\t', ' '])
        .filter(|word| !word.is_empty())
}

/// What the entries of a `Serial` make of a line: each takes the word at its place, or none does (DEVICE-06, DEVICE-07).
/// The computer is in this time zone, as far as that is known.
pub(crate) fn read<'d>(
    version: &Version<'_>,
    device: &'d Declaration,
    line: &str,
    zone: Option<&Zone>,
) -> Vec<Heard<'d>> {
    let is_serial = device.kind.ports == Ports::Words;
    let entries = device.entries.iter().flatten().filter(|_| is_serial);
    let entries: Vec<&Entry> = entries.collect();
    if entries.len() != words(line).count() {
        return Vec::new();
    }
    let mut heard = Vec::new();
    for (entry, word) in entries.into_iter().zip(words(line)) {
        let argument = match entry.declared {
            Declared::String | Declared::Civil(_) => Some(Argument::Text(word.to_string())),
            _ => number_in(word),
        };
        let argument = argument.as_slice();
        let mut arguments = Arguments::of(&version.scoped, zone, argument);
        let value = arguments.one(&entry.declared);
        let told = match value {
            Err(Left::Unfit | Left::NoEvent) => return Vec::new(),
            Err(Left::Refused(reason)) => Err(reason),
            Ok(_) if arguments.needs_a_zone => Err(NO_ZONE),
            Ok(value) => {
                let line = told(version, device, entry, &value, zone);
                line.map(|line| (value, line))
            }
        };
        heard.push(match told {
            Ok((value, line)) => Heard::Value {
                entry: &entry.word,
                value,
                line,
            },
            // The line delivers all of it or nothing.
            Err(reason) => return vec![Heard::Refused(reason)],
        });
    }
    heard
}

/// The number that a word is: a whole one without a point and without an exponent.
fn number_in(word: &str) -> Option<Argument> {
    if word.contains(['.', 'e', 'E']) {
        return word.parse().ok().map(Argument::Double);
    }
    let whole = word.parse().ok().map(Argument::Whole);
    whole.or_else(|| {
        // One that is too large for that is still one for a Float (DEVICE-13).
        let digits = word.strip_prefix(['+', '-']).unwrap_or(word);
        let is_whole = !digits.is_empty() && digits.bytes().all(|byte| byte.is_ascii_digit());
        let number = word.parse().ok().filter(|_| is_whole);
        number.map(Argument::Double)
    })
}

/// A value of this type as a line writes it that names what is declared at this node, or why none can. The computer is in
/// this time zone, as far as that is known.
pub(crate) fn written_as(
    value: &Value,
    declared: (usize, &Declared),
    version: &Version<'_>,
    zone: Option<&Zone>,
) -> Result<String, &'static str> {
    written_where(value, declared, version, zone, false)
}

/// What this `Stored` of a version holds, as a line writes it that stands in the text of the module of that; none where the
/// line would say something else.
pub(crate) fn stored(value: &Value, of: &Stored, version: &Version<'_>) -> Option<String> {
    let text = written_where(value, (of.node, &of.of), version, None, true).ok()?;
    let by = Readers::alone(version.modules.in_the_block(&version.tree, of.node));
    let read = Written {
        text: Cow::Borrowed(&text),
        by,
    };
    let read = crate::value_beside(version, version.size, &read, None, None).ok()?;
    let read = fitted(&read, &of.of, &version.scoped)?;
    (!text.contains('\n') && written(&read) == written(value)).then_some(text)
}

fn written_where(
    value: &Value,
    (node, of): (usize, &Declared),
    version: &Version<'_>,
    zone: Option<&Zone>,
    is_within: bool,
) -> Result<String, &'static str> {
    let mut line = String::new();
    let mut text = Text {
        scoped: &version.scoped,
        zone,
        modules: version.modules,
        of: (&version.tree, node),
        is_within,
        out: &mut line,
        records: 0,
        is_open: false,
    };
    text.write(value, of)?;
    if !text.is_open {
        return Ok(line);
    }
    // Beside something of that type the value has it, too.
    ["first", "or-else", "list"]
        .iter()
        .try_for_each(|name| text.of_the_library(name))?;
    let of = text.name(of)?;
    Ok(format!("(or-else (first (list {of})) {line})"))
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
    /// The one of the computer, where a line has said it.
    zone: &'a Zone,
    has_a_zone: bool,
    /// One of them names a point of the wall clock that nobody knows without it.
    needs_a_zone: bool,
    /// Those that nothing has taken yet.
    left: &'a [Argument],
}

impl<'a> Arguments<'a> {
    fn of(scoped: &'a Scoped, zone: Option<&'a Zone>, left: &'a [Argument]) -> Arguments<'a> {
        Arguments {
            scoped,
            has_a_zone: zone.is_some(),
            needs_a_zone: false,
            zone: zone.unwrap_or(&zone::UTC),
            left,
        }
    }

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
                Ok(vector.value(numbers.collect::<Result<_, _>>()?))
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
            (Declared::Civil(of), _) => {
                let count = match of {
                    Civil::WallTime => self.point(argument),
                    Civil::Date | Civil::TimeOfDay => match argument {
                        Argument::Text(text) => civil::parsed(*of, text, &zone::UTC),
                        _ => None,
                    },
                };
                count.map(|count| Value::Civil(*of, count))
            }
            _ => None,
        };
        value.ok_or(Left::Unfit)
    }

    /// The point of the wall clock that an argument names (TIME-40, TIME-41, DEVICE-96).
    fn point(&mut self, argument: &Argument) -> Option<i64> {
        let told = match argument {
            Argument::Whole(n) => return civil::moment_of_a_number(&n.to_string()),
            // To the microsecond, where it counts seconds.
            Argument::Double(x) if x.is_finite() => {
                return civil::moment_of_a_number(&format!("{x:.6}"));
            }
            Argument::Text(text) => civil::told(text)?,
            _ => return None,
        };
        self.needs_a_zone |= !self.has_a_zone && matches!(told, Told::Shown(..));
        told.point(self.zone)
    }
}

/// A value as a program writes it, on its way into a line.
struct Text<'t> {
    scoped: &'t Scoped,
    zone: Option<&'t Zone>,
    /// They say what a name means where the line is read.
    modules: &'t Modules,
    /// What the line names, by the node where it is declared.
    of: (&'t Tree<'t>, usize),
    /// Whether the line stands in the text of the same module.
    is_within: bool,
    out: &'t mut String,
    /// In how many records and cases of the program it writes: they fix the types of what is in them.
    records: usize,
    /// Whether it has written something whose type nothing around it fixes, such as `(None)`.
    is_open: bool,
}

impl Text<'_> {
    /// Writes a value of this type, or says why the program cannot.
    fn write(&mut self, value: &Value, of: &Declared) -> Result<(), &'static str> {
        // Values stand in one another, and the stack of a thread is small. So what a value needs beside those in it lies in
        // functions of its own.
        match (value, of) {
            (Value::Record { fields, .. }, Declared::Named(of)) => self.record(fields, *of),
            (Value::Case { name, payload }, Declared::Named(of)) => self.case(name, payload, *of),
            (Value::Case { name, payload }, Declared::Option(_) | Declared::Result(_)) => {
                self.held(name, payload, of.args())
            }
            (Value::Map(entries), Declared::Map(of)) => self.map(entries, of),
            (Value::List(values), Declared::List(of)) => self.list(values, of),
            (Value::Pair(parts), Declared::Pair(of)) => self.pair(parts, of),
            (
                Value::Curve(values) | Value::Mesh(values) | Value::Anim(values),
                Declared::Geometry(kind, of),
            ) => {
                self.opens(&kind.name().to_lowercase())?;
                self.out.push(' ');
                self.list(values, of)?;
                self.out.push(')');
                Ok(())
            }
            _ => self.alone(value, of),
        }
    }

    /// Begins a call of this operator of the library.
    fn opens(&mut self, name: &str) -> Result<(), &'static str> {
        self.of_the_library(name)?;
        self.out.push('(');
        self.out.push_str(name);
        Ok(())
    }

    fn record(&mut self, fields: &[(String, Value)], of: usize) -> Result<(), &'static str> {
        let Parts::Record(types) = &self.scoped.types[of].parts else {
            unreachable!("a record has the type of one")
        };
        self.opens_one_of_its(of, None)?;
        self.records += 1;
        for ((field, value), of) in fields.iter().zip(types) {
            self.begins_the_field(field);
            self.write(value, of)?;
        }
        self.records -= 1;
        self.out.push(')');
        Ok(())
    }

    fn case(&mut self, name: &str, payload: &[Value], of: usize) -> Result<(), &'static str> {
        let types = &self.scoped.types[of];
        let number = types.names.parts.iter().position(|part| part == name);
        let (Parts::Enum(payloads), Some(number)) = (&types.parts, number) else {
            unreachable!("a case has the type of its enum")
        };
        self.opens_one_of_its(of, Some(name))?;
        self.records += 1;
        for (value, of) in payload.iter().zip(&payloads[number]) {
            self.out.push(' ');
            self.write(value, of)?;
        }
        self.records -= 1;
        self.out.push(')');
        Ok(())
    }

    /// Begins a record of this type of the program, or this case of it.
    fn opens_one_of_its(&mut self, of: usize, case: Option<&str>) -> Result<(), &'static str> {
        let of = &self.scoped.types[of];
        let name = case.unwrap_or(&of.names.name);
        *self.out += &format!("({}", self.defined(of, name)?);
        Ok(())
    }

    fn begins_the_field(&mut self, field: &str) {
        *self.out += &format!(" :{field} ");
    }

    /// An `Option` or a `Result`.
    fn held(&mut self, name: &str, payload: &[Value], of: &[Declared]) -> Result<(), &'static str> {
        // What is in a `Some` or an `Ok` fixes the type (FAIL-29).
        self.is_open |= matches!(name, "None" | "Err") && self.records == 0;
        let of = if name == "Err" { &of[1] } else { &of[0] };
        self.out.push('(');
        self.out.push_str(name);
        for value in payload {
            self.out.push(' ');
            self.write(value, of)?;
        }
        self.out.push(')');
        Ok(())
    }

    fn map(&mut self, entries: &[(Value, Value)], of: &[Declared; 2]) -> Result<(), &'static str> {
        self.is_open |= entries.is_empty() && self.records == 0;
        self.out.push('{');
        for (k, (key, value)) in entries.iter().enumerate() {
            self.out.push_str(if k > 0 { " " } else { "" });
            self.write(key, &of[0])?;
            self.out.push(' ');
            self.write(value, &of[1])?;
        }
        self.out.push('}');
        Ok(())
    }

    fn pair(&mut self, parts: &[Value; 2], of: &[Declared; 2]) -> Result<(), &'static str> {
        self.opens("pair")?;
        for (part, of) in parts.iter().zip(of) {
            self.out.push(' ');
            self.write(part, of)?;
        }
        self.out.push(')');
        Ok(())
    }

    /// A value in which no other one of a type of the program stands.
    fn alone(&mut self, value: &Value, of: &Declared) -> Result<(), &'static str> {
        match (value, of) {
            (Value::Vector(channels), Declared::Vector(vector)) if vector.is_a_color() => {
                self.color(channels)
            }
            (Value::Vector(numbers), Declared::Vector(vector)) => {
                self.opens(&vector.name().to_lowercase())?;
                numbers.iter().for_each(|number| {
                    self.out.push(' ');
                    self.out.push_str(&written(number));
                });
                self.out.push(')');
                Ok(())
            }
            (Value::Record { fields, .. }, Declared::Camera) => {
                self.opens("camera")?;
                for (field, value) in fields {
                    self.begins_the_field(field);
                    match value {
                        Value::Vector(_) => self.alone(value, &Declared::Vector(Vector::VEC3))?,
                        _ => self.out.push_str(&written(value)),
                    }
                }
                self.out.push(')');
                Ok(())
            }
            (Value::Stereo(both), _) => {
                self.of_the_library("stereo")?;
                let both: Vec<String> = both.iter().map(written).collect();
                *self.out += &format!("(stereo {})", both.join(" "));
                Ok(())
            }
            (Value::OscMessage { address, arguments }, _) => {
                self.of_the_library("osc")?;
                let address = Value::String(address.clone());
                let all = [&address].into_iter().chain(arguments);
                let all: Vec<String> = all.map(written).collect();
                *self.out += &format!("(osc {})", all.join(" "));
                Ok(())
            }
            (Value::ToWrite { name, content }, _) if matches!(**content, Value::String(_)) => {
                self.of_the_library("WriteText")?;
                let name = written(&Value::String(name.clone()));
                *self.out += &format!("(WriteText {name} {})", written(content));
                Ok(())
            }
            (&Value::Duration(units), _) => {
                self.of_the_library("seconds")?;
                *self.out += &time::written(units);
                Ok(())
            }
            (Value::Curve(vertices), Declared::Geometry(_, of)) => {
                self.of_the_library("curve")?;
                self.out.push_str("(curve ");
                self.write(&Value::List(vertices.clone()), &Declared::List(of.clone()))?;
                self.out.push(')');
                Ok(())
            }
            (Value::Id(id), Declared::StrokeId) => {
                self.of_the_library("StrokeId")?;
                let (_, from) = id.parts();
                *self.out += &format!("(StrokeId {})", written(&from[0]));
                Ok(())
            }
            (&Value::Civil(Civil::WallTime, micros), _) => {
                let zone = self.zone.ok_or(NO_ZONE)?;
                let call = civil::call(micros, zone).ok_or(FAR_AWAY)?;
                self.of_the_library("wall-time")?;
                if call.contains("(seconds ") {
                    self.of_the_library("seconds")?;
                }
                *self.out += &call;
                Ok(())
            }
            (one, _) => {
                self.out.push_str(&written(one));
                Ok(())
            }
        }
    }

    fn list(&mut self, values: &[Value], of: &Declared) -> Result<(), &'static str> {
        if values.is_empty() {
            self.of_the_library("list")?;
            *self.out += &format!("(list {})", self.name(of)?);
            return Ok(());
        }
        let mut between = '[';
        for value in values {
            self.out.push(between);
            self.write(value, of)?;
            between = ' ';
        }
        self.out.push(']');
        Ok(())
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
        match !self.is_within && self.modules.hides.contains(name) {
            true => Err(HIDDEN),
            false => Ok(()),
        }
    }

    /// The word for a type, or for one of its cases, that means it where the line is read.
    fn defined<'n>(&'n self, of: &Defined, name: &'n str) -> Result<&'n str, &'static str> {
        if of.node.is_none() {
            self.of_the_library(name)?;
            return Ok(name);
        }
        let (tree, node) = self.of;
        let word = match self.is_within {
            true => self.modules.word_within(tree, node, name),
            false => self.modules.word_for(tree, node, name),
        };
        word.ok_or(UNSEEN)
    }

    /// The name of a type that a message can have.
    fn name(&self, of: &Declared) -> Result<String, &'static str> {
        Ok(match of {
            Declared::Int => "Int".to_string(),
            Declared::Float => "Float".to_string(),
            Declared::Bool => "Bool".to_string(),
            Declared::String => "String".to_string(),
            Declared::Civil(of) => {
                self.of_the_library(of.name())?;
                of.name().to_string()
            }
            Declared::Vector(vector) => {
                self.of_the_library(vector.name())?;
                vector.name().to_string()
            }
            Declared::Named(of) => {
                let of = &self.scoped.types[*of];
                self.defined(of, &of.names.name)?.to_string()
            }
            Declared::List(of) => format!("(List {})", self.name(of)?),
            Declared::Option(of) => format!("(Option {})", self.name(of)?),
            Declared::Result(of) => {
                format!("(Result {} {})", self.name(&of[0])?, self.name(&of[1])?)
            }
            Declared::Map(of) => format!("(Map {} {})", self.name(&of[0])?, self.name(&of[1])?),
            Declared::Pair(of) => format!("(Pair {} {})", self.name(&of[0])?, self.name(&of[1])?),
            Declared::Geometry(kind, of) => format!("({} {})", kind.name(), self.name(of)?),
            Declared::Keyword => "Keyword".to_string(),
            Declared::Id => "Id".to_string(),
            Declared::Duration => {
                self.of_the_library("Duration")?;
                "Duration".to_string()
            }
            Declared::OscMessage => {
                self.of_the_library("OscMessage")?;
                "OscMessage".to_string()
            }
            // None stands in a file or at an entry (FILE-48, DEVICE-08).
            _ => return Err(NO_WORD),
        })
    }
}

/// A number, a truth value, a text, a day or a time of day as a program writes it.
pub(crate) fn written(of: &Value) -> String {
    match of {
        Value::Float(x) => {
            let digits = x.to_string();
            match digits.contains('.') || !x.is_finite() {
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
