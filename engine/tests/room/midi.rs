//! The devices for MIDI: what is played on the instruments comes in, and what a program sends goes to the synthesizer.

use std::sync::atomic::Ordering;
use std::time::Duration;

use fugator::command::{State, Told};
use fugator::media::Midi;
use fugator::named::Named;

use super::again::again_if_late;
use super::{Next, Room, heard, is_as_recorded, states, values};

const NOTE_ON: u8 = 0x90;
const NOTE_OFF: u8 = 0x80;
const CONTROL: u8 = 0xB0;

/// Counts the notes that are held, and says which control was turned last.
const HELD: &str = "(MidiIn tasten)\n\
    (defisland klang :tick 60 :out [(offen Int :init 0)]\n\
      (let [offen (fold (prev offen 0) (port tasten notes)\n\
                (fn [n e] (match e ((NoteOn _ _) (+ n 1)) ((NoteOff _) (- n 1)))))]\n\
        (send offen -> offen)))\n\
    [(port klang offen) (count (port tasten controls))]";

/// DEVICE-23 to DEVICE-25: what is played there comes in, a note of strength 0 as one that ends, and strengths and values as
/// parts of the largest. What else an instrument sends does not come in.
#[test]
fn what_is_played_comes_in() {
    let room = Room::default();
    let told = room.performed(HELD, |ticks, _| {
        match ticks {
            5 => {
                room.plays(0, [NOTE_ON | 2, 60, 127]);
                room.plays(0, [NOTE_ON | 2, 64, 1]);
                room.plays(1, [CONTROL, 7, 0]);
            }
            10 => {
                room.plays(0, [NOTE_ON | 2, 60, 0]);
                room.plays(0, [NOTE_OFF | 2, 64, 90]);
                // A key that is held harder, a wheel, and a number that MIDI does not have.
                room.plays(0, [0xA0, 60, 1]);
                room.plays(0, [0xE0, 60, 1]);
                room.plays(0, [NOTE_ON, 128, 1]);
            }
            20 => return Next::Ends,
            _ => {}
        }
        Next::Plays
    });
    assert_eq!(*room.asked.lock().unwrap(), [None]);
    assert!(matches!(states(&told, "tasten")[..], [State::Open(says)] if says == "the room"));
    let part = 1.0_f32 / 127.0;
    let is = [
        "tasten notes (NoteOn 60 1.0)".to_string(),
        format!("tasten notes (NoteOn 64 {part})"),
        "tasten controls (ControlChange :number 7 :value 0.0)".to_string(),
        "tasten notes (NoteOff 60)".to_string(),
        "tasten notes (NoteOff 64)".to_string(),
    ];
    assert_eq!(heard(&told), is);
    // As many are held in the end as before.
    assert_eq!(values(&told).first(), values(&told).last());
    is_as_recorded(HELD, &told);
}

/// DEVICE-23: with a `:channel` only that one is heard, and with a `:device` only that instrument is asked for.
#[test]
fn only_what_is_named_is_heard() {
    let room = Room::default();
    let text = HELD.replace("tasten)\n", "tasten :device \"K3\" :channel 3)\n");
    let told = room.performed(&text, |ticks, _| {
        if ticks == 5 {
            for channel in 0..16 {
                room.plays(0, [NOTE_ON | channel, 60 + channel, 127]);
            }
        }
        if ticks == 10 { Next::Ends } else { Next::Plays }
    });
    assert_eq!(
        *room.asked.lock().unwrap(),
        [Some(Named::By("K3".to_string()))]
    );
    assert_eq!(heard(&told), ["tasten notes (NoteOn 62 1.0)"]);
    is_as_recorded(&text, &told);
}

