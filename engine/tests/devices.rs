//! The devices of a program that plays (`86-devices`): what a message becomes, what goes out as light and as a
//! picture, and the network that both go over. What a program gives is not stated here (AGENTS.md rule 30): it
//! is held against a rehearsal of the recording (ZS-10), against the same program with something else coming in,
//! or against the effects that it has.

#[path = "devices/camera.rs"]
mod camera;
#[path = "devices/falling.rs"]
mod falling;
#[path = "devices/files.rs"]
mod files;
#[path = "devices/fingers.rs"]
mod fingers;
#[path = "devices/instruments.rs"]
mod instruments;
#[path = "devices/keys.rs"]
mod keys;
#[path = "devices/mouse.rs"]
mod mouse;
#[path = "devices/serial.rs"]
mod serial;

use std::net::UdpSocket;
use std::ops::ControlFlow;
use std::sync::atomic::{AtomicU16, Ordering};
use std::sync::mpsc::channel;
use std::time::{Duration, Instant};

use fugator::command::{
    Changed, END, Performance, Rehearsal, State, Taken, Told, Watches, as_text, in_short, perform,
    perform_and_look, rehearse,
};
use fugator::dmx::Levels;
use fugator::osc::{Argument, Message, messages};
use fugator::picture::Picture;
use fugator::play::{Change, Falls, Host, Incoming, New, Peripheral, play, script_line, swap_line};
use fugator::project::{File, Project};
use fugator::{Finding, Outcome, Program, Recording, Size, Tick, Value, run};

/// A host without a clock and without a network: what comes in, and what it has seen.
#[derive(Default)]
struct Rehearsed {
    /// What comes in, by the tick of `show`.
    incoming: Vec<(u64, Incoming)>,
    /// How many ticks of `show` there are.
    ends: u64,
    /// The versions of the program, each behind so many ticks of `main`.
    versions: Vec<(u64, New)>,
    now: u64,
    ticks: Vec<Tick>,
    /// The recording: the lines that were taken, and the versions between them.
    taken: String,
    refused: Vec<(String, &'static str)>,
    /// The addresses of the messages that no entry took.
    missed: Vec<String>,
    /// The lines that the entries of a `Serial` did not take.
    left_out: Vec<String>,
    opened: Vec<Vec<Peripheral>>,
    /// For each tick of `show` where the lamps stand.
    lights: Vec<Vec<(String, Levels)>>,
    coming: Option<New>,
    /// The engine may keep the old version of the program where it cannot go over to the new one.
    may_keep: bool,
}

impl Host for Rehearsed {
    fn begins(&mut self, _: &[Finding]) {}

    fn opens(&mut self, devices: &[Peripheral]) {
        self.opened.push(devices.to_vec());
    }

    fn comes_in(&mut self, k: u64) -> Option<Vec<Incoming>> {
        self.now = k;
        let now = self.incoming.iter().filter(|(of, _)| *of == k);
        (k < self.ends).then(|| now.map(|(_, of)| of.clone()).collect())
    }

    fn judged(&mut self, k: u64, _: &Incoming, line: &str, judged: Result<(), &'static str>) {
        match judged {
            Ok(()) => self.taken += &(script_line(k, line).unwrap() + "\n"),
            Err(reason) => self.refused.push((line.to_string(), reason)),
        }
    }

    fn passes_by(&mut self, _: &str, message: &Message) {
        self.missed.push(message.address.clone());
    }

    fn leaves_out(&mut self, _: &str, line: &str) {
        self.left_out.push(line.to_string());
    }

    fn gives(&mut self, tick: Tick) -> ControlFlow<()> {
        self.ticks.push(tick);
        ControlFlow::Continue(())
    }

    fn shines(&mut self, _: Vec<Falls>, lights: &[(&str, Levels)]) {
        let lights = lights.iter();
        let lights = lights.map(|(name, levels)| (name.to_string(), *levels));
        self.lights.push(lights.collect());
    }

    fn changes(&mut self) -> Option<New> {
        let is_next = |of: &mut (u64, New)| 2 * of.0 == self.now + 1;
        let next = self.versions.first_mut().is_some_and(is_next);
        self.coming = next.then(|| self.versions.remove(0).1);
        self.coming.clone()
    }

    fn changed(&mut self, change: Change<'_>, _: &[Finding]) {
        let New { text, confirm } = self.coming.take().expect("a version is on its way");
        match change {
            Change::Swapped { after } => {
                self.taken += &format!("{}\n{text}\n", swap_line(after, confirm));
            }
            Change::Kept { .. } if self.may_keep => {}
            _ => panic!("{change:?}"),
        }
    }
}

fn program(text: &str) -> Program<'_> {
    Program {
        text,
        size: Size::Unknown,
    }
}

/// Plays a program for so many ticks of `main` while this comes in.
fn played(text: &str, ticks: usize, incoming: Vec<(u64, Incoming)>) -> Rehearsed {
    changing(text, ticks, incoming, Vec::new())
}

fn changing(
    text: &str,
    ticks: usize,
    incoming: Vec<(u64, Incoming)>,
    versions: Vec<(u64, New)>,
) -> Rehearsed {
    let mut host = Rehearsed {
        incoming,
        ends: 2 * ticks as u64,
        versions,
        ..Rehearsed::default()
    };
    match play(&program(text), None, &mut host) {
        Outcome::Values { .. } => host,
        other => panic!("{text}\n{other:?}"),
    }
}

/// The ticks of a rehearsal of what a performance has recorded.
fn rehearsed(text: &str, host: &Rehearsed) -> Vec<Tick> {
    let recording = format!("{text}\n{}", host.taken);
    let ticks = Recording::of_block(&recording, host.ticks.len());
    match run(&program(&recording), &ticks) {
        Outcome::Values { ticks, .. } => ticks,
        other => panic!("{recording}\n{other:?}"),
    }
}

/// To the bit, which `==` of two Floats does not say.
fn same(one: &[Tick], other: &[Tick]) -> bool {
    format!("{one:?}") == format!("{other:?}")
}

fn message(address: &str, arguments: &[Argument]) -> Incoming {
    let message = Message {
        address: address.to_string(),
        arguments: arguments.to_vec(),
    };
    Incoming::Message("s".to_string(), message)
}

fn floats(of: &[f32]) -> Vec<Argument> {
    of.iter().map(|&x| Argument::Single(x)).collect()
}

fn text(of: &str) -> Argument {
    Argument::Text(of.to_string())
}

/// A program with an entry of each type that a message fills (DEVICE-08) and that the engine has.
const TYPES: &str = r#"(defrecord Ort (wo Vec3) (nummer Int))
(defrecord Spur (name String) (punkte (List Vec2)))
(defenum Befehl (Los) (Tempo (v Float)) (Zu (ort Ort) (hell Color)) (Alle (von (List Int))))
(OscIn s :port 9000 :out [
  (zahl Float :init 0.0) (ganz Int :init 0) (wahr Bool :init false) (wort String :init "")
  (v2 Vec2 :init (vec2 0.0 0.0)) (v3 Vec3 :init (vec3 0.0 0.0 0.0))
  (i2 IVec2 :init (ivec2 0 0)) (i3 IVec3 :init (ivec3 0 0 0)) (farbe Color :init (rgb 0.0 0.0 0.0))
  (ort Ort :init (Ort :wo (vec3 0.0 0.0 0.0) :nummer 0)) (spur Spur :init (Spur :name "" :punkte (list Vec2)))
  (liste (List Float) :init (list Float)) (orte (Events (List Ort)))
  (knopf (Events Unit)) (befehl (Events Befehl)) (schlag (Events Float)) (mensch (Events Body))
  (finger (Events TouchPoint)) (regler (Events ControlChange)) (taste (Events NoteEvent))])
(send (port s zahl) -> zahl) (send (port s ganz) -> ganz) (send (port s wahr) -> wahr)
(send (port s wort) -> wort) (send (port s v2) -> v2) (send (port s v3) -> v3)
(send (port s i2) -> i2) (send (port s i3) -> i3) (send (port s farbe) -> farbe)
(send (port s ort) -> ort) (send (port s spur) -> spur) (send (port s liste) -> liste)
(send (count (port s orte)) -> orte) (send (count (port s knopf)) -> knopf)
(send (count (port s befehl)) -> befehl) (send (count (port s schlag)) -> schlag)
(for-each [k (port s mensch)] (send k -> mensch))
(for-each [f (port s finger)] (send f -> finger)) (for-each [r (port s regler)] (send r -> regler))
(for-each [t (port s taste)] (send t -> taste))
(send (ready? s) -> bereit)"#;

/// The addresses of its entries, and of the cases of one.
const ADDRESSES: [&str; 24] = [
    "/zahl",
    "/ganz",
    "/wahr",
    "/wort",
    "/v2",
    "/v3",
    "/i2",
    "/i3",
    "/farbe",
    "/ort",
    "/spur",
    "/liste",
    "/orte",
    "/knopf",
    "/befehl/Los",
    "/befehl/Tempo",
    "/befehl/Zu",
    "/befehl/Alle",
    "/schlag",
    "/mensch",
    "/finger",
    "/regler",
    "/taste/NoteOn",
    "/taste/NoteOff",
];

