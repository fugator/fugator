//! The versions of a program, as someone at the window has them: each is kept once another one takes its place, stands there
//! as a picture, and one goes back to it with the mouse. What a version does is not stated here (AGENTS.md rule 30).

use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use egui::{Event, Modifiers, PointerButton, Pos2, RawInput, Rect, TextureId, Vec2};
use fugator::command::{Reason, Shown, Told};
use fugator::picture::Picture;
use fugator::project::{File, Project};
use fugator::versions::Versions;
use fugator::{Size, Texels, Value};
use fugator_window::areas::{Area, Areas};
use fugator_window::desk::{Desk, SHOW};
use fugator_window::performer::{Latest, News};
use fugator_window::versions::{GOES, NOW};

const FIRST: &str = "(let [a 1.0]\n  (+ a 2.0))\n";
const SECOND: &str = "(let [a 1.0]\n  (+ a 3.0))\n";
const THIRD: &str = "(let [a 4.0]\n  (+ a 3.0))\n";

/// A program in a folder of its own, and a desk with a pointer that keeps its versions.
struct Table {
    folder: PathBuf,
    context: egui::Context,
    /// None once the window has let the program go.
    desk: Option<Desk>,
    areas: Areas,
    texts: Vec<(String, Rect)>,
    /// The pictures that are seen, but for that of the program.
    pictures: Vec<Rect>,
    version: usize,
    time: f64,
}

impl Drop for Table {
    fn drop(&mut self) {
        self.desk = None;
        let _ = std::fs::remove_dir_all(&self.folder);
    }
}

impl Table {
    /// Each version is kept that has performed for so long.
    fn new(name: &str, stands: Duration) -> Table {
        let folder = format!("fugator-versions-{}-{name}", std::process::id());
        let folder = std::env::temp_dir().join(folder);
        std::fs::create_dir(&folder).unwrap();
        std::fs::write(folder.join("a.fuga"), FIRST).unwrap();
        let context = egui::Context::default();
        context.set_fonts(fugator_window::of_this_computer().unwrap());
        let mut table = Table {
            folder,
            context,
            desk: None,
            areas: Areas::default(),
            texts: Vec::new(),
            pictures: Vec::new(),
            version: 0,
            time: 0.0,
        };
        table.opens(stands);
        table
    }

    /// Opens the program as its file is now. As in the window the one before goes first, and what it keeps in the end is there
    /// then.
    fn opens(&mut self, stands: Duration) {
        self.desk = None;
        let mut desk = Desk::new("a.fuga".to_string(), Size::Unknown);
        desk.keeps_versions(&self.folder.join("a.fuga"), stands);
        desk.hears(News::Begins(self.project()));
        (self.desk, self.version) = (Some(desk), 1);
        self.frame(Vec::new());
        self.areas.brings(Area::Versions);
        self.settles();
    }

    fn desk(&mut self) -> &mut Desk {
        self.desk.as_mut().unwrap()
    }

    fn text(&self) -> String {
        std::fs::read_to_string(self.folder.join("a.fuga")).unwrap()
    }

    fn project(&self) -> Project {
        let name = self.folder.join("a.fuga").to_str().unwrap().to_string();
        let text = self.text();
        Project::new(File { name, text }, Vec::new()).unwrap()
    }

    /// What stands in the file performs.
    fn swaps(&mut self) {
        let project = self.project();
        self.version += 1;
        self.desk().hears(News::Told(Told::Swapped {
            from: 7,
            findings: Vec::new(),
            project,
            confirm: false,
        }));
        self.settles();
    }

    /// Someone writes this into the file, and it performs.
    fn writes(&mut self, text: &str) {
        std::fs::write(self.folder.join("a.fuga"), text).unwrap();
        self.swaps();
    }

    /// The version with this number gives a picture as bright as this.
    fn gives(&mut self, version: usize, light: f32) {
        let (size, texels) = (vec![64, 36], Texels::Float(vec![light; 64 * 36]));
        let picture = Picture::of(&Value::Raster { size, texels }).unwrap();
        self.desk().takes(&Latest {
            number: 2,
            shown: Shown {
                value: None,
                effects: Vec::new(),
                picture: None,
                no_picture: None,
                is_dark: false,
                given: None,
            },
            sees: Some(picture.format()),
            picture: Some(picture),
            late: 0,
            seen: Arc::default(),
            version,
        });
    }

