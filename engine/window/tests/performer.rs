//! A program that performs beside a window. What it gives is not stated here (AGENTS.md rule 30): it is held against a
//! rehearsal of the recording (ZS-10).

#[path = "../../tests/shared/device.rs"]
mod device;

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::net::UdpSocket;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use device::StepByStep;
use fugator::command::{self, Opened, Opens, State, Told, in_short};
use fugator::files::Watched;
use fugator::kernel::{Device, Given, Kernel, Outside, Refusal};
use fugator::keys::Stroke;
use fugator::learn::Heard;
use fugator::lighting::Lighting;
use fugator::media::{
    self, Camera, Input, Instruments, Media, Microphone, Midi, Opening, Output, Sight, Speaker,
    Synth,
};
use fugator::medium::Fit;
use fugator::mode::Mode;
use fugator::named::Named;
use fugator::pen::Drawn;
use fugator::picture::{Format, Picture};
use fugator::refresh::Refresh;
use fugator::together::{Follower, Leader};
use fugator::touch::{Place, Touched};
use fugator::wall::Wall;
use fugator::{Outcome, Program, Recording, run};
use fugator::{Size, Texels, Value};
use fugator_media::Files;
use fugator_window::performer::{Call, Latest, News, Parts, Performer, View};

const SIZE: Size = Size::Of(4, 2);
const PROGRAM: &str = "\
(Control light :default 0.25 :range [0 1])
(let [n (+ (prev n 0) 1) l (control light)]
  (generate (rel 1.0) (fn [p] (* l (+ p.uv.x (* 0.0001 (float n)))))))";

/// The picture in the file `foto.png`.
const PHOTO: &str = "(generate (rel 1.0) (fn [p] p.uv.x))";

/// A number at which the engine stops: it holds no list of so many.
const MANY: &str = "(float (sum (range 2000000000)))";

/// How long a test waits for what is to come.
const PATIENCE: Duration = Duration::from_secs(20);

/// A performance in a folder of its own, on the CPU unless a device is opened for it.
struct Performance {
    folder: PathBuf,
    call: Call,
    /// As the window has it.
    lighting: Lighting,
    refresh: Refresh,
    performer: Performer,
    woken: Receiver<()>,
    news: Vec<News>,
    /// The ticks that did something beside their picture, which are not among the news here.
    ticked: Vec<News>,
}

impl Performance {
    fn of(name: &str, program: &str) -> Performance {
        Performance::on(name, program, None)
    }

    fn on(name: &str, program: &str, device: Option<Opens>) -> Performance {
        let parts = Parts {
            device,
            ..Parts::default()
        };
        Performance::with(name, program, false, parts)
    }

    /// With the files of [`WITH_FILES`] where it is to have them.
    fn with(name: &str, program: &str, has_files: bool, parts: Parts) -> Performance {
        Performance::in_mode(Mode::Develop, name, program, has_files, parts)
    }

    fn in_mode(
        mode: Mode,
        name: &str,
        program: &str,
        has_files: bool,
        parts: Parts,
    ) -> Performance {
        Performance::called(name, program, has_files, parts, |call| call.mode = mode)
    }

    /// The same where something in the call is otherwise.
    fn called(
        name: &str,
        program: &str,
        has_files: bool,
        parts: Parts,
        changes: impl FnOnce(&mut Call),
    ) -> Performance {
        let folder = format!("fugator-window-{}-{name}", std::process::id());
        let folder = std::env::temp_dir().join(folder);
        std::fs::create_dir(&folder).unwrap();
        let mut call = Call {
            program: folder.join("a.fuga"),
            others: Vec::new(),
            size: SIZE,
            record: Some(folder.join("record.fuga")),
            confirm: false,
            mode: Mode::Develop,
            lead: None,
            follow: None,
        };
        changes(&mut call);
        std::fs::write(&call.program, program).unwrap();
        if has_files {
            // Those that the part for pictures, films and sounds has for its tests, and a picture of the engine itself.
            let from = Path::new(env!("CARGO_MANIFEST_DIR")).join("../media/tests/files");
            for file in ["steady.mp4", "tone.ogg"] {
                std::fs::copy(from.join(file), folder.join(file)).unwrap();
            }
            let photo = rehearsed(PHOTO, 1).remove(0);
            std::fs::write(folder.join("foto.png"), photo.unwrap().png()).unwrap();
        }
        let (wake, woken) = channel();
        let (lighting, refresh) = (Lighting::default(), Refresh::default());
        let performer = Performer::of(&call, parts, &lighting, &refresh, move || {
            let _ = wake.send(());
        });
        let performer = performer.unwrap();
        Performance {
            folder,
            call,
            lighting,
            refresh,
            performer,
            woken,
            news: Vec::new(),
            ticked: Vec::new(),
        }
    }

    /// Waits until this holds, of what was told and the last tick.
    fn until(&mut self, holds: impl Fn(&[News], Option<&Latest>) -> bool) -> Option<Latest> {
        let ends = Instant::now() + PATIENCE;
        loop {
            // Any tick can be late, and what one waits for is then no longer the last thing that was told.
            let is_a_tick = |of: &News| matches!(of, News::Ticked { .. });
            let (ticked, news): (Vec<News>, Vec<News>) = self.performer.news().partition(is_a_tick);
            self.ticked.extend(ticked);
            self.news.extend(news);
            let latest = self.performer.latest();
            if holds(&self.news, latest.as_ref()) {
                return latest;
            }
            let left = ends.saturating_duration_since(Instant::now());
            let woken = self.woken.recv_timeout(left);
            woken.unwrap_or_else(|_| panic!("it did not come: {:?}", self.news));
        }
    }

    fn saves(&self, program: &str) {
        std::fs::write(&self.call.program, program).unwrap();
    }

    fn told(&self, is: impl Fn(&Told) -> bool) -> bool {
        self.news
            .iter()
            .any(|news| matches!(news, News::Told(told) if is(told)))
    }

    /// Closes the window, and gives the recording.
    fn closed(self) -> String {
        drop(self.performer);
        let record = std::fs::read_to_string(self.folder.join("record.fuga")).unwrap_or_default();
        std::fs::remove_dir_all(self.folder).unwrap();
        record
    }
}

fn is_taken(news: &[News]) -> bool {
    news.iter()
        .any(|news| matches!(news, News::Told(Told::Took { .. })))
}