/// What a sender may send, whatever the entry is: each fits some of them.
fn arguments() -> Vec<Vec<Argument>> {
    use Argument::{Double, Other, Single, Truth, Whole};
    let ort = [Single(0.1), Double(0.1), Whole(-3), Whole(7)];
    let mut zu = ort.to_vec();
    zu.extend(floats(&[0.5, 0.25, -0.0, 0.5]));
    vec![
        vec![],
        vec![Whole(0)],
        vec![Whole(1)],
        vec![Whole(i64::from(i32::MIN))],
        vec![Whole(1 << 40)],
        vec![Single(1.0)],
        vec![Single(-0.0)],
        vec![Single(f32::MIN_POSITIVE / 8.0)],
        vec![Single(f32::MAX)],
        vec![Single(f32::NAN)],
        vec![Double(1e39)],
        vec![Truth(true)],
        vec![Truth(false)],
        vec![Other],
        vec![text("")],
        vec![text("zwei \"Worte\"\\\n\t")],
        vec![text("Hänsel"), Whole(1), Whole(2)],
        vec![text("Ha\u{308}nsel")],
        vec![Whole(1), Whole(2)],
        vec![Whole(1), Whole(2), Whole(3)],
        floats(&[0.1, -0.0]),
        floats(&[0.1, 1e-30, 2.0]),
        floats(&[0.5, -0.0, 2.0, 1.0]),
        floats(&[0.5, -0.0, 0.1, 0.0]),
        floats(&[0.5, -0.0, 0.1, -0.0]),
        floats(&[0.0, 0.3, 0.1, -0.7]),
        ort.to_vec(),
        [ort, [Whole(1), Whole(2), Whole(3), Whole(4)]].concat(),
        zu,
        [vec![Whole(1)], floats(&[0.1; 12])].concat(),
        vec![Single(1.0), Other],
    ]
}

#[test]
fn what_a_message_becomes_is_what_its_recording_says() {
    let mut delivered = [0; ADDRESSES.len()];
    for arguments in arguments() {
        let all = ADDRESSES.iter().zip(1..);
        let all = all.map(|(address, k)| (k, message(address, &arguments)));
        let host = played(TYPES, 12, all.collect());
        assert!(same(&host.ticks, &rehearsed(TYPES, &host)), "{arguments:?}");
        assert_eq!(host.refused, [], "{arguments:?}");
        for (address, count) in ADDRESSES.iter().zip(&mut delivered) {
            let entry = address[1..].split('/').next().unwrap();
            let is_its = |line: &&str| line.contains(&format!(" s {entry}"));
            *count += host.taken.lines().filter(is_its).count();
        }
    }
    assert!(delivered.iter().all(|&count| count > 0), "{delivered:?}");
}

/// DEVICE-12, DEVICE-15, DEVICE-16: a message that fits nothing changes nothing, and is no sign of life. That of a
/// button that is let go nobody has to hear of.
#[test]
fn what_no_entry_takes_changes_nothing() {
    let silent = played(TYPES, 4, Vec::new());
    let nothing = [
        ("/fremd", vec![Argument::Whole(1)]),
        ("/zahl/x", floats(&[1.0])),
        ("/zahlen", floats(&[1.0])),
        ("/zahl", vec![text("1.0")]),
        ("/zahl", floats(&[1.0, 2.0])),
        ("/v3", floats(&[1.0, 2.0])),
        ("/befehl", vec![]),
        ("/befehl/Fremd", vec![]),
        ("/orte", vec![Argument::Whole(1)]),
    ];
    for (address, arguments) in nothing {
        let host = played(TYPES, 4, vec![(1, message(address, &arguments))]);
        assert!(same(&host.ticks, &silent.ticks), "{address}");
        assert_eq!(host.missed, [address]);
    }
    let is_let_go = [
        Argument::Whole(0),
        Argument::Single(0.0),
        Argument::Single(-0.0),
        Argument::Double(0.0),
        Argument::Truth(false),
    ];
    for argument in is_let_go {
        for address in ["/knopf", "/befehl/Los"] {
            let of = [argument.clone()];
            let host = played(TYPES, 4, vec![(1, message(address, &of))]);
            assert!(same(&host.ticks, &silent.ticks), "{address} {argument:?}");
            assert!(host.missed.is_empty() && host.taken.is_empty());
        }
    }
    // Something else makes one: another device, too.
    let host = played(TYPES, 4, vec![(1, message("/knopf", &[]))]);
    assert!(!same(&host.ticks, &silent.ticks));
    let host = played(
        "(OscIn s :port 1 :out [])\n1",
        2,
        vec![(1, message("/x", &[]))],
    );
    assert_eq!(host.missed, ["/x"]);
}

/// DEVICE-02, DEVICE-03: whether an entry has its address from its name or from `:at`, and whoever else has it.
#[test]
fn an_entry_takes_the_messages_with_its_address() {
    let of = |out: &str| {
        format!("(OscIn s :port 9000 :out [{out}])\n[(port s a) (float (count (port s b)))]")
    };
    let come = |address: &str| vec![(1, message(address, &floats(&[0.5])))];
    let own = played(&of("(a Float :init 0.0) (b (Events Float))"), 3, come("/a"));
    let at = r#"(a Float :init 0.0 :at "/tor/x\"") (b (Events Float))"#;
    let at = played(&of(at), 3, come("/tor/x\""));
    assert!(same(&own.ticks, &at.ticks));
    let both = r#"(a Float :init 0.0) (b (Events Float) :at "/a")"#;
    let both = played(&of(both), 3, come("/a"));
    assert_eq!(both.taken.lines().count(), 2);
    let twice = [
        message("/a", &floats(&[0.5])),
        message("/b", &floats(&[0.5])),
    ];
    let twice = twice.into_iter().map(|of| (1, of)).collect();
    let twice = played(&of("(a Float :init 0.0) (b (Events Float))"), 3, twice);
    assert!(same(&both.ticks, &twice.ticks));
}

/// DEVICE-11, RASTER-53: the four numbers of a colour are its channels as they are held, to the bit.
#[test]
fn a_colour_has_the_channels_that_come() {
    let of = "(OscIn s :port 9000 :out [(c Color :init (rgb 0.0 0.0 0.0)) \
              (r Float :init 0.0) (g Float :init 0.0) (b Float :init 0.0) (a Float :init 1.0)])\n";
    let colour = format!("{of}(let [c (port s c)] [c.r c.g c.b c.a])");
    let numbers = format!("{of}[(port s r) (port s g) (port s b) (port s a)]");
    for channels in [
        [0.1, 1.5, -0.25, 1.0],
        [0.1, 0.0, -0.0, 0.25],
        [0.1, 0.0, -0.0, 0.0],
        [0.1, 0.0, -0.0, -0.0],
        [0.1, 0.0, -0.0, -2.0],
        [1e-30, 1e30, 0.1, 1e30],
    ] {
        let one = played(&colour, 3, vec![(1, message("/c", &floats(&channels)))]);
        let each = ["/r", "/g", "/b", "/a"].into_iter().zip(channels);
        let each = each.map(|(address, x)| (1, message(address, &floats(&[x]))));
        let each = played(&numbers, 3, each.collect());
        assert!(same(&one.ticks, &each.ticks), "{channels:?}");
    }
}

/// DEVICE-61: a text is the same however its sender composes the characters.
#[test]
fn a_text_comes_in_one_form() {
    let of = |word: &str| played(TYPES, 3, vec![(1, message("/wort", &[text(word)]))]);
    assert!(same(&of("Ha\u{308}nsel").ticks, &of("H\u{e4}nsel").ticks));
}

/// A program with an entry of each type of a day or a time (DEVICE-08).
const TIMES: &str = r#"(defrecord Termin (tag Date) (von TimeOfDay) (seit WallTime) (pausen (List TimeOfDay)))
(OscIn s :port 9000 :out [
  (tag Date :init 2026-01-01) (um TimeOfDay :init 18:00) (tage (List Date) :init [2026-01-01])
  (punkte (List WallTime) :init (list WallTime)) (wann (Events WallTime)) (termin (Events Termin))
  (heute (Events Weekday))])
(send (port s tag) -> tag) (send (port s um) -> um) (send (port s tage) -> tage)
(send (port s punkte) -> punkte) (send (port s termin) -> termin) (send (port s heute) -> heute)
(port s wann)"#;

/// The computer is an hour ahead of UTC.
const CLOCK: &str = "wall-clock 2026-12-24T18:29:50+01:00";

/// TIME-40, TIME-41, DEVICE-96: days and times come in as text, a point of the wall clock also as a number, and the
/// recording says the same of them.
#[test]
fn days_and_times_come_in() {
    use Argument::{Double, Other, Single, Truth, Whole};
    let point = 1_797_965_241;
    let points = [
        Whole(point),
        Whole(point * 1000),
        Double(point as f64),
        text("1797965241"),
        text("2026-12-22T18:47:21Z"),
        text("22.12.2026 19:47:21"),
        text("2026-12-23 00:17:21+05:30"),
    ];
    // Each group says one and the same.
    let groups = [
        ("/wann", points.to_vec()),
        ("/punkte", points.to_vec()),
        (
            "/tag",
            vec![text("2026-02-01"), text("1.2.2026"), text("01.02.2026")],
        ),
        ("/tage", vec![text("2026-02-01"), text("1.2.2026")]),
        (
            "/um",
            vec![text("08:30"), text("8:30:00"), text("08:30:00")],
        ),
    ];
    let silent = played(TIMES, 4, Vec::new());
    let clock = (0, Incoming::Line(CLOCK.into()));
    let with = |address: &str, arguments: &[Argument]| {
        let host = played(
            TIMES,
            4,
            vec![clock.clone(), (1, message(address, arguments))],
        );
        assert!(
            same(&host.ticks, &rehearsed(TIMES, &host)),
            "{address} {arguments:?}"
        );
        host
    };
    for (address, arguments) in &groups {
        let first = with(address, &arguments[..1]);
        assert!(!same(&first.ticks, &silent.ticks), "{address}");
        for argument in &arguments[1..] {
            let other = with(address, std::slice::from_ref(argument));
            assert!(same(&first.ticks, &other.ticks), "{address} {argument:?}");
        }
        let nothing = [
            Single(1.0),
            Truth(true),
            Other,
            Double(f64::NAN),
            Double(1e300),
        ];
        let texts = ["", "gestern", "2026-02-30", "24:00", "2026-02-30 08:30"].map(text);
        for argument in nothing.into_iter().chain(texts) {
            let host = with(address, std::slice::from_ref(&argument));
            assert_eq!(host.missed, [*address], "{argument:?}");
            assert!(same(&host.ticks, &silent.ticks), "{address} {argument:?}");
        }
    }
    // To a microsecond, at both ends of what a leaf can write, and none at all.
    for argument in [
        Double(point as f64 + 0.123_456),
        text("2026-12-22T18:47:21.000001Z"),
        text("2026-12-22T18:47:21.999999Z"),
        text("1965-03-02 04:05:06.5"),
        text("0001-01-01 01:00"),
        text("9999-12-31 23:59:59.999999"),
    ] {
        assert!(with("/wann", &[argument]).refused.is_empty());
    }
    let termin = [
        text("1.2.2026"),
        text("8:30"),
        Whole(point),
        text("9:00"),
        text("9:30"),
    ];
    for (address, arguments) in [
        ("/tage", &termin[..0]),
        ("/punkte", &[]),
        ("/termin", &termin),
        ("/termin", &termin[..3]),
        ("/heute/Friday", &[]),
    ] {
        let host = with(address, arguments);
        assert_eq!(host.taken.lines().count(), 2, "{address}");
        // A list without points is what that entry begins with.
        let is_the_start = address == "/punkte";
        assert_eq!(same(&host.ticks, &silent.ticks), is_the_start, "{address}");
    }
}