/// DEVICE-26, DEVICE-42: what was held on an instrument that is gone is held no more, also while another one is still
/// there.
#[test]
fn what_is_gone_holds_no_note() {
    let room = Room::default();
    let told = room.performed(HELD, |ticks, told| {
        let is_gone = states(told, "tasten").len() > 1;
        match ticks {
            5 => {
                room.plays(0, [NOTE_ON, 60, 127]);
                room.plays(1, [NOTE_ON, 60, 127]);
                room.plays(0, [NOTE_ON | 1, 72, 127]);
            }
            10 => room.played.lock().unwrap().push(Midi::Gone { from: 0 }),
            20 => {
                assert_ne!(values(told).first(), values(told).last());
                room.is_empty.store(true, Ordering::Relaxed);
                *room.problem.lock().unwrap() = Some("pulled out".to_string());
            }
            _ if ticks > 30 && is_gone => return Next::Ends,
            _ => {}
        }
        Next::Plays
    });
    let ends = heard(&told).into_iter().filter(|of| of.contains("NoteOff"));
    assert_eq!(
        ends.collect::<Vec<_>>(),
        [
            "tasten notes (NoteOff 60)",
            "tasten notes (NoteOff 72)",
            "tasten notes (NoteOff 60)"
        ]
    );
    assert_eq!(heard(&told).last(), Some(&"tasten :gone"));
    assert!(matches!(
        states(&told, "tasten")[..],
        [State::Open(_), State::Gone(then), ..] if then == "pulled out"
    ));
    // As many are held in the end as before.
    assert_eq!(values(&told).first(), values(&told).last());
    is_as_recorded(HELD, &told);
}

/// PLUG-20: a key that nobody held there before, or one of another instrument or another channel, ends no note when it goes
/// up.
#[test]
fn a_note_that_is_not_held_does_not_end() {
    let room = Room::default();
    let told = room.performed(HELD, |ticks, _| {
        match ticks {
            3 => room.plays(0, [NOTE_OFF, 60, 90]),
            5 => room.plays(1, [NOTE_ON, 60, 127]),
            10 => {
                room.plays(0, [NOTE_OFF, 60, 90]);
                room.plays(1, [NOTE_ON | 1, 60, 0]);
                room.plays(1, [NOTE_OFF, 61, 90]);
            }
            15 => {
                room.plays(1, [NOTE_OFF, 60, 90]);
                room.plays(1, [NOTE_OFF, 60, 90]);
            }
            20 => return Next::Ends,
            _ => {}
        }
        Next::Plays
    });
    let is = ["tasten notes (NoteOn 60 1.0)", "tasten notes (NoteOff 60)"];
    assert_eq!(heard(&told), is);
    assert_eq!(values(&told).first(), values(&told).last());
    is_as_recorded(HELD, &told);
}

/// PLUG-20: a note that began twice on one instrument, as in a sequencer whose notes overlap, ends twice, and no more often.
#[test]
fn a_note_that_began_twice_ends_twice() {
    let room = Room::default();
    let told = room.performed(HELD, |ticks, _| {
        match ticks {
            3 | 5 => room.plays(0, [NOTE_ON, 60, 127]),
            8 | 11 | 14 => room.plays(0, [NOTE_OFF, 60, 90]),
            20 => return Next::Ends,
            _ => {}
        }
        Next::Plays
    });
    let [on, off] = ["tasten notes (NoteOn 60 1.0)", "tasten notes (NoteOff 60)"];
    assert_eq!(heard(&told), [on, on, off, off]);
    assert_eq!(values(&told).first(), values(&told).last());
    is_as_recorded(HELD, &told);
}

/// DEVICE-42: an instrument that disappears lets go of a note once, however often it began, and not of one that ended last.
#[test]
fn a_note_that_began_twice_is_let_go_of_once() {
    let [on, off] = ["tasten notes (NoteOn 60 1.0)", "tasten notes (NoteOff 60)"];
    for ends in [false, true] {
        let room = Room::default();
        let told = room.performed(HELD, |ticks, _| {
            match ticks {
                3 | 5 => room.plays(0, [NOTE_ON, 60, 127]),
                8 if ends => room.plays(0, [NOTE_OFF, 60, 90]),
                11 => room.played.lock().unwrap().push(Midi::Gone { from: 0 }),
                14 => room.plays(0, [NOTE_OFF, 60, 90]),
                20 => return Next::Ends,
                _ => {}
            }
            Next::Plays
        });
        assert_eq!(heard(&told), [on, on, off]);
        is_as_recorded(HELD, &told);
    }
}

/// DEVICE-26: a `MidiIn` without a name stands for all of them, so a person hears when they are others, and the program
/// hears nothing of it.
#[test]
fn an_instrument_that_comes_later_is_told() {
    let room = Room::default();
    let told = room.performed(HELD, |ticks, _| match ticks {
        20 => Next::Ends,
        _ => {
            if ticks == 5 {
                room.more.lock().unwrap().push_str(", nano");
            }
            Next::Plays
        }
    });
    assert!(matches!(
        states(&told, "tasten")[..],
        [State::Open(first), State::Open(then)] if first == "the room" && then == "the room, nano"
    ));
    assert!(heard(&told).is_empty());
    is_as_recorded(HELD, &told);
}

