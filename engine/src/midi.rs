//! The devices for MIDI of a program that plays (`86-devices`): what comes from the instruments of a `MidiIn` (DEVICE-23
//! to DEVICE-26) and from the controls that a `Bind` names (`99-cues`, CUE-39), and what goes to a `MidiOut` (DEVICE-92,
//! DEVICE-93, DEVICE-99, MIDI-01). A note that began there ends at the latest when an island that sends to it has not
//! computed for a second or has lacked a value for it so long (FALLBACK-13), and when the device closes.

use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};
use std::time::{Duration, Instant};

use crate::Value;
use crate::beside::{Beside, Devices, named, number};
use crate::command::Told;
use crate::media::{Instruments, Media, Midi, NOTICED, Synth};
use crate::message::written;
use crate::play::{Computed, Incoming, Peripheral, Sent};

/// How long a note goes on without the island that sends to its device (FALLBACK-13).
const HOLDS: Duration = Duration::from_secs(1);
/// How often whoever keeps the notes looks whether they are to end.
const PAUSE: Duration = Duration::from_millis(20);

/// What a message says, above the four bits of its channel.
const NOTE_OFF: u8 = 0x80;
const NOTE_ON: u8 = 0x90;
const CONTROL: u8 = 0xB0;
/// The largest number that MIDI has.
const MOST: u8 = 127;

/// Each `MidiIn` of the program that plays.
pub(crate) type Keys = Devices<Played>;
/// What the controls of each `Bindings` stand on.
pub(crate) type Desks = Devices<Turned>;
/// Each `MidiOut`.
pub(crate) type Synths = Devices<Voices>;

/// The channel behind `:channel`, counted from 0.
fn channel(of: &Peripheral) -> Option<u8> {
    let written = number(of, ":channel").and_then(|n| u8::try_from(n).ok());
    written.and_then(|n| n.checked_sub(1)).filter(|n| *n < 16)
}

/// The instruments of a `MidiIn`, and what is held on them.
pub(crate) struct Played {
    on: Box<dyn Instruments>,
    /// The only channel that counts, if the program names one.
    channel: Option<u8>,
    /// The notes that began and have not ended as often: each on which instrument, on which channel, and its number.
    held: BTreeMap<(u32, u8, u8), Began>,
}

/// A note that began, of which an end is to come.
#[derive(Clone, Copy, Default)]
struct Began {
    /// How often it began and did not end (PLUG-20).
    times: u32,
    /// Whether nothing ended it since it began last: only then the instrument lets go of it (DEVICE-42).
    is_down: bool,
}

impl Beside for Played {
    const KIND: &'static str = "MidiIn";

    fn missing(name: &str) -> String {
        format!(
            "this program opens no device for MIDI: the line `{name} :back` says that it is there, and then lines say \
             what is played"
        )
    }

    fn opens(media: &dyn Media, of: &Peripheral) -> Result<Self, String> {
        Ok(Played {
            on: media.is_played_on(named(of)?.as_ref())?,
            channel: channel(of),
            held: BTreeMap::new(),
        })
    }

    fn says(&self) -> String {
        self.on.says()
    }

    fn problem(&mut self) -> Option<String> {
        self.on.problem()
    }

    /// What was played last, and the end of each note: one that is held on two instruments began twice (DEVICE-42).
    fn ends(&mut self, name: &str) -> Vec<Incoming> {
        let mut says = self.hears();
        says.extend(self.lets_go(|_| true));
        let says = says.into_iter();
        says.map(|says| Incoming::Says(name.to_string(), says))
            .collect()
    }
}

impl Played {
    /// What the device delivers of what has come, as a line of a script has it behind the name.
    fn hears(&mut self) -> Vec<String> {
        let mut says = Vec::new();
        for midi in self.on.hears() {
            match midi {
                Midi::Message { from, bytes } => says.extend(self.delivers(from, bytes)),
                Midi::Gone { from } => {
                    // The declaration stays, and lets go of what was held on this one (DEVICE-26).
                    says.extend(self.lets_go(|on| on == from));
                }
                // A `Timecode` hears that.
                Midi::Quarter { .. } | Midi::Whole { .. } => {}
            }
        }
        says
    }

    /// Ends the notes that are held on these instruments, each once however often it began.
    fn lets_go(&mut self, of: impl Fn(u32) -> bool) -> Vec<String> {
        let held = self.held.extract_if(.., |held, _| of(held.0));
        let held = held.filter(|(_, began)| began.is_down);
        held.map(|((.., note), _)| delivered(note, None)).collect()
    }

