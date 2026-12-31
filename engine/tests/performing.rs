//! What stands between a program that performs and the one who hears of it: which mode counts, whether someone looks
//! into it, where its faders stand, and when its show begins. What a program gives is not stated here (AGENTS.md rule
//! 30): what is heard is held against what the same performance says elsewhere, or against another one.

use std::fs;
use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use fugator::command::{Performance, Told, Watches, in_short, perform_and_look};
use fugator::mcp::Server;
use fugator::media::{
    Camera, Input, Instruments, Media, Microphone, Opened, Opening, Output, Show, Sight, Speaker,
    Synth,
};
use fugator::medium::{Fit, Inside, Medium};
use fugator::mode::Mode;
use fugator::named::Named;
use fugator::play::{Seen, UNFINISHED};
use fugator::project::{File, Project};
use fugator::{Outcome, Program, Recording, Size, run};

fn project(text: &str) -> Project {
    let file = File {
        name: "a.fuga".to_string(),
        text: text.to_string(),
    };
    Project::new(file, Vec::new()).unwrap()
}

/// Performs a program for so many ticks, in which this line comes in at once.
fn performed(
    project: &Project,
    ticks: usize,
    line: Option<&str>,
    look: Option<&mut dyn FnMut(Seen)>,
    mut hears: impl FnMut(&Told),
) -> Vec<Told> {
    let (send, lines) = channel();
    if let Some(line) = line {
        send.send(Ok(line.to_string())).unwrap();
    }
    let performance = Performance {
        size: Size::Of(4, 2),
        keeps_up: false,
        ticks: Some(ticks),
        lines: &lines,
        writes: false,
        confirm: false,
        changes: None,
    };
    let mut told = Vec::new();
    let mut hear = |of: Told| {
        hears(&of);
        told.push(of);
        Ok(())
    };
    let watches = Watches {
        look,
        ..Watches::default()
    };
    perform_and_look(project, &performance, None, in_short, watches, &mut hear).unwrap();
    told
}

/// MATCH-08: only in `develop` a program performs in which something that goes out hangs on a hole.
#[test]
fn the_mode_of_a_project_says_whether_it_performs() {
    for (word, mode) in Mode::WORDS {
        let ticks = |text: &str| {
            let told = performed(&project(text).with_mode(mode), 2, None, None, |_| {});
            let stops = told.iter().filter(|of| match of {
                Told::Stops(reason) => format!("{reason:?}").contains(UNFINISHED),
                _ => false,
            });
            let ticks = told.iter().filter(|of| matches!(of, Told::Tick { .. }));
            (ticks.count(), stops.count())
        };
        assert_eq!(ticks("(send 1 -> p)"), (2, 0), "{word}");
        let performs = if mode == Mode::Develop {
            (2, 0)
        } else {
            (0, 1)
        };
        assert_eq!(ticks("(send _ -> p)"), performs, "{word}");
    }
}

/// Who looks into a program that performs sees it before each of its ticks, and hears the same as one who does not.
#[test]
fn who_looks_sees_each_tick() {
    let project = project(
        "(defenum Weg (Hier) (Dort))\n(states (Hier) ((Hier) (to (Dort) :after 0.05)) ((Dort) (to (Hier) :after 0.02)))",
    );
    let values = |told: &[Told]| {
        let values = told.iter().filter_map(|of| match of {
            Told::Tick { shown, .. } => shown.value.clone(),
            _ => None,
        });
        values.collect::<Vec<_>>()
    };
    let mut seen = Vec::new();
    let mut look = |of: Seen| seen.push(of);
    let told = performed(&project, 12, None, Some(&mut look), |_| {});
    assert!(seen.len() == 12 && seen.iter().all(|of| of.states.len() == 1));
    let states = seen.iter().map(|of| in_short(&of.states[0].state));
    assert!(states.eq(values(&told)));
    assert_eq!(
        values(&performed(&project, 12, None, None, |_| {})),
        values(&told)
    );
}