    fn frame(&mut self, events: Vec<Event>) {
        self.time += 1.0 / 60.0;
        let input = RawInput {
            time: Some(self.time),
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 1000.0))),
            events,
            ..RawInput::default()
        };
        let desk = self.desk.as_mut().unwrap();
        let output = self.context.run_ui(input, |ui| {
            assert_eq!(desk.show(&mut self.areas, ui), []);
        });
        (self.texts, self.pictures) = (Vec::new(), Vec::new());
        for of in &output.shapes {
            seen(&of.shape, &mut self.texts, &mut self.pictures);
        }
        output.drop_without_applying_deltas();
    }

    /// Lets the thread beside the window do what is to be done.
    fn settles(&mut self) {
        let begin = Instant::now();
        let mut rests = 0;
        while rests < 5 {
            assert!(begin.elapsed() < Duration::from_secs(20), "it goes on");
            std::thread::sleep(Duration::from_millis(2));
            self.frame(Vec::new());
            let is_ready = self.desk().sheet().is_ready() || self.desk().sheet().place().is_none();
            rests = match is_ready && !self.desk().reads_versions() {
                true => rests + 1,
                false => 0,
            };
        }
    }

    fn clicks(&mut self, at: Pos2) {
        for event in [Event::PointerMoved(at), button(at, true), button(at, false)] {
            self.frame(vec![event]);
        }
    }

    fn clicks_on(&mut self, word: &str) {
        let all = self.texts.iter();
        let mut there = all.filter(|(of, _)| of == word);
        let at = there.next().unwrap_or_else(|| panic!("no {word}")).1;
        self.clicks_once(at.center());
    }

    /// Clicks on the version with this text. Its time does not tell it from others here, as all begin within a second.
    fn clicks_on_version(&mut self, text: &str) {
        let versions = Versions::of(&self.folder.join("a.fuga"));
        let mut all = versions.all().unwrap().into_iter().rev();
        let is_it = |of| versions.files(&of).unwrap()[0].text == text;
        let number = all.position(is_it).expect("it is kept");
        let mut times = self.texts.iter().filter(|(of, _)| is_time(of));
        let at = times.nth(number).expect("it is seen").1.center();
        self.clicks_once(at);
    }

    fn clicks_once(&mut self, at: Pos2) {
        self.clicks(at);
        // A click that follows at once would count as the second of two.
        self.time += 1.0;
        self.settles();
    }

    /// The words below the pictures, the newest first.
    fn times(&self) -> Vec<&str> {
        // The log has some, too, but it lies behind them.
        let texts = self.texts.iter().map(|(of, _)| of.as_str());
        texts.filter(|of| is_time(of)).collect()
    }

    fn shows(&self, text: &str) -> bool {
        self.texts.iter().any(|(of, _)| of.contains(text))
    }

    /// Whether this stands in the right half, where the versions are; the text of the program is in the left one.
    fn says(&self, text: &str) -> bool {
        let there = |(of, at): &(String, Rect)| at.min.x > 640.0 && of.contains(text);
        self.texts.iter().any(there)
    }

    /// What is kept on the disk: the text of each version. As they begin here within the same second, their order says
    /// nothing.
    fn kept(&self) -> Vec<String> {
        let versions = Versions::of(&self.folder.join("a.fuga"));
        let all = versions.all().unwrap().into_iter();
        let texts = all.map(|of| versions.files(&of).unwrap()[0].text.clone());
        let mut texts: Vec<String> = texts.collect();
        texts.sort();
        texts
    }
}

fn is_time(text: &str) -> bool {
    text.len() >= 8 && text.as_bytes()[2] == b':'
}

fn button(pos: Pos2, pressed: bool) -> Event {
    Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    }
}

fn seen(shape: &egui::Shape, texts: &mut Vec<(String, Rect)>, pictures: &mut Vec<Rect>) {
    match shape {
        egui::Shape::Text(text) => {
            texts.push((text.galley.text().to_string(), text.visual_bounding_rect()));
        }
        egui::Shape::Vec(all) => all.iter().for_each(|of| seen(of, texts, pictures)),
        egui::Shape::Mesh(of) if matches!(of.texture_id, TextureId::Managed(1..)) => {
            pictures.push(of.calc_bounds());
        }
        _ => {}
    }
}