/// DEVICE-92, DEVICE-93, MIDI-01: what is sent goes out in its order on the channel of the declaration, with
/// strengths between 0 and 127, and what MIDI does not have does not. When the program ends, no note goes on.
#[test]
fn what_is_sent_goes_out() {
    let text = "(MidiOut synth :device \"K3\" :channel 16)\n\
        (let [n (+ (prev n 0) 1)] (every-when (= n 1) (do\n\
          (send (NoteOn 60 1.0) -> synth)\n\
          (send (NoteOn 61 0.000001) -> synth)\n\
          (send (NoteOn 62 7.5) -> synth)\n\
          (send (NoteOn 128 1.0) -> synth)\n\
          (send (NoteOn -1 1.0) -> synth)\n\
          (send (NoteOff 60) -> synth)\n\
          (send (ControlChange :number 7 :value 0.5) -> synth))))";
    let room = Room::default();
    let told = room.performed(text, |ticks, _| match ticks {
        20 => Next::Ends,
        _ => Next::Plays,
    });
    assert_eq!(
        *room.asked.lock().unwrap(),
        [Some(Named::By("K3".to_string()))]
    );
    assert!(matches!(states(&told, "synth")[..], [State::Open(_)]));
    let (on, off) = (NOTE_ON | 15, NOTE_OFF | 15);
    let sent = [
        [on, 60, 127],
        // It is hardly to be heard, but a note of strength 0 is one that ends.
        [on, 61, 1],
        [on, 62, 127],
        [off, 60, 0],
        [CONTROL | 15, 7, 64],
        // These were still held.
        [off, 61, 0],
        [off, 62, 0],
    ];
    assert_eq!(room.sent(), sent);
}

/// How long the first note was held that the synthesizer got.
fn lasted(room: &Room) -> Option<Duration> {
    let sent = room.sent.lock().unwrap();
    let begins = sent.iter().find(|of| of.1[0] == NOTE_ON)?;
    let ends = sent
        .iter()
        .find(|of| of.1[0] == NOTE_OFF && of.1[1] == begins.1[1])?;
    Some(ends.0 - begins.0)
}

/// How far the end of a note may be from the second for which it goes on, on a computer that does other things too.
const ABOUT: Duration = Duration::from_millis(400);

fn is_a_second(lasted: Duration) -> bool {
    lasted.abs_diff(Duration::from_secs(1)) < ABOUT
}

/// FALLBACK-13: a note ends a second after the last tick in which its island had a value for the device.
#[test]
fn a_note_ends_where_a_value_is_missing() {
    let text = "(MidiOut synth :device \"K3\")\n\
        (let [n (+ (prev n 0) 1)]\n\
          (send (if (= n 1) (NoteOn 60 0.5) (raise \"kaputt\")) -> synth))\n\
        0";
    let room = Room::default();
    let told = room.performed(text, |ticks, _| {
        let is_over = lasted(&room).is_some() && ticks > 150;
        if is_over { Next::Ends } else { Next::Plays }
    });
    assert!(is_a_second(lasted(&room).unwrap()), "{:?}", room.sent);
    // It ends once.
    assert_eq!(room.sent().len(), 2);
    assert!(values(&told).len() > 150);
}

