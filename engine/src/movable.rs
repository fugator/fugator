//! What one moves of a program while it plays: its Controls and its triggers (`72-sources`), for whoever
//! shows them, such as a window. A line with the name of one, as [`play`](crate::play) takes it, moves it.

use crate::module::as_written;
use crate::port::Post;
use crate::read::apart;
use crate::scope::Parts;
use crate::session::Version;
use crate::{Program, Value, compute, module, passed, read_as_far, version};

/// The Controls and the triggers of a program, each in the order of the text.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Movable {
    pub controls: Vec<Control>,
    /// Their names.
    pub triggers: Vec<String>,
}

/// A Control of a program.
#[derive(Clone, Debug, PartialEq)]
pub struct Control {
    pub name: String,
    /// Where its fader stands until something moves it (SRC-16). Without it, or where it has no value, `show` sends
    /// nothing before that (SRC-09, FAIL-02).
    pub default: Option<Value>,
    /// The bounds of its `:range`, of the type of the `:default` (SRC-10); none where they have no value.
    pub range: Option<[Value; 2]>,
    /// Every value it can take, in the order of the text, where the `:default` is an enum of the program of which no
    /// case holds anything (ENUM-02); otherwise none, also where a line cannot name one of its cases.
    pub choices: Vec<Choice>,
}

/// One of the values that a Control can take.
#[derive(Clone, Debug, PartialEq)]
pub struct Choice {
    pub value: Value,
    /// How a line says it, as [`play`](crate::play) takes it: `(Sturm)`, or `(wetter/Sturm)` out of a module.
    pub text: String,
}

impl Choice {
    /// Those of a Control with this `:default`, as [`Control::choices`] has them.
    fn all(version: &Version<'_>, default: &Value) -> Vec<Choice> {
        let Value::Case { name, .. } = default else {
            return Vec::new();
        };
        let types = version.scoped.types.iter();
        let mut of_the_type = types.filter_map(|of| match &of.parts {
            Parts::Enum(payloads) => {
                let cases = of.names.parts.iter().zip(payloads).enumerate();
                let own = cases.filter(|(case, _)| !of.meant_elsewhere.contains(case));
                let own: Vec<(&String, &Vec<_>)> = own.map(|(_, of)| of).collect();
                own.iter().any(|&(case, _)| case == name).then_some(own)
            }
            Parts::Record(_) => None,
        });
        let choices = of_the_type.next().and_then(|cases| {
            let choices = cases.into_iter().map(|(case, holds)| {
                let word = version.modules.types.get(case)?;
                let mut value = Value::Case {
                    name: case.clone(),
                    payload: Vec::new(),
                };
                as_written(&mut value);
                let text = format!("({word})");
                holds.is_empty().then_some(Choice { value, text })
            });
            choices.collect()
        });
        choices.unwrap_or_default()
    }
}

impl Movable {
    /// What this program has; none where it has an error or the engine stops at it before the first tick.
    pub fn of(program: &Program<'_>) -> Option<Movable> {
        let text = program.text;
        let read = read_as_far(text).ok()?.ok()?;
        let pairs = apart::Names::of(&read);
        let read = read.with_pairs_apart(&pairs);
        let written = module::read(text, &read, None).ok()?;
        let version = version(text, &read, &written, program.size, None).ok()?;
        passed(
            std::slice::from_ref(&version),
            version.checked.findings.clone(),
        )
        .ok()?;
        let (tree, scoped) = (&version.tree, &version.scoped);
        let mut post = Post::new(tree, scoped, 0).ok()?;
        let mut computed = |node: usize| {
            compute::alone(tree, scoped, &version.checked.typed, node, &mut post).ok()
        };
        let sources = &scoped.outside.sources;
        let controls = sources.controls.iter().map(|control| {
            let range = match control.bounds {
                Some([lo, hi]) => match (computed(lo)?, computed(hi)?) {
                    (Ok(lo), Ok(hi)) => Some([lo, hi]),
                    _ => None,
                },
                None => None,
            };
            let mut default = match control.default {
                Some(default) => computed(default)?.ok(),
                None => None,
            };
            let choices = default.as_ref().map(|of| Choice::all(&version, of));
            default.iter_mut().for_each(as_written);
            Some(Control {
                name: control.name.clone(),
                default,
                range,
                choices: choices.unwrap_or_default(),
            })
        });
        let controls = controls.collect::<Option<_>>()?;
        let mut triggers: Vec<(&String, &usize)> = sources.triggers.iter().collect();
        triggers.sort_by_key(|&(_, output)| output);
        let triggers = triggers.into_iter().map(|(name, _)| name.clone());
        Some(Movable {
            controls,
            triggers: triggers.collect(),
        })
    }
}
