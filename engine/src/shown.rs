//! The values and the effects as text, as the vault shows them (`spec.py`): the comparison with the
//! model holds this text against the model's.

use crate::lettering::{Layout, Sign};
use crate::{Effect, Texels, Value, Voice, civil, time};

/// How a value is written.
#[derive(Clone, Copy)]
struct Way {
    /// Of a raster with more texels only the size is written.
    most: usize,
    float: fn(f32) -> String,
}

/// What the model shows of a value, for the values the engine computes. A Float is shown as its
/// value in 64 bits, which holds it exactly, so that `same_shown` compares its bits.
pub fn shown_value(value: &Value) -> String {
    shortened_value(value, usize::MAX)
}

/// The same, but of a raster with more texels than `most` only its size, as in `640x360[…]`.
pub fn shortened_value(value: &Value, most: usize) -> String {
    let float = |x: f32| format!("{:?}", f64::from(x));
    shown(value, Way { most, float })
}

/// The same for a person: of a Float the shortest number that is the same Float, so `0.6` and not
/// `0.6000000238418579`.
pub fn readable_value(value: &Value, most: usize) -> String {
    let float = |x: f32| format!("{x:?}");
    shown(value, Way { most, float })
}

/// It calls itself for what stands in a value, as deep as a value goes. What needs more room than a few texts
/// stands in a function of its own, so that a deep value does not end the stack.
fn shown(value: &Value, way: Way) -> String {
    let shown_value = |value: &Value| shown(value, way);
    match value {
        Value::Int(n) => n.to_string(),
        Value::Float(x) => (way.float)(*x),
        Value::Bool(b) => b.to_string(),
        Value::String(text) => quoted(text),
        Value::Keyword(text) => text.clone(),
        Value::Size(size) => sides(size),
        Value::Raster { size, texels } => raster(size, texels, way),
        Value::List(items) => format!("[{}]", all(items, "|", way)),
        Value::Pair(parts) => format!("(pair {})", all(&parts[..], " ", way)),
        Value::Map(entries) => {
            let entries = entries.iter();
            let entries = entries.map(|(k, v)| format!("{} {}", shown_value(k), shown_value(v)));
            format!("{{{}}}", entries.collect::<Vec<_>>().join(" "))
        }
        Value::Pool { places, on_the_gpu } => pool(places, *on_the_gpu, way),
        Value::Record { name, fields } => {
            let fields = fields.iter();
            let fields = fields.map(|(field, value)| format!(" :{field} {}", shown_value(value)));
            format!("({name}{})", fields.collect::<String>())
        }
        Value::Layers(fields) => {
            let fields = fields.iter();
            let fields = fields.map(|(field, value)| format!(":{field} {}", shown_value(value)));
            format!("({})", fields.collect::<Vec<_>>().join(" "))
        }
        Value::Curve(vertices) | Value::Mesh(vertices) | Value::Anim(vertices) => {
            let of = match value {
                Value::Curve(_) => "curve",
                Value::Mesh(_) => "mesh",
                _ => "anim",
            };
            format!("{of}[{}]", all(vertices, "|", way))
        }
        Value::Vector(components) | Value::Stereo(components) => {
            format!("({})", all(components, " ", way))
        }
        Value::Case { name, payload } => {
            let payload = payload
                .iter()
                .map(|value| format!(" {}", shown_value(value)));
            format!("({name}{})", payload.collect::<String>())
        }
        Value::Unit => "()".to_string(),
        Value::ShowTime(units) => format!("(ShowTime {units})"),
        Value::Duration(units) => format!("(Duration {units})"),
        Value::Audio(voices) => sound(voices, way),
        Value::Layout(text) => lettering(text, way),
        Value::ToWrite { name, content } => {
            let kind = match **content {
                Value::Raster { .. } => "WriteImage",
                _ => "WriteText",
            };
            format!("{kind}[{}|{}]", quoted(name), shown_value(content))
        }
        Value::OscMessage { address, arguments } => match arguments.is_empty() {
            true => address.clone(),
            false => format!("{address}[{}]", all(arguments, "|", way)),
        },
        Value::Medium(of) => format!("({} …)", of.kind()),
        Value::Civil(of, count) => civil::shown(*of, *count),
        // It shows nothing of what it comes from.
        Value::Id(_) => "Id".to_string(),
        // Events as the model shows them: its values between bars.
        Value::Events(events) => format!("[{}]", all(&events.values, "|", way)),
        Value::Score { clips, free, reach } => {
            let reach = reach.map_or_else(String::new, |reach| format!("@{reach}"));
            format!("score[{}]+{free}{reach}", all(clips, "|", way))
        }
    }
}