/// FALLBACK-18: so it does where nobody can say whether it is the turn of what would end it, and not where that is so of
/// what goes to another device.
#[test]
fn a_note_ends_where_its_turn_is_not_known() {
    let begins = "(send (NoteOn 60 0.5) -> synth)";
    let (ends, lacks) = ("(send (NoteOff 60) -> synth)", "(raise \"kaputt\")");
    let first = |value: &str| format!("(if (= n 1) {value} {lacks})");
    let lasts = |show: &str| {
        let text = format!(
            "(MidiOut synth :device \"K3\")\n\
             (MidiOut bass :device \"Moog\")\n\
             (defop beendet [(note Int)] -> Unit (send (NoteOff note) -> synth))\n\
             (let [n (+ (prev n 0) 1)] {show})\n0"
        );
        let room = Room::default();
        room.performed(&text, |ticks, _| match ticks {
            100 => Next::Ends,
            _ => Next::Plays,
        });
        lasted(&room).unwrap()
    };
    let hangs = [
        format!("(when (> {} 0.5) {begins})", first("1.0")),
        format!("(if {} {begins} (beendet 60))", first("true")),
        format!(
            "(match {} ((None) {ends}) ((Some x) {begins}))",
            first("(Some 1)")
        ),
        format!(
            "(for-each [x {}] (send (NoteOn x 0.5) -> synth))",
            first("[60]")
        ),
        format!("(sequence {begins} (wait-for (< {lacks} 1)) {ends})"),
    ];
    let other = format!("(do (when (= n 1) {begins}) (when {lacks} (send (NoteOff 60) -> bass)))");
    std::thread::scope(|scope| {
        let hangs = hangs
            .each_ref()
            .map(|show| (show, scope.spawn(|| lasts(show))));
        let other = scope.spawn(|| lasts(&other));
        for (show, lasted) in hangs {
            let lasted = lasted.join().unwrap();
            assert!(is_a_second(lasted), "{show} {lasted:?}");
        }
        assert!(other.join().unwrap() > Duration::from_millis(1500));
    });
}

/// FALLBACK-21: so it does where the sequence waits at a step that only something without a value could end, and only of what
/// comes behind that step: not where the step has something else that can end it, or where nothing is broken.
#[test]
fn a_note_ends_where_nothing_can_end_a_step() {
    let begins = "(send (NoteOn 60 0.5) -> synth)";
    let (ends, broken) = ("(send (NoteOff 60) -> synth)", "(raise \"kaputt\")");
    let lasts = |show: &str| {
        let text = format!(
            "(MidiOut synth :device \"K3\")\n\
             (MidiOut bass :device \"Moog\")\n\
             (defop wartet [] -> Unit (sequence (wait-for (< {broken} 1))))\n{show}"
        );
        let room = Room::default();
        room.performed(&text, |ticks, _| match ticks {
            100 => Next::Ends,
            _ => Next::Plays,
        });
        lasted(&room).unwrap()
    };
    let hang = [
        format!("(sequence {begins} (wait {broken}) {ends})"),
        format!(
            "(sequence {begins} (stay 1 :until (< {broken} 1) :for {broken}) (do {ends} (stay 2)))"
        ),
        format!("(sequence {begins} (let [weg (wait-for (< {broken} 1))] {ends}))"),
        format!("(sequence {begins} (wartet) {ends})"),
        format!("(sequence {begins} (together (wartet) (wait 0.1)) {ends})"),
        format!("(sequence (repeat {begins} (wait-for (< {broken} 1))))"),
        format!("(sequence (repeat :times 2 {begins} (wartet)))"),
    ];
    let hold = [
        format!("(sequence {begins} (let [weg (wait-for (< {broken} 1) :timeout 9.0)] {ends}))"),
        format!("(sequence {begins} (let [weg (wait-for (< 2 1) :timeout {broken})] {ends}))"),
        format!("(sequence {begins} (stay 1) {ends})"),
        format!("(sequence {begins} (wartet) (send (NoteOff 60) -> bass))"),
        format!("(sequence {begins} (if (< 1 2) (wartet) {ends}))"),
        format!("(sequence {begins} (together (wartet) (sequence (wait 9.0) {ends})))"),
        format!("(sequence (repeat :times 1 {begins} (wartet)))"),
    ];
    std::thread::scope(|scope| {
        let all = hang.iter().chain(&hold);
        let all: Vec<_> = all.map(|show| scope.spawn(|| lasts(show))).collect();
        for (k, lasted) in all.into_iter().enumerate() {
            let lasted = lasted.join().unwrap();
            match hang.get(k) {
                Some(show) => assert!(is_a_second(lasted), "{show} {lasted:?}"),
                None => assert!(lasted > Duration::from_millis(1500), "{k} {lasted:?}"),
            }
        }
    });
}

