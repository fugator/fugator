//! What one moves of a program while it plays: its Controls and its triggers (`72-sources`), for whoever
//! shows them, such as a window. A line with the name of one, as [`play`](crate::play) takes it, moves it.

use crate::port::Post;
use crate::read::apart;
use crate::typeface::Faces;
use crate::{Given, Program, Value, compute, module, passed, read_as_far, version};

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
}

impl Movable {
    /// What this program has with these fonts; none where it has an error or the engine stops at it before the first tick.
    pub fn of(program: &Program<'_>, faces: &Faces) -> Option<Movable> {
        let given = Given {
            program: *program,
            faces: Some(faces),
        };
        let text = program.text;
        let read = read_as_far(text).ok()?.ok()?;
        let pairs = apart::Names::of(&read);
        let read = read.with_pairs_apart(&pairs);
        let written = module::read(text, &read, None).ok()?;
        let version = version(given, &read, &written, None).ok()?;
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
            Some(Control {
                name: control.name.clone(),
                default: match control.default {
                    Some(default) => computed(default)?.ok(),
                    None => None,
                },
                range,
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