/// The pictures that a rehearsal of a recording gives, tick by tick.
fn rehearsed(record: &str, ticks: usize) -> Vec<Option<Picture>> {
    let program = Program {
        text: record,
        size: SIZE,
    };
    let outcome = run(&program, &Recording::of_block(record, ticks));
    let Outcome::Values { ticks, .. } = outcome else {
        panic!("{outcome:?}")
    };
    let pictures = ticks
        .iter()
        .map(|tick| tick.value.as_ref().and_then(|of| Picture::of(of).ok()));
    pictures.collect()
}

/// Whether it tells that a performance of this text begins.
fn begins(news: &News, text: &str) -> bool {
    matches!(news, News::Begins(of) if of.text() == text)
}

/// What the window shows is what a rehearsal of the recording gives in the same tick, also behind a line that came in.
#[test]
fn a_recording_computes_what_was_shown() {
    let mut performance = Performance::of("recording", PROGRAM);
    let first = performance.until(|_, latest| latest.is_some()).unwrap();
    performance.performer.send("light 0.75".to_string());
    performance.until(|news, _| is_taken(news));
    // The line may take hold only in the next tick of `main`.
    let least = first.number + 4;
    let behind = performance.until(|_, latest| latest.is_some_and(|of| of.number > least));
    let behind = behind.unwrap();
    assert!(begins(&performance.news[0], PROGRAM));
    let record = performance.closed();
    let pictures = rehearsed(&record, behind.number);
    for of in [first, behind] {
        assert!(of.picture.is_some());
        assert_eq!(of.picture, pictures[of.number - 1], "tick {}", of.number);
    }
}

/// A saved file takes the place of the program; one with an error leaves it there.
#[test]
fn a_saved_file_comes_in() {
    let mut performance = Performance::of("saved", PROGRAM);
    performance.until(|_, latest| latest.is_some());
    performance.saves("(Control light");
    performance.until(|news, _| matches!(news.last(), Some(News::Told(Told::Kept { .. }))));
    performance.saves(&PROGRAM.replace("0.0001", "0.0002"));
    performance.until(|news, _| matches!(news.last(), Some(News::Told(Told::Swapped { .. }))));
    performance.until(|_, latest| latest.is_some());
    assert!(!performance.told(|of| matches!(of, Told::Stops(_))));
    assert!(performance.closed().contains(";; === swap"));
}

/// With each tick comes what the program holds, and which of the versions that were told about it does.
#[test]
fn what_it_holds_comes_with_the_tick() {
    let program = "(defenum Weg (Hier) (Dort))
(states (Hier) ((Hier) (to (Dort) :after 0.05)) ((Dort) (to (Hier) :after 0.05)))";
    let mut performance = Performance::of("holds", program);
    let next = format!("\n\n{program}");
    for (version, text) in [(1, program), (2, &next)] {
        if version > 1 {
            performance.saves(text);
        }
        let mut number = 0;
        for _ in 0..5 {
            let is_later = |of: &Latest| of.version == version && of.number > number;
            let latest = performance.until(|_, latest| latest.is_some_and(is_later));
            let latest = latest.unwrap();
            number = latest.number;
            let [held] = &latest.seen.states[..] else {
                panic!("{latest:?}");
            };
            assert_eq!(Some(held.at), text.find("(states"));
            let Value::Case { name, .. } = &held.state else {
                panic!("{held:?}");
            };
            assert!(latest.shown.value.unwrap().contains(name));
        }
    }
    let versions = performance.news.iter().filter(|of| of.is_another_version());
    assert_eq!(versions.count(), 2);
    performance.closed();
}

/// Where the first program has an error, the next one that is saved begins, and only that is recorded.
#[test]
fn a_program_with_an_error_waits_for_the_next() {
    let mut performance = Performance::of("anew", "(control light)");
    performance.until(|news, _| news.last() == Some(&News::Ended(None)));
    assert!(
        performance.told(|of| matches!(of, Told::Findings(all) if all.iter().any(|of| of.error)))
    );
    performance.saves(PROGRAM);
    performance.until(|news, _| news.iter().any(|of| begins(of, PROGRAM)));
    let latest = performance.until(|_, latest| latest.is_some()).unwrap();
    let record = performance.closed();
    assert!(record.starts_with(PROGRAM));
    assert_eq!(
        rehearsed(&record, latest.number).pop(),
        Some(latest.picture)
    );
}

/// [`PROGRAM`], at which the engine stops after a few ticks.
fn stopping() -> String {
    PROGRAM.replace("(* l (+", &format!("(* (if (> n 3) {MANY} l) (+"))
}

/// Where the engine stops, the next program that is saved begins, and has a recording of its own.
#[test]
fn after_a_stop_another_one_begins() {
    let stops = stopping();
    let mut performance = Performance::of("stops", &stops);
    performance.until(|news, _| matches!(news.last(), Some(News::Ended(_))));
    performance.saves(PROGRAM);
    performance.until(|news, _| news.iter().any(|of| begins(of, PROGRAM)));
    let latest = performance.until(|_, latest| latest.is_some()).unwrap();
    let second = performance.folder.join("record-2.fuga");
    let second = std::fs::read_to_string(second).unwrap();
    assert!(performance.closed().starts_with(&stops));
    assert!(second.starts_with(PROGRAM));
    assert_eq!(
        rehearsed(&second, latest.number).pop(),
        Some(latest.picture)
    );
}

/// Where the engine has stopped, the program can also begin anew without a change.
#[test]
fn a_program_begins_anew_when_asked() {
    let stops = stopping();
    let mut performance = Performance::of("again", &stops);
    performance.until(|news, _| matches!(news.last(), Some(News::Ended(_))));
    performance.news.clear();
    performance.performer.again();
    performance.until(|news, _| matches!(news.last(), Some(News::Ended(_))));
    assert!(begins(&performance.news[0], &stops));
    // It is read anew, so where its file is gone that is told, and it can still come back.
    std::fs::remove_file(&performance.call.program).unwrap();
    performance.news.clear();
    performance.performer.again();
    performance.until(|news, _| matches!(news.last(), Some(News::Ended(Some(_)))));
    performance.saves(PROGRAM);
    performance.until(|_, latest| latest.is_some());
    performance.closed();
}

/// How often a device was opened by [`lost`].
static OPENED: AtomicUsize = AtomicUsize::new(0);

/// A device that is lost as soon as something is to be computed.
struct Lost;