/// TIME-34: where a clock is set back it shows an hour twice, and where it is set forward it jumps over one. A line
/// names each point, also the second of two and where the change lies in the middle of a second.
#[test]
fn a_point_beside_a_change_of_the_clocks_comes_in() {
    for fraction in ["", ".1", ".5"] {
        let clock = format!(
            "wall-clock 2026-10-25T00:30+02:00, 2026-10-25T02:00:00{fraction}+01:00, 2027-03-28T03:00:00{fraction}+02:00"
        );
        let clock = (0, Incoming::Line(clock));
        let mut before: Option<Rehearsed> = None;
        // From an hour before each change to two hours behind it, each to a fraction of a second.
        let near = |change: f64| (-4..8).map(move |quarter| change + 900.0 * f64::from(quarter));
        for point in near(1_792_890_000.25).chain(near(1_806_195_600.75)) {
            let come = vec![
                clock.clone(),
                (1, message("/wann", &[Argument::Double(point)])),
            ];
            let host = played(TIMES, 4, come);
            assert!(
                host.refused.is_empty() && host.taken.lines().count() == 2,
                "{point}"
            );
            assert!(
                same(&host.ticks, &rehearsed(TIMES, &host)),
                "{}",
                host.taken
            );
            if let Some(before) = before {
                assert!(!same(&host.ticks, &before.ticks), "{point}");
            }
            before = Some(host);
        }
    }
}

/// TIME-33: only with the time zone of the computer does a program name a point of the wall clock. Where no line has
/// said it, the program goes on without the message.
#[test]
fn a_point_needs_the_zone_of_the_computer() {
    let silent = played(TIMES, 4, Vec::new());
    let point = |of: &str| (1, message("/wann", &[text(of)]));
    for of in ["2026-12-22T18:47:21Z", "2026-12-22 18:47", "1797965241"] {
        let host = played(TIMES, 4, vec![point(of)]);
        assert_eq!((host.refused.len(), host.missed.len()), (1, 0), "{of}");
        assert!(same(&host.ticks, &silent.ticks));
    }
    let clock = Incoming::Line(CLOCK.into());
    let far = [(0, clock.clone()), point("9223372036854775807000")];
    assert_eq!(played(TIMES, 4, far.to_vec()).refused.len(), 1);
    // Only the fraction of a second is written with `seconds`.
    let own = format!("(defop seconds [(x Float)] -> Float x)\n{TIMES}");
    let come = [point("1797965241.5"), point("1797965241")];
    let host = played(&own, 4, [vec![(0, clock)], come.to_vec()].concat());
    assert_eq!((host.refused.len(), host.taken.lines().count()), (1, 2));
    // DEVICE-12: what has an argument too many is for no entry, whether the zone is known or not.
    let two = message("/wann", &[text("2026-12-22 18:47"), text("x")]);
    let host = played(TIMES, 4, vec![(1, two)]);
    assert_eq!((host.refused.len(), host.missed.len()), (0, 1));
}

/// A line writes some values with names of the library: where the program means something else by one of them, the
/// value is not taken, and any other is.
#[test]
fn a_name_that_the_program_defines_writes_no_value() {
    let own = "(defop vec2 [(x Float) (y Float)] -> Float x)\n\
               (OscIn s :port 9000 :out [(a Vec3 :init (vec3 0.0 0.0 0.0)) (b (Events Vec2))])\n\
               (send (count (port s b)) -> b)\n(port s a)";
    let come = [
        (1, message("/a", &floats(&[1.0, 2.0, 3.0]))),
        (1, message("/b", &floats(&[1.0, 2.0]))),
    ];
    let host = played(own, 2, come.to_vec());
    assert_eq!(host.taken.lines().count(), 1);
    assert_eq!(host.refused.len(), 1);
    assert!(same(&host.ticks, &rehearsed(own, &host)));
}

/// A record or a case of the program can have the name of one of the library, which it hides (MOD-30): a line writes
/// the program's by this name, and the library's not at all.
#[test]
fn a_type_with_a_name_of_the_library_comes_in() {
    let own = "(defenum Tag (Friday) (Andere (x Float)))\n(defrecord Hit (x Int))\n\
               (OscIn s :port 9000 :out [(tag (Events Tag)) (heute (Events Weekday)) (ort (Events Hit)) \
                 (orte (List Hit) :init [(Hit :x 1)])])\n\
               (send (count (port s tag)) -> a) (send (count (port s heute)) -> b) (send (port s ort) -> c)\n\
               (port s orte)";
    let none = [
        message("/orte", &[]),
        message("/tag/Friday", &[]),
        message("/tag/Andere", &floats(&[0.5])),
    ];
    for (come, refused) in none.map(|of| (of, 0)).into_iter().chain([
        (message("/heute/Monday", &[]), 0),
        (message("/heute/Friday", &[]), 1),
        (message("/ort", &[Argument::Whole(3)]), 0),
    ]) {
        let host = played(own, 3, vec![(1, come.clone())]);
        assert_eq!(host.refused.len(), refused, "{come:?}");
        assert!(same(&host.ticks, &rehearsed(own, &host)), "{come:?}");
    }
}

/// The recording stands behind the last module of the text, which reads it, and what that one does not see the module of
/// the device (ADR-0186): a value with a type of the program comes in unless the last module means another one by its name.
#[test]
fn the_last_module_reads_what_comes_in() {
    let of = |behind: &str| {
        format!(
            "(module haupt)\n(defrecord Ort (x Int))\n(defop rgb [(r Float) (g Float) (b Float)] -> Color \
               (rgba b g r 1.0))\n\
             (OscIn s :port 9000 :out [(ort (Events Ort)) (orte (List Ort) :init [(Ort :x 1)]) (n Int :init 0) \
               (farbe (Events Color)) (v (Events Vec2))])\n\
             (send (port s ort) -> a) (send (port s farbe) -> b) (send (port s v) -> c) (send (port s n) -> d)\n\
             (port s orte){behind}"
        )
    };
    let come = [
        message("/ort", &[Argument::Whole(3)]),
        message("/orte", &[]),
        message("/orte", &[Argument::Whole(4)]),
        message("/n", &[Argument::Whole(5)]),
        message("/v", &floats(&[0.5, 0.25])),
        message("/farbe", &floats(&[0.5, 0.25, 0.125, 1.0])),
    ];
    let come = come.map(|of| (1, of)).to_vec();
    for (behind, taken) in [
        ("", 5),
        ("\n;; ---\n(module entwurf)\n(use haupt)", 5),
        // Behind a prefix, and where nobody uses `haupt`, its `rgb` hides none of the library, with which a colour is
        // written.
        ("\n;; ---\n(module entwurf)\n(use haupt :as h)", 6),
        ("\n;; ---\n(module entwurf)", 6),
        ("\n;; ---\n(module entwurf)\n(defrecord Ort (y Int))", 3),
        (
            "\n;; ---\n(module entwurf)\n(defop vec2 [(x Float)] -> Float x)",
            5,
        ),
        // Beside a module that is not there it sees the same (MOD-01, MOD-46).
        ("\n;; ---\n(module entwurf)\n(use haupt fehlt)", 5),
    ] {
        let text = of(behind);
        let host = played(&text, 3, come.clone());
        assert_eq!(host.taken.lines().count(), taken, "{behind}");
        assert_eq!(host.refused.len(), come.len() - taken, "{behind}");
        assert!(same(&host.ticks, &rehearsed(&text, &host)), "{behind}");
    }
}

