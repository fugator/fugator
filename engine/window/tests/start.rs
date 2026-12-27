//! The page on which one chooses a program, without a window: someone's mouse goes in, a file comes out.

use std::path::{Path, PathBuf};

use egui::{Event, Modifiers, PointerButton, Pos2, RawInput, Rect, Vec2};
use fugator::files::{Root, as_recorded, gathered};
use fugator_window::start::{Start, is_program};

/// A folder that is gone again behind the test.
struct Folder(PathBuf);

impl Folder {
    fn of(name: &str, files: &[(&str, &str)]) -> Folder {
        let folder = std::env::temp_dir().join(format!("fugator-{name}-{}", std::process::id()));
        for (file, text) in files {
            let file = folder.join(file);
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(file, text).unwrap();
        }
        Folder(folder)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// The page with a pointer, and the texts on it with the places where they stand.
struct Page {
    context: egui::Context,
    start: Start,
    time: f64,
    texts: Vec<(String, Rect)>,
}

impl Page {
    fn of(folder: &Path) -> Page {
        let context = egui::Context::default();
        context.set_fonts(fugator_window::of_this_computer().unwrap());
        let mut page = Page {
            context,
            start: Start::of(Some(folder.to_path_buf())),
            time: 0.0,
            texts: Vec::new(),
        };
        // Its first frames only find out how much place everything takes.
        for _ in 0..3 {
            page.frame(Vec::new());
        }
        page
    }

    fn frame(&mut self, events: Vec<Event>) -> Option<PathBuf> {
        self.time += 0.1;
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(900.0, 600.0))),
            time: Some(self.time),
            events,
            ..RawInput::default()
        };
        let mut chosen = None;
        let output = self.context.run_ui(input, |ui| {
            chosen = self.start.show(ui).or(chosen.take());
        });
        self.texts.clear();
        for of in &output.shapes {
            texts(&of.shape, &mut self.texts);
        }
        output.drop_without_applying_deltas();
        chosen
    }

    fn clicks(&mut self, text: &str) -> Option<PathBuf> {
        let place = self.texts.iter().find(|(of, _)| of == text);
        let pos = place.unwrap_or_else(|| panic!("no {text} in {:?}", self.texts));
        let pos = pos.1.center();
        let button = |pressed| Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        self.frame(vec![Event::PointerMoved(pos)]);
        let pressed = self.frame(vec![button(true)]);
        pressed.or(self.frame(vec![button(false)]))
    }

    fn shows(&self, text: &str) -> bool {
        self.texts.iter().any(|(of, _)| of.contains(text))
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

#[test]
fn a_program_beside_the_window_is_chosen() {
    let files = [
        ("beispiele/kreis.fuga", "; Ein Kreis, der wächst\n(+ 1 2)"),
        ("beispiele/welle.fuga", ";; @ 1 tempo 1.0\n(+ 1 2)"),
        ("eigenes.fuga", "(+ 1 2)"),
        ("beispiele/LIES.txt", "; kein Programm"),
        ("leer/nichts.txt", ""),
    ];
    let folder = Folder::of("chosen", &files);
    let mut page = Page::of(&folder.0);
    for text in [
        "kreis",
        "Ein Kreis, der wächst",
        "welle",
        "eigenes",
        "beispiele",
    ] {
        assert!(page.shows(text), "no {text} in {:?}", page.texts);
    }
    // A line of a script says nothing about the program, and what holds no Fuga is not on the page.
    for text in ["tempo", "LIES", "leer"] {
        assert!(!page.shows(text), "{text} in {:?}", page.texts);
    }
    assert_eq!(
        page.clicks("kreis"),
        Some(folder.0.join("beispiele/kreis.fuga"))
    );
    assert_eq!(page.clicks("eigenes"), Some(folder.0.join("eigenes.fuga")));
    assert_eq!(page.clicks("Fugator"), None);
}

/// A module that a program reaches (MOD-33) stands apart from the programs and can be opened all the same.
#[test]
fn the_modules_of_a_program_stand_apart() {
    let files = [
        (
            "abend/a-bild.fuga",
            "; Das Bild\n(module abend.bild)\n(use abend.ton)",
        ),
        (
            "abend/b-show.fuga",
            "; Der Abend\n(module abend)\n(use abend.bild)\n(+ 1 2)",
        ),
        // Half written, but one sees which module it is.
        ("abend/c-ton.fuga", "; Der Ton\n(module abend.ton)\n(+ 1"),
        (
            "abend/d-probe.fuga",
            "; Eine Probe\n(module probe)\n(+ 1 2)",
        ),
        ("kreis/e.fuga", "; Einer\n(module e)\n(use f)"),
        ("kreis/f.fuga", "; Ein anderer\n(module f)\n(use e)"),
    ];
    let folder = Folder::of("parts", &files);
    let mut page = Page::of(&folder.0);
    // Only what a program is says so with the comment of its first line.
    for text in ["Der Abend", "Eine Probe", "Einer"] {
        assert!(page.shows(text), "no {text} in {:?}", page.texts);
    }
    for text in ["Das Bild", "Der Ton", "Ein anderer"] {
        assert!(!page.shows(text), "{text} in {:?}", page.texts);
    }
    for file in ["b-show", "d-probe", "a-bild", "c-ton"] {
        let path = folder.0.join(format!("abend/{file}.fuga"));
        assert_eq!(page.clicks(file), Some(path));
    }
}

/// A recording has the modules of its program in itself, so it is a program beside that one.
#[test]
fn a_recording_is_a_program_beside_its_own() {
    let files = [
        ("a-bild.fuga", "; Das Bild\n(module abend.bild)"),
        (
            "b-show.fuga",
            "; Der Abend\n(module abend)\n(use abend.bild)",
        ),
    ];
    let folder = Folder::of("recording", &files);
    let program = folder.0.join("b-show.fuga");
    let others = [folder.0.clone()];
    let project = gathered(Root::Path(program), &others, None, None).unwrap();
    let text = as_recorded(&project.performing()).unwrap();
    std::fs::write(folder.0.join("evening.fuga"), text).unwrap();
    let page = Page::of(&folder.0);
    // Both say so with their first line, as only programs do.
    let says = page.texts.iter().filter(|(of, _)| of == "Der Abend");
    assert_eq!(says.count(), 2, "{:?}", page.texts);
    assert!(!page.shows("Das Bild"), "{:?}", page.texts);
}

/// While one writes at a program, or at a module in the middle, its modules stay where they are.
#[test]
fn a_program_that_cannot_be_read_keeps_its_modules() {
    let show = "; Der Abend\n(module abend)\n(use abend.bild)\n(+ 1 2)";
    let bild = "; Das Bild\n(module abend.bild)\n(use core\n  abend.ton :as ton)\n(+ 1 2)";
    let ton = "; Der Ton\n(module abend.ton)";
    let broken = |text: &str| text.replace("(+ 1 2)", "(+ 1");
    for (show, bild) in [
        (show.to_string(), broken(bild)),
        (broken(show), bild.to_string()),
    ] {
        let files = [
            ("show.fuga", &*show),
            ("bild.fuga", &*bild),
            ("ton.fuga", ton),
        ];
        let folder = Folder::of("broken", &files);
        let page = Page::of(&folder.0);
        assert!(page.shows("Der Abend"));
        assert!(
            !page.shows("Das Bild") && !page.shows("Der Ton"),
            "{:?}",
            page.texts
        );
    }
}

#[test]
fn a_new_program_comes_onto_the_page_by_itself() {
    let folder = Folder::of("new", &[("a.fuga", "(+ 1 2)")]);
    let mut page = Page::of(&folder.0);
    assert!(!page.shows("spaeter"));
    std::fs::write(folder.0.join("spaeter.fuga"), "(+ 1 2)").unwrap();
    for _ in 0..12 {
        page.frame(Vec::new());
    }
    assert!(page.shows("spaeter"));
}

#[test]
fn the_page_says_why_a_program_did_not_begin() {
    let folder = Folder::of("why", &[]);
    let mut page = Page::of(&folder.0);
    page.start.trouble(Some("x.fuga: it is gone".to_string()));
    page.start.about("device   A".to_string());
    page.start.about("device   A".to_string());
    page.frame(Vec::new());
    assert!(page.shows("x.fuga: it is gone"));
    assert_eq!(
        page.texts
            .iter()
            .filter(|(of, _)| of == "device   A")
            .count(),
        1
    );
    page.start.trouble(None);
    page.frame(Vec::new());
    assert!(!page.shows("x.fuga"));
}

#[test]
fn a_program_is_a_file_with_the_ending_of_fuga() {
    let folder = Folder::of(
        "ending",
        &[("a.FUGA", ""), ("b.txt", ""), ("c.fuga/d.fuga", "")],
    );
    assert!(is_program(&folder.0.join("a.FUGA")));
    for no in ["b.txt", "c.fuga", "e.fuga"] {
        assert!(!is_program(&folder.0.join(no)), "{no}");
    }
}