/// CUE-24: whoever hears a performance hears where a cue moves a fader, and that is where the program reads it.
#[test]
fn where_a_cue_moves_a_fader_is_told() {
    let project = project(
        "(Control w :default 0.25 :range [0 1])\n(Cues M (Cue 1 :set {w 1.0} :fade 0.1))\n(control w)",
    );
    let told = performed(&project, 20, Some("(Go M)"), None, |_| {});
    let moved = told.iter().filter_map(|of| match of {
        Told::Moved { control, value } => Some((control.as_str(), value.as_str())),
        _ => None,
    });
    let moved: Vec<_> = moved.collect();
    assert!(moved.len() > 3 && moved.iter().all(|of| of.0 == "w"));
    assert_ne!(moved[0], moved[1]);
    let read = told.iter().rev().find_map(|of| match of {
        Told::Tick { shown, .. } => shown.value.as_deref(),
        _ => None,
    });
    assert_eq!(Some(moved[moved.len() - 1].1), read);
}

/// Films in which nothing stands, and how each was to be opened: how its pictures lie, and by which clock it goes.
#[derive(Debug, Default)]
struct Films(Mutex<Vec<(String, Fit, Option<Show>)>>);

#[derive(Debug)]
struct Nothing;

impl Inside for Nothing {}

const NONE: &str = "there is none here";

impl Media for Films {
    fn about(&self) -> &'static str {
        "films in which nothing stands"
    }

    fn opens(&self, of: &Opening<'_>) -> Result<Opened, String> {
        let opening = (of.source.to_string(), of.fit, of.show.cloned());
        self.0.lock().unwrap().push(opening);
        let medium = Medium::film([4, 2], [25, 1], 100, Arc::new(Nothing));
        Ok(Opened {
            medium: medium.ok_or("it has no picture")?,
            unreadable: Vec::new(),
        })
    }

    fn speaks(&self, _: &Output<'_>) -> Result<Box<dyn Speaker>, String> {
        Err(NONE.to_string())
    }

    fn listens(&self, _: &Input<'_>) -> Result<Box<dyn Microphone>, String> {
        Err(NONE.to_string())
    }

    fn looks(&self, _: &Sight<'_>) -> Result<Box<dyn Camera>, String> {
        Err(NONE.to_string())
    }

    fn is_played_on(&self, _: Option<&Named>) -> Result<Box<dyn Instruments>, String> {
        Err(NONE.to_string())
    }

    fn plays_on(&self, _: &Named) -> Result<Box<dyn Synth>, String> {
        Err(NONE.to_string())
    }
}

/// Performs a program that reads these films in a folder of its own, and gives how each was to be opened.
fn opened(name: &str, text: &str, hears: impl FnMut(&Told, &Films)) -> Vec<(String, Fit)> {
    let name = format!("fugator-{}-performing-{name}", std::process::id());
    let folder = std::env::temp_dir().join(name);
    fs::create_dir(&folder).unwrap();
    fs::write(folder.join("a.film"), "").unwrap();
    let films = Arc::new(Films::default());
    let project = project(text).in_folder(&folder);
    let project = project.with_media(Some(Arc::clone(&films) as Arc<dyn Media>));
    let mut hears = hears;
    performed(&project, 20, None, None, |of| hears(of, &films));
    fs::remove_dir_all(folder).unwrap();
    let films = films.0.lock().unwrap();
    films.iter().map(|of| (of.0.clone(), of.1)).collect()
}