/// A device, its entries and their types can stand in a module of their own (MOD-13 to MOD-15): what comes in
/// from it gives the same in the recording, where the last module sees the types, also behind a prefix (MOD-21), and where
/// it sees nothing of that name (ADR-0186).
#[test]
fn a_device_in_a_module_takes_what_comes_in() {
    let first = |uses: &str| {
        format!(
            "(module haupt)\n(use technik)\n{uses}(defop s [] -> Float 0.5)\n\
             (send (port s ort) -> a) (send (port s wahl) -> b) (send (port s orte) -> c)\n\
             [(if (ok? s) (s) 0.0) (port s pegel)]"
        )
    };
    let devices = "\n;; ---\n(module technik)\n(defrecord Ort (x Int))\n(defenum Wahl (An) (Zu (ort Ort)))\n\
                   (OscIn s :port 9000 :out [(ort (Events Ort)) (wahl (Events Wahl)) (orte (Events (List Ort))) \
                     (pegel Float :init 0.0)])";
    let come = [
        message("/ort", &[Argument::Whole(3)]),
        message("/wahl/An", &[]),
        message("/wahl/Zu", &[Argument::Whole(4)]),
        message("/orte", &[]),
        message("/pegel", &floats(&[0.25])),
        Incoming::Gone("s".to_string()),
    ];
    let come = come.map(|of| (1, of)).to_vec();
    for (uses, last, taken) in [
        ("", "", 6),
        ("(use bild)\n", "\n;; ---\n(module bild)\n(use technik)", 6),
        (
            "(use bild)\n",
            "\n;; ---\n(module bild)\n(use technik :as t)\n(defrecord Ort (y Int))",
            6,
        ),
        (
            "(use bild :as b)\n",
            "\n;; ---\n(module bild)\n(use technik :only [An Zu Wahl])",
            6,
        ),
        ("(use bild)\n", "\n;; ---\n(module bild)", 6),
        (
            "(use bild)\n",
            "\n;; ---\n(module bild)\n(defrecord Ort (y Int))",
            3,
        ),
    ] {
        let text = [&first(uses), devices, last].concat();
        let host = played(&text, 3, come.clone());
        assert_eq!(host.taken.lines().count(), taken, "{last}");
        assert_eq!(host.refused.len(), come.len() - taken, "{last}");
        assert!(same(&host.ticks, &rehearsed(&text, &host)), "{last}");
    }
}

/// What the command and MCP let play has a module behind the others that sees each of them behind its name (MOD-21):
/// so a value comes in whichever module is the last one, also where two of them have a type of that name and where
/// one calls something `vec2`, and it gives the same in the recording (ZS-10).
#[test]
fn no_module_has_to_see_what_comes_in() {
    let devices = "(defrecord Ort (x Int) (wo Vec2))\n\
                   (OscIn s :port 9000 :out [(ort (Events Ort)) (orte (Events (List Ort)))])";
    let come = [
        message("/ort", &floats(&[3.0, 0.5, 0.25])),
        message(
            "/ort",
            &[&[Argument::Whole(3)][..], &floats(&[0.5, 0.25])].concat(),
        ),
        message("/orte", &[]),
    ];
    let come = come.map(|of| (1, of)).to_vec();
    for (technik, bild, behind) in [
        ("technik", "bild", ""),
        (
            "technik",
            "bild",
            "\n(defrecord Ort (y Int))\n(defop vec2 [(x Float)] -> Float x)",
        ),
        ("outside", "bild", ""),
        ("geraete.osc", "geraete-osc", ""),
    ] {
        let block = format!(
            "(module haupt)\n(use {technik})\n(use {bild})\n(send (port s ort) -> a)\n(send (port s orte) -> b)\n\
             ;; ---\n(module {technik})\n{devices}\n;; ---\n(module {bild}){behind}"
        );
        // Without that module those are lost for whose type `bild` has another meaning.
        let lost = if behind.is_empty() { 0 } else { 2 };
        assert_eq!(
            played(&block, 3, come.clone()).refused.len(),
            lost,
            "{block}"
        );
        let text = project(&block).performing().text().to_string();
        let host = played(&text, 3, come.clone());
        // An `Int` is no `Float` (DEVICE-13).
        assert_eq!(host.taken.lines().count(), 2, "{text}");
        assert!(host.refused.is_empty(), "{text}");
        assert!(same(&host.ticks, &rehearsed(&text, &host)), "{text}");
    }
}

/// A type that its module keeps to itself (MOD-26), or one of a root without a name, which no `use` can name (MOD-46), has
/// the name in a line that it has where the device stands (ADR-0186). So its value comes in, and it does in the recording,
/// too (ZS-10).
#[test]
fn what_only_the_module_of_a_device_sees_comes_in() {
    let devices = "(defrecord Ort (x Int))\n(defenum Person (Gast) (Kind (alter Int)))\n\
                   (OscIn s :port 9000 :out [(ort (Events Ort)) (wer (Events Person)) (n (Events Int))])";
    let reads = "(send (port s ort) -> a)\n(send (port s wer) -> b)\n(send (port s n) -> c)";
    let come = [
        message("/wer/Kind", &[Argument::Whole(3)]),
        message("/wer/Gast", &[]),
        message("/n", &[Argument::Whole(4)]),
        message("/ort", &[Argument::Whole(5)]),
    ];
    let come = come.map(|of| (1, of)).to_vec();
    for block in [
        format!(
            "(module a)\n(use b)\n{reads}\n;; ---\n(module b :private [Ort Person])\n{devices}"
        ),
        format!("(use b)\n{devices}\n{reads}\n;; ---\n(module b)"),
        // Anyone may name these.
        format!("(module a)\n(use b)\n{reads}\n;; ---\n(module b)\n{devices}"),
        format!("(module a)\n(use b)\n{devices}\n{reads}\n;; ---\n(module b)"),
    ] {
        let text = project(&block).performing().text().to_string();
        let host = played(&text, 4, come.clone());
        assert!(host.refused.is_empty(), "{text}: {:?}", host.refused);
        assert_eq!(host.taken.lines().count(), come.len(), "{text}");
        assert!(same(&host.ticks, &rehearsed(&text, &host)), "{text}");
    }
}

/// What a third module keeps to itself, neither the last module sees nor the one where the device stands. So no line can
/// name it, and the host hears of it.
#[test]
fn what_no_line_can_name_does_not_come_in() {
    let block = "(module a)\n(use b)\n(OscIn s :port 9000 :out [(paar (Events Paar)) (n (Events Int))])\n1\n\
                 ;; ---\n(module b)\n(defrecord Ort (x Int))\n(defrecord Paar (von Ort))";
    let come = [
        message("/paar", &[Argument::Whole(3)]),
        message("/n", &[Argument::Whole(4)]),
    ];
    let come = come.map(|of| (1, of)).to_vec();
    for (block, comes_in) in [
        (block.to_string(), 2),
        (block.replace("(module b)", "(module b :private [Ort])"), 1),
    ] {
        let text = project(&block).performing().text().to_string();
        let host = played(&text, 3, come.clone());
        assert_eq!(
            host.taken.lines().count(),
            comes_in,
            "{text}: {:?}",
            host.refused
        );
        assert_eq!(host.refused.len(), 2 - comes_in, "{text}");
        assert!(same(&host.ticks, &rehearsed(&text, &host)), "{text}");
    }
}

/// DEVICE-43, DEVICE-52: a device that goes and comes back does so in the recording, too, and what comes from it
/// while it is gone the program does not hear.
#[test]
fn a_device_that_goes_is_gone_in_the_recording() {
    let of = "(OscIn s :port 9000 :timeout 0.03 :out [(pegel Float :init 0.25) (a (Events Float))])\n\
              (send (port s pegel) -> pegel) (send (count (port s a)) -> a) (send (ok? s) -> da)\n\
              (send (seconds (age s)) -> alter)";
    let (gone, back) = (|| Incoming::Gone("s".into()), || Incoming::Back("s".into()));
    let pegel = |x: f32| message("/pegel", &floats(&[x]));
    let incoming = vec![
        (0, gone()),
        (1, pegel(0.5)),
        (3, back()),
        (4, pegel(0.75)),
        (4, message("/a", &floats(&[1.0]))),
        (7, gone()),
        (9, back()),
    ];
    let host = played(of, 9, incoming);
    assert_eq!(host.refused.len(), 1);
    assert!(same(&host.ticks, &rehearsed(of, &host)));
    let values = |k: usize| format!("{:?}", host.ticks[k].effects);
    // It is there.
    assert_ne!(values(2), values(1));
}

/// GONE-01: an output that the program names itself keeps its last value when its device goes, whatever it is called.
#[test]
fn an_output_that_the_program_names_keeps_its_value() {
    let gone = (3, Incoming::Gone("s".into()));
    for declared in ["Float :init 0.0", "(Events Float)"] {
        let ticks = |name: &str| {
            let of = format!("(OscIn s :port 9000 :out [({name} {declared})])\n(port s {name})");
            let number = (1, message(&format!("/{name}"), &floats(&[0.5])));
            let host = played(&of, 5, vec![number, gone.clone()]);
            assert_eq!(host.refused, [], "{of}");
            assert!(same(&host.ticks, &rehearsed(&of, &host)), "{of}");
            host.ticks
        };
        for name in ["level", "held", "audio", "bodies", "notes"] {
            assert!(same(&ticks(name), &ticks("zahl")), "{name} {declared}");
        }
    }
}

const BUTTONS: &str = "(Gpio g :pin 17) (Keyboard t) (AudioIn m)\n\
    (Serial a :device \"COM3\" :out [(wert Int :init 1) (zeile (Events String))])\n\
    (send (port t held) -> tasten) (send (if (port g held) 1 0) -> knopf) (send (port m level) -> pegel)\n\
    (for-each [k (port t released)] (send k -> los)) (send (count (port g released)) -> auf)\n\
    (send (port a wert) -> zahl) (for-each [z (port a zeile)] (send z -> text))\n\
    (Tracker k) (send (port k bodies) -> leute)";

/// Lines as they are typed, each for its tick of `show`.
fn typed(lines: &[(u64, &str)]) -> Vec<(u64, Incoming)> {
    let lines = lines.iter();
    let lines = lines.map(|(k, line)| (*k, Incoming::Line(line.to_string())));
    lines.collect()
}

/// Two persons before a tracker, the fields of the second in another order.
const PERSONS: &str = "k bodies [(Body :id 1 :pos (vec3 0.0 0.0 2.0) :head (vec3 0.0 0.625 2.0) \
    :hand-left (vec3 -0.25 0.0 2.0) :hand-right (vec3 0.5 0.75 1.5)) (Body :hand-right (vec3 1.0 0.5 2.0) \
    :head (vec3 1.0 0.75 2.5) :id 2 :pos (vec3 1.0 0.0 2.5) :hand-left (vec3 0.75 0.0 2.5))]";