    /// What the device delivers of a message; nothing of one that is neither a note nor a control, and of one on another
    /// channel.
    fn delivers(&mut self, from: u32, [kind, number, value]: [u8; 3]) -> Option<String> {
        let (kind, on) = (kind & 0xF0, kind & 0x0F);
        let is_heard = self.channel.is_none_or(|only| only == on);
        if !is_heard || number > MOST || value > MOST {
            return None;
        }
        match kind {
            // A note of strength 0 is one that ends (DEVICE-24).
            NOTE_ON if value > 0 => {
                let began = self.held.entry((from, on, number)).or_default();
                began.times += 1;
                began.is_down = true;
                Some(delivered(number, Some(value)))
            }
            // One that is not held there does not end (PLUG-20).
            NOTE_ON | NOTE_OFF => {
                let Entry::Occupied(mut held) = self.held.entry((from, on, number)) else {
                    return None;
                };
                let began = held.get_mut();
                began.times -= 1;
                began.is_down = false;
                if began.times == 0 {
                    held.remove();
                }
                Some(delivered(number, None))
            }
            CONTROL => Some(format!(
                "controls (ControlChange :number {number} :value {})",
                written(&Value::Float(part(value)))
            )),
            _ => None,
        }
    }
}

/// The event of a note: it begins as strong as this, or it ends.
fn delivered(note: u8, strength: Option<u8>) -> String {
    match strength {
        Some(strength) => {
            let strength = written(&Value::Float(part(strength)));
            format!("notes (NoteOn {note} {strength})")
        }
        None => format!("notes (NoteOff {note})"),
    }
}

/// A number of MIDI as a part of the largest (DEVICE-25).
fn part(value: u8) -> f32 {
    f32::from(value) / f32::from(MOST)
}

impl Keys {
    /// What has happened to them since the last tick of `show`, and what was played on them.
    pub(crate) fn comes_in(&mut self) -> (Vec<Incoming>, Vec<Told>) {
        let (mut incoming, told) = self.turns();
        for (name, played) in self.open() {
            let says = played.hears().into_iter();
            incoming.extend(says.map(|says| Incoming::Says(name.to_string(), says)));
        }
        (incoming, told)
    }
}

/// Every instrument, as the controls of a `Bindings` may be on any one (CUE-39).
pub(crate) struct Turned(Box<dyn Instruments>);

impl Beside for Turned {
    const KIND: &'static str = "Bindings";

    fn missing(name: &str) -> String {
        format!(
            "this program opens no device for MIDI: the line `{name} (midi-cc n) v` says that control n stands at v, \
             between 0 and 1"
        )
    }

    fn opens(media: &dyn Media, _: &Peripheral) -> Result<Self, String> {
        Ok(Turned(media.is_played_on(None)?))
    }

    fn says(&self) -> String {
        self.0.says()
    }

    fn problem(&mut self) -> Option<String> {
        self.0.problem()
    }

    /// What its controls said last.
    fn ends(&mut self, name: &str) -> Vec<Incoming> {
        self.turns(name)
    }

    /// Its keys are there also where no instrument is.
    fn is_called(name: &str) -> String {
        format!("{name} (midi-cc)")
    }
}

impl Turned {
    /// The controls that have turned, on any channel.
    fn turns(&mut self, name: &str) -> Vec<Incoming> {
        let turned = self.0.hears().into_iter().filter_map(|midi| match midi {
            Midi::Message {
                bytes: [kind, number, value],
                ..
            } if kind & 0xF0 == CONTROL && number <= MOST && value <= MOST => {
                Some(Incoming::Turns(name.to_string(), number, part(value)))
            }
            _ => None,
        });
        turned.collect()
    }
}

impl Desks {
    /// What has happened to them since the last tick of `show`, and the controls that have turned. That no instrument is
    /// there is nothing that the program hears: a `Bindings` is no device.
    pub(crate) fn comes_in(&mut self) -> (Vec<Incoming>, Vec<Told>) {
        let (mut incoming, told) = self.turns();
        incoming.retain(|of| matches!(of, Incoming::Turns(..)));
        for (name, turned) in self.open() {
            incoming.extend(turned.turns(name));
        }
        (incoming, told)
    }
}

/// A `MidiOut` that is open, or what is left of it while it is gone. Whoever keeps its notes has it too.
pub(crate) struct Voices(Arc<Mutex<Ringing>>);

