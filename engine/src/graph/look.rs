//! What a graph looks like, for the picture and for the window: every colour, line and letter stands here
//! and nowhere else. How large the nodes are and how far apart they lie stands in `face` and `layout`.

use std::time::Duration;

use super::face::Role;
use super::{Carries, Entry, Kind, Node};

/// A colour of a screen: red, green and blue.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Colour(pub u8, pub u8, pub u8);

/// What lies behind the graph.
pub const GROUND: Colour = Colour(0x17, 0x18, 0x1c);
/// The node one has chosen, and its wires.
pub const CHOSEN: Colour = Colour(0x4c, 0x9d, 0xff);
/// What is wrong: a wire that goes in where it does not fit, or a node with an error.
pub const WRONG: Colour = Colour(0xff, 0x3f, 0x3f);
/// How wide the line around one that stands out is, and that of its wires.
pub const THICK: f64 = 2.5;

const BOX: Colour = Colour(0x2a, 0x2e, 0x36);
const REGION: Colour = Colour(0x1e, 0x20, 0x25);
const HEAD: Colour = Colour(0x26, 0x29, 0x30);
const STATE: Colour = Colour(0x35, 0x3a, 0x45);
const EDGE: Colour = Colour(0x6d, 0x74, 0x80);
/// The edge of a form that is no program.
const FAINT: Colour = Colour(0x42, 0x46, 0x4e);
const INK: Colour = Colour(0xe8, 0xea, 0xed);
const QUIET: Colour = Colour(0x9a, 0xa1, 0xac);
const NAME: Colour = Colour(0xff, 0xb4, 0x5e);
const WIRE: Colour = Colour(0x8b, 0x92, 0x9e);
const OPEN: Colour = Colour(0xff, 0x7a, 0x7a);
const SOURCE: Colour = Colour(0x7f, 0xb2, 0xff);
const KEEPS: Colour = Colour(0xf0, 0xcf, 0x57);
const EFFECT: Colour = Colour(0xff, 0x9d, 0x6b);
const FUNCTION: Colour = Colour(0xb7, 0x9c, 0xf5);
/// What an expression gives while the program runs.
const RUNS: Colour = Colour(0x7d, 0xdb, 0xa3);

/// What the colours of the edges say.
pub const KEY: [(Colour, &str); 4] = [
    (SOURCE, "reads from outside"),
    (KEEPS, "keeps state"),
    (EFFECT, "effect"),
    (FUNCTION, "fn"),
];

/// The line around a shape, or that of a wire.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Line {
    pub colour: Colour,
    pub width: f64,
    /// How long its dashes are and how far apart; none where it goes through.
    pub dash: Option<[f64; 2]>,
}

/// How a shape is filled and what line goes around it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Ink {
    pub fill: Option<Colour>,
    pub line: Option<Line>,
}

/// The letters of a word.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Letters {
    pub colour: Colour,
    /// How wide each of them is: a graph is laid out for letters that are all as wide.
    pub wide: f64,
    pub bold: bool,
    pub slanted: bool,
}

impl Ink {
    fn fill(colour: Colour) -> Ink {
        Ink {
            fill: Some(colour),
            line: None,
        }
    }

    fn line(colour: Colour, width: f64, dash: Option<[f64; 2]>) -> Ink {
        let line = Line {
            colour,
            width,
            dash,
        };
        Ink {
            fill: None,
            line: Some(line),
        }
    }
}

/// The box of a node.
pub(super) fn of_a_box(of: &Node) -> Ink {
    // Of all that holds, the last counts.
    let mut edge = EDGE;
    for (is_it, colour) in [
        (of.kind == Kind::Card, FAINT),
        (of.kind == Kind::Source, SOURCE),
        (of.kind == Kind::Effect, EFFECT),
        (of.state, KEEPS),
        (of.kind == Kind::Function, FUNCTION),
    ] {
        if is_it {
            edge = colour;
        }
    }
    let dash = matches!(of.kind, Kind::Branch | Kind::Function).then_some([4.0, 3.0]);
    let ink = Ink::line(edge, 1.0, dash);
    match of.kind {
        Kind::Divider => Ink::default(),
        Kind::Card => ink,
        _ => Ink {
            fill: Some(if of.region { REGION } else { BOX }),
            ..ink
        },
    }
}

