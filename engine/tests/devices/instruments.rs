//! Instruments and touch screens (`86-devices`): what lines say of them, as the engine does not open one itself.

use super::*;

const PLAYED: &str = "(MidiIn tasten) (Touch tisch)\n\
    (let [noten (port tasten notes) auf (port tisch released) da (port tisch held)]\n\
    (for-each [n noten] (match n ((NoteOn k s) (do (send k -> an) (send s -> laut))) ((NoteOff k) (send k -> aus))))\n\
    (for-each [r (port tasten controls)] (send r.number -> regler) (send r.value -> wert))\n\
    (for-each [f auf] (send f.id -> los) (send f.pos.x -> ort))\n\
    (send (sum (for-each [f da :key f.id] (* f.id (+ 1 (prev f.id 0))))) -> finger))";

const FINGERS: &str =
    "tisch held [(TouchPoint :id 3 :pos (vec2 0.5 0.25)) (TouchPoint :id 4 :pos (vec2 -0.5 0.0))]";

/// DEVICE-42, DEVICE-43: an instrument that goes ends each note that sounds, and a touch screen lets go of each
/// finger, as if they had said so themselves, also where another version has come in the meantime.
#[test]
fn what_goes_ends_its_notes_and_lets_go_of_the_fingers() {
    let held = [
        (1, "tasten notes (NoteOn 60 0.5)"),
        (1, "tasten notes (NoteOn 61 1.0)"),
        (2, "tasten notes (NoteOn 61 0.25)"),
        (2, "tasten notes (NoteOff 60)"),
        (3, "tasten notes (NoteOn 62 0.75)"),
        (3, "tasten notes (NoteOff 70)"),
        (3, FINGERS),
    ];
    let goes = [(8, "tasten :gone"), (8, "tisch :gone")];
    let says_so = [
        (8, "tasten notes (NoteOff 61)"),
        (8, "tasten notes (NoteOff 62)"),
        (8, "tisch released (TouchPoint :id 3 :pos (vec2 0.5 0.25))"),
        (8, "tisch released (TouchPoint :id 4 :pos (vec2 -0.5 0.0))"),
        (8, "tisch held (list TouchPoint)"),
    ];
    let one = played(PLAYED, 7, typed(&[&held[..], &goes].concat()));
    let other = played(PLAYED, 7, typed(&[&held[..], &says_so].concat()));
    assert_eq!([&one.refused, &other.refused], [&[][..], &[]]);
    assert!(same(&one.ticks, &other.ticks));
    assert!(same(&one.ticks, &rehearsed(PLAYED, &one)));
    let effects = |k: usize| format!("{:?}", one.ticks[k].effects);
    assert_ne!(effects(4), effects(5));
    let version = New {
        text: format!("{PLAYED}\n(send 1 -> mehr)"),
        confirm: false,
    };
    let lines = typed(&[&held[..], &goes].concat());
    let after = changing(PLAYED, 7, lines, vec![(3, version)]);
    for (one, after) in one.ticks.iter().zip(&after.ticks) {
        assert!(after.effects.starts_with(&one.effects), "{one:?} {after:?}");
    }
}

/// ZS-10, DEVICE-23, DEVICE-32: what comes from them is in the recording, and what is of another type does not come in.
#[test]
fn what_is_played_is_in_the_recording() {
    let lines = [
        (0, "tasten notes (NoteOn 60 0.5)"),
        (0, "tasten controls (ControlChange :value 0.25 :number 7)"),
        (1, "tasten notes (NoteOn 60 1)"),
        (1, "tasten notes (ControlChange :number 7 :value 0.25)"),
        (2, "tasten controls (NoteOff 60)"),
        (2, "tisch pressed (TouchPoint :id 3 :pos (vec2 0.0 0.0))"),
        (3, FINGERS),
        (3, "tisch held [1]"),
        (4, "tisch released (TouchPoint :id 3 :pos (vec2 0.5 0.25))"),
        (5, "tisch notes (NoteOff 60)"),
    ];
    let host = played(PLAYED, 5, typed(&lines));
    assert!(same(&host.ticks, &rehearsed(PLAYED, &host)));
    let refused = host.refused.iter().map(|(line, _)| line.as_str());
    assert!(
        refused.eq([3, 4, 7, 9].map(|k| lines[k].1)),
        "{:?}",
        host.refused
    );
}
