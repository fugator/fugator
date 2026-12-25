//! A program that performs beside a window. What it gives is not stated here (AGENTS.md rule 30): it is held against a
//! rehearsal of the recording (ZS-10).

use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, channel};
use std::time::{Duration, Instant};

use fugator::Size;
use fugator::command::{Opened, Opens, Told};
use fugator::kernel::{Device, Given, Kernel, Outside, Refusal};
use fugator::keys::Stroke;
use fugator::picture::Picture;
use fugator::{Outcome, Program, Recording, run};
use fugator_window::performer::{Call, Latest, News, Performer};

const SIZE: Size = Size::Of(4, 2);
const PROGRAM: &str = "\
(Control light :default 0.25 :range [0 1])
(let [n (+ (prev n 0) 1) l (control light)]
  (generate (rel 1.0) (fn [p] (* l (+ p.uv.x (* 0.0001 (float n)))))))";

/// How long a test waits for what is to come.
const PATIENCE: Duration = Duration::from_secs(20);

/// A performance in a folder of its own, on the CPU unless a device is opened for it.
struct Performance {
    folder: PathBuf,
    call: Call,
    performer: Performer,
    woken: Receiver<()>,
    news: Vec<News>,
}

impl Performance {
    fn of(name: &str, program: &str) -> Performance {
        Performance::on(name, program, None)
    }

    fn on(name: &str, program: &str, opens: Option<Opens>) -> Performance {
        let folder = format!("fugator-window-{}-{name}", std::process::id());
        let folder = std::env::temp_dir().join(folder);
        std::fs::create_dir(&folder).unwrap();
        let call = Call {
            program: folder.join("a.fuga"),
            others: Vec::new(),
            size: SIZE,
            record: Some(folder.join("record.fuga")),
            confirm: false,
        };
        std::fs::write(&call.program, program).unwrap();
        let (wake, woken) = channel();
        let performer = Performer::of(&call, opens, move || {
            let _ = wake.send(());
        });
        let performer = performer.unwrap();
        Performance {
            folder,
            call,
            performer,
            woken,
            news: Vec::new(),
        }
    }

    /// Waits until this holds, of what was told and the last tick.
    fn until(&mut self, holds: impl Fn(&[News], Option<&Latest>) -> bool) -> Option<Latest> {
        let ends = Instant::now() + PATIENCE;
        loop {
            self.news.extend(self.performer.news());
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
    assert_eq!(performance.news[0], News::Begins(PROGRAM.to_string()));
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

/// Where the first program has an error, the next one that is saved begins, and only that is recorded.
#[test]
fn a_program_with_an_error_waits_for_the_next() {
    let mut performance = Performance::of("anew", "(control light)");
    performance.until(|news, _| news.last() == Some(&News::Ended(None)));
    assert!(
        performance.told(|of| matches!(of, Told::Findings(all) if all.iter().any(|of| of.error)))
    );
    performance.saves(PROGRAM);
    performance.until(|news, _| news.contains(&News::Begins(PROGRAM.to_string())));
    let latest = performance.until(|_, latest| latest.is_some()).unwrap();
    let record = performance.closed();
    assert!(record.starts_with(PROGRAM));
    assert_eq!(
        rehearsed(&record, latest.number).pop(),
        Some(latest.picture)
    );
}

/// Where the engine stops, the next program that is saved begins, and has a recording of its own.
#[test]
fn after_a_stop_another_one_begins() {
    // The engine lacks what stands in the branch, or the number leaves the finite ones there.
    let stops = PROGRAM.replace("(* l (+", "(* (if (> n 3) (/ l 0.0) l) (+");
    let mut performance = Performance::of("stops", &stops);
    performance.until(|news, _| matches!(news.last(), Some(News::Ended(_))));
    performance.saves(PROGRAM);
    performance.until(|news, _| news.contains(&News::Begins(PROGRAM.to_string())));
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
    let stops = PROGRAM.replace("(* l (+", "(* (if (> n 3) (/ l 0.0) l) (+");
    let mut performance = Performance::of("again", &stops);
    performance.until(|news, _| matches!(news.last(), Some(News::Ended(_))));
    performance.news.clear();
    performance.performer.again();
    performance.until(|news, _| matches!(news.last(), Some(News::Ended(_))));
    assert_eq!(performance.news[0], News::Begins(stops));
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
    };
    let problem = |call: &Call| Performer::of(call, None, || {}).err().unwrap();
    assert!(problem(&call).contains("a.fuga"));
    std::fs::write(&call.program, PROGRAM).unwrap();
    std::fs::write(folder.join("b"), "").unwrap();
    call.record = Some(folder.join("b"));
    assert!(problem(&call).contains("there is a file already"));
    std::fs::remove_dir_all(folder).unwrap();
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
