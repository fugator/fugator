//! What goes over the network, against packets that other programs wrote: python-osc 1.10.3, sacn 1.11.0 and
//! stupidArtnet 1.6.0. Nothing here says what a Fuga program gives (AGENTS.md rule 30).

use std::time::Duration;

use fugator::dmx::{Levels, Protocol, Sender, Universe};
use fugator::osc::{Argument, Message, messages};

const MESSAGE: &[u8] = b"/tor/abstand\0\0\0\0,fisTFhdbNi\0?\0\0\0\0\0\0\x03Finale\0\0\
    \0\0\x01\0\0\0\0\0?\xb9\x99\x99\x99\x99\x99\x9a\0\0\0\x03abc\0\0\0\0\x07";

/// A bundle with a message, a bundle of two for a later time, and a message.
const BUNDLE: &[u8] = b"#bundle\0\0\0\0\0\0\0\0\x01\0\0\0\x18/pult/Szene\0,s\0\0Finale\0\0\0\0\08\
    #bundle\0\xee\xd5\xcc\0\0\0\0\0\0\0\0\x10/innen\0\0,i\0\0\0\0\0\x01\
    \0\0\0\x10/innen\0\0,i\0\0\0\0\0\x02\0\0\0\x10/pult/Go\0\0\0\0,\0\0\0";

/// What [`arguments_that_go_out`] are in a packet.
const GOES_OUT: &[u8] =
    b"/cue/3/go\0\0\0,fissTFhd\0\0\0?\0\0\0\xff\xff\xff\xfdGr\xc3\xbcn\0\0\0\0\0\0\0\
    \0\0\x01\0\0\0\0\0?\xb9\x99\x99\x99\x99\x99\x9a";

/// What stands before the channels in a packet of universe 513, by a sender with the numbers 0 to 15.
const SACN: &[u8] = b"\0\x10\0\0ASC-E1.17\0\0\0rn\0\0\0\x04\
    \0\x01\x02\x03\x04\x05\x06\x07\x08\t\n\x0b\x0c\r\x0e\x0f\
    rX\0\0\0\x02Probe\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\
    \0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0d\0\0\0\0\
    \x02\x01r\x0b\x02\xa1\0\0\0\x01\x02\x01\0";

/// The same of Art-Net for universe 259, in the first packet.
const ART_NET: &[u8] = b"Art-Net\0\0P\0\x0e\x01\0\x03\x01\x02\0";

fn message(address: &str, arguments: &[Argument]) -> Message {
    Message {
        address: address.to_string(),
        arguments: arguments.to_vec(),
    }
}

fn arguments_that_go_out() -> [Argument; 8] {
    [
        Argument::Single(0.5),
        Argument::Whole(-3),
        Argument::Text("Grün".to_string()),
        Argument::Text(String::new()),
        Argument::Truth(true),
        Argument::Truth(false),
        Argument::Whole(1 << 40),
        Argument::Double(0.1),
    ]
}

fn levels() -> Levels {
    std::array::from_fn(|k| (k * 7 % 256) as u8)
}

fn universe(protocol: Protocol, number: u16) -> Universe {
    let sender = Sender {
        id: std::array::from_fn(|k| k as u8),
        name: "Probe".to_string(),
    };
    Universe::new(protocol, number, sender)
}

#[test]
fn a_message_has_its_arguments_in_order() {
    let arguments = [
        Argument::Single(0.5),
        Argument::Whole(3),
        Argument::Text("Finale".to_string()),
        Argument::Truth(true),
        Argument::Truth(false),
        Argument::Whole(1 << 40),
        Argument::Double(0.1),
        Argument::Other,
        Argument::Other,
        Argument::Whole(7),
    ];
    let read = messages(MESSAGE).unwrap();
    assert_eq!(read, [message("/tor/abstand", &arguments)]);
}

/// DEVICE-05: the messages of a bundle in their order, those of a bundle in it at its place.
#[test]
fn a_bundle_gives_its_messages_in_order() {
    let expected = [
        message("/pult/Szene", &[Argument::Text("Finale".to_string())]),
        message("/innen", &[Argument::Whole(1)]),
        message("/innen", &[Argument::Whole(2)]),
        message("/pult/Go", &[]),
    ];
    assert_eq!(messages(BUNDLE).unwrap(), expected);
}

/// DEVICE-14: a message is one also where nobody knows what it carries.
#[test]
fn a_message_with_unknown_arguments_is_still_one() {
    let untagged: &[u8] = b"/go\0\0\0\0\x01";
    let unknown: &[u8] = b"/go\0,iXi\0\0\0\0\0\0\0\x01?";
    let no_text: &[u8] = b"/go\0,s\0\0\xff\xfe\0\0";
    for (packet, arguments) in [
        (untagged, vec![Argument::Other]),
        (unknown, vec![Argument::Whole(1), Argument::Other]),
        (no_text, vec![Argument::Other]),
        (b"/go\0", vec![]),
    ] {
        assert_eq!(messages(packet), Some(vec![message("/go", &arguments)]));
    }
}

