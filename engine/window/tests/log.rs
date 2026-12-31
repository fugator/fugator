//! The log of the window, with someone's mouse and keys: what was told stands there, and one chooses among it. What a
//! program gives is not stated here (AGENTS.md rule 30).

use std::time::Duration;

use egui::{Event, Modifiers, PointerButton, Pos2, RawInput, Rect, Vec2};
use fugator::Size;
use fugator::behind::{Beat, Behind};
use fugator::command::{At, Placed, Reason, State, Told, UNKNOWN};
use fugator::project::{File, Project};
use fugator_window::areas::Areas;
use fugator_window::desk::Desk;
use fugator_window::performer::News;
use fugator_window::texts::{of_a_finding, of_a_reason, plain};

const PROGRAM: &str = "(Control speed :default 1.0 :range [0 4])\n(control speed)";

/// A desk whose log is in front, and the texts in that with their places.
struct Table {
    context: egui::Context,
    desk: Desk,
    areas: Areas,
    texts: Vec<(String, Rect)>,
}

impl Table {
    fn new() -> Table {
        let context = egui::Context::default();
        context.set_fonts(fugator_window::of_this_computer().unwrap());
        let mut desk = Desk::new("a.fuga".to_string(), Size::Unknown);
        desk.hears(News::Begins(project(PROGRAM)));
        let areas = "(beside 1 (tabs 1 log) 1 (tabs 1 text graph picture controls))";
        let mut table = Table {
            context,
            desk,
            areas: Areas::read(areas).unwrap(),
            texts: Vec::new(),
        };
        table.settles();
        table
    }

    fn frame(&mut self, events: Vec<Event>) {
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1800.0, 720.0))),
            events,
            ..RawInput::default()
        };
        let output = self.context.run_ui(input, |ui| {
            self.desk.show(&mut self.areas, ui);
        });
        self.texts.clear();
        for of in &output.shapes {
            texts(&of.shape, &mut self.texts);
        }
        // Beside it stands the text, and below it what holds now.
        self.texts
            .retain(|(_, at)| at.min.x < 890.0 && at.max.y < 560.0);
        output.drop_without_applying_deltas();
    }

    fn settles(&mut self) {
        for _ in 0..5 {
            self.frame(Vec::new());
        }
    }

    fn hears(&mut self, told: Told) {
        self.desk.hears(News::Told(told));
    }

    /// What is sent to `dmx` in a tick.
    fn sends(&mut self, number: usize, values: &[&str]) {
        let effects = values.iter().map(|of| (of.to_string(), "dmx".to_string()));
        self.desk.hears(News::Ticked {
            number,
            effects: effects.collect(),
            late: None,
        });
    }

    fn shows(&self, text: &str) -> bool {
        self.count(text) > 0
    }

    fn count(&self, text: &str) -> usize {
        let is_it = |(of, _): &&(String, Rect)| of.contains(text);
        self.texts.iter().filter(is_it).count()
    }

    fn clicks(&mut self, text: &str) {
        let place = self.texts.iter().find(|(of, _)| of == text);
        let (_, place) = place.unwrap_or_else(|| panic!("no {text} in {:?}", self.texts));
        let pos = place.center();
        let button = |pressed| Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        self.frame(vec![Event::PointerMoved(pos)]);
        self.frame(vec![button(true)]);
        self.frame(vec![button(false)]);
        // Else what lies under it says more about itself.
        self.frame(vec![Event::PointerGone]);
        self.settles();
    }

    fn types(&mut self, text: &str) {
        self.clicks("find, or -without");
        self.frame(vec![Event::Text(text.to_string())]);
        self.settles();
    }
}

fn texts(shape: &egui::Shape, into: &mut Vec<(String, Rect)>) {
    match shape {
        egui::Shape::Text(text) => {
            let place = text.galley.rect.translate(text.pos.to_vec2());
            into.push((text.galley.text().to_string(), place));
        }
        egui::Shape::Vec(shapes) => shapes.iter().for_each(|of| texts(of, into)),
        _ => {}
    }
}

fn project(text: &str) -> Project {
    let file = File {
        name: "a.fuga".to_string(),
        text: text.to_string(),
    };
    Project::new(file, Vec::new()).unwrap()
}

fn finding(code: &str, line: u32) -> Placed {
    Placed {
        code: code.to_string(),
        file: "a.fuga".to_string(),
        line,
        error: code.starts_with("E-"),
    }
}

fn device(name: &str, state: State) -> Told {
    let name = name.to_string();
    Told::Device { name, state }
}

fn refused(line: &str) -> Told {
    Told::Refused {
        line: line.to_string(),
        reason: "no reason".to_string(),
    }
}