/// DEVICE-42, DEVICE-43, TRACK-11: a device that goes lets go of what it holds, as if it had said so itself, also where
/// another version has come in the meantime; at another output holds what it gave last (DEVICE-40).
#[test]
fn a_device_that_goes_lets_go_of_what_it_holds() {
    let held = [
        (1, "t held [\"a\" \"b\"]"),
        (1, "g held true"),
        (2, "m level 0.5"),
        (2, "a wert 7"),
        (3, "a zeile \"ab\""),
        (3, PERSONS),
    ];
    let goes = [
        (8, "t :gone"),
        (8, "g :gone"),
        (8, "m :gone"),
        (8, "a :gone"),
        (8, "k :gone"),
    ];
    let says_so = [
        (8, "t released \"a\""),
        (8, "t released \"b\""),
        (8, "t held (list String)"),
        (8, "g released"),
        (8, "g held false"),
        (8, "m level 0.0"),
        (8, "k bodies (list Body)"),
    ];
    let one = played(BUTTONS, 7, typed(&[&held[..], &goes].concat()));
    let other = played(BUTTONS, 7, typed(&[&held[..], &says_so].concat()));
    assert_eq!([&one.refused, &other.refused], [&[][..], &[]]);
    assert!(same(&one.ticks, &other.ticks));
    let effects = |k: usize| format!("{:?}", one.ticks[k].effects);
    assert_ne!(effects(4), effects(5));
    let version = New {
        text: format!("{BUTTONS}\n(send 1 -> mehr)"),
        confirm: false,
    };
    let after = changing(
        BUTTONS,
        7,
        typed(&[&held[..], &goes].concat()),
        vec![(3, version)],
    );
    for (one, after) in one.ticks.iter().zip(&after.ticks) {
        assert!(after.effects.starts_with(&one.effects), "{one:?} {after:?}");
    }
}

/// ZS-10: what buttons, keys and microphones do is in the recording. One that is gone does nothing, nor does one
/// without the port that it says.
#[test]
fn what_is_pressed_is_in_the_recording() {
    let lines = [
        (0, "g pressed"),
        (1, "g :gone"),
        (2, "g held true"),
        (3, "g :back"),
        (3, "g held true"),
        (4, "t released \"ü\""),
        (4, "t text 1"),
        (5, "t losgelassen \"a\""),
        (6, "m audio 0.0"),
        (6, "m level 1.0"),
        (7, "a zeile \"x\\ny\""),
        (7, "a zeile \"z\""),
        (7, PERSONS),
        (8, "k bodies [1]"),
        (8, "k leute (list Body)"),
        (9, "k :gone"),
        (10, "k bodies (list Body)"),
    ];
    let host = played(BUTTONS, 6, typed(&lines));
    assert!(same(&host.ticks, &rehearsed(BUTTONS, &host)));
    let refused = host.refused.iter().map(|(line, _)| line.as_str());
    let expected = [
        "g held true",
        "t text 1",
        "t losgelassen \"a\"",
        "k bodies [1]",
        "k leute (list Body)",
        "k bodies (list Body)",
    ];
    assert!(refused.eq(expected), "{:?}", host.refused);
}

/// Who sends more than the program can keep for a slow island loses messages, and the program goes on. So does one
/// that sends more in a tick.
#[test]
fn no_sender_ends_the_run() {
    let slow = "(OscIn s :port 9000 :out [(w String :init \"\") (e (Events Unit))])\n\
                (defisland langsam :tick 1 :out [(n Int :init 0)] (send 1 -> n))\n\
                (count (port s e))";
    let long = message("/w", &[text(&"x".repeat(60_000))]);
    for (ticks, each) in [(1..80, 2), (3..4, 200)] {
        let mut incoming: Vec<_> = ticks
            .flat_map(|k| std::iter::repeat_n((k, long.clone()), each))
            .collect();
        incoming.push((100, message("/e", &[])));
        let host = played(slow, 60, incoming);
        assert_eq!(host.ticks.len(), 60);
        assert!(host.refused.iter().any(|of| of.1.contains("more messages")));
        assert!(same(&host.ticks, &rehearsed(slow, &host)));
    }
}

/// DEVICE-55: an island and a device can take each other's place under one name, as the one that stands for a sensor
/// at home and the sensor; what is new begins with its start value.
#[test]
fn a_device_takes_the_place_of_an_island() {
    let island = "(defisland s :tick 60 :out [(x Float :init 0.0)] (send 1.0 -> x))\n(port s x)";
    let device = "(OscIn s :port 9000 :out [(x Float :init 0.5)])\n(port s x)";
    for [first, then] in [[island, device], [device, island]] {
        let new = New {
            text: then.to_string(),
            confirm: true,
        };
        let host = changing(first, 6, Vec::new(), vec![(3, new)]);
        let alone = played(then, 3, Vec::new());
        assert!(same(&host.ticks[3..], &alone.ticks), "{then}");
    }
}

/// What a sender writes reaches the terminal of who plays as characters alone.
#[test]
fn a_text_from_outside_gives_a_terminal_no_order() {
    let hostile = "\u{1b}]0;x\u{7}\u{1b}[2J\u{202E}\u{9b}1m";
    let message = Message {
        address: format!("/{hostile}"),
        arguments: vec![text(hostile)],
    };
    for shown in [
        as_text(&Value::String(hostile.to_string())),
        message.to_string(),
    ] {
        let mut chars = shown.chars();
        assert!(
            chars.all(|c| !c.is_control() && c != '\u{202E}'),
            "{shown:?}"
        );
        assert!(shown.contains("[2J"));
    }
}

/// DEVICE-40, DEVICE-54: over a swap the host has the same device where only its entries or its `:timeout` change,
/// and one that it opens again keeps what it gave, too.
#[test]
fn a_device_goes_on_in_another_version() {
    let of = |port: u16, more: &str| {
        format!("(OscIn s :port {port} {more}:out [(a Float :init 0.0)])\n(port s a)")
    };
    let first = of(9000, "");
    let versions = [of(9000, ":timeout 1.0 "), of(9001, "")];
    let versions = versions.into_iter().zip([2, 4]);
    let versions = versions.map(|(text, after)| {
        (
            after,
            New {
                text,
                confirm: false,
            },
        )
    });
    let come = vec![
        (1, message("/a", &floats(&[0.5]))),
        (9, message("/a", &floats(&[0.75]))),
    ];
    let without = played(&first, 7, come.clone());
    let host = changing(&first, 7, come, versions.collect());
    assert!(same(&host.ticks, &without.ticks));
    let [before, same, other] = host.opened.as_slice() else {
        panic!("{:?}", host.opened);
    };
    assert_eq!(before, same);
    assert_ne!(same, other);
}

/// DEVICE-53: what a device has given at an entry of a type of its module is not lost where another version changes
/// something else, also where that module has another place or another name in it.
#[test]
fn a_device_in_a_module_goes_on_in_another_version() {
    let devices = "(defrecord Ort (x Int))\n(OscIn s :port 9000 :out [(ort Ort :init (Ort :x 1))])";
    let of = |modules: [&str; 2], [one, other]: [&str; 2]| {
        let [first, second] = modules;
        format!(
            "(module haupt)\n(use {first} {second})\n(let [o (port s ort)] o.x)\n\
             ;; ---\n(module {first})\n{one}\n;; ---\n(module {second})\n{other}"
        )
    };
    let sees = "(use technik)";
    let first = of(["technik", "bild"], [devices, sees]);
    let come = vec![(1, message("/ort", &[Argument::Whole(3)]))];
    let without = played(&first, 7, come.clone());
    assert_ne!(without.ticks.first(), without.ticks.last());
    for (text, is_sure) in [
        (
            of(
                ["technik", "bild"],
                [devices, "(use technik)\n(defop b [] -> Int 1)"],
            ),
            true,
        ),
        (of(["technik", "buehne"], [devices, sees]), true),
        (of(["bild", "technik"], [sees, devices]), false),
        (of(["geraete", "bild"], [devices, "(use geraete)"]), false),
        (of(["bild", "technik"], [devices, "(use bild)"]), false),
    ] {
        let new = New {
            text: text.clone(),
            confirm: false,
        };
        let mut host = Rehearsed {
            incoming: come.clone(),
            ends: 14,
            versions: vec![(3, new)],
            may_keep: !is_sure,
            ..Rehearsed::default()
        };
        let played = play(&program(&first), None, &mut host);
        assert!(matches!(played, Outcome::Values { .. }), "{text}");
        assert!(same(&host.ticks, &without.ticks), "{text}");
    }
}

/// DEVICE-53, TRACK-02: whom a tracker sees stays over a swap, also where another version has more or fewer records and
/// enums, and where the message is on its way just then. What a `Body` of the program is, changes nothing at it.
#[test]
fn a_tracker_goes_on_in_another_version() {
    let of = |types: &str| format!("{types}(Tracker k)\n(port k bodies)");
    let others = [
        "(defrecord Ort (x Int))\n",
        "(defenum Art (Laut) (Leise))\n",
    ];
    let own = "(defrecord Body (n Int))\n";
    let changes = others.map(|types| [["", types], [types, ""]]);
    let changes = (1..5).flat_map(|after| changes.concat().into_iter().map(move |of| (of, after)));
    // Before it stands at the port, no line can write a person where the program has a `Body` of its own.
    let changes = changes.chain((2..5).map(|after| (["", own], after)));
    let come = typed(&[(1, "k :back"), (3, PERSONS)]);
    let without = played(&of(""), 6, come.clone());
    assert_ne!(without.ticks.first(), without.ticks.last());
    for ([first, then], after) in changes {
        let new = New {
            text: of(then),
            confirm: false,
        };
        let host = changing(&of(first), 6, come.clone(), vec![(after, new)]);
        assert!(host.refused.is_empty(), "{:?}", host.refused);
        assert!(same(&host.ticks, &without.ticks), "{first} {then} {after}");
    }
}