impl Device for Lost {
    fn texels(&mut self, _: &Kernel, _: &[u32], _: Outside<'_>) -> Result<Given, Refusal> {
        Err(Refusal::Lost("the driver broke down".to_string()))
    }
}

fn lost() -> Result<Opened, String> {
    OPENED.fetch_add(1, Ordering::Relaxed);
    Ok(Box::new(Lost))
}

/// Where the device was lost, the next performance opens another one.
#[test]
fn each_performance_opens_its_own_device() {
    let mut performance = Performance::on("lost", PROGRAM, Some(lost));
    for opened in 1..4 {
        performance.until(|news, _| matches!(news.last(), Some(News::Ended(_))));
        assert!(performance.told(|of| matches!(of, Told::Stops(_))));
        assert_eq!(OPENED.load(Ordering::Relaxed), opened);
        performance.news.clear();
        performance.performer.again();
    }
    performance.closed();
}

/// Computes with the beginning of a film and with a photo, and plays a sound.
const WITH_FILES: &str = "\
(Image foto :file \"foto.png\")
(Video film :file \"steady.mp4\")
(Sound ton :file \"tone.ogg\")
(AudioOut boxen)
(let [n (+ (prev n 0) 1) t (seconds 0.0)]
  (do
    (output boxen (audio ton))
    (generate (rel 1.0) (fn [p]
      (let [a (sample (texture film t) p.uv)
            b (sample (texture foto) p.uv)]
        (rgb a.r (* 0.5 (+ a.g b.g)) b.b))))))";

fn files() -> Arc<dyn Media> {
    Arc::new(Files::default())
}

/// The first so many different pictures of a program, as `play` gives them on the CPU.
fn played(call: &Call, count: usize) -> Vec<Picture> {
    let (project, _) = Watched::gathered(&call.program, &call.others, None).unwrap();
    let (_lines, lines) = channel();
    let performance = command::Performance {
        size: call.size,
        keeps_up: false,
        ticks: None,
        lines: &lines,
        writes: false,
        confirm: false,
        changes: None,
    };
    let pictures = RefCell::new(Vec::new());
    let mut keep = |_, taken: command::Taken| {
        let picture = taken.seen();
        let mut pictures = pictures.borrow_mut();
        if pictures.last() != Some(&picture) {
            pictures.push(picture);
        }
        Ok(None)
    };
    let begun = Instant::now();
    // No picture that cannot be kept ends a performance, but whoever hears it does.
    let mut hear = |_| match pictures.borrow().len() < count && begun.elapsed() < PATIENCE {
        true => Ok(()),
        false => Err("these are all".to_string()),
    };
    let project = project.with_media(Some(files()));
    let keep: Option<command::Keep<'_>> = Some(&mut keep);
    let ends = command::perform(&project, &performance, None, in_short, keep, &mut hear);
    assert!(ends.is_err());
    let pictures = pictures.into_inner();
    assert_eq!(pictures.len(), count);
    pictures
}

/// A program shows its films and photos and has its sounds in the window as with `play`, also where a GPU computes with
/// them, where it begins anew and where another version takes its place.
#[test]
fn films_photos_and_sounds_are_there_in_every_performance() {
    let later = WITH_FILES.replace("(seconds 0.0)", "(seconds 1.0)");
    let stopping = format!("(seconds (if (> n 9) {MANY} 0.0))");
    let stops = WITH_FILES.replace("(seconds 0.0)", &stopping);
    // Without that part of the engine nobody reads them.
    let mut without = Performance::with("no-files", WITH_FILES, true, Parts::default());
    let nothing = without.until(|_, latest| latest.is_some()).unwrap();
    let first = Some(played(&without.call, 1).remove(0));
    assert!(nothing.picture.is_some() && nothing.picture != first);
    without.saves(&later);
    // Until the later one is unpacked, there is none.
    let second = Some(played(&without.call, 2).remove(1));
    assert!(second != first);
    without.closed();

    for (name, device) in [
        ("files", None),
        ("files-gpu", Some(fugator_gpu::open as Opens)),
    ] {
        let parts = Parts {
            device,
            media: Some(files),
            ..Parts::default()
        };
        let mut performance = Performance::with(name, &stops, true, parts);
        let shows_it = |performance: &mut Performance| {
            performance.news.clear();
            let latest = performance.until(|_, latest| latest.is_some()).unwrap();
            for file in ["foto", "film", "ton"] {
                let is_open = |told: &Told| matches!(told, Told::Device { name, state: State::Open(_) } if name == file);
                assert!(performance.told(is_open), "{:?}", performance.news);
            }
            assert_eq!(latest.picture, first);
        };
        let ends = |performance: &mut Performance| {
            performance.until(|news, _| matches!(news.last(), Some(News::Ended(_))));
        };
        shows_it(&mut performance);
        ends(&mut performance);
        performance.performer.again();
        shows_it(&mut performance);
        ends(&mut performance);
        performance.saves(WITH_FILES);
        shows_it(&mut performance);
        performance.saves(&later);
        performance.until(|_, latest| latest.is_some_and(|of| of.picture == second));
        assert!(performance.told(|of| matches!(of, Told::Swapped { .. })));
        performance.closed();
    }
}

/// Without a program, or with a recording that would go over another file, nothing begins.
#[test]
fn what_cannot_begin_says_why() {
    let folder = std::env::temp_dir().join(format!("fugator-window-{}-none", std::process::id()));
    std::fs::create_dir(&folder).unwrap();
    let mut call = Call {
        program: folder.join("a.fuga"),
        others: Vec::new(),
        size: SIZE,
        record: None,
        confirm: false,
        mode: Mode::Develop,
        lead: None,
        follow: None,
    };
    let problem = |call: &Call| {
        let performer = Performer::of(
            call,
            Parts::default(),
            &Lighting::default(),
            &Refresh::default(),
            || {},
        );
        performer.err().unwrap()
    };
    assert!(problem(&call).contains("a.fuga"));
    std::fs::write(&call.program, PROGRAM).unwrap();
    std::fs::write(folder.join("b"), "").unwrap();
    call.record = Some(folder.join("b"));
    assert!(problem(&call).contains("there is a file already"));
    std::fs::remove_dir_all(folder).unwrap();
}

/// What a program sends is told of each tick, in their order, also where the window takes only the last one that is ready.
#[test]
fn what_is_sent_is_told_of_each_tick() {
    let mut performance = Performance::of("sent", "(send 1.5 -> somewhere)");
    while performance.ticked.len() < 30 {
        performance.until(|_, latest| latest.is_some());
    }
    let ticks = performance.ticked.iter().map(|of| match of {
        News::Ticked {
            number, effects, ..
        } => (*number, effects.len()),
        _ => unreachable!(),
    });
    let ticks: Vec<(usize, usize)> = ticks.collect();
    let each: Vec<(usize, usize)> = (1..=ticks.len()).map(|number| (number, 1)).collect();
    assert_eq!(ticks, each);
    performance.closed();
}

/// DEVICE-28, DEVICE-52: the program hears the keys of the window as long as it has a `Keyboard`, also as another
/// version and when it begins anew, and nobody else does.
#[test]
fn the_keys_of_the_window_are_for_a_keyboard() {
    let stroke = |place: &str| Stroke::Down {
        place: place.to_string(),
        name: "a".to_string(),
        text: "a".to_string(),
        is_again: false,
    };
    let heard = |news: &[News]| {
        let news = news.iter();
        let heard = news.filter(|of| matches!(of, News::Told(Told::Heard { .. })));
        heard.count()
    };
    let mut performance = Performance::of("keys", "(Keyboard t)\n(count (port t held))");
    performance.until(|_, latest| latest.is_some());
    // Whether a program hears it shows only after its first tick of `show`.
    while !performance.performer.is_struck(stroke("KeyA")) {
        std::thread::sleep(Duration::from_millis(1));
    }
    performance.until(|news, _| heard(news) == 3);
    performance.saves("(Keyboard t)\n(+ 1 (count (port t held)))");
    let is_swapped = |of: &Told| matches!(of, Told::Swapped { .. });
    performance.until(|news, _| {
        let mut news = news.iter();
        news.any(|of| matches!(of, News::Told(of) if is_swapped(of)))
    });
    // It holds that key still.
    assert!(performance.performer.is_struck(stroke("KeyA")));
    performance.until(|news, _| heard(news) == 4);
    performance.saves("1");
    let begun = Instant::now();
    while performance.performer.is_struck(stroke("KeyB")) {
        assert!(begun.elapsed() < PATIENCE);
        std::thread::sleep(Duration::from_millis(1));
    }
    performance.closed();
}

/// DEVICE-32: the program hears the fingers on the picture of the output that the window shows, as long as it has a
/// `Touch`.
#[test]
fn the_fingers_on_the_picture_are_for_a_touch() {
    let down = |output: String| Touched::Down {
        finger: 1,
        output,
        at: Place {
            at: [1.0, 1.0],
            size: [2, 2],
        },
    };
    let program = format!("(Touch t)\n{PHOTO}");
    let parts = Parts {
        media: Some(files),
        ..Parts::default()
    };
    let mut performance = Performance::in_mode(Mode::Develop, "finger", &program, true, parts);
    performance.until(|_, latest| latest.is_some_and(|of| of.sees.is_some()));
    let output = performance.performer.output().unwrap();
    // Whether a program hears it shows only after its first tick of `show`.
    while !performance.performer.is_touched(down(output.clone())) {
        std::thread::sleep(Duration::from_millis(1));
    }
    let is_pressed = |of: &News| match of {
        News::Told(Told::Heard { line, .. }) => line.starts_with("t pressed"),
        _ => false,
    };
    performance.until(|news, _| news.iter().any(is_pressed));
    performance.closed();
}

/// SRC-30: a `Pen` of the program hears what the mouse draws on its picture.
#[test]
fn the_mouse_draws_for_a_pen() {
    let program = "(Pen stift)\n(count (port stift pen))";
    let parts = Parts::default();
    let mut performance = Performance::in_mode(Mode::Develop, "maus", program, true, parts);
    let place = Place {
        at: [1.0, 1.0],
        size: [2, 2],
    };
    // Whether a program hears it shows only after its first tick of `show`.
    while !performance.performer.draws(Drawn::Down(place)) {
        std::thread::sleep(Duration::from_millis(1));
    }
    performance.performer.draws(Drawn::Up);
    let is_drawn = |of: &News| match of {
        News::Told(Told::Heard { line, .. }) => line.starts_with("stift pen (Committed "),
        _ => false,
    };
    performance.until(|news, _| news.iter().any(is_drawn));
    performance.closed();
}

/// FALLBACK-05: where a program computes but gives no picture, what stands behind `:fallback` stays to be seen with each of
/// its ticks. While someone works on it that is its value, also where the version before was a picture.
#[test]
fn a_program_without_a_picture_shows_what_it_falls_back_to() {
    let venue =
        "(Venue saal (Output wand :display 1 :fallback [:last-frame 0.1 (still \"foto.png\")]))";
    let parts = Parts {
        media: Some(files),
        ..Parts::default()
    };
    let program = format!("{venue}\n1");
    let mut performance = Performance::in_mode(Mode::Show, "leer", &program, true, parts);
    let still = rehearsed(PHOTO, 1).remove(0).unwrap();
    shown_until(&performance.performer, &still.rgba());
    for _ in 0..5 {
        let last = performance.until(|_, latest| latest.is_some()).unwrap();
        assert_eq!((last.sees, last.picture), (Some(still.format()), None));
    }
    performance.closed();

    let mut performance = Performance::in_mode(Mode::Develop, "wert", PHOTO, true, parts);
    performance.until(|_, latest| latest.is_some_and(|of| of.sees.is_some()));
    performance.saves("1");
    performance.until(|_, latest| {
        latest.is_some_and(|of| of.shown.value.as_deref() == Some("1") && of.sees.is_none())
    });
    performance.closed();
}

/// What the window shows one after the other until this is to be seen, and when each came.
fn shown_until(performer: &Performer, last: &[u8]) -> Vec<(Instant, Vec<u8>)> {
    let ends = Instant::now() + PATIENCE;
    let mut shown: Vec<(Instant, Vec<u8>)> = Vec::new();
    while shown.last().is_none_or(|(_, of)| of != last) {
        assert!(Instant::now() < ends, "it did not come: {shown:?}");
        let picture = performer.shows(None).map(|of| (Instant::now(), of.rgba()));
        shown.extend(picture);
        std::thread::sleep(Duration::from_millis(2));
    }
    shown
}

/// FALLBACK-04, FALLBACK-06 to FALLBACK-09: where a program has ended, whatever the reason, the wall goes to what stands
/// behind `:fallback`, and back when there are pictures again. A version with an error performs nothing and so changes
/// nothing of that. While someone works on it, the last picture stays.
#[test]
fn a_wall_without_new_pictures_falls_back() {
    let of = |light: &str| {
        format!(
            "(Venue saal (Output wand :display 1 :fallback
              [:last-frame 0.4 (still \"fehlt.png\") 9.0 (still \"foto.png\") 0.8 :black]))
            (let [n (+ (prev n 0) 1)] (output wand (generate (rel 1.0) (fn [p] {light}))))"
        )
    };
    let parts = Parts {
        media: Some(files),
        ..Parts::default()
    };
    let stops = of(&format!("(if (> n 9) {MANY} 1.0)"));
    let mut performance = Performance::in_mode(Mode::Show, "wall", &stops, true, parts);
    let shown = |of: &str| rehearsed(of, 1).remove(0).unwrap().rgba();
    let [white, black] =
        ["1.0", "0.0"].map(|light| shown(&format!("(generate (rel 1.0) (fn [p] {light}))")));
    let still = shown(PHOTO);
    shown_until(&performance.performer, &white);
    let ended = Instant::now();
    let has_ended = |news: &[News], _: Option<&Latest>| matches!(news.last(), Some(News::Ended(_)));
    performance.until(has_ended);
    performance.saves(&(of("1.0") + "("));
    let performer = &performance.performer;
    let to_still = shown_until(performer, &still);
    let to_black = shown_until(performer, &black);
    for (shown, at) in [(&to_still, 0.9), (&to_black, 1.7)] {
        assert!(shown.len() > 10, "it fades");
        let (last, _) = shown.last().unwrap();
        let after = last.duration_since(ended).as_secs_f64();
        assert!((at - 0.05..at + 1.0).contains(&after), "{after}");
    }
    performance.saves(&of("1.0"));
    assert!(shown_until(&performance.performer, &white).len() > 10);
    performance.closed();

    let mut performance = Performance::in_mode(Mode::Develop, "desk", &stops, true, parts);
    performance.until(has_ended);
    shown_until(&performance.performer, &white);
    std::thread::sleep(Duration::from_millis(600));
    assert!(
        performance.performer.shows(None).is_none()
            && performance.performer.shows_again().is_none()
    );
    performance.closed();
}

/// Whether the device of [`held`] is to compute on, and whether it waits for that.
static HOLDS: AtomicBool = AtomicBool::new(false);
static WAITS: AtomicBool = AtomicBool::new(false);

/// A device that takes a while for each picture, and longer when it is held.
struct Held;

impl Device for Held {
    fn texels(
        &mut self,
        kernel: &Kernel,
        sides: &[u32],
        outside: Outside<'_>,
    ) -> Result<Given, Refusal> {
        std::thread::sleep(Duration::from_millis(20));
        while HOLDS.load(Ordering::Relaxed) {
            WAITS.store(true, Ordering::Relaxed);
            std::thread::sleep(Duration::from_millis(1));
        }
        WAITS.store(false, Ordering::Relaxed);
        StepByStep::default().texels(kernel, sides, outside)
    }
}

/// Lets the device go on, also where the test fails: else nobody could wait for the end of the performance.
struct LetsGo;

impl Drop for LetsGo {
    fn drop(&mut self) {
        HOLDS.store(false, Ordering::Relaxed);
    }
}

/// RASTER-27, DEVICE-71: a wall hears how the picture of its output is to lie there, and another version can say something
/// else. The desk hears the same.
#[test]
fn a_wall_hears_how_its_picture_lies() {
    let of = |fit| {
        format!(
            "(Venue saal (Output wand :display 1))\n(output wand (generate (rel 1.0) (fn [p] 1.0)) {fit})"
        )
    };
    let mut performance = Performance::of("fit", &of(":fit :cover"));
    for (text, fit) in [
        (None, Fit::Cover),
        (Some(":fit :stretch"), Fit::Stretch),
        (Some(""), Fit::Contain),
        (Some(":fit :cover"), Fit::Cover),
        (Some(":fit :contain"), Fit::Contain),
    ] {
        if let Some(text) = text {
            performance.saves(&of(text));
        }
        let sees = |of: &Latest| of.sees.is_some_and(|sees| sees.fit == fit);
        performance.until(|_, latest| latest.is_some_and(sees));
        let ends = Instant::now() + PATIENCE;
        let view = performance.performer.view("wand");
        while view
            .shows(&mut 0, None)
            .is_none_or(|picture| picture.format().fit != fit)
        {
            assert!(Instant::now() < ends, "it lies otherwise: {fit:?}");
            std::thread::sleep(Duration::from_millis(1));
        }
        assert_eq!(view.format().map(|of| of.fit), Some(fit));
    }
    performance.closed();
}

/// CUE-49: whoever presses Panic while a picture computes for long does not wait for it. The walls are black at once, and
/// behind that they show the picture again that they had.
#[test]
fn panic_does_not_wait_for_a_picture() {
    // With one processor everyone waits for the picture.
    if std::thread::available_parallelism().is_ok_and(|of| of.get() < 2) {
        return;
    }
    let mut performance = Performance::on("panic", PROGRAM, Some(|| Ok(Box::new(Held))));
    performance.until(|_, latest| latest.is_some_and(|of| of.number > 3));
    // One tick more, which nobody has looked at yet.
    let (view, mut seen) = (performance.performer.view("main"), 0);
    let ends = Instant::now() + PATIENCE;
    for _ in 0..2 {
        while view.shows(&mut seen, None).is_none() {
            assert!(Instant::now() < ends, "no picture came");
            std::thread::sleep(Duration::from_millis(1));
        }
    }
    let held = LetsGo;
    HOLDS.store(true, Ordering::Relaxed);
    while !WAITS.load(Ordering::Relaxed) {
        assert!(Instant::now() < ends, "it computes nothing");
        std::thread::sleep(Duration::from_millis(1));
    }
    // Time for the window to take the picture before that.
    std::thread::sleep(Duration::from_millis(50));
    let performer = &performance.performer;
    let before = performer.view("main").shows(&mut 0, None).unwrap().rgba();
    let black = rehearsed("(generate (rel 1.0) (fn [p] 0.0))", 1).remove(0);
    let black = black.unwrap().rgba();
    assert_ne!(before, black);
    performer.shows(None);
    for seen in [&black, &before] {
        performer.send("(Panic)".to_string());
        assert_eq!(shown_until(performer, seen).len(), 1);
    }
    assert!(WAITS.load(Ordering::Relaxed), "it still computes");
    let is_put_out = |news: &News| match news {
        News::Told(Told::PutOut { is_dark }) => Some(*is_dark),
        _ => None,
    };
    let told: Vec<bool> = performer.news().filter_map(|of| is_put_out(&of)).collect();
    assert_eq!(told, [true, false]);
    // The desk says why the picture is black, also with the tick before that and with the next one.
    performer.send("(Panic)".to_string());
    while performer.news().all(|of| is_put_out(&of).is_none()) {
        assert!(Instant::now() < ends, "nobody has heard of it");
        std::thread::sleep(Duration::from_millis(1));
    }
    assert!(performer.latest().unwrap().shown.is_dark);
    drop(held);
    let latest = performance.until(|_, latest| latest.is_some());
    assert!(latest.unwrap().shown.is_dark);
    performance.closed();
}

/// Two windows show the same performance, each at the pace of its own screen: a slow one leaves pictures out and sees the
/// newest that is there, and neither the other nor the program waits for it.
#[test]
fn a_slow_screen_holds_up_neither_the_other_nor_the_program() {
    let performance = Performance::of("screens", PROGRAM);
    let performer = &performance.performer;
    // In each tick of this program every texel is brighter.
    let light = |of: Picture| of.light()[0][0];
    let next = |view: &View, seen: &mut u64| {
        let ends = Instant::now() + PATIENCE;
        loop {
            if let Some(picture) = view.shows(seen, None) {
                return light(picture);
            }
            assert!(Instant::now() < ends, "no picture came");
            std::thread::sleep(Duration::from_millis(1));
        }
    };
    let (fast, mut seen_fast) = (performer.view("main"), 0);
    let (slow, mut seen_slow) = (performer.view("main"), 0);
    let mut before = 0.0;
    for _ in 0..3 {
        // The slow one looks at nothing meanwhile.
        let shown: Vec<f32> = (0..10).map(|_| next(&fast, &mut seen_fast)).collect();
        // The slow one may have been the first to see it.
        assert!(shown[0] >= before && shown.is_sorted_by(|a, b| a < b));
        let newest = next(&slow, &mut seen_slow);
        assert!(newest >= shown[9], "{newest} after {shown:?}");
        before = newest;
    }
    // One that opens later sees at once what is there, though it is nothing new to the others.
    assert!(performer.view("main").shows(&mut 0, None).is_some());
    performance.closed();
}

/// RASTER-27, FALLBACK-07: where a picture goes over into another one that lies otherwise, each stays where it lies, at each of
/// two windows of other sides that show the same output. Here a show begins anew, so that a picture that covers the place goes
/// over into black, and before that is there, the first picture of the new show cuts it short.
#[test]
fn a_fade_moves_no_picture() {
    let picture = |size: [u32; 2], light: Vec<f32>, fit| {
        let size = size.to_vec();
        let texels = Texels::Float(light);
        Picture::of(&Value::Raster { size, texels })
            .unwrap()
            .lying(fit)
    };
    let mut bar = vec![0.0; 32];
    bar[10..13].fill(1.0);
    let begin = Instant::now() - Duration::from_secs(1);
    let mut wall = Wall::new(Mode::Show, Size::Unknown, begin);
    wall.begins(begin);
    wall.takes("wand", picture([8, 4], bar, Fit::Cover), begin);
    let wall = Arc::new(Mutex::new(wall));
    let view = View::of(Arc::clone(&wall));
    let places = [[24, 24], [40, 12]];
    let mut seen = [0; 2];
    let mut look = || [0, 1].map(|k| view.shows(&mut seen[k], Some(places[k])));
    assert!(
        look()
            .map(Option::unwrap)
            .iter()
            .all(|of| of.format().fit == Fit::Cover)
    );
    wall.lock().unwrap().begins(Instant::now());
    let ends = Instant::now() + PATIENCE;
    // Where at each place there is light of the old picture, as it was seen first while that fades.
    let mut lit: [Option<Vec<bool>>; 2] = [None, None];
    let mut fades = 0;
    loop {
        assert!(Instant::now() < ends, "it fades for ever");
        for ((picture, place), lit) in look().into_iter().zip(places).zip(&mut lit) {
            let is_lit =
                |of: &Picture| of.light()[0].iter().map(|of| *of > 0.0).collect::<Vec<_>>();
            let Some(now) = picture.filter(|of| is_lit(of).contains(&true)) else {
                continue;
            };
            let fit = Fit::Stretch;
            assert_eq!(now.format(), Format { size: place, fit });
            let now = is_lit(&now);
            assert!(now.contains(&false));
            assert_eq!(&now, lit.get_or_insert(now.clone()));
            fades += 1;
        }
        // What a finger is on is the picture into which it goes over.
        assert_eq!(view.format().unwrap().fit, Fit::Contain);
        if fades == 10 {
            let dark = picture([3, 5], vec![0.0; 15], Fit::Contain);
            wall.lock().unwrap().takes("wand", dark, Instant::now());
        }
        if view.shows_again().is_none() {
            break;
        }
    }
    assert!(fades > 20, "nothing was seen of the second fade");
}

/// DEVICE-63, DEVICE-73: each output of a `Venue` has a picture of its own, which stays where the program gives only the
/// others something, and the desk turns from one to the other.
#[test]
fn each_output_has_its_own_picture() {
    let venue = "(Venue halle (Output links :display 1) (Output rechts :display 2))";
    let program = format!(
        "{venue}
(let [n (+ (prev n 0) 1)]
  (do (output links (generate (rel 1.0) (fn [p] (* 0.0001 (float n)))))
      (when (= n 1) (output rechts {PHOTO}))))"
    );
    let mut performance = Performance::of("outputs", &program);
    performance.until(|_, latest| latest.is_some_and(|of| of.number > 5));
    let performer = &performance.performer;
    let once = rehearsed(PHOTO, 1).remove(0).unwrap().rgba();
    // Also for someone who looks for the first time only now.
    let seen = performer.view("rechts").shows(&mut 0, None).unwrap();
    assert_eq!(seen.rgba(), once);
    let (links, mut looked) = (performer.view("links"), 0);
    let first = links.shows(&mut looked, None).unwrap();
    assert_ne!(first.rgba(), once);

    assert_eq!(performer.output().as_deref(), Some("links"));
    performer.turns_to(Some("rechts"));
    shown_until(performer, &once);
    assert_eq!(performer.output().as_deref(), Some("rechts"));
    assert!(performer.shows(None).is_none(), "its picture stands still");
    performer.turns_to(None);
    let ends = Instant::now() + PATIENCE;
    let light = |of: &Picture| of.light()[0][0];
    while performer
        .shows(None)
        .is_none_or(|of| light(&of) <= light(&first))
    {
        assert!(Instant::now() < ends, "the program does not go on");
        std::thread::sleep(Duration::from_millis(1));
    }

    // A version whose value is its picture shows that, at the desk and at a projector.
    // It goes on with the `n` that the one before has counted, so it takes over without being asked.
    let bright = "(let [n (+ (prev n 0) 1)] (generate (rel 1.0) (fn [p] (if (> n 0) 1.0 0.0))))";
    performance.saves(bright);
    let bright = rehearsed(bright, 1).remove(0).unwrap().rgba();
    shown_until(&performance.performer, &bright);
    let seen = performance
        .performer
        .view("main")
        .shows(&mut 0, None)
        .unwrap();
    assert_eq!(seen.rgba(), bright);
    performance.closed();
}

/// FALLBACK-01, FALLBACK-07: each output falls back to what stands behind its own `:fallback`, also one that was never given
/// anything.
#[test]
fn each_output_falls_back_by_itself() {
    let program = "\
(Venue saal (Output wand :display 1)
            (Output seite :display 2 :fallback [:last-frame 0.1 (still \"foto.png\")]))
(output wand (generate (rel 1.0) (fn [p] 1.0)))";
    let parts = Parts {
        media: Some(files),
        ..Parts::default()
    };
    let performance = Performance::in_mode(Mode::Show, "beside", program, true, parts);
    let performer = &performance.performer;
    let shown = |of: &str| rehearsed(of, 1).remove(0).unwrap().rgba();
    let white = shown("(generate (rel 1.0) (fn [p] 1.0))");
    for (output, expected) in [("seite", shown(PHOTO)), ("wand", white)] {
        let (view, mut seen) = (performer.view(output), 0);
        let ends = Instant::now() + PATIENCE;
        while view
            .shows(&mut seen, None)
            .is_none_or(|of| of.rgba() != expected)
        {
            assert!(Instant::now() < ends, "{output}");
            std::thread::sleep(Duration::from_millis(2));
        }
    }
    performance.closed();
}

/// FILE-66: while someone rehearses, the picture of a file that the wall falls back to is read anew when it changes, also
/// where the program has ended.
#[test]
fn a_still_is_read_anew_when_its_file_changes() {
    let parts = Parts {
        media: Some(files),
        ..Parts::default()
    };
    let program =
        "(Venue saal (Output wand :display 1 :fallback [:last-frame 0.1 (still \"foto.png\")]))\n1";
    let performance = Performance::in_mode(Mode::Rehearsal, "still", program, true, parts);
    let other = "(generate (rel 1.0) (fn [p] (- 1.0 p.uv.x)))";
    let [first, second] = [PHOTO, other].map(|of| rehearsed(of, 1).remove(0).unwrap());
    shown_until(&performance.performer, &first.rgba());
    performance.saves("(");
    std::fs::write(performance.folder.join("foto.png"), second.png()).unwrap();
    shown_until(&performance.performer, &second.rgba());
    performance.closed();
}

/// FALLBACK-04: the light goes on also where the window has left the program, until it is closed itself.
#[test]
fn the_light_goes_on_without_the_program() {
    let receiver = {
        let begun = Instant::now();
        loop {
            match UdpSocket::bind(("127.0.0.1", 5568)) {
                // The tests of the engine hear light there too.
                Err(_) if begun.elapsed() < PATIENCE => {
                    std::thread::sleep(Duration::from_millis(20));
                }
                bound => break bound.unwrap(),
            }
        }
    };
    receiver.set_read_timeout(Some(PATIENCE)).unwrap();
    // The first channel of the next packet for universe 77 of which this holds.
    let next = |holds: fn(u8, bool) -> bool| {
        let begun = Instant::now();
        let mut packet = [0; 1000];
        loop {
            assert!(begun.elapsed() < PATIENCE, "it did not come");
            receiver.recv(&mut packet).unwrap();
            let is_last = packet[112] == 0x40;
            if packet[113..115] == [0, 77] && holds(packet[126], is_last) {
                break;
            }
        }
    };
    let lamps = "(DmxOut s :universe 77 :address \"127.0.0.1\" :in ";
    let program =
        format!("{lamps}[(a Int :at 1 :fallback [:hold 0.3 (value 4)])])\n(output s.a 200)");
    let performance = Performance::of("light", &program);
    next(|level, _| level == 200);
    let lighting = performance.lighting.clone();
    performance.closed();
    next(|level, is_last| level == 4 && !is_last);
    drop(lighting);
    next(|_, is_last| is_last);
}

/// A window that follows another one shows the same pictures in the same ticks, also behind a line, for another version and
/// for another program. As long as there is none it waits, and says so.
#[test]
fn a_window_follows_another() {
    const STEPS: usize = 5;
    const LONG: Duration = Duration::from_secs(60);
    let leader = Leader::at(0).unwrap();
    let address = format!("127.0.0.1:{}", leader.port());
    let mut follows = Performance::called("follows", "", false, Parts::default(), |call| {
        // What the leader says of that counts.
        (call.size, call.record) = (Size::Of(1, 1), None);
        call.follow = Some(Follower::of(&address));
    });
    let waits = |news: &News| matches!(news, News::Ended(Some(why)) if why.contains("waits for"));
    follows.until(|news, _| news.iter().any(waits));

    let leads = |name: &str, program: &str| {
        Performance::called(name, program, false, Parts::default(), |call| {
            (call.mode, call.lead) = (Mode::Show, Some(leader.clone()));
        })
    };
    let show_the_same = |leads: &mut Performance, follows: &mut Performance| {
        let mut shown = [BTreeMap::new(), BTreeMap::new()];
        let begun = Instant::now();
        let both = |shown: &[BTreeMap<usize, Picture>; 2]| {
            let there = shown[0].keys();
            there.filter(|tick| shown[1].contains_key(tick)).count()
        };
        while both(&shown) < STEPS {
            assert!(begun.elapsed() < LONG, "they show other ticks");
            for (of, shown) in [&mut *leads, &mut *follows].into_iter().zip(&mut shown) {
                let latest = of.until(|_, latest| latest.is_some()).unwrap();
                shown.insert(latest.number, latest.picture.expect("a picture"));
            }
        }
        for (number, picture) in &shown[0] {
            if let Some(there) = shown[1].get(number) {
                assert_eq!(picture, there, "tick {number}");
                assert_eq!(picture.size(), (4, 2));
            }
        }
    };
    let mut first = leads("leads", PROGRAM);
    let is_told = |of: &News| matches!(of, News::Follows(_, Mode::Show));
    follows.until(|news, _| news.iter().any(is_told));
    follows.until(|news, _| news.iter().any(|of| begins(of, PROGRAM)));
    show_the_same(&mut first, &mut follows);
    follows.performer.send("light 0.75".to_string());
    first.until(|news, _| is_taken(news));
    follows.until(|news, _| is_taken(news));
    show_the_same(&mut first, &mut follows);
    let other = PROGRAM.replace("0.0001", "0.0002");
    // In a show the text of a program is read anew, too.
    first.saves(&other);
    let is_swapped = |of: &News| matches!(of, News::Told(Told::Swapped { .. }));
    first.until(|news, _| news.iter().any(is_swapped));
    follows.until(|news, _| news.iter().any(is_swapped));
    show_the_same(&mut first, &mut follows);

    let project = follows.news.iter().rev().find_map(|of| match of {
        News::Told(Told::Swapped { project, .. }) => Some(project.clone()),
        _ => None,
    });
    let project = project.unwrap();
    assert_eq!((project.text(), project.mode()), (&*other, Mode::Show));
    assert!(project.can_change().unwrap_err().contains(&address));

    // The next program of the leader is another show.
    first.closed();
    follows.until(|news, _| matches!(news.last(), Some(News::Ended(_))));
    let mut second = leads("leads-again", PHOTO);
    follows.until(|news, _| news.iter().any(|of| begins(of, PHOTO)));
    show_the_same(&mut second, &mut follows);
    second.closed();
    // Also where it waits it closes at once.
    let begun = Instant::now();
    follows.closed();
    assert!(begun.elapsed() < PATIENCE / 2);
}

/// Someone who turns the control 21 of an instrument all the time, beside the files that the engine reads.
#[derive(Debug, Default)]
struct Turning(u8);

impl Media for Turning {
    fn about(&self) -> &'static str {
        "MIDI"
    }

    fn opens(&self, _: &Opening<'_>) -> Result<media::Opened, String> {
        Err("it reads no files".to_string())
    }

    fn speaks(&self, _: &Output<'_>) -> Result<Box<dyn Speaker>, String> {
        Err("it is silent".to_string())
    }

    fn listens(&self, _: &Input<'_>) -> Result<Box<dyn Microphone>, String> {
        Err("it hears nothing".to_string())
    }

    fn looks(&self, _: &Sight<'_>) -> Result<Box<dyn Camera>, String> {
        Err("it sees nothing".to_string())
    }

    fn is_played_on(&self, _: Option<&Named>) -> Result<Box<dyn Instruments>, String> {
        Ok(Box::new(Turning::default()))
    }

    fn plays_on(&self, _: &Named) -> Result<Box<dyn Synth>, String> {
        Err("nothing takes MIDI".to_string())
    }
}

impl Instruments for Turning {
    fn says(&self) -> String {
        "a desk".to_string()
    }

    fn hears(&mut self) -> Vec<Midi> {
        self.0 = (self.0 + 1) % 128;
        let bytes = [0xB0, 21, self.0];
        vec![Midi::Message { from: 0, bytes }]
    }

    fn problem(&mut self) -> Option<String> {
        None
    }
}

/// Only where the window wants to know it for a Control, it hears which control is turned, also where the program has ended,
/// and is woken for it.
#[test]
fn it_says_which_control_is_turned() {
    let parts = Parts {
        media: Some(|| Arc::new(Turning::default()) as Arc<dyn Media>),
        ..Parts::default()
    };
    let mut performance = Performance::with("learns", PROGRAM, false, parts);
    let is_heard = |news: &[News]| news.iter().any(|of| matches!(of, News::Learns(_)));
    let hears = |performance: &mut Performance| {
        // For another Control it says again which devices there are.
        for control in ["speed", "wild"] {
            performance.performer.is_learning(Some(control));
            let turned = News::Learns(Heard::Turned(21));
            performance.until(|news, _| news.contains(&turned));
            let open = News::Learns(Heard::Stands(State::Open("a desk".to_string())));
            assert!(performance.news.contains(&open));
            performance.news.clear();
        }
        performance.performer.is_learning(None);
        performance.news.clear();
    };
    performance.until(|_, latest| latest.is_some());
    assert!(!is_heard(&performance.news));
    hears(&mut performance);
    performance.until(|_, latest| latest.is_some());
    assert!(!is_heard(&performance.news));
    performance.saves(MANY);
    performance.performer.send(command::END.to_string());
    performance.until(|news, _| matches!(news.last(), Some(News::Ended(_))));
    hears(&mut performance);
    performance.closed();
}

/// LAG-21, LAG-26, LAG-29: `main` computes as many pictures as the window says that its screen shows, also where that
/// changes, and the recording says it, too.
#[test]
fn the_window_says_how_many_pictures_a_second_there_are() {
    let program = "(Venue F (Output wall :display 1))
(output wall (generate (pixels 1 1) (fn [p] (rgb 0.0 0.0 0.0))))
(round-int (/ 1.0 (seconds tick-dt)))";
    let mut performance = Performance::of("refresh", program);
    for rate in [240, 24] {
        performance.refresh.is(Some(1000 * rate), Vec::new());
        let rate = rate.to_string();
        performance
            .until(|_, latest| latest.is_some_and(|of| of.shown.value.as_deref() == Some(&*rate)));
    }
    let record = performance.closed();
    let lines = record.lines().filter_map(|line| line.split_once(":shows "));
    let lines: Vec<&str> = lines.map(|(_, rate)| rate).collect();
    assert_eq!(lines, ["240", "24"], "{record}");
}
