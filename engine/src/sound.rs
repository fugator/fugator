//! What the outputs for sound play (`87-files`): the voices that a program gives to them tick by tick, and what the host
//! does with each. How it mixes them, the model does not compute (FILE-09): that is up to a [`Speaker`].
//!
//! [`Speaker`]: crate::media::Speaker

use std::collections::{BTreeMap, HashMap};

use crate::effect::Goal;
use crate::island::{Clock, SECOND};
use crate::media::{Does, Played, Sounding};
use crate::port::{Outside, Owner, Turn};
use crate::read::Tree;
use crate::sampled::{Blocks, Sampled};
use crate::scope::Scoped;
use crate::{Effect, Step, Value, Voice};

/// How far a sound may be from the time that the program names, and still goes on (FILE-08).
const NEAR: i128 = SECOND / 25;

/// The voices at the outputs, each output by its name.
#[derive(Clone, Debug, Default)]
pub(crate) struct Sounds {
    outputs: HashMap<String, Vec<Run>>,
    /// What the last tick gave to each of them, as it sounds without `Panic`.
    last: BTreeMap<String, Played>,
    /// How many voices there were.
    voices: u64,
    /// What islands in the clock of samples gave to them.
    blocks: Blocks,
    /// `Panic` is on: each voice goes on, and none is heard (CUE-49, CUE-50).
    is_silent: bool,
}

/// A voice from tick to tick.
#[derive(Clone, Debug)]
struct Run {
    voice: u64,
    /// The film or the sound.
    name: String,
    given: Given,
    /// When its last tick lay, and which time the program named in it.
    at: i128,
    time: i128,
    does: Does,
    place: i128,
    /// How loud it was in the tick before, and is in this one.
    factor: [f32; 2],
    /// Where each `pan` had put it then, and has now.
    places: [Vec<f32>; 2],
}

/// Who gives a voice to its output, and so with what it goes on in the next tick there.
#[derive(Clone, Debug, PartialEq)]
enum Given {
    /// This `audio` of the program (FILE-96).
    By(Vec<Step>),
    /// Another version of it, before a swap, in elements with these keys, from outside: whichever `audio` gives the same
    /// source there next, first in elements with the same keys (MEDIA-01).
    Before(Vec<Value>),
    /// Another version, which had another file under this name: it ends.
    Elsewhere,
}

/// The keys of the elements in which an `audio` with this way lies, from outside.
fn keys(way: &[Step]) -> impl Iterator<Item = &Value> {
    way.iter().filter_map(|step| match step {
        Step::Element(key, _) => Some(key),
        Step::At(_) | Step::Clip(_) => None,
    })
}

/// How much a sound holds: each voice counts, and each `pan` around it.
pub(crate) fn size(voices: &[Voice]) -> usize {
    1 + voices
        .iter()
        .map(|voice| 1 + voice.places.len())
        .sum::<usize>()
}

impl Sounds {
    /// Whether `Panic` is on from this time on. Where that changes while a tick of an island sounds, the rest of it does
    /// so silently, or is heard again (CUE-49): this comes to the outputs, each with its name, and so does the rest of a
    /// block of samples.
    pub(crate) fn go_on_in_silence(
        &mut self,
        is_silent: bool,
        at: i128,
    ) -> (Vec<(String, Played)>, Vec<Sampled>) {
        if std::mem::replace(&mut self.is_silent, is_silent) == is_silent {
            return Default::default();
        }
        let sounds = |of: &&Played| of.at < at && at < of.at + of.lasts && !of.voices.is_empty();
        let rest = self.last.iter().filter(|(_, of)| sounds(of));
        let rest = rest.map(|(name, of)| (name.clone(), self.told(of.rest(at))));
        (rest.collect(), self.blocks.again(is_silent, at))
    }

    /// Takes what a tick of an island in the clock of samples gives to outputs for sound, for the host.
    pub(crate) fn takes_samples(
        &mut self,
        outside: &Outside,
        of: (Owner, u64, &Clock),
        sent: &[(Goal, Effect)],
        out: &mut Vec<Sampled>,
    ) {
        self.blocks.takes(outside, of, sent, self.is_silent, out);
    }

    /// What an output gets of this.
    fn told(&self, mut played: Played) -> Played {
        if self.is_silent {
            for voice in &mut played.voices {
                voice.factor = [0.0; 2];
            }
        }
        played
    }

