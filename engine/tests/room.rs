//! The devices of a program that plays which the engine opens beside its ticks (`86-devices`), in a room with a camera
//! before which the test holds pictures, instruments on which it plays, a synthesizer and an outlet for pictures that write
//! down what they get, and a tape with a timecode.
//! What a program gives is not stated here (AGENTS.md rule 30): it is held against a rehearsal of the recording (ZS-10).

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex};
use std::time::Instant;

use fugator::Size;
use fugator::command::{
    Changed, END, Performance, Rehearsal, State, Told, in_short, perform, rehearse,
};
use fugator::media::{
    Camera, Input, Instruments, Line, Media, Microphone, Midi, Opened, Opening, Outlet, Output,
    Sending, Sight, Speaker, Synth,
};
use fugator::medium::Placed;
use fugator::named::Named;
use fugator::play::script_line;
use fugator::project::{File, Project};

#[path = "room/again.rs"]
mod again;
#[path = "room/cameras.rs"]
mod cameras;
#[path = "room/learning.rs"]
mod learning;
#[path = "room/midi.rs"]
mod midi;
#[path = "room/ndi.rs"]
mod ndi;
#[path = "room/timecode.rs"]
mod timecode;

const SIZE: Size = Size::Of(4, 2);
/// For a test that waits for something: it does not come for ever.
const LONG: usize = 60 * 20;

/// A room with a camera and with instruments for MIDI.
#[derive(Clone, Debug, Default)]
struct Room {
    /// What was played.
    played: Arc<Mutex<Vec<Midi>>>,
    /// How much of it whoever listens here has heard.
    heard: usize,
    /// The newest picture that the camera saw and that nobody took yet.
    seen: Arc<Mutex<Option<Arc<Placed>>>>,
    /// The devices that were asked for.
    asked: Arc<Mutex<Vec<Option<Named>>>>,
    /// How large the pictures were to be, and how many there were to be in a second.
    sights: Arc<Mutex<Vec<Sighted>>>,
    /// None of it is in it.
    is_empty: Arc<AtomicBool>,
    /// Why what is open is gone.
    problem: Arc<Mutex<Option<String>>>,
    /// The instruments that were plugged in later.
    more: Arc<Mutex<String>>,
    /// What the synthesizer got, and when.
    sent: Arc<Mutex<Vec<Sent>>>,
    /// The timecode on the tape.
    tape: timecode::Tape,
    /// What the outlets were asked for and got, one after the other.
    out: Arc<Mutex<Vec<ndi::Out>>>,
}

/// When a message came to the synthesizer, and its bytes.
type Sent = (Instant, [u8; 3]);

/// How large the pictures of a camera are to be, and how many are to come in a second.
type Sighted = ([u32; 2], Option<f32>);

impl Room {
    fn opens(&self, device: Option<&Named>) -> Result<Box<Room>, String> {
        self.asked.lock().unwrap().push(device.cloned());
        match self.is_empty.load(Ordering::Relaxed) {
            true => Err("nothing is there".to_string()),
            false => Ok(Box::new(Room {
                heard: self.played.lock().unwrap().len(),
                ..self.clone()
            })),
        }
    }

    fn plays(&self, from: u32, bytes: [u8; 3]) {
        let midi = Midi::Message { from, bytes };
        self.played.lock().unwrap().push(midi);
    }

    fn sent(&self) -> Vec<[u8; 3]> {
        self.sent.lock().unwrap().iter().map(|of| of.1).collect()
    }

    fn project(&self, text: &str) -> Project {
        let project = project(text);
        project.with_media(Some(Arc::new(self.clone())))
    }