/// DEVICE-90: what goes out has the bytes that others write for it, and is read as what was written, however long its
/// texts are.
#[test]
fn a_message_is_written_as_others_write_it() {
    let all = message("/cue/3/go", &arguments_that_go_out());
    assert_eq!(all.packet().unwrap(), GOES_OUT);
    assert_eq!(message("/go", &[]).packet().unwrap(), b"/go\0,\0\0\0");
    for length in 0..9 {
        let text = Argument::Text("x".repeat(length));
        let one = message(&format!("/{}", "y".repeat(length)), &vec![text; length]);
        let packet = one.packet().unwrap();
        assert_eq!(packet.len() % 4, 0);
        assert_eq!(messages(&packet), Some(vec![one]));
    }
}

/// DEVICE-99, and what no packet carries.
#[test]
fn what_no_packet_carries_does_not_go_out() {
    let one = |of: Argument| message("/a", &[of]).packet();
    for number in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        assert!(one(Argument::Single(number)).is_err());
        assert!(one(Argument::Double(number.into())).is_err());
    }
    assert!(one(Argument::Other).is_err());
    assert!(one(Argument::Text("a\0b".to_string())).is_err());
    assert!(one(Argument::Text("x".repeat(65_000))).is_ok());
    assert!(one(Argument::Text("x".repeat(66_000))).is_err());
    for address in ["", "a", "#bundle", "/a\0"] {
        assert!(message(address, &[]).packet().is_err(), "{address:?}");
    }
}

/// A packet that ends too early gives nothing, and none makes the reader fail, however deep its bundles lie.
#[test]
fn a_broken_packet_gives_nothing() {
    for packet in [MESSAGE, BUNDLE] {
        for end in 0..packet.len() {
            let read = messages(&packet[..end]);
            assert!(read.is_none_or(|read| read.len() < 4), "{end}");
        }
        for k in 0..packet.len() {
            for byte in [0, 1, b',', 0x7f, 0xff] {
                let mut packet = packet.to_vec();
                packet[k] = byte;
                let _ = messages(&packet);
            }
        }
    }
    for packet in ["", "abc\0", "go\0\0,\0\0\0", "#bundle\0", "/go"] {
        assert_eq!(messages(packet.as_bytes()), None, "{packet:?}");
    }
    let mut deep = Vec::new();
    while deep.len() < 65_000 {
        let mut around = b"#bundle\0\0\0\0\0\0\0\0\x01".to_vec();
        around.extend((deep.len() as i32).to_be_bytes());
        around.extend(&deep);
        deep = around;
    }
    assert_eq!(messages(&deep), None);
}

#[test]
fn a_universe_is_written_as_others_write_it() {
    let levels = levels();
    for (protocol, number, begins) in [
        (Protocol::Sacn, 513, SACN),
        (Protocol::ArtNet, 259, ART_NET),
    ] {
        let packet = universe(protocol, number).packet(&levels, Duration::ZERO);
        assert_eq!(packet.len(), begins.len() + levels.len());
        assert!(packet.starts_with(begins), "{protocol:?}");
        assert!(packet.ends_with(&levels), "{protocol:?}");
    }
}

/// Each packet has the next number, so that a receiver sees which came late.
#[test]
fn packets_are_counted() {
    for (protocol, at, last, first) in [
        (Protocol::Sacn, 111, 255, 0),
        (Protocol::ArtNet, 12, 255, 1),
    ] {
        let mut universe = universe(protocol, 1);
        let mut packet = || universe.packet(&levels(), Duration::ZERO)[at];
        let mut before = packet();
        for _ in 0..600 {
            let next = packet();
            assert_eq!(next, if before == last { first } else { before + 1 });
            before = next;
        }
    }
}

/// DEVICE-63: what was given last is sent again and again, at once where a channel changes.
#[test]
fn a_sender_goes_on() {
    let (dark, bright) = ([0; 512], levels());
    let mut universe = universe(Protocol::Sacn, 1);
    let mut now = Duration::ZERO;
    let mut times = Vec::new();
    for _ in 0..8 {
        assert!(universe.due(&dark) >= now);
        now = universe.due(&dark);
        universe.packet(&dark, now);
        times.push(now);
    }
    let waits: Vec<Duration> = times.windows(2).map(|pair| pair[1] - pair[0]).collect();
    assert!(waits.is_sorted());
    // A receiver of sACN takes a sender for lost after 2.5 seconds.
    assert!(waits.iter().all(|wait| *wait < Duration::from_secs(1)));
    // Two packets lie so far apart that a cable carries both.
    assert!(waits.iter().all(|wait| *wait >= Duration::from_millis(22)));
    let soon = universe.due(&bright);
    assert!(soon < universe.due(&dark));
    universe.packet(&bright, soon);
    assert!(universe.due(&dark) > soon);
}

/// A sender of sACN says that it ends, in packets that differ from the one before only by that and by their
/// number.
#[test]
fn a_sender_says_that_it_ends() {
    let mut universe = universe(Protocol::Sacn, 1);
    assert!(universe.ends().is_empty(), "nobody has heard of it");
    let last = universe.packet(&levels(), Duration::ZERO);
    let ends = universe.ends();
    assert!(!ends.is_empty());
    for packet in ends {
        let differ: Vec<usize> = (0..last.len()).filter(|&k| packet[k] != last[k]).collect();
        assert_eq!(differ, [111, 112]);
    }
}