    /// What a tick of an island gives to outputs for sound, each with its name. Where it gives nothing to one, the voices
    /// there end (FILE-12).
    pub(crate) fn hear(
        &mut self,
        (tree, scoped): (&Tree<'_>, &Scoped),
        turn: &Turn<'_>,
        sent: &[(Goal, Effect)],
    ) -> Vec<(String, Played)> {
        let outside = &scoped.outside;
        let sounds = || outside.sounds.iter().filter(|of| of.is_whole);
        let mut given: Vec<(&str, &[Voice])> = Vec::new();
        for of in sounds().filter(|of| of.by == turn.owner) {
            let name = outside.sinks[of.sink].name.as_str();
            if !given.iter().any(|given| given.0 == name) {
                given.push((name, last_to(outside, of.sink, sent)));
            }
        }
        if turn.owner == Owner::Main {
            // To these another version gave something, and this one does not (DEVICE-64).
            let is_given = |name: &str| sounds().any(|of| outside.sinks[of.sink].name == name);
            let mut silent = Vec::new();
            self.outputs.retain(|name, runs| {
                let is_silent = !runs.is_empty() && !is_given(name);
                silent.extend(is_silent.then(|| name.clone()));
                !is_silent
            });
            return self.heard(&given, (tree, scoped), turn, silent);
        }
        self.heard(&given, (tree, scoped), turn, Vec::new())
    }

    fn heard(
        &mut self,
        given: &[(&str, &[Voice])],
        (tree, scoped): (&Tree<'_>, &Scoped),
        turn: &Turn<'_>,
        silent: Vec<String>,
    ) -> Vec<(String, Played)> {
        let at = turn.clock.time(turn.k);
        let lasts = turn.clock.time(turn.k + 1) - at;
        let devices = &scoped.outside.sources.devices;
        let sounding = |run: &Run| {
            let device = devices.iter().position(|of| of.name == run.name);
            Sounding {
                voice: run.voice,
                name: run.name.clone(),
                of: device.and_then(|device| turn.content(scoped, device)),
                loops: device.is_some_and(|device| devices[device].says(tree, ":loop", "true")),
                does: run.does,
                place: run.place,
                time: run.time,
                factor: run.factor,
                places: run.places.clone(),
            }
        };
        let mut heard: Vec<(String, Played)> = Vec::new();
        for (name, voices) in given {
            let before = self.outputs.remove(*name).unwrap_or_default();
            if before.is_empty() && voices.is_empty() {
                continue;
            }
            let runs = self.go_on(before, at, voices);
            let voices = runs.iter().map(sounding).collect();
            let played = Played { at, lasts, voices };
            self.last.insert(name.to_string(), played.clone());
            heard.push((name.to_string(), self.told(played)));
            self.outputs.insert(name.to_string(), runs);
        }
        let silent = silent.into_iter().map(|name| {
            self.last.remove(&name);
            let voices = Vec::new();
            (name, Played { at, lasts, voices })
        });
        heard.extend(silent);
        heard
    }

    /// The voices of an output in the next tick. The n-th that the same `audio` gives goes on with the n-th that it gave
    /// before (FILE-96), and behind a swap the n-th of a source with the n-th of it: first of those in elements with the
    /// same keys, then of all that are left (MEDIA-01).
    fn go_on(&mut self, before: Vec<Run>, at: i128, voices: &[Voice]) -> Vec<Run> {
        let mut before: Vec<Option<Run>> = before.into_iter().map(Some).collect();
        let all = before.iter().flatten();
        let comes_from_another = all.clone().any(|run| matches!(run.given, Given::Before(_)));
        let by_its_keys = |voice: &Voice| {
            let is_it = |run: &Option<Run>| {
                run.as_ref().is_some_and(|run| match &run.given {
                    Given::Before(of) if !of.is_empty() && run.name == voice.name => {
                        of.iter().eq(keys(&voice.call))
                    }
                    _ => false,
                })
            };
            before.iter().position(is_it).and_then(|k| before[k].take())
        };
        let found = voices.iter().map(by_its_keys);
        let found: Vec<Option<Run>> = match comes_from_another {
            true => found.collect(),
            false => vec![None; voices.len()],
        };
        // Mostly they come in the same order again.
        let mut next = 0;
        let mut goes_on = |voice: &Voice| {
            let is_it = |run: &Option<Run>| {
                run.as_ref().is_some_and(|run| match &run.given {
                    Given::By(call) => *call == voice.call,
                    Given::Before(_) => run.name == voice.name,
                    Given::Elsewhere => false,
                })
            };
            let first = before.iter().position(|run| run.is_some());
            let place = match before.get(next).is_some_and(is_it) && first == Some(next) {
                true => next,
                false => before.iter().position(is_it)?,
            };
            next = place + 1;
            before[place].take()
        };
        // With a voice that is infinitely loud, or not a number, no sample of the output is finite. They all become
        // silent as they do at any other factor, so they fade out and in again (DEVICE-98).
        let are_heard = voices.iter().all(|voice| voice.factor.is_finite());
        let mut runs = Vec::with_capacity(voices.len());
        for (voice, found) in voices.iter().zip(found) {
            let factor = if are_heard { voice.factor } else { 0.0 };
            runs.push(match found.or_else(|| goes_on(voice)) {
                Some(run) => run.goes_on(at, voice, factor),
                None => {
                    self.voices += 1;
                    Run::begins(self.voices, at, voice, factor)
                }
            });
        }
        runs
    }

    /// The same voices for another version of the program, in which the sources of these names are the same ones.
    pub(crate) fn of_another_version(&self, stay: &[&str]) -> Sounds {
        let mut sounds = self.clone();
        for run in sounds.outputs.values_mut().flatten() {
            let stays = stay.contains(&run.name.as_str());
            run.given = match std::mem::replace(&mut run.given, Given::Elsewhere) {
                Given::By(call) if stays => Given::Before(keys(&call).cloned().collect()),
                Given::Before(keys) if stays => Given::Before(keys),
                _ => Given::Elsewhere,
            };
        }
        sounds
    }
}

impl Run {
    /// In its first tick a voice waits (FILE-10).
    fn begins(voice: u64, at: i128, of: &Voice, factor: f32) -> Run {
        Run {
            voice,
            name: of.name.clone(),
            given: Given::By(of.call.clone()),
            at,
            time: of.time,
            does: Does::Waits,
            place: of.time,
            factor: [factor; 2],
            places: [of.places.clone(), of.places.clone()],
        }
    }

    fn goes_on(self, at: i128, of: &Voice, factor: f32) -> Run {
        let place = match self.does {
            Does::Waits => self.place,
            Does::Plays | Does::Jumps => self.place + at - self.at,
        };
        let (does, place) = if of.time == self.time {
            (Does::Waits, of.time)
        } else if (place - of.time).abs() <= NEAR {
            (Does::Plays, place)
        } else {
            (Does::Jumps, of.time)
        };
        let [_, before] = self.places;
        Run {
            given: Given::By(of.call.clone()),
            name: self.name,
            voice: self.voice,
            at,
            time: of.time,
            does,
            place,
            // FILE-23.
            factor: [self.factor[1], factor],
            places: [before, of.places.clone()],
        }
    }
}

impl Played {
    /// What is left of it from this time on, in which it sounds.
    fn rest(&self, at: i128) -> Played {
        let after = at - self.at;
        let voices = self.voices.iter().map(|voice| {
            let [from, to] = voice.factor;
            let on = after as f32 / self.lasts as f32;
            let (does, after) = match voice.does {
                Does::Waits => (Does::Waits, 0),
                Does::Plays | Does::Jumps => (Does::Plays, after),
            };
            Sounding {
                does,
                place: voice.place + after,
                time: voice.time + after,
                factor: [from + (to - from) * on, to],
                ..voice.clone()
            }
        });
        Played {
            at,
            lasts: self.lasts - after,
            voices: voices.collect(),
        }
    }
}

/// The voices that a tick gives to an output.
fn last_to<'s>(outside: &Outside, sink: usize, sent: &'s [(Goal, Effect)]) -> &'s [Voice] {
    match last_value_to(outside, sink, sent) {
        Some(Value::Audio(voices)) => voices,
        _ => &[],
    }
}

/// What a tick gives to an output: of several times the last counts (DEVICE-65).
pub(crate) fn last_value_to<'s>(
    outside: &Outside,
    sink: usize,
    sent: &'s [(Goal, Effect)],
) -> Option<&'s Value> {
    let goes_there = |goal: Goal| match goal {
        Goal::Shown(to) => to == sink,
        // PORT-45.
        Goal::Main(output) | Goal::Own(output) => outside.outputs[output].to == Some(sink),
        Goal::Told(_) | Goal::Stored(_) | Goal::None => false,
    };
    let last = sent.iter().rev().find(|(goal, _)| goes_there(*goal));
    last.map(|(_, effect)| &effect.value)
}