/// What lies behind the words of a region.
pub(super) fn of_a_head() -> Ink {
    Ink::fill(HEAD)
}

pub(super) fn of_a_wire(carries: Carries) -> Ink {
    let (colour, dash) = match carries {
        Carries::Value => (WIRE, None),
        Carries::Before => (KEEPS, Some([5.0, 4.0])),
        Carries::Function => (FUNCTION, Some([2.0, 3.0])),
    };
    Ink::line(colour, 1.5, dash)
}

/// An end of a wire at the edge of a node; none for the output.
pub(super) fn of_a_pin(input: Option<Entry>) -> Ink {
    Ink::fill(match input {
        Some(Entry::Hole) => OPEN,
        _ => WIRE,
    })
}

/// The point in a node under which a wire comes in, and an open input.
pub(super) fn of_a_point(is_open: bool) -> Ink {
    match is_open {
        true => Ink::line(OPEN, 1.6, None),
        false => Ink::fill(WIRE),
    }
}

/// How wide a letter of the head is, and one of the small words.
pub(super) const WIDE: f64 = 7.8;
pub(super) const SMALL: f64 = 6.2;

/// The letters of a word on a node of this kind.
pub(super) fn of_a_word(role: Role, kind: Kind) -> Letters {
    let small = |colour| Letters {
        colour,
        wide: SMALL,
        bold: false,
        slanted: false,
    };
    match role {
        Role::Head | Role::Value => Letters {
            wide: WIDE,
            bold: role == Role::Head,
            ..small(INK)
        },
        Role::Name => small(NAME),
        Role::Reads => small(SOURCE),
        Role::Line if kind == Kind::Divider => small(INK),
        Role::Caption | Role::Line | Role::Point | Role::Hole => small(QUIET),
    }
}

/// The box of a state, or that around several.
pub(super) fn of_a_state(is_around: bool) -> Ink {
    let (fill, edge) = match is_around {
        true => (REGION, FAINT),
        false => (STATE, EDGE),
    };
    Ink {
        fill: Some(fill),
        ..Ink::line(edge, 1.0, None)
    }
}

/// The name of a state, and what stands in the row of a line.
pub(super) fn of_a_title() -> Letters {
    of_a_word(Role::Head, Kind::Form)
}

pub(super) fn of_a_condition() -> Letters {
    Letters {
        colour: INK,
        ..of_a_word(Role::Line, Kind::Form)
    }
}

/// The point at the state with which a `states` begins.
pub(super) fn of_a_start() -> Ink {
    Ink::fill(INK)
}

/// The row of a track, and in it the bar of a Clip, the slope where that comes or goes, the way of the values between
/// Keys, where they go or stay, and the point of a Key.
pub(super) fn of_a_row() -> Ink {
    Ink::fill(REGION)
}

pub(super) fn of_a_clip() -> Ink {
    Ink {
        fill: Some(STATE),
        ..Ink::line(EDGE, 1.0, None)
    }
}

pub(super) fn of_a_fade() -> Ink {
    Ink::line(QUIET, 1.0, None)
}

pub(super) fn of_a_way() -> Ink {
    Ink::line(SOURCE, 1.4, None)
}

/// The line where a `playhead` stands.
pub(super) fn of_a_head_of_time() -> Ink {
    Ink::line(INK, 1.6, None)
}

pub(super) fn of_a_key() -> Ink {
    Ink::fill(INK)
}

pub(super) fn of_a_key_without_a_height() -> Ink {
    Ink::line(SOURCE, 1.4, None)
}

/// The line of a time at the scale, a `Loop` above the tracks, and the line of a `Marker`.
pub(super) fn of_a_time() -> Ink {
    Ink::line(FAINT, 0.7, None)
}

pub(super) fn of_a_loop() -> Ink {
    Ink {
        fill: Some(HEAD),
        ..Ink::line(KEEPS, 1.0, None)
    }
}

pub(super) fn of_a_marker() -> Ink {
    Ink::line(NAME, 1.0, None)
}

/// What a hand holds in a score, over what stands there.
pub(super) fn of_what_is_held() -> Ink {
    Ink::line(CHOSEN, 1.6, None)
}

/// The line at a time at which something else stands, too.
pub(super) fn of_what_it_meets() -> Ink {
    Ink::line(CHOSEN, 4.0, None)
}