/// RASTER-27, DEVICE-71: with each picture for an output comes how it is to lie there, also where the program says nothing of
/// it. No other effect says anything else.
#[test]
fn a_picture_comes_with_its_fit() {
    let fits = [
        ("a", "", Fit::Contain),
        ("b", ":fit :contain", Fit::Contain),
        ("c", ":fit :cover", Fit::Cover),
        ("d", ":fit :stretch", Fit::Stretch),
    ];
    let mut text = "(Venue saal".to_string();
    for (k, (name, ..)) in fits.iter().enumerate() {
        text += &format!(" (Output {name} :display {})", k + 1);
    }
    text += ")\n(let [n (+ (prev n 0) 1)] (do";
    for (name, fit, _) in fits {
        text += &format!(" (output {name} (generate (pixels 1 1) (fn [p] (float n))) {fit})");
    }
    let program = Program {
        text: &(text + "))"),
        size: Size::Of(4, 2),
    };
    let Outcome::Values { ticks, .. } = run(&program, &Recording::ticks(6)) else {
        panic!("{} has no values", program.text);
    };
    assert_eq!(ticks.len(), 6);
    for tick in ticks {
        let given = tick.effects.iter().map(|of| (of.target.as_str(), of.fit));
        assert_eq!(given.collect::<Vec<_>>(), fits.map(|of| (of.0, of.2)));
    }
}

/// FILE-28, FILE-29: whoever opens a film hears how its pictures are to lie, also where the program says nothing of it.
#[test]
fn a_film_is_opened_with_its_fit() {
    let mut text = String::new();
    let fits = [
        ("a", "", Fit::Contain),
        ("b", ":fit :contain", Fit::Contain),
        ("c", ":fit :cover", Fit::Cover),
        ("d", ":fit :stretch", Fit::Stretch),
    ];
    for (name, fit, _) in fits {
        text += &format!("(Video {name} :file \"a.film\" {fit})\n");
    }
    let mut opened = opened("fit", &(text + "1"), |_, _| {});
    opened.sort_by(|a, b| a.0.cmp(&b.0));
    assert_eq!(opened, fits.map(|of| (of.0.to_string(), of.2)));
}

/// FILE-02: a film that the program reads without a time goes with the show, which begins with the first tick and not
/// before the devices are there.
#[test]
fn the_show_begins_with_its_first_tick() {
    let mut times = Vec::new();
    let hears = |of: &Told, films: &Films| {
        let films = films.0.lock().unwrap();
        let show = films.first().and_then(|of| of.2.as_ref());
        let time = show.map(|show| show.time(Instant::now()));
        if let Told::Tick { number, .. } = of {
            times.push((*number, time.flatten()));
        }
    };
    let begun = Instant::now();
    opened("show", "(Video k :file \"a.film\")\n(texture k)", hears);
    assert_eq!(times.len(), 20);
    let mut last = Duration::ZERO;
    for (number, time) in times {
        let time = time.expect("the film goes with the show, and that has begun");
        // The first tick begins with the show, and each is told once it is computed.
        let begins = Duration::from_secs(1) / 60 * (number as u32 - 1);
        assert!(time >= begins && time >= last, "{number}: {time:?}");
        last = time;
    }
    assert!(last <= begun.elapsed());
}

/// A client of MCP gets a program computed with the pictures and films that the server was given a reader for.
#[test]
fn a_server_reads_with_what_it_was_given() {
    let name = format!("fugator-{}-performing-server", std::process::id());
    let folder = std::env::temp_dir().join(name);
    fs::create_dir(&folder).unwrap();
    fs::write(folder.join("a.film"), "").unwrap();
    let text = r#"(Video k :file \"a.film\") (size-of (texture k))"#;
    let request = format!(
        r#"{{"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {{"name": "run", "arguments": {{"program": "{text}"}}}}}}"#
    );
    let films = Arc::new(Films::default());
    for media in [None, Some(Arc::clone(&films) as Arc<dyn Media>)] {
        let is_there = media.is_some();
        let server = Server::default().within(&folder).unwrap();
        let answer = server.reading(media).answer(&request).expect("an answer");
        assert_eq!(!films.0.lock().unwrap().is_empty(), is_there, "{answer}");
    }
    fs::remove_dir_all(folder).unwrap();
}
