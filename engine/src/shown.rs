//! The values and the effects as text, as the vault shows them (`spec.py`): the comparison with the
//! model holds this text against the model's.

use crate::{Effect, Value, Voice, civil, time};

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

fn shown(value: &Value, way: Way) -> String {
    let shown_value = |value: &Value| shown(value, way);
    match value {
        Value::Int(n) => n.to_string(),
        Value::Float(x) => (way.float)(*x),
        Value::Bool(b) => b.to_string(),
        Value::String(text) => {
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
        Value::Keyword(text) => text.clone(),
        Value::Size(sides) => {
            let sides: Vec<String> = sides.iter().map(u32::to_string).collect();
            sides.join("x")
        }
        Value::Raster { size, .. }
            if size.iter().map(|&side| side as usize).product::<usize>() > way.most =>
        {
            format!("{}[…]", shown_value(&Value::Size(size.clone())))
        }
        Value::Raster { size, texels } => {
            let texels: Vec<String> = texels.values().map(|texel| shown_value(&texel)).collect();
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
            let size = shown_value(&Value::Size(size.clone()));
            format!("{size}[{}]", layers.join("||"))
        }
        Value::List(items) => {
            let items: Vec<String> = items.iter().map(shown_value).collect();
            format!("[{}]", items.join("|"))
        }
        Value::Pair(parts) => {
            let parts = parts.each_ref().map(shown_value);
            format!("(pair {})", parts.join(" "))
        }
        Value::Map(entries) => {
            let entries = entries.iter();
            let entries = entries.map(|(k, v)| format!("{} {}", shown_value(k), shown_value(v)));
            format!("{{{}}}", entries.collect::<Vec<_>>().join(" "))
        }
        Value::Pool { places, on_the_gpu } => {
            let empty = || "_".to_string();
            let places = places.iter();
            let places: Vec<String> = places
                .map(|place| place.as_ref().map_or_else(empty, shown_value))
                .collect();
            let of = if *on_the_gpu { "gpu" } else { "" };
            format!("{of}<{}>", places.join("|"))
        }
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
        Value::Curve(vertices) | Value::Mesh(vertices) => {
            let of = match value {
                Value::Curve(_) => "curve",
                _ => "mesh",
            };
            let vertices: Vec<String> = vertices.iter().map(shown_value).collect();
            format!("{of}[{}]", vertices.join("|"))
        }
        Value::Vector(components) => {
            let components: Vec<String> = components.iter().map(shown_value).collect();
            format!("({})", components.join(" "))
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
        Value::Audio(voices) => {
            let voice = |of: &Voice| {
                let factor = match of.factor == 1.0 {
                    true => String::new(),
                    false => format!("{}*", (way.float)(of.factor)),
                };
                let begin = (way.float)(time::in_seconds(of.time));
                format!("{factor}{}@{begin}", of.name)
            };
            let voices: Vec<String> = voices.iter().map(voice).collect();
            format!("Ton[{}]", voices.join("|"))
        }
        Value::ToWrite { name, content } => {
            let kind = match **content {
                Value::Raster { .. } => "WriteImage",
                _ => "WriteText",
            };
            let name = shown_value(&Value::String(name.clone()));
            format!("{kind}[{name}|{}]", shown_value(content))
        }
        Value::Medium(of) => format!("({} …)", of.kind()),
        Value::Civil(of, count) => civil::shown(*of, *count),
        // It shows nothing of what it comes from.
        Value::Id(_) => "Id".to_string(),
        // Events as the model shows them: its values between bars.
        Value::Events(values) => {
            let values: Vec<String> = values.iter().map(shown_value).collect();
            format!("[{}]", values.join("|"))
        }
    }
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
