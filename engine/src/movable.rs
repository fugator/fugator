//! What one moves of a program while it plays: its Controls and its triggers (`72-sources`), its lists of cues and the
//! keys of its desk (`99-cues`), for whoever shows them, such as a window. A line with the name of one, as
//! [`play`](crate::play) takes it, moves it.

use std::collections::BTreeMap;

use crate::desk::{Does, Source};
use crate::device::Shows;
use crate::leaf::string_of;
use crate::module::{as_written, without_a_mark};
use crate::port::Post;
use crate::read::apart;
use crate::scope::{Parts, declared_name};
use crate::session::Version;
use crate::typeface::Faces;
use crate::{Given, Program, Value, compute, module, passed, read_as_far, version};

/// What one can move of a program, the Controls, the triggers and the lists each in the order of the text.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Movable {
    pub controls: Vec<Control>,
    /// Their names.
    pub triggers: Vec<String>,
    /// The lists of cues: `(Go l)` goes on in the one of this name (CUE-15).
    pub lists: Vec<CueList>,
    /// The keys that do something, by the name that `KeyboardEvent.key` has for each, in lower case and `space` for the
    /// space bar, each with the line that says it was pressed, such as `Desk (key :t)` (CUE-41, CUE-42).
    pub keys: BTreeMap<String, String>,
    /// The names of its outputs for a picture: those of its `Venue`, or `main` (DEVICE-72, DEVICE-73).
    pub outputs: Vec<String>,
}

/// A list of cues.
#[derive(Clone, Debug, PartialEq)]
pub struct CueList {
    pub name: String,
    /// In the order of the text, which is that in which they come (CUE-04).
    pub cues: Vec<Cue>,
}

/// A cue of a list.
#[derive(Clone, Debug, PartialEq)]
pub struct Cue {
    /// How it is called, as it is written: `(Go l :cue k)` goes to it (CUE-02, CUE-16).
    pub key: String,
    /// What it is for those at the desk (CUE-03).
    pub title: Option<String>,
    /// The preset that it recalls (CUE-07).
    pub recall: Option<String>,
    /// How many seconds it takes behind `:fade`; none where nothing stands there, or nothing that counts (CUE-63).
    pub fade: Option<f32>,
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
    /// The numbers of the controls of a MIDI device that move it, in the order of the text; none where it is not one that
    /// such a control can move (CUE-39, CUE-44).
    pub turned_by: Option<Vec<u8>>,
}

/// One of the values that a Control can take.
#[derive(Clone, Debug, PartialEq)]
pub struct Choice {
    pub value: Value,
    /// How a line says it, as [`play`](crate::play) takes it: `(Sturm)`, or `(wetter/Sturm)` out of a module.
    pub text: String,
}

impl Choice {
    /// Those of the Control at this node with this `:default`, as [`Control::choices`] has them.
    fn all(version: &Version<'_>, node: usize, default: &Value) -> Vec<Choice> {
        let Value::Case { name, .. } = default else {
            return Vec::new();
        };
        let types = version.scoped.types.iter();
        let mut of_the_type = types.filter_map(|of| match &of.parts {
            Parts::Enum(payloads) => {
                let own: Vec<(&String, &Vec<_>)> = of.names.parts.iter().zip(payloads).collect();
                own.iter().any(|&(case, _)| case == name).then_some(own)
            }
            Parts::Record(_) => None,
        });
        let choices = of_the_type.next().and_then(|cases| {
            let choices = cases.into_iter().map(|(case, holds)| {
                let word = version.modules.word_for(&version.tree, node, case)?;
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
        let version = version(given, &read, &written, false).ok()?;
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
            let choices = default
                .as_ref()
                .map(|of| Choice::all(&version, control.node, of));
            default.iter_mut().for_each(as_written);
            let binds = sources.board.binds.iter();
            let turned_by = binds.filter_map(|bind| match (&bind.source, &bind.does) {
                (Source::Turns(number), Does::Else(does)) => {
                    let is_it = tree.leaf(*does).map(without_a_mark)? == control.name;
                    is_it.then_some(*number)
                }
                _ => None,
            });
            let can_be_turned = matches!(range, Some([Value::Float(_), Value::Float(_)]));
            Some(Control {
                name: control.name.clone(),
                default,
                range,
                choices: choices.unwrap_or_default(),
                turned_by: can_be_turned.then(|| turned_by.collect()),
            })
        });
        let controls = controls.collect::<Option<_>>()?;
        let mut triggers: Vec<(&String, &usize)> = sources.triggers.iter().collect();
        triggers.sort_by_key(|&(_, output)| output);
        let triggers = triggers.into_iter().map(|(name, _)| name.clone());
        let board = &sources.board;
        let mut keys = BTreeMap::new();
        for bind in &board.binds {
            let Source::Key(key) = &bind.source else {
                continue;
            };
            let mut tops = tree.tops().iter();
            let desk = tops.find(|&&top| tree.children(top).contains(&bind.node))?;
            let (_, desk) = declared_name(tree, *desk)?;
            let name = key.strip_prefix(':')?;
            keys.insert(name.to_string(), format!("{desk} (key {key})"));
        }
        let sinks = scoped.outside.sinks.iter();
        // A screen or a projector shows no picture that goes to other programs (NDI-09).
        let pictures = sinks.filter(|of| of.shows == Shows::Picture);
        let word = |node: usize| tree.leaf(node);
        let lists = board.lists.iter().map(|list| {
            let cues = list.cues.iter().map(|cue| {
                let fade = cue.fade.and_then(&mut computed).and_then(Result::ok);
                Cue {
                    key: cue.key.clone(),
                    title: cue.title.and_then(word).map(string_of),
                    recall: cue
                        .recall
                        .and_then(word)
                        .map(|of| without_a_mark(of).into_owned()),
                    fade: fade.and_then(|of| match of {
                        Value::Float(seconds) if seconds.is_finite() && seconds > 0.0 => {
                            Some(seconds)
                        }
                        _ => None,
                    }),
                }
            });
            CueList {
                name: list.name.clone(),
                cues: cues.collect(),
            }
        });
        let lists = lists.collect();
        Some(Movable {
            controls,
            triggers: triggers.collect(),
            lists,
            keys,
            outputs: pictures.map(|of| of.name.clone()).collect(),
        })
    }
}