    /// Performs a program, and does after each tick of `show` what this says, which gets how many there were and what was
    /// told so far. Those that come while a version is read are none of them, and neither are those that come late: behind a
    /// standstill of the computer many come at once, before anything that is played in between can. Gives what was told.
    fn performed(&self, text: &str, mut goes_on: impl FnMut(usize, &[Told]) -> Next) -> Vec<Told> {
        let (send, lines) = channel();
        let (change, changes) = channel();
        let performance = Performance {
            size: SIZE,
            keeps_up: false,
            ticks: Some(LONG),
            lines: &lines,
            writes: false,
            confirm: false,
            changes: Some(&changes),
        };
        let (mut told, mut is_read, mut counts) = (Vec::new(), false, 0);
        let mut hear = |of: Told| {
            let is_refused = |of: &Told| match of {
                Told::Findings(of) => of.iter().any(|of| of.error),
                _ => false,
            };
            assert!(!is_refused(&of), "{of:?}");
            again::hears(&of);
            is_read &= !matches!(of, Told::Swapped { .. } | Told::Kept { .. });
            let counted = matches!(of, Told::Tick { late: None, .. }) && !is_read;
            told.push(of);
            if counted {
                counts += 1;
                match goes_on(counts, &told) {
                    Next::Plays => {}
                    Next::Swaps(text) => {
                        let version = Changed::Version {
                            project: Ok(self.project(&text)),
                            confirm: true,
                        };
                        change.send(version).unwrap();
                        is_read = true;
                    }
                    Next::Hears(line) => send.send(Ok(line.to_string())).unwrap(),
                    Next::Ends => _ = send.send(Ok(END.to_string())),
                }
            }
            Ok(())
        };
        perform(
            &self.project(text),
            &performance,
            None,
            in_short,
            None,
            &mut hear,
        )
        .unwrap();
        told
    }
}

/// What comes after a tick.
enum Next {
    Plays,
    Swaps(String),
    /// This line comes in.
    Hears(&'static str),
    Ends,
}

impl Media for Room {
    fn about(&self) -> &'static str {
        "a camera and MIDI"
    }

    fn opens(&self, _: &Opening<'_>) -> Result<Opened, String> {
        Err("it reads no files".to_string())
    }

    fn speaks(&self, _: &Output<'_>) -> Result<Box<dyn Speaker>, String> {
        Err("it is silent".to_string())
    }

    fn listens(&self, _: &Input<'_>) -> Result<Box<dyn Microphone>, String> {
        Err("it hears nothing".to_string())
    }

    fn looks(&self, of: &Sight<'_>) -> Result<Box<dyn Camera>, String> {
        self.sights.lock().unwrap().push((of.size, of.rate));
        Ok(self.opens(of.device)?)
    }

    fn follows(&self, device: Option<&Named>, channel: u32) -> Result<Box<dyn Line>, String> {
        let room = self.opens(device)?;
        Ok(room.tape.follows(channel, Arc::clone(&room.problem)))
    }

    fn receives(&self, of: &Sight<'_>) -> Result<Box<dyn Camera>, String> {
        self.looks(of)
    }

    fn transmits(&self, of: &Sending<'_>) -> Result<Box<dyn Outlet>, String> {
        self.sends(of)
    }

    fn is_played_on(&self, device: Option<&Named>) -> Result<Box<dyn Instruments>, String> {
        Ok(self.opens(device)?)
    }

    fn plays_on(&self, device: &Named) -> Result<Box<dyn Synth>, String> {
        Ok(self.opens(Some(device))?)
    }
}

impl Camera for Room {
    fn says(&self) -> String {
        "the room".to_string()
    }

    fn sees(&mut self) -> Option<Arc<Placed>> {
        self.seen.lock().unwrap().take()
    }

    fn problem(&mut self) -> Option<String> {
        self.problem.lock().unwrap().take()
    }
}

impl Instruments for Room {
    fn says(&self) -> String {
        format!("the room{}", self.more.lock().unwrap())
    }

    fn hears(&mut self) -> Vec<Midi> {
        let new = self.played.lock().unwrap()[self.heard..].to_vec();
        self.heard += new.len();
        new
    }

    fn problem(&mut self) -> Option<String> {
        self.problem.lock().unwrap().take()
    }
}

impl Synth for Room {
    fn says(&self) -> String {
        "the room".to_string()
    }

    fn sends(&mut self, bytes: [u8; 3]) {
        self.sent.lock().unwrap().push((Instant::now(), bytes));
    }