/// What a `MidiOut` was given.
struct Ringing {
    /// None once it closes, and while it is gone.
    synth: Option<Box<dyn Synth>>,
    channel: u8,
    /// The notes that began there and have not ended.
    held: BTreeSet<u8>,
    /// Those whose end went out so lately that it may not have arrived, each with when, the first one first.
    ended: Vec<(u8, Instant)>,
    /// The held ones whose end was lost, the first one first.
    lost: Vec<u8>,
    /// The islands that have sent something to it.
    senders: HashMap<String, Sender>,
}

/// An island that has sent something to a `MidiOut`.
struct Sender {
    /// Its last tick.
    computes: Lasts,
    /// The last one that did not lack a value for the device.
    has_all: Lasts,
}

/// Something that lasts from tick to tick.
struct Lasts {
    since: Instant,
    /// The notes have ended because it was over.
    is_over: bool,
}

impl Lasts {
    fn from(since: Instant) -> Lasts {
        Lasts {
            since,
            is_over: false,
        }
    }

    /// Whether it has just been over for so long that the notes end.
    fn ends(&mut self, now: Instant) -> bool {
        let is_new = !self.is_over && now.saturating_duration_since(self.since) >= HOLDS;
        self.is_over |= is_new;
        is_new
    }
}

impl Beside for Voices {
    const KIND: &'static str = "MidiOut";

    fn missing(_: &str) -> String {
        "this program opens no device for MIDI".to_string()
    }

    fn opens(media: &dyn Media, of: &Peripheral) -> Result<Self, String> {
        let device = named(of)?.ok_or("it lacks its :device")?;
        let ringing = Arc::new(Mutex::new(Ringing {
            synth: Some(media.plays_on(&device)?),
            channel: channel(of).unwrap_or(0),
            held: BTreeSet::new(),
            ended: Vec::new(),
            lost: Vec::new(),
            senders: HashMap::new(),
        }));
        // The notes also end where the program does not come to its next tick.
        let kept = Arc::downgrade(&ringing);
        std::thread::spawn(move || {
            while let Some(ringing) = Weak::upgrade(&kept) {
                locked(&ringing).goes_on(Instant::now());
                drop(ringing);
                std::thread::sleep(PAUSE);
            }
        });
        Ok(Voices(ringing))
    }

    fn says(&self) -> String {
        let ringing = locked(&self.0);
        ringing
            .synth
            .as_ref()
            .map_or_else(String::new, |synth| synth.says())
    }

    fn problem(&mut self) -> Option<String> {
        let mut ringing = locked(&self.0);
        let problem = ringing.synth.as_mut()?.problem();
        if problem.is_none() {
            // It was still there so long ago.
            let is_late = |(_, at): &(u8, Instant)| at.elapsed() < NOTICED;
            ringing.ended.retain(is_late);
        }
        problem
    }

    /// Its notes: a synthesizer with a power supply of its own still sounds.
    fn leaves(&mut self) -> Option<Voices> {
        let mut ringing = locked(&self.0);
        let closes = Ringing {
            synth: ringing.synth.take(),
            channel: ringing.channel,
            held: BTreeSet::new(),
            ended: Vec::new(),
            lost: Vec::new(),
            senders: HashMap::new(),
        };
        // It was gone already before anyone knew.
        for (note, _) in std::mem::take(&mut ringing.ended) {
            ringing.held.insert(note);
            ringing.lost.push(note);
        }
        drop(ringing);
        let closes = Voices(Arc::new(Mutex::new(closes)));
        Some(std::mem::replace(self, closes))
    }

    /// First each note ends there whose end was lost, and one that is still held sounds on (PLUG-19).
    fn goes_on(&mut self, left: Voices) {
        let synth = locked(&self.0).synth.take();
        let mut ringing = locked(&left.0);
        ringing.synth = synth;
        for note in std::mem::take(&mut ringing.lost) {
            ringing.lets_go(note);
        }
        drop(ringing);
        *self = left;
    }
}

/// Whoever plays there no more leaves no note behind. The device closes here, also while whoever keeps the notes looks at
/// them, so that the end of the program waits for the last of them.
impl Drop for Voices {
    fn drop(&mut self) {
        let mut ringing = locked(&self.0);
        ringing.ends();
        let synth = ringing.synth.take();
        drop(ringing);
        drop(synth);
    }
}

