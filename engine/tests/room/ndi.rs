//! What goes out over NDI and comes in (`99-ndi`): each outlet gets what the program gives it, and nobody has to look at
//! the pictures for that.

use std::collections::BTreeSet;
use std::sync::atomic::Ordering;
use std::time::Instant;

use fugator::Program;
use fugator::command::{Performance, State, Taken, Told, Watches, in_short, perform_and_look};
use fugator::media::{Outlet, Sending};
use fugator::mode::Mode;
use fugator::movable::Movable;
use fugator::named::Named;
use fugator::picture::Picture;
use fugator::typeface::Faces;
use fugator::wall::{Outputs, Wall};

use super::{Next, Room, SIZE, heard, is_as_recorded, is_as_with, states, values};

/// What an outlet was asked for or got.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Out {
    Opens(String, [u32; 2], f64),
    Shows(String, Picture),
    Darkens(String, bool),
}

struct Sends {
    name: String,
    room: Room,
}

impl Room {
    pub(super) fn sends(&self, of: &Sending<'_>) -> Result<Box<dyn Outlet>, String> {
        let name = of.name.to_string();
        let room = *self.opens(None)?;
        let mut out = room.out.lock().unwrap();
        out.push(Out::Opens(name.clone(), of.size, of.rate));
        drop(out);
        Ok(Box::new(Sends { name, room }))
    }

    /// The pictures that this outlet got.
    fn shown_at(&self, outlet: &str) -> Vec<Picture> {
        let out = self.out.lock().unwrap();
        let pictures = out.iter().filter_map(|of| match of {
            Out::Shows(name, picture) if name == outlet => Some(picture.clone()),
            _ => None,
        });
        pictures.collect()
    }
}

impl Outlet for Sends {
    fn says(&self) -> String {
        "the room".to_string()
    }

    fn shows(&mut self, picture: Picture) {
        let shows = Out::Shows(self.name.clone(), picture);
        self.room.out.lock().unwrap().push(shows);
    }

    fn is_put_out(&mut self, is_dark: bool) {
        let put_out = Out::Darkens(self.name.clone(), is_dark);
        self.room.out.lock().unwrap().push(put_out);
    }

    fn problem(&mut self) -> Option<String> {
        self.room.problem.lock().unwrap().take()
    }
}

/// Gives an outlet another picture in each tick, transparent by half.
const SENDS: &str = "(NdiOut sende :name \"Programm\" :size [4 2] :fps 25)\n\
    (output sende (let [n (+ (prev n 0) 1)]\n\
      (generate (pixels 2 1) (fn [p] (rgba (float n) 0.0 0.0 0.5)))))\n\
    (ok? sende)";

/// The same once.
const ONCE: &str = "(NdiOut sende :size [4 2])\n\
    (output sende (generate (pixels 2 1) (fn [p] 0.5)))\n\
    (ok? sende)";

fn ends_after(ticks: usize) -> impl FnMut(usize, &[Told]) -> Next {
    move |at, _| match at >= ticks {
        true => Next::Ends,
        false => Next::Plays,
    }
}

/// NDI-10 to NDI-12: an outlet is opened as the program says, else with its own name.
#[test]
fn an_outlet_is_opened_as_the_program_says() {
    let room = Room::default();
    room.performed(&format!("(NdiOut titel)\n{SENDS}"), ends_after(1));
    let out = room.out.lock().unwrap().clone();
    let is_opened = |of: &&Out| matches!(of, Out::Opens(..));
    assert_eq!(out.iter().filter(is_opened).count(), 2);
    for (name, size, rate) in [("titel", [1920, 1080], 60.0), ("Programm", [4, 2], 25.0)] {
        assert!(
            out.contains(&Out::Opens(name.to_string(), size, rate)),
            "{out:?}"
        );
    }
}