/// DEVICE-53, PORT-05: events that every island has read hold up no other version, wherever it has the module of
/// their type, or whatever that is called there.
#[test]
fn events_that_all_have_read_do_not_hold_up_a_version() {
    let devices = "(defrecord Ort (x Int))\n(OscIn s :port 9000 :out [(ort (Events Ort))])";
    let of = |[first, second]: [&str; 2], [one, other]: [&str; 2]| {
        format!(
            "(module haupt)\n(use {first} {second})\n(let [n (+ (prev n 0) (count (port s ort)))] n)\n\
             ;; ---\n(module {first})\n{one}\n;; ---\n(module {second})\n{other}"
        )
    };
    let first = of(["technik", "bild"], [devices, "(use technik)"]);
    let come = vec![(1, message("/ort", &[Argument::Whole(3)]))];
    let without = played(&first, 7, come.clone());
    assert_ne!(without.ticks.first(), without.ticks.last());
    for text in [
        of(["bild", "technik"], ["(use technik)", devices]),
        of(["geraete", "bild"], [devices, "(use geraete)"]),
    ] {
        let new = New {
            text: text.clone(),
            confirm: false,
        };
        let mut host = Rehearsed {
            incoming: come.clone(),
            ends: 14,
            versions: vec![(3, new)],
            ..Rehearsed::default()
        };
        let played = play(&program(&first), None, &mut host);
        assert!(matches!(played, Outcome::Values { .. }), "{text}");
        assert!(same(&host.ticks, &without.ticks), "{text}");
    }
}

/// DEVICE-63, DEVICE-87, DEVICE-88: a lamp stands at the last number that was given to it, before that at 0.
#[test]
fn a_lamp_stands_at_what_was_given_to_it() {
    let of = "(DmxOut licht :universe 1 :in [(a Int :at 3) (b Int :at 512)])\n\
              (let [n (+ (prev n 0) 1)]\n\
                (output licht.a (* 40 n))\n\
                (if (= n 3) (output licht.b n) (nothing)))";
    let host = played(of, 9, Vec::new());
    let mut stand = [0; 512];
    let mut has_been_dark = false;
    for (k, lights) in host.lights.iter().enumerate() {
        for effect in &host.ticks[k / 2].effects {
            let Value::Int(given) = effect.value else {
                panic!("{effect:?}");
            };
            let channel = if effect.target == "licht.a" { 3 } else { 512 };
            stand[channel - 1] = given.clamp(0, 255) as u8;
        }
        assert_eq!(lights, &[("licht".to_string(), stand)], "{k}");
        has_been_dark |= stand[511] == 0;
    }
    assert!(has_been_dark && stand[511] != 0);
}

/// The channels of a lamp for a value that a program gave it, by DEVICE-85 to DEVICE-87.
fn channels(of: &Value) -> Vec<u8> {
    let level = |x: f32| (f64::from(x.clamp(0.0, 1.0)) * 255.0).round_ties_even() as u8;
    match of {
        Value::Int(n) => vec![(*n).clamp(0, 255) as u8],
        Value::Float(x) => vec![level(*x)],
        Value::Vector(parts) => parts[..3].iter().flat_map(channels).collect(),
        Value::List(each) => each.iter().flat_map(channels).collect(),
        other => panic!("{other:?}"),
    }
}

/// DEVICE-83 to DEVICE-87: what each kind of lamp makes of a value, and a row of lamps of a list that is shorter or
/// longer than the row.
#[test]
fn each_kind_of_lamp_stands_on_its_channels() {
    let of = "(DmxOut licht :universe 1 :in [(f Float :at 2) (i Int :at 4) (c Color :at 6) \
                (fs Float :at 20 :count 3) (is Int :at 30 :count 2) (cs Color :at 40 :count 3)])\n\
              (let [n (+ (prev n -3) 1) x (+ (prev x -0.7) 0.13)]\n\
                (output licht.f x)\n\
                (output licht.i (* 77 n))\n\
                (output licht.c (rgba x (- 1.0 x) (* 2.0 x) 0.5))\n\
                (output licht.fs (for-each [i (range (* n 1))] x))\n\
                (output licht.is (for-each [i (range (- 4 n))] (* 9 (+ i n))))\n\
                (output licht.cs (for-each [i (range n)] (rgb x 0.25 (- 1.0 x)))))";
    // Where each lamp begins, and how many channels it has.
    let lamps = [
        ("f", 2, 1),
        ("i", 4, 1),
        ("c", 6, 3),
        ("fs", 20, 3),
        ("is", 30, 2),
        ("cs", 40, 9),
    ];
    let host = played(of, 10, Vec::new());
    let (mut short, mut long) = (0, 0);
    for (k, lights) in host.lights.iter().enumerate() {
        let mut stand = [0; 512];
        for effect in &host.ticks[k / 2].effects {
            let name = effect.target.strip_prefix("licht.").unwrap();
            let &(_, first, count) = lamps.iter().find(|of| of.0 == name).unwrap();
            let given = channels(&effect.value);
            short += usize::from(given.len() < count);
            long += usize::from(given.len() > count);
            for (channel, level) in (first..first + count).zip(given) {
                stand[channel - 1] = level;
            }
        }
        assert_eq!(lights, &[("licht".to_string(), stand)], "{k}");
    }
    assert!(short > 0 && long > 0);
}

/// PORT-45: what an island sends to an output with `:to` its lamp gets, as if the island gave it itself.
#[test]
fn a_lamp_gets_what_is_sent_to_it() {
    let of = |out: &str, gives: &str| {
        format!(
            "(DmxOut licht :universe 1 :in [(a Float :at 1)])\n\
             (defisland i :tick 40 :out [{out}] (let [n (+ (prev n 0.0) 0.03)] {gives}))\n1"
        )
    };
    let sent = of("(o Float :init 0.0 :to licht.a)", "(send n -> o)");
    let given = of("(o Float :init 0.0)", "(output licht.a n)");
    let [sent, given] = [sent, given].map(|text| played(&text, 20, Vec::new()));
    assert_eq!(sent.lights, given.lights);
    assert_ne!(sent.lights[0], sent.lights[39]);
}

/// An island on the clock of the sound computes many ticks at once, before their time; the light of each waits for it.
#[test]
fn light_comes_at_the_time_of_its_tick() {
    let of = "(DmxOut licht :universe 1 :in [(a Int :at 1)])\n\
              (defisland i :tick 48000 :block 4096 :out [] \
                (let [n (+ (prev n 0) 1)] (if (= n 10000) (output licht.a 5) (nothing))))\n1";
    let host = played(of, 20, Vec::new());
    // Of 48000 ticks in a second 400 begin with each one of `show`; the block of the 10000th begins with the 8193rd.
    let is_lit = host.lights.iter().map(|lights| lights[0].1[0] != 0);
    let expected = (0..host.lights.len()).map(|k| (k + 1) * 400 >= 10_000);
    assert_eq!(is_lit.collect::<Vec<_>>(), expected.collect::<Vec<_>>());
}

/// DEVICE-63: a lamp stays where it is over a swap, also one that opens the device again.
#[test]
fn a_lamp_stays_over_a_swap() {
    let of = |more: &str| {
        format!(
            "(DmxOut licht :universe 1 {more}:in [(a Int :at 1)])\n\
             (let [n (+ (prev n 0) 1)] (if (= n 1) (output licht.a 99) (nothing)))"
        )
    };
    let versions = [of(":address \"10.0.0.1\" "), of("")];
    let versions = versions.into_iter().zip([2, 4]);
    let versions = versions.map(|(text, after)| {
        (
            after,
            New {
                text,
                confirm: false,
            },
        )
    });
    let host = changing(&of(""), 6, Vec::new(), versions.collect());
    assert_eq!(host.opened.len(), 3);
    for lights in &host.lights {
        assert_eq!(lights, &host.lights[0]);
    }
    assert_ne!(host.lights[0][0].1, [0; 512]);
}

/// DEVICE-60: what a program computes does not depend on whether its lamps are there.
#[test]
fn light_that_is_gone_changes_nothing() {
    let of = "(DmxOut licht :universe 1 :in [(a Float :at 1)])\n\
              (let [n (+ (prev n 0.0) 0.125)] (output licht.a n) (send n -> n))";
    let there = played(of, 4, Vec::new());
    let gone = played(of, 4, vec![(3, Incoming::Gone("licht".to_string()))]);
    assert!(same(&there.ticks, &gone.ticks));
    assert_eq!(there.lights, gone.lights);
}

fn project(text: &str) -> Project {
    let file = File {
        name: "a.fuga".to_string(),
        text: text.to_string(),
    };
    Project::new(file, Vec::new()).unwrap()
}

/// DEVICE-62, DEVICE-63: the picture of a program is what its output shows, which stays; without one the value.
#[test]
fn the_picture_is_what_the_output_shows() {
    let pictures = |text: &str| {
        let mut pictures = Vec::new();
        let rehearsal = Rehearsal {
            ticks: 4,
            size: Size::Of(3, 2),
            limit: None,
        };
        let mut keep = |_: usize, picture: Taken| {
            pictures.push(picture.seen());
            Ok(None)
        };
        let project = project(text);
        rehearse(&project, rehearsal, None, in_short, Some(&mut keep)).unwrap();
        pictures
    };
    let n = "(let [n (+ (prev n 0.0) 0.125) bild (generate (rel 1.0) (fn [p] (+ p.uv.x n)))]";
    let value = pictures(&format!("{n} bild)"));
    assert_eq!(value.len(), 4);
    assert_ne!(value[0], value[1]);
    assert_eq!(pictures(&format!("{n} (output main bild))")), value);
    let shown = format!("{n} (output main bild) (generate (rel 1.0) (fn [p] 0.0)))");
    assert_eq!(pictures(&shown), value);
    let once = pictures(&format!("{n} (if (< n 0.2) (output main bild) (nothing)))"));
    assert_eq!(once, vec![value[0].clone(); 4]);
    // What is sent is no picture.
    assert_eq!(pictures(&format!("{n} (send bild -> main2) 1)")), []);
}