/// A desk to which something of nearly each kind was told.
fn told() -> Table {
    let mut table = Table::new();
    table.hears(Told::Findings(vec![finding("W-HINWEIS-01", 2)]));
    table.hears(device("pult", State::Open("port 9000".to_string())));
    table.hears(device("pult", State::Gone("no cable".to_string())));
    table.hears(Told::Took {
        at: 1,
        after: 1,
        line: "speed 1.5".to_string(),
    });
    table.hears(refused("speed Rot"));
    table.sends(3, &["0.5", "0.7"]);
    table.settles();
    table
}

/// What holds no more can still be read, in the order in which it came.
#[test]
fn what_is_over_stays() {
    let mut table = told();
    let explained = of_a_finding("W-HINWEIS-01").unwrap();
    let explained = format!("W-HINWEIS-01 line 2  {}", plain(&explained.says));
    let rows = [
        "begins",
        &explained,
        "is open: port 9000",
        "is gone: no cable",
        "speed 1.5",
        "refused  speed Rot: no reason",
        "0.5   0.7",
    ];
    let height = |table: &Table, row: &str| {
        let place = table.texts.iter().find(|(of, _)| of == row);
        place
            .unwrap_or_else(|| panic!("no {row}: {:?}", table.texts))
            .1
            .min
            .y
    };
    let heights: Vec<f32> = rows.iter().map(|row| height(&table, row)).collect();
    assert!(heights.is_sorted(), "{heights:?}");
    // The same finding in the next version is nothing new.
    table.hears(Told::Swapped {
        from: 7,
        findings: vec![finding("W-HINWEIS-01", 2), finding("W-HINWEIS-02", 1)],
        project: project(PROGRAM),
        confirm: false,
    });
    table.desk.hears(News::Ended(None));
    table.desk.hears(News::Begins(project(PROGRAM)));
    let both = vec![finding("W-HINWEIS-01", 2), finding("W-HINWEIS-02", 1)];
    table.hears(Told::Findings(both));
    table.settles();
    assert_eq!(table.count("W-HINWEIS-01"), 1);
    assert_eq!(table.count("W-HINWEIS-02"), 1);
    assert_eq!(table.count("begins"), 2);
    assert!(table.shows("has ended") && table.shows("no cable"));
}

/// One chooses by kind, by where it comes from and by words, all at once, and gets everything back.
#[test]
fn one_sees_what_one_looks_for() {
    let mut table = told();
    table.clicks("errors 2");
    assert!(table.shows("no cable") && table.shows("refused") && !table.shows("port 9000"));
    table.clicks("devices 1");
    assert!(table.shows("no cable") && table.shows("port 9000") && !table.shows("0.5   0.7"));
    // The rows of `pult` stand below each other, and a click on the name of the first chooses it.
    table.clicks("pult");
    assert!(table.shows("no cable") && table.shows("port 9000") && !table.shows("refused"));
    table.types("CABLE");
    assert!(table.shows("no cable") && !table.shows("port 9000"));
    table.clicks("show all");
    assert!(table.shows("0.5   0.7") && table.shows("refused") && table.shows("port 9000"));
    table.types("-pult -speed");
    assert!(table.shows("0.5   0.7") && table.shows("W-HINWEIS-01"));
    assert!(!table.shows("port 9000") && !table.shows("refused"));
    table.clicks("show all");
    table.types("nowhere");
    assert!(table.shows("nothing of that was told"));
    table.clicks("show all");
    table.clicks("empty");
    assert!(table.shows("nothing was told yet") && table.shows("errors 0"));
}

/// A number below zero can be looked for, as it is none that is left out.
#[test]
fn a_minus_can_be_a_sign() {
    let mut table = told();
    table.sends(100, &["-1.5"]);
    table.sends(200, &["2.5"]);
    table.settles();
    table.types("-1.5");
    assert!(table.shows("dmx") && !table.shows("2.5") && !table.shows("pult"));
}

/// What comes with every tick has a row for each at first, and one for all that follow. After a pause it begins anew.
#[test]
fn what_goes_on_shares_a_row() {
    let mut table = Table::new();
    for tick in 1..=500 {
        table.sends(tick, &[&format!("v{tick}")]);
    }
    table.settles();
    assert_eq!(table.count("dmx"), 11);
    assert!(table.shows("v10") && table.shows("v500") && !table.shows("v499"));
    assert!(table.shows("×490"), "{:?}", table.texts);
    table.sends(600, &["later"]);
    table.settles();
    assert!(table.count("dmx") == 12 && table.shows("v500") && table.shows("later"));
}

/// What a slider does shares a row, but nothing that is told only once, however fast it comes: each address of a device
/// that the program does not take, and each line at which something was dropped.
#[test]
fn what_is_told_once_is_not_lost() {
    let mut table = Table::new();
    for k in 10..30 {
        table.hears(Told::Missed {
            device: "pult".to_string(),
            message: format!("/a{k} 1.0"),
            reason: "no reason".to_string(),
        });
        table.hears(Told::Took {
            at: 1,
            after: 1,
            line: format!("speed 1.{k}"),
        });
    }
    table.settles();
    assert!(table.shows("errors 20") && table.shows("lines 11"));
    assert!(table.shows("speed 1.29") && !table.shows("speed 1.28"));
}