/// NDI-09, NDI-13: it gets each picture that the program gives it, as that is, although nobody looks at the pictures here.
#[test]
fn an_outlet_gets_what_the_program_gives_it() {
    let room = Room::default();
    let told = room.performed(SENDS, ends_after(10));
    let shown = room.shown_at("Programm");
    assert_eq!(shown.len(), values(&told).len());
    assert!(shown.windows(2).all(|two| two[0] != two[1]), "{shown:?}");
    let has_opacity = |of: &Picture| of.size() == (2, 1) && of.light().len() == 4;
    assert!(shown.iter().all(has_opacity), "{shown:?}");
    is_as_recorded(SENDS, &told);
}

/// NDI-09: what goes out is no screen of the show. It is to be seen where nothing else is, and whoever wants the pictures of
/// all outputs gets it, too.
#[test]
fn an_outlet_is_no_screen() {
    let beside = format!("(output main (generate (pixels 4 2) (fn [p] 1.0)))\n{SENDS}");
    for (text, seen, outputs) in [
        (beside.as_str(), "main", vec!["main", "sende"]),
        (SENDS, "sende", vec!["sende"]),
    ] {
        let room = Room::default();
        let (_send, lines) = std::sync::mpsc::channel();
        let performance = Performance {
            size: SIZE,
            ticks: Some(5),
            lines: &lines,
            writes: false,
            confirm: false,
            changes: None,
            keeps_up: true,
        };
        let mut given = BTreeSet::new();
        let mut gives = |name: &str, _: Picture| _ = given.insert(name.to_string());
        let mut keep = |_, _: Taken| Ok(None);
        let watches = Watches {
            keep: Some(&mut keep),
            gives: Some(&mut gives),
            ..Watches::default()
        };
        let mut shows = Vec::new();
        let mut hear = |told: Told| {
            if let Told::Tick { shown, .. } = told {
                shows.push(shown.given);
            }
            Ok(())
        };
        let project = room.project(text);
        perform_and_look(&project, &performance, None, in_short, watches, &mut hear).unwrap();
        assert_eq!(shows, vec![Some(seen.to_string()); 5]);
        assert!(given.iter().eq(&outputs), "{given:?}");
        assert_eq!(room.shown_at("Programm").len(), 5);
    }
}

/// NDI-09: a projector is offered the outputs that are screens, wherever an outlet stands in the text, and a wall that shows
/// nothing yet stands in front of the first of them.
#[test]
fn a_projector_throws_no_outlet() {
    let room = Room::default();
    let sends = "(NdiOut sende)\n(output sende (generate (pixels 2 1) (fn [p] 0.5)))\n";
    let shows = |output: &str| format!("(output {output} (generate (pixels 2 1) (fn [p] 1.0)))");
    let main = format!("{sends}{}", shows("main"));
    let venue = "(Venue haus (Output wand :display 1) (Output boden :display 2))\n";
    let venue = format!("{sends}{venue}{}", shows("boden"));
    for (text, screens) in [(main, vec!["main"]), (venue, vec!["wand", "boden"])] {
        let movable = Movable::of(&Program::new(&text), &Faces::default());
        assert_eq!(movable.unwrap().outputs, screens);
        let mut wall = Wall::new(Mode::Show, SIZE, Instant::now());
        let version = wall.is_for_another().unwrap();
        wall.has(version, &Outputs::of(&room.project(&text), SIZE).unwrap());
        assert_eq!(wall.first(), Some(screens[0]));
    }
}

/// NDI-11: a size that no raster has is told, and the show goes on without that outlet or that source.
#[test]
fn a_size_beyond_every_raster_is_told() {
    let size = ":size [1920000 1080000]";
    for text in [
        format!("(NdiOut fern {size})\n1"),
        format!("(NdiIn fern {size})\n1"),
    ] {
        let room = Room::default();
        let told = room.performed(&text, ends_after(2));
        assert!(room.out.lock().unwrap().is_empty());
        let is_told = |of: &State| matches!(of, State::Gone(why) if why.contains("1080000"));
        assert!(
            states(&told, "fern").iter().any(|of| is_told(of)),
            "{told:?}"
        );
        assert_eq!(values(&told).len(), 2);
    }
}