/// A version stands there once another one takes its place, with the picture that was seen last of it, and only once however
/// often it comes back. What performs is marked, and stands before the others where it is none of them.
#[test]
fn a_version_stands_there_as_a_picture() {
    let mut table = Table::new("stands", Duration::ZERO);
    assert!(table.shows(NOW) && table.times().is_empty());
    assert_eq!(table.kept().len(), 0);
    table.gives(1, 1.0);
    // This is of no version that the desk has heard of.
    table.gives(2, 0.0);
    table.writes(SECOND);
    assert_eq!(table.kept(), [FIRST]);
    assert_eq!((table.times().len(), table.pictures.len()), (1, 1));
    let versions = Versions::of(&table.folder.join("a.fuga"));
    let small = versions.picture(&versions.all().unwrap()[0]).unwrap();
    assert_eq!((small.size, small.rgba[0]), ([64, 36], 255));
    // It gives no picture before the next one comes.
    table.writes(THIRD);
    assert_eq!(table.kept().len(), 2);
    assert_eq!((table.times().len(), table.pictures.len()), (2, 1));
    assert!(table.shows("no picture"));
    assert!(table.texts.iter().any(|(of, _)| of == NOW));
    table.writes(FIRST);
    assert_eq!(table.kept().len(), 3);
    assert!(!table.texts.iter().any(|(of, _)| of == NOW));
    let marked = |of: &&&str| of.ends_with(NOW);
    assert_eq!(table.times().iter().filter(marked).count(), 1);
    table.writes(SECOND);
    assert_eq!(table.kept().len(), 3);
}

/// One chooses a picture, sees the lines that would be other ones, and goes back, and on again in the same way.
#[test]
fn one_goes_back_with_the_mouse() {
    let mut table = Table::new("goes", Duration::ZERO);
    table.writes(SECOND);
    let first = table.times()[0].to_string();
    table.clicks_on(&first);
    assert!(table.says("-   (+ a 3.0))") && table.says("+   (+ a 2.0))"));
    assert!(!table.says("(let [a 1.0]") && table.shows("(let [a 1.0]"));
    assert_eq!(table.text(), SECOND);
    table.clicks_on(GOES);
    assert_eq!(table.text(), FIRST);
    // What stood there is kept before it performs no more.
    assert_eq!(table.kept(), [FIRST, SECOND]);
    assert!(table.shows("what stands in the files"));
    table.swaps();
    let is_now = |of: &&&str| of.ends_with(NOW);
    let other = table.times().into_iter().find(|of| !is_now(&of));
    let other = other.unwrap().to_string();
    // Two clicks in a row go nowhere, wherever the second one comes to: only the button does.
    let all = table.texts.iter();
    let at = all.clone().find(|(of, _)| *of == other).unwrap().1.center();
    (0..2).for_each(|_| table.clicks(at));
    table.settles();
    assert_eq!(table.text(), FIRST);
    if !table.shows(GOES) {
        table.time += 1.0;
        table.clicks_on(&other);
    }
    table.clicks_on(GOES);
    assert_eq!(table.text(), SECOND);
    // Where nothing is another one there is nothing to press.
    table.clicks_on(GOES);
    assert_eq!(table.kept().len(), 2);
}

/// What stands in the files counts, also where it does not perform, as a bracket is missing.
#[test]
fn one_goes_back_from_what_does_not_perform() {
    let mut table = Table::new("refused", Duration::ZERO);
    table.writes(SECOND);
    table.writes(FIRST);
    let mut times = table.times().into_iter();
    let now = times.find(|of| of.ends_with(NOW)).unwrap().to_string();
    table.clicks_on(&now);
    assert!(table.shows("what stands in the files"));
    let broken = "(+ 1";
    std::fs::write(table.folder.join("a.fuga"), broken).unwrap();
    let refused = || {
        let reason = Reason::from("it cannot be read");
        let findings = Vec::new();
        News::Told(Told::Kept { reason, findings })
    };
    table.desk().hears(refused());
    table.settles();
    assert!(table.says("- (+ 1"));
    // Someone has mended it by hand, and then it is broken again.
    table.writes(FIRST);
    assert!(table.shows("what stands in the files"));
    std::fs::write(table.folder.join("a.fuga"), broken).unwrap();
    table.desk().hears(refused());
    table.settles();
    table.clicks_on(GOES);
    assert_eq!(table.text(), FIRST);
    assert!(table.kept().contains(&broken.to_string()));
}