/// Performs a program on the network for so many ticks, and gives what was told.
fn performed(
    text: &str,
    ticks: usize,
    changes: Vec<Changed>,
    hears: impl FnMut(&Told),
) -> Vec<Told> {
    performed_as(&project(text), ticks, changes, hears)
}

/// DEVICE-63, DEVICE-73: whoever wants the pictures of all outputs gets each with its name, also that of one that is given
/// nothing first, and the same as where the program has no other output.
#[test]
fn each_output_gives_its_pictures() {
    let given = |text: &str| {
        let (_send, lines) = channel();
        let performance = Performance {
            size: Size::Of(3, 2),
            ticks: Some(4),
            lines: &lines,
            writes: false,
            confirm: false,
            keeps_up: false,
            changes: None,
        };
        let mut pictures = Vec::new();
        let watches = Watches {
            keep: Some(&mut |_, _| Ok(None)),
            gives: Some(&mut |output: &str, picture: Picture| {
                pictures.push((output.to_string(), picture));
            }),
            look: None,
            values: None,
            costs: None,
            rests: false,
        };
        let mut hear = |_| Ok(());
        perform_and_look(
            &project(text),
            &performance,
            None,
            in_short,
            watches,
            &mut hear,
        )
        .unwrap();
        pictures
    };
    let venue = "(Venue halle (Output links :display 1) (Output rechts :display 2))";
    let count = "(let [n (+ (prev n 0) 1)] (do";
    let links = "(when (> n 2) (output links (generate (rel 1.0) (fn [p] p.uv.x))))";
    let rechts = "(output rechts (generate (rel 1.0) (fn [p] (* 0.1 (float n)))))";
    let both = given(&format!("{venue}\n{count} {links} {rechts}))"));
    for (name, text) in [("links", links), ("rechts", rechts)] {
        let alone = given(&format!("{venue}\n{count} {text}))"));
        let of: Vec<_> = both.iter().filter(|(of, _)| of == name).cloned().collect();
        assert!(!alone.is_empty());
        assert_eq!(of, alone, "{name}");
    }
    // The value of a program that names no output is what `main` shows (DEVICE-72).
    let value = given("(generate (rel 1.0) (fn [p] p.uv.y))");
    let main = given("(output main (generate (rel 1.0) (fn [p] p.uv.y)))");
    assert_eq!((value.len(), &value), (4, &main));
}

/// Performs a project on the network for so many ticks, and gives what was told. Those that come while a version of it is
/// read are none of them: how many, that depends on the computer.
fn performed_as(
    project: &Project,
    ticks: usize,
    changes: Vec<Changed>,
    mut hears: impl FnMut(&Told),
) -> Vec<Told> {
    let (send, lines) = channel();
    let (change, changing) = channel();
    let mut is_read = !changes.is_empty();
    changes.into_iter().for_each(|of| change.send(of).unwrap());
    let performance = Performance {
        size: Size::Unknown,
        keeps_up: false,
        ticks: Some(if is_read { ticks + LONG } else { ticks }),
        lines: &lines,
        writes: false,
        confirm: false,
        changes: Some(&changing),
    };
    let (mut told, mut left) = (Vec::new(), ticks);
    let mut hear = |of: Told| {
        hears(&of);
        match &of {
            Told::Swapped { .. } | Told::Kept { .. } => is_read = false,
            Told::Tick { .. } if !is_read && left > 0 => {
                left -= 1;
                if left == 0 {
                    // Where nobody hears it any more, the last one has been.
                    let _ = send.send(Ok(END.to_string()));
                }
            }
            _ => {}
        }
        told.push(of);
        Ok(())
    };
    perform(project, &performance, None, in_short, None, &mut hear).unwrap();
    told
}

/// For a test that waits for something: it does not come for ever.
const LONG: usize = 60 * 60;

/// Performs a program with one device until it was told how that is, and then for so many ticks. That can take a while: on
/// Windows a PowerShell opens a serial port, and one that starts for the first time may need many seconds.
fn performed_once_told(text: &str, ticks: usize) -> Vec<Told> {
    let (send, lines) = channel();
    let performance = Performance {
        size: Size::Unknown,
        keeps_up: false,
        ticks: Some(ticks + LONG),
        lines: &lines,
        writes: false,
        confirm: false,
        changes: None,
    };
    let (mut told, mut left) = (Vec::new(), None);
    let mut hear = |of: Told| {
        match (&of, &mut left) {
            (Told::Device { .. }, None) => left = Some(ticks),
            (Told::Tick { .. }, Some(left)) if *left > 0 => {
                *left -= 1;
                if *left == 0 {
                    send.send(Ok(END.to_string())).unwrap();
                }
            }
            _ => {}
        }
        told.push(of);
        Ok(())
    };
    let project = project(text);
    perform(&project, &performance, None, in_short, None, &mut hear).unwrap();
    told
}

/// The line `;; end` ends a program that plays as the last of its ticks does.
#[test]
fn a_line_ends_the_performance() {
    let (send, lines) = channel();
    let performance = Performance {
        size: Size::Unknown,
        keeps_up: false,
        ticks: None,
        lines: &lines,
        writes: false,
        confirm: false,
        changes: None,
    };
    let mut ticks = 0;
    let mut hear = |of: Told| {
        ticks += usize::from(matches!(of, Told::Tick { .. }));
        if ticks == 3 {
            send.send(Ok(END.to_string())).unwrap();
        }
        Ok(())
    };
    perform(&project("1"), &performance, None, in_short, None, &mut hear).unwrap();
    assert!((3..60).contains(&ticks));
}

/// A socket at a port that no other test gets, also not after it is closed: each call looks behind the port of the
/// last one, and below all that a system gives to a socket that names none.
fn a_port() -> (UdpSocket, u16) {
    static LOOKED_AT: AtomicU16 = AtomicU16::new(0);
    let first = 20_000 + std::process::id() % 8_000;
    loop {
        let port = first + u32::from(LOOKED_AT.fetch_add(1, Ordering::Relaxed));
        let port = u16::try_from(port).expect("one of so many ports is free");
        if let Ok(socket) = UdpSocket::bind(("0.0.0.0", port)) {
            return (socket, port);
        }
    }
}

/// A port on which nothing listens.
fn free_port() -> u16 {
    a_port().1
}

/// The port of a protocol for light at this machine. Every test that sends light there takes it first, and waits
/// while another has it, also one in another process: it would hear the light of both.
fn port_for_light(port: u16) -> UdpSocket {
    let begun = Instant::now();
    loop {
        match UdpSocket::bind(("127.0.0.1", port)) {
            Err(problem)
                if problem.kind() == std::io::ErrorKind::AddrInUse
                    && begun.elapsed() < Duration::from_secs(60) =>
            {
                std::thread::sleep(Duration::from_millis(20));
            }
            bound => return bound.unwrap(),
        }
    }
}

fn states(told: &[Told]) -> Vec<&State> {
    let states = told.iter().filter_map(|of| match of {
        Told::Device { state, .. } => Some(state),
        _ => None,
    });
    states.collect()
}

/// The lines of a script that give this evening again (ZS-10): what has come in, and how long ticks have computed beside others
/// (LAG-34), which is told only when they have ended.
fn script_of(told: &[Told]) -> String {
    let lines = told.iter().filter_map(|of| match of {
        Told::Heard { at, line, .. } | Told::Lasted { at, line, .. } => Some((*at, line)),
        _ => None,
    });
    let mut lines: Vec<_> = lines.collect();
    lines.sort_by_key(|of| of.0);
    let lines = lines.into_iter();
    lines
        .filter_map(|(at, line)| Some(script_line(at, line)? + "\n"))
        .collect()
}

/// The lines that were heard of the devices.
fn heard(told: &[Told]) -> Vec<&str> {
    let heard = told.iter().filter_map(|of| match of {
        Told::Heard { line, .. } => Some(line.as_str()),
        _ => None,
    });
    heard.collect()
}

#[test]
fn a_message_comes_in_over_the_network() {
    let port = free_port();
    let of = format!("(OscIn s :port {port} :out [(a Float :init 0.0)])\n(port s a)");
    let sender = UdpSocket::bind("127.0.0.1:0").unwrap();
    let send = |of: &Told| {
        if let Told::Tick { number: 3, .. } = of {
            // The same address twice is told once, and so is what is no message at all.
            for packet in [
                &b"/a\0\0,f\0\0?\0\0\0"[..],
                b"/b\0\0,\0\0\0",
                b"/b\0\0,\0\0\0",
                b"?",
            ] {
                sender.send_to(packet, ("127.0.0.1", port)).unwrap();
            }
        }
    };
    let told = performed(&of, 20, Vec::new(), send);
    assert!(matches!(states(&told)[..], [State::Open(_)]), "{told:?}");
    assert_eq!(heard(&told).len(), 1, "{told:?}");
    let missed = told.iter().filter(|of| matches!(of, Told::Missed { .. }));
    assert_eq!(missed.count(), 2);
}