    fn problem(&mut self) -> Option<String> {
        self.problem.lock().unwrap().take()
    }
}

fn project(text: &str) -> Project {
    let file = File {
        name: "a.fuga".to_string(),
        text: text.to_string(),
    };
    Project::new(file, Vec::new()).unwrap()
}

/// How it was with a device, one state after the other.
fn states<'t>(told: &'t [Told], device: &str) -> Vec<&'t State> {
    let states = told.iter().filter_map(|of| match of {
        Told::Device { name, state } if name == device => Some(state),
        _ => None,
    });
    states.collect()
}

fn values(told: &[Told]) -> Vec<&str> {
    let values = told.iter().filter_map(|of| match of {
        Told::Tick { shown, .. } => shown.value.as_deref(),
        _ => None,
    });
    values.collect()
}

/// What came in, each as the line that stands for it in a recording.
fn heard(told: &[Told]) -> Vec<&str> {
    let heard = told.iter().filter_map(|of| match of {
        Told::Heard { line, .. } => Some(line.as_str()),
        _ => None,
    });
    heard.collect()
}

/// ZS-10: what came in, as the lines of a script behind the program, gives the same ticks.
fn is_as_recorded(text: &str, told: &[Told]) {
    is_as_with(text, told, |_, line| line.to_string());
}

/// The same where these lines stand for what came in; each is made from the number of the one that was told, and from it.
fn is_as_with(text: &str, told: &[Told], says: impl Fn(usize, &str) -> String) {
    let mut recording = text.to_string();
    let heard = told.iter().filter_map(|of| match of {
        Told::Heard { at, line, .. } | Told::Lasted { at, line, .. } => Some((*at, line)),
        _ => None,
    });
    let mut heard: Vec<_> = heard.collect();
    // How long a tick has computed is told when it has ended (LAG-34).
    heard.sort_by_key(|of| of.0);
    for (k, (at, line)) in heard.into_iter().enumerate() {
        recording += "\n";
        recording += &script_line(at, &says(k, line)).unwrap();
    }
    let rehearsal = Rehearsal {
        ticks: values(told).len(),
        size: SIZE,
        limit: None,
    };
    let answer = rehearse(&project(&recording), rehearsal, None, in_short, None).unwrap();
    assert_eq!(answer.stops, None, "{recording}");
    let rehearsed = answer.ticks.into_iter().map(|tick| tick.value.unwrap());
    assert_eq!(rehearsed.collect::<Vec<_>>(), values(told), "{recording}");
}

/// PLUG-01, PLUG-04, DEVICE-52: behind `:device` stands a text or a number. Anything else names no device, so none is
/// opened, and the program plays on.
#[test]
fn a_device_is_known_by_a_text_or_a_number() {
    for kind in [
        "Camera", "MidiIn", "MidiOut", "AudioIn", "AudioOut", "Timecode",
    ] {
        let source = if kind == "Timecode" {
            " :source :ltc"
        } else {
            ""
        };
        let named = |word: &str| {
            let room = Room::default();
            let text = format!("({kind} geraet{source} :device {word})\n(ok? geraet)");
            let told = room.performed(&text, |ticks, _| match ticks {
                0..3 => Next::Plays,
                _ => Next::Ends,
            });
            let asked = room.asked.lock().unwrap().clone();
            let states = states(&told, "geraet");
            (asked, states.into_iter().cloned().collect::<Vec<_>>())
        };
        for (word, means) in [
            ("\"K3\"", Named::By("K3".to_string())),
            ("1", Named::Number(Some(1))),
            ("-1", Named::Number(None)),
        ] {
            // This room has none for sound.
            if kind.starts_with("Audio") {
                continue;
            }
            let (asked, states) = named(word);
            assert_eq!(asked, [Some(means)], "{kind} {word}");
            assert!(matches!(states[..], [State::Open(_)]), "{kind} {states:?}");
        }
        let (asked, states) = named("tasten");
        let says = matches!(&states[..], [State::Gone(why)] if why.contains("tasten"));
        assert!(says && asked.is_empty(), "{kind} {states:?}");
    }
}