/// STEP-57: a step that ends by its time in any case says when what comes behind it has its turn, whatever else it waits
/// for.
#[test]
fn a_note_waits_for_a_step_whose_time_is_known() {
    let text = "(MidiOut synth :device \"K3\")\n\
        (sequence (send (NoteOn 60 0.5) -> synth) (stay 1 :until (< (raise \"kaputt\") 1) :for 2.0)\n\
          (do (send (NoteOff 60) -> synth) (stay 2)))";
    let room = Room::default();
    room.performed(text, |_, _| match lasted(&room) {
        Some(_) => Next::Ends,
        None => Next::Plays,
    });
    assert!(lasted(&room).unwrap() > Duration::from_millis(1500));
}

/// FALLBACK-13: one that sends nothing, as there is nothing to play, holds its note.
#[test]
fn a_long_note_goes_on() {
    let text = "(MidiOut synth :device \"K3\")\n\
        (defisland lied :tick 60\n\
          (let [n (+ (prev n 0) 1)] (every-when (= n 1) (send (NoteOn 60 0.5) -> synth))))\n\
        0";
    let room = Room::default();
    room.performed(text, |ticks, _| match ticks {
        120 => {
            assert_eq!(lasted(&room), None);
            Next::Ends
        }
        _ => Next::Plays,
    });
    assert!(lasted(&room).unwrap() > Duration::from_secs(1));
}

/// FALLBACK-13, CUE-33: a note that a cue has begun goes on as well, for `show` computes in each of its ticks.
#[test]
fn a_note_of_a_cue_goes_on() {
    let text = "(MidiOut synth :device \"K3\")\n\
        (Cues M (Cue 1 :do [(Send synth (NoteOn 60 0.5))]) (Cue 2 :do [(Send synth (NoteOff 60))]))\n\
        0";
    let room = Room::default();
    room.performed(text, |ticks, _| match ticks {
        5 => Next::Hears("(Go M)"),
        125 => {
            assert_eq!((room.sent().len(), lasted(&room)), (1, None));
            Next::Hears("(Go M)")
        }
        _ if lasted(&room).is_some() => Next::Ends,
        _ => Next::Plays,
    });
    assert!(lasted(&room).unwrap() > Duration::from_millis(1500));
    assert_eq!(room.sent().len(), 2);
}

/// FALLBACK-13: where another version has the island no more, or it computes too seldom, its note ends.
#[test]
fn a_note_ends_where_its_island_does_not_compute() {
    let text = "(MidiOut synth :device \"K3\")\n\
        (defisland lied :tick 60\n\
          (let [n (+ (prev n 0) 1)] (every-when (= n 1) (send (NoteOn 60 0.5) -> synth))))\n\
        0";
    let without = "(MidiOut synth :device \"K3\")\n0";
    let room = Room::default();
    room.performed(text, |ticks, _| match ticks {
        10 => Next::Swaps(without.to_string()),
        _ if lasted(&room).is_some() => Next::Ends,
        _ => Next::Plays,
    });
    assert_eq!(room.asked.lock().unwrap().len(), 1);
    let lasted = lasted(&room).unwrap();
    assert!(
        is_a_second(lasted - Duration::from_millis(200)),
        "{lasted:?}"
    );
}

/// DEVICE-75: what is sent to one that is not there is lost, and it is looked for until it is there.
#[test]
fn one_that_is_not_there_gets_nothing() {
    let text = "(MidiOut synth :device \"K3\")\n\
        (let [n (+ (prev n 0) 1)] (send (ControlChange :number 7 :value (/ (float n) 127.0)) -> synth))";
    let room = Room::default();
    room.is_empty.store(true, Ordering::Relaxed);
    let told = room.performed(text, |ticks, told| {
        if ticks == 30 {
            assert!(matches!(states(told, "synth")[..], [State::Gone(_)]));
            assert_eq!(room.sent(), [[0; 3]; 0]);
            room.is_empty.store(false, Ordering::Relaxed);
        }
        let is_open = matches!(states(told, "synth").last(), Some(State::Open(_)));
        if is_open && !room.sent().is_empty() {
            return Next::Ends;
        }
        Next::Plays
    });
    assert!(values(&told).len() > 30);
    // The first one that went out is from a tick after those that were lost.
    assert!(room.sent()[0][2] > 30, "{:?}", room.sent());
}

/// The number of the last tick, which this program gives.
fn tick(told: &[Told]) -> usize {
    values(told).last().unwrap().parse().unwrap()
}

/// PLUG-19: once an instrument is back, first each note ends there whose end was lost, once. One that the program still holds
/// sounds on, and one that began meanwhile has none to end.
#[test]
fn a_note_ends_late_whose_end_was_lost() {
    again_if_late(ends_late);
}