/// DEVICE-52: a port that another program has is one that is gone, until it can be had.
#[test]
fn a_port_that_is_taken_comes_back() {
    let (taken, port) = a_port();
    let mut taken = Some(taken);
    let of = format!("(OscIn s :port {port} :out [(a Float :init 0.0)])\n(ok? s)");
    let told = performed(&of, 80, Vec::new(), |of| {
        if let Told::Tick { number: 5, .. } = of {
            taken = None;
        }
    });
    assert!(
        matches!(states(&told)[..], [State::Gone(_), State::Open(_)]),
        "{told:?}"
    );
    assert_eq!(heard(&told), ["s :gone", "s :back"]);
}

/// A device that the engine cannot open, and one whose declaration does not say how (DEVICE-58): the program goes on.
#[test]
fn a_program_goes_on_without_its_devices() {
    for of in [
        "(DmxOut s :universe 1 :address \"nirgends\" :in [])\n1",
        "(DmxOut s :universe 1 :address 7 :in [])\n1",
        "(OscOut s :address \"nirgends\" :port 9000)\n1",
        "(Serial s :device \"COM3\" :out [])\n1",
        "(Gpio s :pin 17)\n1",
        "(Keyboard s)\n1",
        "(AudioIn s)\n1",
        "(Tracker s)\n1",
        "(MidiIn s)\n1",
        "(MidiOut s :device \"K3\")\n1",
        "(Touch s)\n1",
        "(Camera s)\n1",
    ] {
        let told = performed_once_told(of, 3);
        assert!(
            matches!(states(&told)[..], [State::Gone(_)]),
            "{of} {told:?}"
        );
        assert_eq!(heard(&told), ["s :gone"], "{of}");
    }
    let told = performed("(OscIn s :out [])\n1", 3, Vec::new(), |_| {});
    assert!(states(&told).is_empty() && heard(&told).is_empty());
}

/// DEVICE-54, LIGHT-04: a swap closes what the new version does not have, opens what it brings, and leaves alone what
/// stays, also where the new version names the protocol that held before without a word.
#[test]
fn a_swap_opens_and_closes_devices() {
    let _light = port_for_light(5568);
    let [a, b, c] = [free_port(), free_port(), free_port()];
    let device = |name: &str, port: u16| format!("(OscIn {name} :port {port} :out [])\n");
    let light = |more: &str| {
        format!("(DmxOut l :universe 7 {more} :address \"127.0.0.1\" :in [(x Int :at 1)])\n1")
    };
    let [before, after] = [
        device("a", a) + &device("b", b) + &light(""),
        device("b", b) + &device("c", c) + &light(":protocol :sacn"),
    ];
    let version = Changed::Version {
        project: Ok(project(&after)),
        confirm: false,
    };
    let told = performed(&before, 8, vec![version], |_| {});
    let of_devices = told.iter().filter_map(|of| match of {
        Told::Device { name, state } => Some((name.as_str(), matches!(state, State::Open(_)))),
        _ => None,
    });
    let expected = [
        ("a", true),
        ("b", true),
        ("l", true),
        ("a", false),
        ("c", true),
    ];
    assert_eq!(of_devices.collect::<Vec<_>>(), expected, "{told:?}");
}

/// The channels go out as they stand, again and again, as sACN or where the program says so as Art-Net (LIGHT-01,
/// LIGHT-03), and the last packets of sACN say that no more come.
#[test]
fn light_goes_out_over_the_network() {
    // The port of each, the place before the channels, where both have a 0, and how many packets say the end.
    for (protocol, port, before, ends) in [("", 5568, 125, 3), (":protocol :art-net", 6454, 17, 0)]
    {
        let receiver = port_for_light(port);
        receiver
            .set_read_timeout(Some(Duration::from_millis(100)))
            .unwrap();
        let of = format!(
            "(DmxOut s :universe 9 {protocol} :address \"127.0.0.1\" :in [(a Int :at 2)])\n\
             (let [n (+ (prev n 0) 1)] (output s.a (if (< n 20) 100 200)))"
        );
        let begun = Instant::now();
        let told = performed(&of, 40, Vec::new(), |_| {});
        assert!(matches!(states(&told)[..], [State::Open(_)]), "{told:?}");
        let mut packets = Vec::new();
        let mut packet = [0; 1000];
        while let Ok(length) = receiver.recv(&mut packet) {
            assert_eq!(length, before + 1 + 512);
            let [zero, a, b, c] = packet[before..before + 4].try_into().unwrap();
            packets.push((packet[112], (zero, a, b, c)));
        }
        let levels: Vec<(u8, u8, u8, u8)> = packets.iter().map(|of| of.1).collect();
        let changes: Vec<_> = levels.chunk_by(|a, b| a == b).map(|run| run[0]).collect();
        assert_eq!(changes, [(0, 0, 100, 0), (0, 0, 200, 0)], "{packets:?}");
        let ended = packets.iter().filter(|of| of.0 == 0x40).count();
        assert_eq!(ended, ends, "{protocol}");
        assert!(packets.len() as u32 <= begun.elapsed().as_millis() as u32 * 44 / 1000 + 4);
    }
}

/// The messages that have come in until now, in their order.
fn arrived(receiver: &UdpSocket) -> Vec<Message> {
    let mut packet = [0; 1000];
    let packets = std::iter::from_fn(|| {
        receiver
            .recv(&mut packet)
            .ok()
            .map(|n| packet[..n].to_vec())
    });
    packets
        .flat_map(|packet| messages(&packet).unwrap())
        .collect()
}

/// DEVICE-90, PORT-45: what an island sends to an `OscOut` goes out, and as well what it gives its output with a `:to`,
/// all in its order.
#[test]
fn messages_go_out_over_the_network() {
    let receiver = UdpSocket::bind("127.0.0.1:0").unwrap();
    let port = receiver.local_addr().unwrap().port();
    let wait = Duration::from_millis(100);
    receiver.set_read_timeout(Some(wait)).unwrap();
    let of = |sends: &str| {
        format!(
            "(OscOut q :address \"127.0.0.1\" :port {port})\n\
             (defisland a :tick 60 :out [(o (Events OscMessage) :to q)]\n\
               (let [n (+ (prev n 0) 1)] {sends}))"
        )
    };
    let one = "(send (osc \"/a\" n true \"ä\" (vec2 0.5 1.0)) ->";
    let mut all = Vec::new();
    for to in ["q", "o"] {
        let told = performed(&of(&format!("{one} {to})")), 10, Vec::new(), |_| {});
        assert!(matches!(states(&told)[..], [State::Open(_)]), "{told:?}");
        all.push(arrived(&receiver));
    }
    assert!(all[0].len() >= 10 && all[0].len().abs_diff(all[1].len()) <= 1);
    assert!(all[0].iter().zip(&all[1]).all(|(a, b)| a == b));
    let numbers = all[0].iter().map(|of| of.arguments[0].clone());
    assert!(numbers.eq((1..=all[0].len() as i64).map(Argument::Whole)));
    // What is no message of OSC does not go out, which is told once and not at any length, and holds up no other.
    let long = "x".repeat(1000);
    let both = of(&format!("(do (send (osc \"a\" \"{long}\") -> q) {one} q))"));
    let told = performed(&both, 10, Vec::new(), |_| {});
    let missed = told.iter().filter_map(|of| match of {
        Told::Missed { message, .. } => Some(message.len()),
        _ => None,
    });
    let missed: Vec<usize> = missed.collect();
    assert!(matches!(missed[..], [length] if length < 300), "{told:?}");
    assert!(arrived(&receiver).len() >= 10);
}

/// ISLAND-04, ISLAND-22: islands whose ticks begin at one time send in the order of their names, each all of its block, also
/// where they compute beside each other: each tick here takes long enough for a thread of its own. The others do not go on
/// beside one with so many ticks a second, so none of these leaves before another one has ended (LAG-29).
#[test]
fn islands_beside_each_other_send_one_after_the_other() {
    let receiver = UdpSocket::bind("127.0.0.1:0").unwrap();
    let port = receiver.local_addr().unwrap().port();
    let wait = Duration::from_millis(100);
    receiver.set_read_timeout(Some(wait)).unwrap();
    for (clock, block) in [("240", 1), ("240 :block 4", 4)] {
        let mut text = format!("(OscOut q :address \"127.0.0.1\" :port {port})\n");
        for name in ["c", "a", "b"] {
            text += &format!(
                "(defisland {name} :tick {clock} :out [(o (Events OscMessage) :to q)]\n\
                 \u{20} (let [n (+ (prev n -1) 1)\n\
                 \u{20}       x (fold n (range 9000) (fn [a k] (mod (+ (* a 7) k) 1009)))]\n\
                 \u{20}   (send (osc \"/{name}\" n x) -> o)))\n"
            );
        }
        performed(&text, 10, Vec::new(), |_| {});
        let messages = arrived(&receiver);
        let of_one = |of: &Message| (of.address.clone(), of.arguments[0].clone());
        let sent: Vec<_> = messages.iter().map(of_one).collect();
        let blocks = sent.len() / (3 * block);
        assert!(blocks >= 9, "{sent:?}");
        let expected = (0..blocks).flat_map(|k| {
            let ticks = move |name: &'static str| {
                (k * block..(k + 1) * block)
                    .map(move |n| (name.to_string(), Argument::Whole(n as i64)))
            };
            ["/a", "/b", "/c"].into_iter().flat_map(ticks)
        });
        assert_eq!(sent, expected.collect::<Vec<_>>());
    }
}

/// DEVICE-75: a message to a device that is not there is lost, and the program goes on.
#[test]
fn a_message_to_a_device_that_is_not_there_is_lost() {
    let of = "(OscOut q :address \"10.0.0\" :port 9000)\n(send (osc \"/a\") -> q)";
    let told = performed(of, 10, Vec::new(), |_| {});
    assert!(matches!(states(&told)[..], [State::Gone(_)]), "{told:?}");
    let ticks = told.iter().filter(|of| matches!(of, Told::Tick { .. }));
    assert_eq!(ticks.count(), 10);
}