impl Ringing {
    /// Sends a message of this island, unless MIDI has none like it.
    fn sends(&mut self, island: &str, message: &Value, now: Instant) {
        let sender = || Sender {
            computes: Lasts::from(now),
            has_all: Lasts::from(now),
        };
        self.senders
            .entry(island.to_string())
            .or_insert_with(sender);
        let Some((kind, number, value)) = sent(message) else {
            return;
        };
        match kind {
            NOTE_ON if self.synth.is_some() => {
                self.held.insert(number);
                self.ended.retain(|(note, _)| *note != number);
            }
            NOTE_OFF => return self.lets_go(number),
            _ => {}
        }
        self.passes_on([kind | self.channel, number, value]);
    }

    /// This note ends, or has to once the instrument is back.
    fn lets_go(&mut self, note: u8) {
        if self.synth.is_some() {
            if self.held.remove(&note) {
                self.ended.push((note, Instant::now()));
            }
            self.passes_on([NOTE_OFF | self.channel, note, 0]);
        } else if self.held.contains(&note) && !self.lost.contains(&note) {
            self.lost.push(note);
        }
    }

    fn passes_on(&mut self, bytes: [u8; 3]) {
        if let Some(synth) = &mut self.synth {
            synth.sends(bytes);
        }
    }

    /// An island has computed a tick, and has lacked a value for it or not.
    fn computes(&mut self, island: &str, lacks: bool, now: Instant) {
        if let Some(sender) = self.senders.get_mut(island) {
            sender.computes = Lasts::from(now);
            if !lacks {
                sender.has_all = Lasts::from(now);
            }
        }
    }

    /// Ends the notes where one of the islands has not computed for so long, or has lacked a value (FALLBACK-13): once,
    /// as another one may play on.
    fn goes_on(&mut self, now: Instant) {
        let mut ends = false;
        for sender in self.senders.values_mut() {
            ends |= sender.computes.ends(now) | sender.has_all.ends(now);
        }
        if ends {
            self.ends();
        }
    }

    fn ends(&mut self) {
        for note in self.held.clone() {
            self.lets_go(note);
        }
    }
}

/// What a message is for MIDI, with its two numbers; none for one that does not go out: with a number that MIDI does not
/// have (MIDI-01), or one that is not finite (DEVICE-99).
fn sent(message: &Value) -> Option<(u8, u8, u8)> {
    let within = |number: &Value| match number {
        Value::Int(n) => u8::try_from(*n).ok().filter(|n| *n <= MOST),
        _ => None,
    };
    // It lies between 0.0 and 1.0 (DEVICE-93).
    let of_most = |part: &Value| match part {
        Value::Float(x) if x.is_finite() => {
            Some((f32::from(MOST) * x.clamp(0.0, 1.0)).round_ties_even() as u8)
        }
        _ => None,
    };
    match message {
        Value::Case { name, payload } => match (name.as_str(), payload.as_slice()) {
            // A note of strength 0 would be one that ends.
            ("NoteOn", [note, strength]) => {
                Some((NOTE_ON, within(note)?, of_most(strength)?.max(1)))
            }
            ("NoteOff", [note]) => Some((NOTE_OFF, within(note)?, 0)),
            _ => None,
        },
        Value::Record { fields, .. } => match fields.as_slice() {
            [(_, number), (_, value)] => Some((CONTROL, within(number)?, of_most(value)?)),
            _ => None,
        },
        _ => None,
    }
}

impl Synths {
    /// What has happened to them since the last tick of `show`.
    pub(crate) fn comes_in(&mut self) -> (Vec<Incoming>, Vec<Told>) {
        self.turns()
    }

    /// Sends the messages to those of them that are there; what is for another one is lost (DEVICE-75), but one that was there
    /// before still hears of the notes that have ended meanwhile (PLUG-19).
    pub(crate) fn sends(&mut self, sent: &[Sent]) {
        let now = Instant::now();
        for (name, voices) in self.open_or_left() {
            let mut ringing = locked(&voices.0);
            for of in sent.iter().filter(|of| of.device == name) {
                ringing.sends(&of.island, &of.message, now);
            }
        }
    }

    /// The islands have computed these ticks.
    pub(crate) fn compute(&mut self, ticks: &[Computed]) {
        let now = Instant::now();
        for (name, voices) in self.open_or_left() {
            let mut ringing = locked(&voices.0);
            for of in ticks {
                let lacks = of.lacks.iter().any(|device| device == name);
                ringing.computes(&of.island, lacks, now);
            }
        }
    }
}

fn locked(of: &Mutex<Ringing>) -> MutexGuard<'_, Ringing> {
    of.lock().unwrap_or_else(PoisonError::into_inner)
}