fn ends_late() {
    let text = "(MidiOut synth :device \"K3\")\n\
        (let [n (+ (prev n 0) 1)]\n\
          (when (= n 1) (do (send (NoteOn 60 1.0) -> synth) (send (NoteOn 64 1.0) -> synth) (send (NoteOn 67 1.0) -> synth)))\n\
          (when (or (= n 25) (= n 27)) (send (NoteOff 67) -> synth))\n\
          (when (= n 26) (do (send (NoteOff 60) -> synth) (send (NoteOn 72 1.0) -> synth)))\n\
          (when (= n 28) (do (send (NoteOn 60 1.0) -> synth) (send (NoteOff 72) -> synth)))\n\
          n)";
    let room = Room::default();
    let ([mut is_away, mut is_there], mut back) = ([false; 2], None);
    room.performed(text, |_, told| {
        let n = tick(told);
        if n >= 10 && !is_away {
            is_away = true;
            room.is_empty.store(true, Ordering::Relaxed);
            *room.problem.lock().unwrap() = Some("pulled out".to_string());
        }
        // Until then nothing has ended there.
        if n >= 35 && !is_there {
            is_there = true;
            assert_eq!(room.sent().len(), 3);
            room.is_empty.store(false, Ordering::Relaxed);
        }
        let states = states(told, "synth");
        if n > 35 && matches!(states.last(), Some(State::Open(_))) {
            let since = *back.get_or_insert(n);
            if n > since + 10 {
                return Next::Ends;
            }
        }
        Next::Plays
    });
    let notes = [60, 64, 67].map(|note| [NOTE_ON, note, 127]);
    let ends = [67, 60, 64].map(|note| [NOTE_OFF, note, 0]);
    // The last one ends with the program.
    assert_eq!(room.sent(), [notes, ends].concat());
}

/// PLUG-19: that it is gone is known a little late, so the end of a note may be lost that went out just before. One that
/// ended long before gets nothing more, nor does one that began anew.
#[test]
fn a_note_ends_again_whose_end_may_be_lost() {
    again_if_late(ends_again);
}

fn ends_again() {
    let text = "(MidiOut synth :device \"K3\")\n\
        (let [n (+ (prev n 0) 1)]\n\
          (when (= n 1) (do (send (NoteOn 60 1.0) -> synth) (send (NoteOn 62 1.0) -> synth) (send (NoteOn 64 1.0) -> synth)))\n\
          (when (= n 2) (send (NoteOff 60) -> synth))\n\
          (when (= n 58) (send (NoteOff 62) -> synth))\n\
          (when (= n 59) (do (send (NoteOn 62 1.0) -> synth) (send (NoteOff 64) -> synth)))\n\
          n)";
    let room = Room::default();
    let (mut is_away, mut back) = (false, None);
    room.performed(text, |ticks, told| {
        // Soon after the last end has gone out, which it does once its tick is told.
        if tick(told) >= 60 && !is_away {
            is_away = true;
            room.is_empty.store(true, Ordering::Relaxed);
            *room.problem.lock().unwrap() = Some("pulled out".to_string());
        }
        let states = states(told, "synth");
        if matches!(states.last(), Some(State::Gone(_))) {
            room.is_empty.store(false, Ordering::Relaxed);
        } else if is_away && states.len() > 1 {
            let since = *back.get_or_insert(ticks);
            if ticks > since + 10 {
                return Next::Ends;
            }
        }
        Next::Plays
    });
    let [on, off] =
        [(NOTE_ON, 127), (NOTE_OFF, 0)].map(|(kind, last)| move |note| [kind, note, last]);
    let before = [on(60), on(62), on(64), off(60), off(62), on(62), off(64)];
    // The last one ends with the program.
    assert_eq!(room.sent(), [&before[..], &[off(64), off(62)]].concat());
}

/// A desk with two controls, the second in a declaration of its own.
const DESK: &str = "(Control w :default 0.25 :range [0 1])\n\
    (Control h :default 2.0 :range [2 4])\n\
    (Bindings Desk (Bind (midi-cc 1) w) (Bind (key :p) (Panic)))\n\
    (Bindings Rand (Bind (midi-cc 7) h))\n\
    [(control w) (control h)]";