/// The same thing long after is told anew, also where the program itself sends nothing in between (`flash` is no value).
#[test]
fn after_a_pause_it_is_told_anew() {
    let mut table = Table::new();
    for number in 1..=600 {
        table.sends(number, &[]);
        if number % 20 == 0 {
            table.hears(refused("speed Rot"));
        }
    }
    table.settles();
    assert!(table.shows("errors 30") && !table.shows("×"));
}

/// A computer that is too slow for a while fills no rows with it.
#[test]
fn late_ticks_share_a_row() {
    let mut table = Table::new();
    for number in [5, 9, 40, 200, 1000] {
        table.desk.hears(News::Ticked {
            number,
            effects: Vec::new(),
            late: Some(Duration::from_millis(20)),
        });
    }
    table.settles();
    assert!(table.shows("tick 200 is 20 ms late") && table.shows("×4"));
    assert!(table.shows("tick 1000 is 20 ms late") && table.count("clock") == 2);
}

/// Which island the computer does not keep up with stands there, and since when it does again; a click leads to what takes
/// longest (LAG-31, LAG-32).
#[test]
fn an_island_that_is_behind_has_a_row() {
    let mut table = told();
    let at = At {
        word: Some("fold".to_string()),
        file: "a.fuga".to_string(),
        line: 2,
    };
    table.hears(Told::Behind(Behind {
        island: "main".to_string(),
        beat: Beat::Picture,
        computes: 36,
        of: 60,
        takes: Duration::from_micros(27_100),
        has: Duration::from_micros(16_667),
        dearest: Some((at, Duration::from_micros(23_200))),
        waits_for: None,
        since_swap: None,
    }));
    let island = "main".to_string();
    table.hears(Told::KeepsUp { island });
    table.areas =
        Areas::read("(beside 1 (tabs 1 log) 1 (tabs 1 controls text graph picture))").unwrap();
    table.settles();
    assert!(table.shows("keeps up again") && table.desk.text().place().is_none());
    let mut texts = table.texts.iter().map(|(of, _)| of.clone());
    let behind = texts.find(|of| of.starts_with("behind: main computes 36 of 60 pictures"));
    table.clicks(&behind.unwrap());
    assert!(table.desk.text().place().is_some());
}

/// However much there is of one kind, what is there of another one stays.
#[test]
fn the_rows_do_not_grow_for_ever() {
    let mut table = told();
    let many: Vec<Placed> = (0..20_000).map(|k| finding("W-HINWEIS-03", k)).collect();
    for many in many.chunks(100) {
        table.hears(Told::Findings(many.to_vec()));
    }
    table.settles();
    let count = table
        .texts
        .iter()
        .find_map(|(of, _)| of.strip_prefix("hints "));
    let count: usize = count.unwrap().parse().unwrap();
    assert!((1000..=1250).contains(&count), "{count}");
    // The newest stand there.
    assert!(table.shows("line 19999") && !table.shows("begins"));
    table.clicks("errors 2");
    assert!(table.shows("no cable") && table.shows("refused"));
}

/// A click on a row about a place in the program leads there, and to nothing else in the other rows.
#[test]
fn a_row_leads_to_its_line() {
    let mut table = told();
    let at = At {
        word: None,
        file: "a.fuga".to_string(),
        line: 2,
    };
    table.hears(Told::Kept {
        reason: Reason {
            says: "no reason".to_string(),
            at: Some(at),
        },
        findings: Vec::new(),
    });
    table.areas =
        Areas::read("(beside 1 (tabs 1 log) 1 (tabs 1 controls text graph picture))").unwrap();
    table.settles();
    assert!(table.desk.text().place().is_none());
    table.clicks("is gone: no cable");
    assert!(table.desk.text().place().is_none());
    table.clicks("the program before plays on: no reason, a.fuga line 2");
    assert!(table.desk.text().place().is_some());
}

/// A row says what is wrong in the words of the vault (ADR-0191), and by these one finds it.
#[test]
fn a_row_explains_itself() {
    let mut table = told();
    let reason = Reason {
        says: UNKNOWN.to_string(),
        at: None,
    };
    let words = plain(&of_a_reason(&reason).unwrap().says);
    table.hears(Told::Kept {
        reason: reason.clone(),
        findings: Vec::new(),
    });
    table.hears(Told::Stops(reason));
    table.settles();
    assert_eq!(table.count(&words), 2);
    let word = words.split(' ').next_back().unwrap();
    table.types(word.trim_end_matches('.'));
    assert_eq!(table.count(&words), 2);
    assert!(!table.shows("no cable"));
}