/// The ground alone, so that a word can be read where others stand.
pub(super) fn of_the_ground() -> Ink {
    Ink::fill(GROUND)
}

/// A word that stands back behind the others.
pub(super) fn of_a_quiet_word() -> Letters {
    of_a_word(Role::Line, Kind::Form)
}

/// The sign at which one opens a node.
pub(super) fn of_an_opener() -> Ink {
    Ink::line(INK, 1.6, None)
}

/// The arrow of a line, which may lead back to where a state was left.
pub(super) fn of_an_arrow(is_back: bool) -> Ink {
    Ink::line(WIRE, 1.2, is_back.then_some([4.0, 3.0]))
}

/// The line around the box of the state that holds, and what is said of it.
pub(super) fn of_a_state_that_holds() -> Ink {
    Ink::line(KEEPS, 2.0, None)
}

pub(super) fn of_what_holds() -> Letters {
    Letters {
        colour: KEEPS,
        ..of_a_word(Role::Line, Kind::Form)
    }
}

/// What an expression gives while the program runs, where it has no value, and what lies behind the word.
pub(super) fn of_a_value() -> Letters {
    Letters {
        colour: RUNS,
        ..of_a_word(Role::Line, Kind::Form)
    }
}

pub(super) fn of_a_missing_value() -> Letters {
    Letters {
        colour: OPEN,
        ..of_a_word(Role::Line, Kind::Form)
    }
}

/// How long something takes, which is this part of the time that a tick may take: the more, the more it stands out.
pub(super) fn of_a_time_it_takes(part: f64) -> Letters {
    let colour = match part {
        ..0.01 => QUIET,
        ..0.05 => RUNS,
        ..0.2 => KEEPS,
        _ => OPEN,
    };
    Letters {
        colour,
        ..of_a_word(Role::Line, Kind::Form)
    }
}

pub(super) fn of_the_place_of_a_value() -> Ink {
    Ink::fill(GROUND)
}

/// The field with the colour that an expression gives.
pub(super) fn of_a_field(colour: Colour) -> Ink {
    Ink {
        fill: Some(colour),
        ..Ink::line(EDGE, 0.7, None)
    }
}

/// An event that came so long ago: bright at first, and then like any other value.
pub(super) fn of_an_event(ago: Duration) -> Letters {
    let left = (1.0 - ago.as_secs_f32() / BRIGHT).max(0.0);
    let (Colour(r, g, b), Colour(red, green, blue)) = (RUNS, INK);
    let colour = Colour(
        mixed(r, red, left),
        mixed(g, green, left),
        mixed(b, blue, left),
    );
    Letters {
        colour,
        bold: left > 0.0,
        ..of_a_value()
    }
}

/// So much of the second one, and the rest of the first.
fn mixed(a: u8, b: u8, of: f32) -> u8 {
    (f32::from(a) + of * (f32::from(b) - f32::from(a))) as u8
}

/// How long an arrow stays bright after its line was taken, and an event after it came, in seconds.
const BRIGHT: f32 = 0.8;

/// The arrow of a line that was taken so long ago: bright at first, and none where it looks like the others again.
pub(super) fn of_a_taken_arrow(ago: Duration, is_back: bool) -> Option<Ink> {
    let left = 1.0 - ago.as_secs_f32() / BRIGHT;
    let (Colour(r, g, b), Colour(red, green, blue)) = (WIRE, KEEPS);
    let colour = Colour(
        mixed(r, red, left),
        mixed(g, green, left),
        mixed(b, blue, left),
    );
    let dash = is_back.then_some([4.0, 3.0]);
    (left > 0.0).then(|| Ink::line(colour, 1.2 + 1.2 * f64::from(left), dash))
}

/// The number of an effect beside its node.
pub(super) fn of_a_number() -> Letters {
    Letters {
        colour: EFFECT,
        ..of_a_word(Role::Line, Kind::Effect)
    }
}

/// The name of an input inside its region: one that has it there, or one that a value from outside takes.
pub(super) fn of_an_input(input: Entry) -> Letters {
    let small = of_a_word(Role::Line, Kind::Form);
    match input {
        Entry::Through => Letters {
            slanted: true,
            ..small
        },
        _ => Letters {
            colour: INK,
            ..small
        },
    }
}