/// A file that does not answer keeps nobody from closing the window: here the program is a pipe that nobody writes into.
#[cfg(unix)]
#[test]
fn the_window_closes_without_an_answer() {
    let folder = std::env::temp_dir().join(format!("fugator-pipe-{}", std::process::id()));
    std::fs::create_dir(&folder).unwrap();
    let pipe = folder.join("a.fuga");
    let made = std::process::Command::new("mkfifo").arg(&pipe).status();
    assert!(made.unwrap().success());
    let (name, text) = (pipe.to_str().unwrap().to_string(), FIRST.to_string());
    let project = Project::new(File { name, text }, Vec::new()).unwrap();
    let mut versions = fugator_window::versions::Versions::of(&pipe, Duration::ZERO);
    versions.performs(&project);
    let begin = Instant::now();
    drop(versions);
    assert!(begin.elapsed() < Duration::from_secs(10));
    std::fs::remove_dir_all(&folder).unwrap();
}

/// Where one cannot go back, the reason stands there, and the program stays as it is.
#[test]
fn it_says_why_one_cannot_go_back() {
    let mut table = Table::new("why", Duration::ZERO);
    table.writes(SECOND);
    let time = table.times()[0].to_string();
    let kept = table.folder.join(".fugator/versions/a.fuga");
    let kept = std::fs::read_dir(kept).unwrap().next().unwrap().unwrap();
    std::fs::write(kept.path().join("a.fuga"), THIRD).unwrap();
    table.clicks_on(&time);
    assert!(table.shows("as they were kept"));
    table.clicks_on(GOES);
    assert_eq!(table.text(), SECOND);
}

/// Not each stop of a slider is kept, only what has performed for a while.
#[test]
fn what_performs_only_for_a_moment_is_not_kept() {
    let mut table = Table::new("moment", Duration::from_secs(3600));
    for text in [SECOND, THIRD] {
        table.writes(text);
    }
    assert!(table.times().is_empty() && table.kept().is_empty());
    // To go back from one of them keeps it all the same: there are others from another time.
    table.opens(Duration::ZERO);
    table.writes(FIRST);
    table.opens(Duration::from_secs(3600));
    table.writes(SECOND);
    assert_eq!(table.kept(), [FIRST, THIRD]);
    assert_eq!(table.times().len(), 2);
    table.clicks_on_version(THIRD);
    table.clicks_on(GOES);
    assert_eq!(table.text(), THIRD);
    assert!(table.kept().contains(&SECOND.to_string()));
}

/// When the window lets a program go, its last version is kept, too. One that nobody has changed leaves nothing behind.
#[test]
fn the_last_one_is_kept_in_the_end() {
    let mut table = Table::new("last", Duration::ZERO);
    table.gives(1, 1.0);
    table.opens(Duration::ZERO);
    table.desk = None;
    assert!(!table.folder.join(".fugator").exists());
    table.opens(Duration::ZERO);
    table.writes(SECOND);
    table.gives(2, 1.0);
    table.desk = None;
    assert_eq!(table.kept(), [FIRST, SECOND]);
    // The next window finds them.
    table.opens(Duration::ZERO);
    assert_eq!((table.times().len(), table.pictures.len()), (2, 1));
}

/// In the view for the show there is nothing of it, and neither where nothing is kept, as at a window that follows another one.
#[test]
fn nothing_of_it_is_there_in_a_show() {
    let mut table = Table::new("show", Duration::ZERO);
    table.writes(SECOND);
    assert!(table.shows("versions") && !table.times().is_empty());
    table.clicks_on(SHOW);
    assert!(!table.shows("versions") && table.times().is_empty());
    let mut desk = Desk::new("a.fuga".to_string(), Size::Unknown);
    desk.follows();
    desk.hears(News::Begins(table.project()));
    table.desk = Some(desk);
    table.settles();
    assert!(!table.shows("versions") && table.shows("graph"));
}