/// The values one behind the other, with `between` between them.
fn all(values: &[Value], between: &str, way: Way) -> String {
    let values: Vec<String> = values.iter().map(|value| shown(value, way)).collect();
    values.join(between)
}

fn quoted(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn sides(size: &[u32]) -> String {
    let sides: Vec<String> = size.iter().map(u32::to_string).collect();
    sides.join("x")
}

fn raster(size: &[u32], texels: &Texels, way: Way) -> String {
    if size.iter().map(|&side| side as usize).product::<usize>() > way.most {
        return format!("{}[…]", sides(size));
    }
    let texels: Vec<String> = texels.values().map(|texel| shown(&texel, way)).collect();
    // A value on the GPU is a raster of no dimension.
    if size.is_empty() {
        return format!("gpu[{}]", texels.concat());
    }
    // The rows of each layer, `;` between texels, `|` between rows, `||` between layers.
    let rows: Vec<String> = texels
        .chunks(size[0] as usize)
        .map(|row| row.join(";"))
        .collect();
    let layers: Vec<String> = rows
        .chunks(size[1] as usize)
        .map(|layer| layer.join("|"))
        .collect();
    format!("{}[{}]", sides(size), layers.join("||"))
}

fn pool(places: &[Option<Value>], on_the_gpu: bool, way: Way) -> String {
    let places = places.iter().map(|place| match place {
        Some(value) => shown(value, way),
        None => "_".to_string(),
    });
    let of = if on_the_gpu { "gpu" } else { "" };
    format!("{of}<{}>", places.collect::<Vec<_>>().join("|"))
}

fn sound(voices: &[Voice], way: Way) -> String {
    let voice = |of: &Voice| {
        let factor = match of.factor == 1.0 {
            true => String::new(),
            false => format!("{}*", (way.float)(of.factor)),
        };
        let begin = (way.float)(time::in_seconds(of.time));
        let places = of
            .places
            .iter()
            .map(|&place| format!("({})", (way.float)(place)));
        format!("{factor}{}@{begin}{}", of.name, places.collect::<String>())
    };
    let voices: Vec<String> = voices.iter().map(voice).collect();
    format!("Ton[{}]", voices.join("|"))
}

fn lettering(text: &Layout, way: Way) -> String {
    let sign = |of: &Sign| {
        let [x, y] = [of.across[0], of.up[0]].map(way.float);
        format!("|{}@{x}/{y}", of.text)
    };
    let signs: String = text.signs.iter().map(sign).collect();
    format!("Satz[{}{signs}]", (way.float)(text.size))
}

/// What the model shows of an effect, for the effects the engine computes.
pub fn shown_effect(effect: &Effect) -> String {
    format!("{}->{}", shown_value(&effect.value), effect.target)
}

/// A text without what a terminal takes for more than a character: an order, such as to clear the screen, or to go
/// on in the other direction. Such a character stands there by its number.
pub(crate) fn tame(text: &str) -> String {
    let is_an_order = |c: char| {
        c.is_control()
            || matches!(c, '\u{61C}' | '\u{200E}' | '\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}')
    };
    let mut tame = String::with_capacity(text.len());
    for c in text.chars() {
        match is_an_order(c) {
            true => tame.extend(c.escape_unicode()),
            false => tame.push(c),
        }
    }
    tame
}