/// CUE-39, CUE-40: a control of any instrument on any channel moves the fader that a `Bind` names, and nothing else that
/// is played does.
#[test]
fn a_control_of_the_desk_moves_its_fader() {
    let room = Room::default();
    let told = room.performed(DESK, |ticks, told| {
        match ticks {
            5 => room.plays(0, [CONTROL | 3, 1, 127]),
            10 => {
                assert_ne!(values(told).first(), values(told).last());
                // A control that no `Bind` names, a note, a wheel, and a number that MIDI does not have.
                room.plays(1, [CONTROL, 2, 64]);
                room.plays(1, [NOTE_ON, 1, 127]);
                room.plays(1, [0xE0, 1, 1]);
                room.plays(1, [CONTROL, 1, 128]);
            }
            15 => {
                room.plays(1, [CONTROL, 7, 1]);
                room.plays(1, [CONTROL, 1, 0]);
            }
            20 => return Next::Ends,
            _ => {}
        }
        Next::Plays
    });
    let part = 1.0_f32 / 127.0;
    let is = [
        "Desk (midi-cc 1) 1.0",
        "Desk (midi-cc 1) 0.0",
        &format!("Rand (midi-cc 7) {part}"),
    ];
    assert_eq!(heard(&told), is);
    assert!(
        !told
            .iter()
            .any(|of| matches!(of, Told::Missed { .. } | Told::Refused { .. }))
    );
    for desk in ["Desk (midi-cc)", "Rand (midi-cc)"] {
        assert!(matches!(states(&told, desk)[..], [State::Open(says)] if says == "the room"));
    }
    is_as_recorded(DESK, &told);
}

/// CUE-39: an instrument that goes is told, and one that comes back is heard again. The program hears neither.
#[test]
fn a_desk_waits_for_its_instrument() {
    let room = Room::default();
    let told = room.performed(DESK, |ticks, told| {
        match ticks {
            5 => {
                // What it says last still counts.
                room.plays(0, [CONTROL, 1, 0]);
                room.is_empty.store(true, Ordering::Relaxed);
                *room.problem.lock().unwrap() = Some("pulled out".to_string());
            }
            20 => room.is_empty.store(false, Ordering::Relaxed),
            _ => {}
        }
        // The room says it once, to the first of the two that asks.
        let desk = states(told, "Desk (midi-cc)");
        if desk.len() > 1 && matches!(desk.last(), Some(State::Open(_))) {
            if heard(told).len() > 1 {
                return Next::Ends;
            }
            room.plays(0, [CONTROL, 1, 127]);
        }
        Next::Plays
    });
    assert!(matches!(
        states(&told, "Desk (midi-cc)")[..],
        [State::Open(_), State::Gone(then), .., State::Open(_)] if then == "pulled out"
    ));
    let lines = heard(&told);
    assert_eq!(lines[0], "Desk (midi-cc 1) 0.0");
    assert!(
        lines[1..]
            .iter()
            .all(|line| *line == "Desk (midi-cc 1) 1.0")
    );
    is_as_recorded(DESK, &told);
}

/// CUE-39: the instruments stay open where another version binds another control, and are closed where none does.
#[test]
fn a_desk_that_changes_keeps_its_instruments() {
    let one =
        "(Control w :default 0.25 :range [0 1])\n(Bindings Desk (Bind (midi-cc 1) w))\n(control w)";
    let another = one.replace("midi-cc 1", "midi-cc 2");
    let none = one.replace("(midi-cc 1) w", "(key :p) (Panic)");
    let room = Room::default();
    let told = room.performed(one, |ticks, told| match ticks {
        5 => Next::Swaps(another.clone()),
        15 => {
            room.plays(0, [CONTROL, 1, 0]);
            room.plays(0, [CONTROL, 2, 127]);
            Next::Plays
        }
        25 => {
            assert_eq!(states(told, "Desk (midi-cc)").len(), 1);
            Next::Swaps(none.clone())
        }
        40 => Next::Ends,
        _ => Next::Plays,
    });
    assert_eq!(*room.asked.lock().unwrap(), [None]);
    assert_eq!(heard(&told), ["Desk (midi-cc 2) 1.0"]);
    assert!(matches!(
        states(&told, "Desk (midi-cc)")[..],
        [State::Open(_), State::Closed]
    ));
}