/// NDI-17: `Panic` puts an outlet out, and nothing else changes there.
#[test]
fn panic_puts_an_outlet_out() {
    let room = Room::default();
    let told = room.performed(SENDS, |ticks, _| match ticks {
        5 => Next::Hears("(Panic)"),
        20 => Next::Ends,
        _ => Next::Plays,
    });
    let out = room.out.lock().unwrap().clone();
    let put_out = out.iter().filter(|of| matches!(of, Out::Darkens(..)));
    let is = Out::Darkens("Programm".to_string(), true);
    assert_eq!(put_out.collect::<Vec<_>>(), [&is]);
    assert_eq!(room.shown_at("Programm").len(), values(&told).len());
}

/// DEVICE-51, DEVICE-63: one that goes is told, and one that is open again, or that another version declares in another way,
/// goes on with its last picture, dark where it was dark.
#[test]
fn an_outlet_goes_on_where_it_was() {
    let room = Room::default();
    let mut is_empty = false;
    let told = room.performed(ONCE, |ticks, told| {
        match ticks {
            5 => return Next::Hears("(Panic)"),
            10 => {
                room.is_empty.store(true, Ordering::Relaxed);
                *room.problem.lock().unwrap() = Some("pulled out".to_string());
            }
            _ if !is_empty && states(told, "sende").len() > 2 => {
                is_empty = true;
                room.is_empty.store(false, Ordering::Relaxed);
            }
            _ if states(told, "sende").len() > 3 => return Next::Ends,
            _ => {}
        }
        Next::Plays
    });
    assert!(matches!(
        states(&told, "sende")[..],
        [
            State::Open(_),
            State::Gone(_),
            State::Gone(_),
            State::Open(_)
        ]
    ));
    assert!(heard(&told).ends_with(&["sende :gone", "sende :back"]));
    let out = room.out.lock().unwrap().clone();
    let again = out.iter().rposition(|of| matches!(of, Out::Opens(..)));
    let is_dark = Out::Darkens("sende".to_string(), true);
    assert_eq!(out[again.unwrap() + 1], is_dark);
    let last = room.shown_at("sende");
    assert_eq!(last.first(), last.last());

    let room = Room::default();
    // The new version gives it nothing by itself.
    let larger = "(NdiOut sende :size [8 4])\n(ok? sende)";
    room.performed(ONCE, |ticks, told| match ticks {
        10 => Next::Swaps(larger.to_string()),
        _ if ticks > 10 && states(told, "sende").len() > 1 => Next::Ends,
        _ => Next::Plays,
    });
    let out = room.out.lock().unwrap().clone();
    let again = out.iter().rposition(|of| matches!(of, Out::Opens(..)));
    let behind = &out[again.unwrap()..];
    let opens = Out::Opens("sende".to_string(), [8, 4], 60.0);
    assert!(
        matches!(behind, [first, Out::Darkens(_, false), Out::Shows(..)] if *first == opens),
        "{behind:?}"
    );
}

/// NDI-01, NDI-02, NDI-07, NDI-08: what a source sends comes in like the picture of a camera, with its opacity, and a
/// recording has a transparent one for it.
#[test]
fn a_source_delivers_like_a_camera() {
    let room = Room::default();
    let text = "(NdiIn regie :device \"Kamera 2\" :size [2 1])\n(port regie image)";
    let told = room.performed(text, |ticks, _| {
        match ticks {
            5 => room.shows([0.5, 0.0, 0.0, 0.5], [2, 1]),
            15 => return Next::Ends,
            _ => {}
        }
        Next::Plays
    });
    assert_eq!(*room.sights.lock().unwrap(), [([2, 1], None)]);
    let named = Named::By("Kamera 2".to_string());
    assert_eq!(*room.asked.lock().unwrap(), [Some(named)]);
    assert_eq!(heard(&told).len(), 1);
    is_as_with(text, &told, |_, line| {
        line.replace("(rgba 0.0 0.0 0.0 0.0)", "(rgba 1.0 0.0 0.0 0.5)")
    });
    let mut values = values(&told);
    values.dedup();
    assert_eq!(values.len(), 2, "{values:?}");
}
