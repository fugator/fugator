//! The pictures, films and sounds of a program that plays (`87-files`), read by one who knows only files of a line, and
//! an output for sound that writes down what it gets, and a microphone at which it hums. What a program gives is not stated here (AGENTS.md rule 30): it is
//! held against a rehearsal of the recording (ZS-10), or against one in which a line of a script says what stands in the
//! file. A picture here is the grey that such a line stands for.

#[path = "shared/device.rs"]
mod device;

use std::collections::BTreeMap;
use std::fs;
use std::io::Read as _;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex};
use std::thread::available_parallelism;
use std::time::{Duration, Instant};

use device::StepByStep;

use fugator::Size;
use fugator::command::{
    Changed, END, Performance, Rehearsal, State, Told, in_short, perform, rehearse,
};
use fugator::figure::{Corner, Figure, Joint, Lie, Motion, Part};
use fugator::kernel::{Device, Given, Kernel, Outside, Refusal};
use fugator::media::{
    Camera, Does, Input, Instruments, Lies, Media, Microphone, Opened, Opening, Output, Played,
    SECOND, Samples, Sight, Sounding, Speaker, Stretch, Synth,
};
use fugator::medium::{Fit, Inside, Medium, Onto, Picture, Placed};
use fugator::named::Named;
use fugator::play::{begins_at, script_line};
use fugator::project::{File, Project};

/// Reads files of one line, such as `Image 4 2`, `Video 4 2 25 100` with the pictures in a second and their count, and
/// `Sound 1.5` in seconds. Behind a picture or a film, `late` says that most of it is not unpacked in time, and `takes 20`
/// that it takes so many milliseconds to open it. `Model 3` has so many joints.
#[derive(Debug, Default)]
struct Lines {
    opened: AtomicUsize,
    /// Of each film that was opened, whether it goes by the clock, and whether it is the next content.
    films: Mutex<Vec<(bool, bool)>>,
    /// How many ticks each film counts when it is read for the first time.
    waited: Arc<Mutex<Vec<u64>>>,
    /// Where those lie that were opened.
    lies: Mutex<Vec<Arc<dyn Lies>>>,
    /// While this is set, nothing comes to an end.
    holds: AtomicBool,
    /// No output for sound and no microphone can be opened, and how often the former was tried.
    is_mute: AtomicBool,
    tried: AtomicUsize,
    /// The outputs that were opened, and for each a word when it is closed.
    outputs: Arc<Mutex<Vec<String>>>,
    played: Arc<Mutex<Vec<Played>>>,
    samples: Arc<Mutex<Vec<Samples>>>,
    problem: Arc<Mutex<Option<String>>>,
    /// How loud it hums at every microphone, in billionths.
    hums: Arc<AtomicUsize>,
}

/// The name behind a `:device`, or a line where none stands.
fn called(device: Option<&Named>) -> &str {
    match device {
        Some(Named::By(name)) => name,
        _ => "-",
    }
}

/// The greys of a file, whose sizes stand here, and whether of three only the first comes in time, and none of the first
/// three.
#[derive(Debug)]
struct Greys(Vec<[u32; 2]>, bool);

struct Grey(usize, [u32; 2]);

impl Picture for Grey {
    fn size(&self) -> [u32; 2] {
        self.1
    }

    fn row(&self, _: u32, texels: &mut [[f32; 4]]) {
        let grey = self.0 as f32;
        texels.fill([grey, grey, grey, 1.0]);
    }
}

impl Inside for Greys {
    fn stands(&self, number: usize, _: Onto, _: u64) -> Option<usize> {
        match self.1 {
            false => Some(number),
            true => Some(number / 3 * 3).filter(|&stands| stands > 0),
        }
    }

    fn placed(&self, number: usize, onto: Onto) -> Option<Arc<Placed>> {
        let size = self.0.get(number).or(self.0.first())?;
        Some(Arc::new(Placed::of(&Grey(number, *size), onto, 1)))
    }

    fn size_of(&self, number: usize) -> Option<[u32; 2]> {
        self.0.get(number).or(self.0.first()).copied()
    }

    /// Each sample says which one it is, and the rate at which someone has asked for it.
    fn sample(&self, number: u64, rate: u32, _: bool) -> Option<[f32; 2]> {
        Some([number as f32, rate as f32])
    }
}

/// A film that counts the ticks until someone reads it.
#[derive(Debug)]
struct Waits {
    greys: Greys,
    ticks: AtomicU64,
    is_read: AtomicBool,
    waited: Arc<Mutex<Vec<u64>>>,
}

impl Inside for Waits {
    fn stands(&self, number: usize, onto: Onto, every: u64) -> Option<usize> {
        if !self.is_read.swap(true, Ordering::Relaxed) {
            let ticks = self.ticks.load(Ordering::Relaxed);
            self.waited.lock().unwrap().push(ticks);
        }
        self.greys.stands(number, onto, every)
    }

    fn placed(&self, number: usize, onto: Onto) -> Option<Arc<Placed>> {
        self.greys.placed(number, onto)
    }

    fn sample(&self, number: u64, rate: u32, loops: bool) -> Option<[f32; 2]> {
        self.greys.sample(number, rate, loops)
    }

    fn ticks(&self) {
        self.ticks.fetch_add(1, Ordering::Relaxed);
    }
}

fn number<T: std::str::FromStr>(words: &[&str], k: usize) -> Result<T, String> {
    let word = words.get(k).ok_or("the line is too short")?;
    word.parse().map_err(|_| format!("{word} is no number"))
}

/// A figure with a chain of so many joints, a motion that has a posture for each of them, a triangle and a picture.
fn figure(joints: usize) -> Figure {
    let lie = |k: usize| Lie {
        pos: [0.1 * k as f32, -0.0, 1.0e-9],
        rot: [0.6, 0.0, -0.8, 0.0],
        scale: 1.0 / 3.0,
    };
    let chain = (0..joints).map(|k| Joint {
        name: format!("of \"{k}\""),
        parent: k as i32 - 1,
        rest: if k == 0 { Lie::NONE } else { lie(k) },
    });
    let corner = |x: f32, y: f32| Corner {
        pos: [x, y, 0.0],
        normal: [0.0, 0.0, 1.0],
        uv: [x, y],
        joints: [0; 4],
        weights: [1.0, 0.0, 0.0, 0.0],
    };
    let onto = Onto {
        size: [2, 1],
        fit: Fit::Contain,
    };
    let grey = Placed::of(&Grey(0, onto.size), onto, 1);
    Figure {
        joints: chain.collect(),
        motions: vec![Motion {
            name: "goes".to_string(),
            postures: joints,
            poses: (0..joints * joints).map(lie).collect(),
        }],
        parts: vec![Part {
            corners: vec![corner(0.0, 0.0), corner(1.0, 0.0), corner(0.0, 1.0)],
            bind: (0..joints).map(lie).collect(),
            color: [0.1, 0.2, 0.3, 1.0],
            image: 0,
        }],
        images: vec![Arc::new(grey)],
    }
}

impl Lines {
    fn medium(&self, kind: &str, line: &str) -> Result<Medium, String> {
        let words: Vec<&str> = line.split_whitespace().collect();
        if words.first() != Some(&kind) {
            return Err(format!("it is no {kind}"));
        }
        let size = || Ok::<_, String>([number(&words, 1)?, number(&words, 2)?]);
        let is_late = words.last() == Some(&"late");
        match kind {
            "Image" => {
                let inside = Arc::new(Greys(vec![size()?], false));
                Ok(Medium::image(size()?, inside))
            }
            "Video" => {
                let inside = Arc::new(Waits {
                    greys: Greys(vec![size()?], is_late),
                    ticks: AtomicU64::new(0),
                    is_read: AtomicBool::new(false),
                    waited: Arc::clone(&self.waited),
                });
                let film =
                    Medium::film(size()?, [number(&words, 3)?, 1], number(&words, 4)?, inside);
                film.ok_or("it has no picture".to_string())
            }
            "Model" => Ok(Medium::figure(Arc::new(figure(number(&words, 1)?)))),
            _ => {
                let units = number::<f64>(&words, 1)? * 254_016_000_000.0;
                Ok(Medium::sound(
                    units as i64,
                    Arc::new(Greys(Vec::new(), false)),
                ))
            }
        }
    }
}

impl Media for Lines {
    fn about(&self) -> &'static str {
        "files of one line"
    }

    fn opens(&self, of: &Opening<'_>) -> Result<Opened, String> {
        self.opened.fetch_add(1, Ordering::Relaxed);
        self.lies.lock().unwrap().push(Arc::clone(of.lies));
        if of.kind == "Video" {
            let mut films = self.films.lock().unwrap();
            films.push((of.show.is_some(), of.is_again));
        }
        while self.holds.load(Ordering::Relaxed) {
            std::thread::sleep(Duration::from_millis(1));
        }
        let read = |name: Option<&str>| {
            let mut line = String::new();
            let file = of.lies.opens(name).map_err(|e| e.to_string());
            let read = file?.read_to_string(&mut line);
            read.map(|_| line).map_err(|e| e.to_string())
        };
        if of.kind != "Images" {
            let line = read(None)?;
            assert!(!line.contains("panic"), "a fault in what reads it");
            if let Some((_, takes)) = line.split_once("takes ") {
                std::thread::sleep(Duration::from_millis(takes.parse().unwrap()));
            }
            let medium = self.medium(of.kind, &line)?;
            return Ok(Opened {
                medium,
                unreadable: Vec::new(),
            });
        }
        let (mut sizes, mut unreadable) = (Vec::new(), Vec::new());
        let mut is_late = false;
        for file in of.files {
            let line = read(Some(file));
            is_late |= line.as_ref().is_ok_and(|line| line.ends_with("late"));
            let medium = line.and_then(|line| self.medium("Image", &line));
            sizes.push(medium.as_ref().map_or([0, 0], Medium::size));
            unreadable.extend(medium.err().map(|reason| (file.clone(), reason)));
        }
        let size = sizes.iter().find(|size| size[0] > 0);
        let size = size.copied().unwrap_or([1, 1]);
        let names: Vec<String> = unreadable.iter().map(|of| of.0.clone()).collect();
        let inside = Arc::new(Greys(sizes, is_late));
        Ok(Opened {
            medium: Medium::images(of.files, &names, size, inside),
            unreadable,
        })
    }

    fn speaks(&self, of: &Output<'_>) -> Result<Box<dyn Speaker>, String> {
        self.tried.fetch_add(1, Ordering::Relaxed);
        if self.is_mute.load(Ordering::Relaxed) {
            return Err("no such output".to_string());
        }
        let says = format!("{} {} {}", called(of.device), of.channels, of.rate);
        self.outputs.lock().unwrap().push(says.clone());
        Ok(Box::new(Writes {
            says,
            outputs: Arc::clone(&self.outputs),
            played: Arc::clone(&self.played),
            samples: Arc::clone(&self.samples),
            problem: Arc::clone(&self.problem),
        }))
    }

    fn listens(&self, of: &Input<'_>) -> Result<Box<dyn Microphone>, String> {
        if self.is_mute.load(Ordering::Relaxed) {
            return Err("no such microphone".to_string());
        }
        Ok(Box::new(Hums {
            says: format!("{} {} {}", called(of.device), of.channels, of.rate),
            rate: of.rate,
            loud: Arc::clone(&self.hums),
            begun: Instant::now(),
            given: 0,
            problem: Arc::clone(&self.problem),
        }))
    }

    fn looks(&self, _: &Sight<'_>) -> Result<Box<dyn Camera>, String> {
        Err("no camera is here".to_string())
    }

    fn is_played_on(&self, _: Option<&Named>) -> Result<Box<dyn Instruments>, String> {
        Err("no such instrument".to_string())
    }

    fn plays_on(&self, _: &Named) -> Result<Box<dyn Synth>, String> {
        Err("no such synthesizer".to_string())
    }
}

/// A microphone at which it hums: each sample is as loud as this number of billionths, and 480 of them come at once.
struct Hums {
    says: String,
    rate: u32,
    loud: Arc<AtomicUsize>,
    begun: Instant,
    given: usize,
    problem: Arc<Mutex<Option<String>>>,
}

impl Microphone for Hums {
    fn says(&self) -> String {
        self.says.clone()
    }

    fn rate(&self) -> u32 {
        self.rate
    }

    fn at_once(&self) -> usize {
        480
    }

    fn hears(&mut self) -> Vec<[f32; 2]> {
        let count = self.begun.elapsed().as_secs_f64() * f64::from(self.rate);
        let count = count as usize / 480 * 480;
        let loud = self.loud.load(Ordering::Relaxed) as f32 / 1e9;
        let new = vec![[loud, -loud]; count - self.given];
        self.given = count;
        new
    }

    fn samples(&mut self, of: Stretch) -> Vec<[f32; 2]> {
        let loud = self.loud.load(Ordering::Relaxed) as f32 / 1e9;
        vec![[loud, -loud]; of.count]
    }

    fn problem(&mut self) -> Option<String> {
        self.problem.lock().unwrap().take()
    }
}

/// An output that writes down what it gets.
struct Writes {
    says: String,
    outputs: Arc<Mutex<Vec<String>>>,
    played: Arc<Mutex<Vec<Played>>>,
    samples: Arc<Mutex<Vec<Samples>>>,
    problem: Arc<Mutex<Option<String>>>,
}

impl Speaker for Writes {
    fn says(&self) -> String {
        self.says.clone()
    }

    fn plays(&mut self, tick: Played) {
        self.played.lock().unwrap().push(tick);
    }

    fn samples(&mut self, samples: Samples) {
        self.samples.lock().unwrap().push(samples);
    }

    fn problem(&mut self) -> Option<String> {
        self.problem.lock().unwrap().take()
    }
}

impl Drop for Writes {
    fn drop(&mut self) {
        let closed = format!("closed {}", self.says);
        self.outputs.lock().unwrap().push(closed);
    }
}

/// A new folder for one test with a program that lies in it, which goes with it.
struct Folder {
    path: PathBuf,
    media: Arc<Lines>,
    /// Whether nothing that lies outside of it may be read.
    is_confined: bool,
}

impl Folder {
    fn new(name: &str) -> Folder {
        let name = format!("fugator-{}-media-{name}", std::process::id());
        let path = std::env::temp_dir().join(name);
        fs::create_dir(&path).unwrap();
        Folder {
            path,
            media: Arc::default(),
            is_confined: false,
        }
    }

    fn write(&self, name: &str, text: &str) {
        let path = self.path.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    fn project(&self, text: &str) -> Project {
        let media = Arc::clone(&self.media) as Arc<dyn Media>;
        let project = project(text).in_folder(&self.path).with_media(Some(media));
        match self.is_confined {
            true => project.confined(),
            false => project,
        }
    }

    fn performed(&self, text: &str, ticks: usize) -> Vec<Told> {
        self.performed_with(text, ticks, |_, _, _| {})
    }

    /// Performs a program for at most so many ticks, and gives what was told. With all of it `hears` can end the run and
    /// change the program.
    fn performed_with(
        &self,
        text: &str,
        ticks: usize,
        hears: impl FnMut(&[Told], &Sender<Result<String, String>>, &Sender<Changed>),
    ) -> Vec<Told> {
        self.performed_by(None, text, ticks, hears)
    }

    /// The same where this device computes the rasters. Then the performance keeps up with the time, so the others go on beside
    /// a picture that takes long.
    fn performed_by(
        &self,
        device: Option<&mut (dyn Device + 'static)>,
        text: &str,
        ticks: usize,
        mut hears: impl FnMut(&[Told], &Sender<Result<String, String>>, &Sender<Changed>),
    ) -> Vec<Told> {
        let (send, lines) = channel();
        let (change, changes) = channel();
        let performance = Performance {
            size: SIZE,
            keeps_up: device.is_some(),
            ticks: Some(ticks),
            lines: &lines,
            writes: false,
            confirm: false,
            changes: Some(&changes),
        };
        let mut told = Vec::new();
        let mut hear = |of: Told| {
            assert!(
                !matches!(&of, Told::Findings(of) if of.iter().any(|of| of.error)),
                "{of:?}"
            );
            told.push(of);
            hears(&told, &send, &change);
            Ok(())
        };
        perform(
            &self.project(text),
            &performance,
            device,
            in_short,
            None,
            &mut hear,
        )
        .unwrap();
        told
    }

    /// Another version of the program for it to go over to.
    fn version(&self, text: &str) -> Changed {
        Changed::Version {
            project: Ok(self.project(text)),
            confirm: true,
        }
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

const SIZE: Size = Size::Of(4, 2);
/// Half as loud as can be, for a microphone at which it hums.
const HALF: usize = 500_000_000;
/// For a test that waits for something: it does not come for ever.
const LONG: usize = 60 * 20;

fn project(text: &str) -> Project {
    let file = File {
        name: "a.fuga".to_string(),
        text: text.to_string(),
    };
    Project::new(file, Vec::new()).unwrap()
}

fn rehearsed(text: &str, ticks: usize) -> Vec<String> {
    let rehearsal = Rehearsal {
        ticks,
        size: SIZE,
        limit: None,
    };
    let answer = rehearse(&project(text), rehearsal, None, in_short, None).unwrap();
    assert_eq!(answer.stops, None, "{text}");
    let values = answer.ticks.into_iter().map(|tick| tick.value.unwrap());
    values.collect()
}

/// How it was with a device, one state after the other.
fn states<'t>(told: &'t [Told], device: &str) -> Vec<&'t State> {
    let states = told.iter().filter_map(|of| match of {
        Told::Device { name, state } if name == device => Some(state),
        _ => None,
    });
    states.collect()
}

fn value(of: &Told) -> Option<&str> {
    match of {
        Told::Tick { shown, .. } => shown.value.as_deref(),
        _ => None,
    }
}

fn values(told: &[Told]) -> Vec<&str> {
    told.iter().filter_map(value).collect()
}

/// The lines with a hint at a file that no one can read, of the program that begins and of each that takes its place.
fn hints(told: &[Told]) -> Vec<Vec<u32>> {
    let findings = told.iter().filter_map(|of| match of {
        Told::Findings(findings) | Told::Swapped { findings, .. } => Some(findings),
        _ => None,
    });
    let lines = findings.map(|findings| {
        let hints = findings.iter().filter(|of| of.code == "W-HINWEIS-24");
        hints.map(|of| of.line).collect()
    });
    lines.collect()
}

/// ZS-10: what came in, as the lines of a script behind the program, gives the same ticks.
fn is_as_recorded(text: &str, told: &[Told]) {
    let mut recording = text.to_string();
    let lines = told.iter().filter_map(|of| match of {
        Told::Heard { at, line, .. } | Told::Lasted { at, line, .. } => Some((*at, line)),
        _ => None,
    });
    let mut lines: Vec<_> = lines.collect();
    // How long a tick has taken is told when it has ended.
    lines.sort_by_key(|of| of.0);
    for (at, line) in lines {
        recording += "\n";
        recording += &script_line(at, line).unwrap();
    }
    assert_eq!(
        rehearsed(&recording, values(told).len()),
        values(told),
        "{recording}"
    );
}

/// FILE-01, FILE-15, FILE-30: what stands in a file is there in the first tick, as if a line of a script said it.
#[test]
fn what_stands_in_the_files_is_there_in_the_first_tick() {
    let folder = Folder::new("first");
    folder.write("a.png", "Image 4 2");
    folder.write("a.mp4", "Video 2 2 25 100");
    folder.write("a.wav", "Sound 1.5");
    folder.write("fotos/b 10.png", "Image 4 2");
    folder.write("fotos/b 9.png", "Image 4 2");
    folder.write("fotos/readme.txt", "no picture");
    for (declared, reads, line) in [
        (
            "(Image x :file \"a.png\")",
            "[(texture x)]",
            "(Image :size 4 2)",
        ),
        (
            "(Video x :file \"a.mp4\")",
            "[(texture x) (texture x (seconds 1.0))]",
            "(Video :fps 25 :duration 4.0 :size 2 2)",
        ),
        (
            "(Video x :file \"a.mp4\")",
            "(duration x)",
            "(Video :fps 25 :duration 4.0 :size 2 2)",
        ),
        (
            "(Sound x :file \"a.wav\")",
            "[(audio x (seconds 1.0))]",
            "(Sound :duration 1.5)",
        ),
        (
            "(Images x :folder \"fotos/\" :watch true)",
            "[(texture x 0) (texture x \"b 10.png\")]",
            "(Images :size 4 2 :names \"b 9.png\" \"b 10.png\")",
        ),
    ] {
        let text = format!("{declared}\n{reads}");
        let told = folder.performed(&text, 2);
        assert_eq!(values(&told).len(), 2);
        // The numbers of the pictures of a folder are those of their files, in whatever order the disk names them.
        if !declared.starts_with("(Images") {
            assert_eq!(
                values(&told),
                rehearsed(&format!("{text}\n;; @ 0 x {line}"), 2)
            );
            is_as_recorded(&text, &told);
        }
        assert_ne!(values(&told), rehearsed(&text, 2));
        assert!(matches!(states(&told, "x")[..], [State::Open(_)]));
        assert_eq!(hints(&told), [[]; 1]);
    }
}

/// FILE-30, FILE-32: a file of a folder that no one can read does not count, and is told.
#[test]
fn a_folder_leaves_out_what_no_one_can_read() {
    let folder = Folder::new("folder");
    folder.write("fotos/a.png", "Image 4 2");
    folder.write("fotos/b.png", "nothing");
    let text = "(Images x :folder \"fotos/\" :watch true)\n[(count x)]";
    let told = folder.performed_with(text, LONG, |told, lines, _| {
        if values(told).len() == 2 {
            folder.write("fotos/c.png", "Image 4 2");
        }
        let mut all = values(told);
        all.dedup();
        if all.len() == 2 {
            lines.send(Ok(END.to_string())).unwrap();
        }
    });
    let missed = told.iter().filter_map(|of| match of {
        Told::Missed { message, .. } => Some(message.as_str()),
        _ => None,
    });
    // Once at the start, and not again with the new file.
    assert!(missed.eq(["b.png"]));
    is_as_recorded(text, &told);
}

/// FILE-72, FILE-24: with a file that no one can read a program plays all the same, and says why.
#[test]
fn a_file_that_no_one_can_read_is_told() {
    let folder = Folder::new("unreadable");
    folder.write("a.png", "nothing");
    folder.write("panic.png", "panic");
    for (file, media, reason) in [
        ("a.png", true, "a.png: it is no Image"),
        ("b.png", true, "b.png is not there"),
        ("panic.png", true, "panic.png: what reads it broke off"),
        (
            "a.png",
            false,
            "this program reads no pictures, films, sounds and fonts",
        ),
    ] {
        let text = format!("(Image x :file \"{file}\")\n[(texture x)]");
        let told = match media {
            true => folder.performed(&text, 2),
            false => {
                let mut told = Vec::new();
                let (_send, lines) = channel();
                let performance = Performance {
                    size: SIZE,
                    keeps_up: false,
                    ticks: Some(2),
                    lines: &lines,
                    writes: false,
                    confirm: false,
                    changes: None,
                };
                let mut hear = |of: Told| {
                    told.push(of);
                    Ok(())
                };
                let project = project(&text).in_folder(&folder.path);
                perform(&project, &performance, None, in_short, None, &mut hear).unwrap();
                told
            }
        };
        assert_eq!(values(&told), rehearsed(&text, 2));
        assert!(
            matches!(states(&told, "x")[..], [State::Gone(why)] if why == reason),
            "{:?}",
            states(&told, "x")
        );
        // Without someone who reads it no one knows whether it can be read.
        assert_eq!(hints(&told), [if media { vec![1] } else { vec![] }]);
    }
}

/// Reads what a program can say of a figure.
const OF_A_FIGURE: &str = "(Model x :file \"a.glb\" :watch true)
(let [m (model x)]
  [(for-each [j m.joints] (str j.name j.parent))
   (for-each [b m.motions] (str b.name (seconds b.step) (count b.poses)))
   (for-each [p m.parts] (str p.image (count p.bind)))
   [(str (count m.images))]])";

/// MODEL-01, MODEL-03, MODEL-04: what stands in a model file is there in the first tick; a file that changes is read anew,
/// and while no one can read it the figure stays. ZS-10: a recording gives the same.
#[test]
fn a_figure_stays_until_the_next_can_be_read() {
    let folder = Folder::new("figure");
    folder.write("a.glb", "Model 3");
    let mut stage = 0;
    let told = folder.performed_with(OF_A_FIGURE, LONG, |told, lines, _| {
        let Some(Told::Tick { .. }) = told.last() else {
            return;
        };
        match (stage, states(told, "x").last()) {
            (0, Some(State::Open(_))) => folder.write("a.glb", "no figure"),
            (1, Some(State::Gone(_))) => folder.write("a.glb", "Model 12"),
            (2, Some(State::Open(_))) => fs::remove_file(folder.path.join("a.glb")).unwrap(),
            (3, Some(State::Gone(_))) => lines.send(Ok(END.to_string())).unwrap(),
            _ => return,
        }
        stage += 1;
    });
    assert_eq!(stage, 4);
    let mut each = values(&told);
    is_as_recorded(OF_A_FIGURE, &told);
    each.dedup();
    assert_eq!(each.len(), 2, "{each:?}");
    assert_ne!(each[0], rehearsed(OF_A_FIGURE, 1)[0]);
}

/// ZS-10, MODEL-12: the line of a recording says every number of a figure.
#[test]
fn a_recording_has_every_number_of_a_figure() {
    let folder = Folder::new("numbers");
    folder.write("a.glb", "Model 4");
    let numbers =
        "(for-each [p ps] [p.pos.x p.pos.y p.pos.z p.rot.w p.rot.x p.rot.y p.rot.z p.scale])";
    for poses in [
        "(for-each [j m.joints] j.rest)",
        "(or-else (at (for-each [p m.parts] p.bind) 0) (list Pose))",
        "(or-else (at (or-else (at (for-each [b m.motions] b.poses) 0) (list (List Pose))) 2) (list Pose))",
    ] {
        let text = format!("(Model x :file \"a.glb\")\n(let [m (model x) ps {poses}] {numbers})");
        let told = folder.performed(&text, 2);
        assert_ne!(values(&told), rehearsed(&text, 2), "{poses}");
        is_as_recorded(&text, &told);
    }
    let text = "(Model x :file \"a.glb\")\n(for-each [p (let [m (model x)] m.parts)] (let [c p.color] [c.r c.g c.b c.a]))";
    is_as_recorded(text, &folder.performed(text, 2));
    let text = "(Model x :file \"a.glb\")\n(for-each [i (let [m (model x)] m.images)] (size-of i))";
    let told = folder.performed(text, 2);
    is_as_recorded(text, &told);
    // A line that someone has touched is read as every value of a script, and says the same.
    let mut lines = told.iter().filter_map(|of| match of {
        Told::Heard { at, line, .. } => script_line(*at, line),
        _ => None,
    });
    let line = lines.next_back().unwrap();
    let touched = line.replace("(mesh (list Corner))", "(mesh  (list Corner))");
    assert_ne!(line, touched);
    for reads in [text, OF_A_FIGURE] {
        let [a, b] = [&line, &touched].map(|line| rehearsed(&format!("{reads}\n{line}"), 1));
        assert_eq!(a, b);
    }
}

/// FILE-65, FILE-66: a file that changes is read anew, and one that then cannot be read, or is gone, says so.
#[test]
fn a_picture_that_changes_is_read_anew() {
    let folder = Folder::new("changes");
    folder.write("a.png", "Image 4 2");
    // Each is of another length than the one before it: two that are written within a few milliseconds may bear one time.
    let text = "(Image x :file \"a.png\" :size :original)\n\
                (if (ok? x) [(texture x)] [(texture x) (texture x)])";
    let mut stage = 0;
    let told = folder.performed_with(text, LONG, |told, lines, _| {
        let Some(Told::Tick { .. }) = told.last() else {
            return;
        };
        let states = states(told, "x");
        let heard = told.iter().filter(|of| matches!(of, Told::Heard { .. }));
        let heard = heard.count();
        match (stage, states.last()) {
            (0, Some(State::Open(_))) => folder.write("a.png", "Image 20 10"),
            (1, Some(State::Open(_))) if heard == 2 => folder.write("a.png", "nothing"),
            (2, Some(State::Gone(_))) => folder.write("a.png", "Image 1 1"),
            (3, Some(State::Open(_))) => fs::remove_file(folder.path.join("a.png")).unwrap(),
            (4, Some(State::Gone(_))) => lines.send(Ok(END.to_string())).unwrap(),
            _ => return,
        }
        stage += 1;
    });
    assert_eq!(stage, 5);
    let is_open: Vec<bool> = states(&told, "x")
        .iter()
        .map(|state| matches!(state, State::Open(_)))
        .collect();
    // That it is as large as it is now is told too.
    assert_eq!(is_open, [true, true, false, true, false]);
    is_as_recorded(text, &told);
}

/// Of a program that is confined to its folder, no link that comes there while it plays leads out of it.
#[cfg(unix)]
#[test]
fn a_link_that_comes_later_leads_nowhere() {
    let mut folder = Folder::new("confined");
    folder.is_confined = true;
    let outside = Folder::new("outside");
    folder.write("a.png", "Image 4 2");
    folder.write("b.json", "1");
    outside.write("a.png", "Image 40 20");
    outside.write("b.json", "111");
    let text = "(Image x :file \"a.png\" :size :original)\n\
                (File y :file \"b.json\" :type Int :else 0)\n\
                [(count [(texture x)]) (file y)]";
    let mut is_replaced = false;
    let told = folder.performed_with(text, LONG, |told, lines, _| {
        if !matches!(told.last(), Some(Told::Tick { .. })) {
            return;
        }
        if !std::mem::replace(&mut is_replaced, true) {
            for name in ["a.png", "b.json"] {
                let link = folder.path.join("link");
                std::os::unix::fs::symlink(outside.path.join(name), &link).unwrap();
                fs::rename(link, folder.path.join(name)).unwrap();
            }
        } else if ["x", "y"].iter().all(|of| states(told, of).len() == 2) {
            let _ = lines.send(Ok(END.to_string()));
        }
    });
    for of in ["x", "y"] {
        assert!(matches!(
            states(&told, of)[..],
            [State::Open(_), State::Gone(_)]
        ));
    }
    let heard = told.iter().filter_map(|of| match of {
        Told::Heard { line, .. } => Some(line),
        _ => None,
    });
    let heard: Vec<&String> = heard.collect();
    let is_outside = |line: &&&String| line.contains("111") || line.contains("40");
    assert_eq!(heard.iter().find(is_outside), None);
    is_as_recorded(text, &told);
    // Whoever read it before does not open it again either.
    let lies = Arc::clone(&folder.media.lies.lock().unwrap()[0]);
    assert!(lies.opens(None).is_err());
}

/// A file of a folder is opened only as long as it lies in the folder of the program.
#[cfg(unix)]
#[test]
fn a_link_that_comes_to_a_folder_later_leads_nowhere() {
    let mut folder = Folder::new("confined-folder");
    folder.is_confined = true;
    let outside = Folder::new("outside-folder");
    folder.write("f/a.png", "Image 4 2");
    folder.write("f/b.png", "Image 4 2");
    outside.write("a.png", "Image 40 20");
    let text = "(Images x :folder \"f/\")\n(count x)";
    folder.performed(text, 1);
    let lies = Arc::clone(&folder.media.lies.lock().unwrap()[0]);
    assert!(lies.opens(Some("a.png")).is_ok());
    fs::remove_file(folder.path.join("f/a.png")).unwrap();
    std::os::unix::fs::symlink(outside.path.join("a.png"), folder.path.join("f/a.png")).unwrap();
    assert!(lies.opens(Some("a.png")).is_err());
    assert!(lies.opens(Some("b.png")).is_ok());
}

/// FILE-40: before a new version takes over, its files are loaded, and until then the one before plays on.
#[test]
fn a_version_waits_for_its_files() {
    let folder = Folder::new("waits");
    folder.write("a.png", "Image 4 2");
    folder.write("b.png", "nothing");
    let before = "[1]";
    let after = "(Image x :file \"a.png\")\n(Image y :file \"b.png\")\n[(texture x)]";
    let mut asked = None;
    let told = folder.performed_with(before, LONG, |told, lines, changes| {
        let ticks = values(told).len();
        let swapped = told.iter().any(|of| matches!(of, Told::Swapped { .. }));
        match (told.last(), asked) {
            (Some(Told::Tick { .. }), None) => {
                folder.media.holds.store(true, Ordering::Relaxed);
                changes.send(folder.version(after)).unwrap();
                asked = Some(ticks);
            }
            (Some(Told::Tick { .. }), Some(at)) if ticks == at + 20 => {
                assert!(!swapped);
                folder.media.holds.store(false, Ordering::Relaxed);
            }
            (Some(Told::Tick { .. }), Some(_)) if swapped => {
                let _ = lines.send(Ok(END.to_string()));
            }
            _ => {}
        }
    });
    // That one of them cannot be read shows only then.
    assert_eq!(hints(&told), [vec![], vec![2]]);
    assert!(matches!(states(&told, "x")[..], [State::Open(_)]));
    assert!(matches!(states(&told, "y")[..], [State::Gone(_)]));
    assert_eq!(folder.media.opened.load(Ordering::Relaxed), 2);
}

/// How many ticks a computer that has much else to do leaves out at most in a short performance: those of ten seconds.
const MOST_LEFT_OUT: usize = 600;

/// Performs a program, and other versions of it one after the other, each for at least six ticks.
fn performed_over(folder: &Folder, versions: &[String]) -> Vec<Told> {
    let mut next = versions[1..].iter();
    folder.performed_with(&versions[0], LONG, |told, lines, changes| {
        let is_a_swap = |of: &Told| matches!(of, Told::Swapped { .. });
        let swaps = told.iter().filter(|of| is_a_swap(of)).count();
        let since = told.iter().rev().take_while(|of| !is_a_swap(of));
        let ticks = since.filter(|of| value(of).is_some()).count();
        let is_due = ticks == 6 && swaps + next.len() + 1 == versions.len();
        if let (Some(Told::Tick { .. }), true) = (told.last(), is_due) {
            match next.next() {
                Some(version) => changes.send(folder.version(version)).unwrap(),
                None => {
                    let _ = lines.send(Ok(END.to_string()));
                }
            }
        }
    })
}

/// MEDIA-02: the first tick after a swap sees what stands in a file that the new version brings, as the first tick of a
/// program does, and its age counts from there. FILE-65: a file that both versions read is as old as it was.
#[test]
fn what_a_version_brings_is_there_in_its_first_tick() {
    let folder = Folder::new("brought");
    folder.write("a.png", "Image 4 2");
    folder.write("b.wav", "Sound 1.5");
    for reads in ["(texture x)", "(age x)", "(duration y)"] {
        let brings =
            format!("(Image x :file \"a.png\")\n(Sound y :file \"b.wav\")\n(let [z 1] [{reads}])");
        let versions = ["[1]".to_string(), brings.clone(), brings.replace('1', "2")];
        let told = performed_over(&folder, &versions);
        let is_a_swap = |of: &Told| matches!(of, Told::Swapped { .. });
        let of_each: Vec<Vec<&str>> = told.split(is_a_swap).map(values).collect();
        assert_eq!(of_each.len(), 3, "{told:?}");
        let script = "\n;; @ 0 x (Image :size 4 2)\n;; @ 0 y (Sound :duration 1.5)";
        let since = of_each[1..].concat();
        // Where a tick takes long on a busy computer, those behind it are left out and the time goes on (LAG-08): not more than
        // that many here. No other tick is missing.
        let from = |of: &Told| match of {
            Told::Swapped { from, .. } => Some(*from),
            _ => None,
        };
        let from: Vec<usize> = told.iter().filter_map(from).collect();
        let is_on_time = !told.iter().any(|of| matches!(of, Told::Lasted { .. }));
        assert!(
            !is_on_time || from[1] - from[0] == of_each[1].len(),
            "{told:?}"
        );
        let as_scripted = rehearsed(&format!("{brings}{script}"), since.len() + MOST_LEFT_OUT);
        assert_eq!(since[0], as_scripted[0], "{reads}");
        let mut run = as_scripted.iter().enumerate();
        for (k, value) in since.iter().enumerate() {
            let there = run.find(|(_, of)| of == value);
            let is_so = there.is_some_and(|(at, _)| at == k || !is_on_time);
            assert!(is_so, "{reads}, tick {k}: {since:?}");
        }
    }
}

/// FILE-34: a wall of which each texel chooses its picture of a folder shows the same after a swap as in a program that
/// begins so, whether the version before had all pictures there, one of them or none.
#[test]
fn a_wall_of_pictures_goes_on_over_a_swap() {
    let folder = Folder::new("wall");
    for name in ["a.png", "b.png", "c.png"] {
        folder.write(&format!("fotos/{name}"), "Image 4 2");
    }
    let wall = |place: &str| {
        format!(
            "(Images x :folder \"fotos/\" :size :original)
             [(mean (generate (pixels 24 16) (fn [p] (let [c (sample (texture x {place}) p.uv)] (* c.r p.uv.y)))) :else 0.0)]"
        )
    };
    let places = ["p.px.x", "(+ 1 (/ p.px.y 6))", "2", "(* p.px.x p.px.y)"];
    let mut versions = places.map(wall).to_vec();
    versions.push("[1]".to_string());
    versions.push(wall("p.px.x"));
    let told = performed_over(&folder, &versions);
    let is_a_swap = |of: &Told| matches!(of, Told::Swapped { .. });
    let of_each: Vec<Vec<&str>> = told.split(is_a_swap).map(values).collect();
    assert_eq!(of_each.len(), versions.len(), "{told:?}");
    let script = "\n;; @ 0 x (Images :size 4 2 :names \"a.png\" \"b.png\" \"c.png\")";
    for (version, values) in versions.iter().zip(&of_each) {
        let script = script.repeat(version.matches("(Images").count());
        let as_scripted = rehearsed(&format!("{version}{script}"), values.len());
        assert_eq!(*values, as_scripted, "{version}");
    }
    let mut first: Vec<_> = of_each.iter().map(|of| of[0]).collect();
    first.dedup();
    assert_eq!(first.len(), versions.len(), "{first:?}");
}

/// MEDIA-01: over a swap a voice goes on as long as its file is the same one, and another one under the same name ends it.
#[test]
fn a_voice_ends_with_its_file() {
    let folder = Folder::new("ends");
    folder.write("a.wav", "Sound 30.0");
    folder.write("b.wav", "Sound 20.0");
    let versions = [("a", "0.5"), ("a", "0.25"), ("b", "0.25")].map(|(file, factor)| {
        format!(
            "(Sound x :file \"{file}.wav\")\n(AudioOut boxen :channels 1)\n\
             (output boxen (* {factor} (audio x)))"
        )
    });
    performed_over(&folder, &versions);
    let played = folder.media.played.lock().unwrap();
    let sounding = played.iter().filter_map(|of| of.voices.first());
    let mut voices: Vec<_> = sounding.map(|of| (of.voice, of.factor[1])).collect();
    voices.dedup();
    // As loud as each version says: only the third one begins anew.
    let [(first, _), (second, _), (third, _)] = voices[..] else {
        panic!("{voices:?}");
    };
    assert!(first == second && second != third, "{voices:?}");
}

/// MEDIA-01: over a swap a voice goes on in the element with the same key, also where a function gives it there, and one
/// whose key is new goes on with the one that is left.
#[test]
fn a_voice_finds_its_element_in_another_version() {
    let folder = Folder::new("elements");
    folder.write("a.wav", "Sound 30.0");
    let sound = "(* (* 0.125 (float e)) (audio x))";
    let versions = [("[1 2 3]", sound), ("[3 4 2]", sound), ("[2 5 3]", "(f e)")].map(|(keys, of)| {
        format!(
            "(Sound x :file \"a.wav\")\n(AudioOut boxen :channels 1)\n\
             (let [f (fn [e] {sound})]\n  (output boxen (fold (silence) (for-each [e {keys} :key e] {of}) \
             (fn [a b] (+ a b)))))"
        )
    });
    performed_over(&folder, &versions);
    let played = folder.media.played.lock().unwrap();
    let voices = played.iter().map(|tick| {
        let voices = tick
            .voices
            .iter()
            .map(|of| ((8.0 * of.factor[1]) as u8, of.voice));
        voices.collect::<BTreeMap<u8, u64>>()
    });
    let mut voices: Vec<_> = voices.collect();
    voices.dedup();
    let [first, second, third] = &voices[..] else {
        panic!("{voices:?}");
    };
    assert_eq!(first.len(), 3);
    for (before, after, [gone, new]) in [(first, second, [1, 4]), (second, third, [4, 5])] {
        for key in [2, 3] {
            assert_eq!(before[&key], after[&key], "{voices:?}");
        }
        assert_eq!(before[&gone], after[&new], "{voices:?}");
    }
}

/// MEDIA-05, ZS-10: a picture that is not there in time is held by a line of the recording, and with it the rehearsal
/// shows the same without the file.
#[test]
fn a_recording_says_which_pictures_were_late() {
    let folder = Folder::new("late-lines");
    folder.write("a.mp4", "Video 2 2 25 100 late");
    folder.write("fotos/b 9.png", "Image 4 2");
    folder.write("fotos/b 10.png", "Image 4 2 late");
    for (text, line) in [
        ("(Video x :file \"a.mp4\")\n[(texture x)]", ":shows 3"),
        (
            "(Images x :folder \"fotos/\")\n[(texture x 0) (texture x \"b 10.png\")]",
            ":late \"b 10.png\"",
        ),
    ] {
        let told = folder.performed(text, 20);
        let late = told.iter().filter_map(|of| match of {
            Told::Heard { line, .. } if line.contains(":late") => Some(line),
            _ => None,
        });
        assert!(late.into_iter().any(|of| of.ends_with(line)), "{told:?}");
        is_as_recorded(text, &told);
    }
}

/// A device that takes long for each raster.
struct Slow;

impl Device for Slow {
    fn texels(
        &mut self,
        kernel: &Kernel,
        sides: &[u32],
        outside: Outside<'_>,
    ) -> Result<Given, Refusal> {
        std::thread::sleep(Duration::from_millis(12));
        StepByStep::default().texels(kernel, sides, outside)
    }
}

/// FILE-40, MEDIA-05, ZS-10: also where each picture takes so long that `show` goes on beside it. What it asks a file for is
/// loaded, and the recording holds which pictures of a film were not there.
#[test]
fn a_long_picture_says_what_it_asks_the_files_for() {
    let folder = Folder::new("long");
    folder.write("a.mp4", "Video 2 2 25 100 late");
    folder.write("b.wav", "Sound 1.5");
    // Its ticks lie beside those of `main`, so someone notices how long these take.
    let wall = "(defisland i :tick 240 :out [(o Int :init 0)] (send 1 -> o))\n\
                (Venue F (Output wall :display 1))\n\
                (output wall (generate (pixels 2 1) (fn [p] (rgb p.uv.x 0.0 0.0))))\n";
    // With one processor everyone waits for the picture.
    let waits = available_parallelism().is_ok_and(|of| of.get() < 2);
    let has_gone_on =
        |told: &[Told]| waits || told.iter().any(|of| matches!(of, Told::Lasted { .. }));
    let text = format!("(Video x :file \"a.mp4\")\n{wall}[(texture x)]");
    let late = |of: &Told| matches!(of, Told::Heard { line, .. } if line.contains(":late"));
    // A version that takes longer to read may come while the picture before it still computes.
    for lines_more in [0, 5, 10, 20, 40, 80, 160, 320] {
        let more: String = (0..lines_more)
            .map(|k| format!("(defop a{k} [(x Int)] -> Int (+ x {k}))\n"))
            .collect();
        let next = more + &text.replace("0.0 0.0", "0.0 1.0");
        let told = folder.performed_by(Some(&mut Slow), &text, LONG, |told, lines, changes| {
            if let Some(Told::Tick { .. }) = told.last() {
                let is_new = |of: &Told| matches!(of, Told::Swapped { .. });
                match told.iter().position(is_new) {
                    None if values(told).len() == 10 => {
                        changes.send(folder.version(&next)).unwrap();
                    }
                    Some(from) if values(&told[from..]).len() == 3 => {
                        lines.send(Ok(END.to_string())).unwrap();
                    }
                    _ => {}
                }
            }
        });
        assert!(has_gone_on(&told) && told.iter().any(late), "{told:?}");
        // The last picture of the first version is over when the next one comes, and all that it has said is told by then.
        let mut of_each = told.split(|of| matches!(of, Told::Swapped { .. }));
        is_as_recorded(&text, of_each.next().unwrap());
        assert!(of_each.next().is_some(), "{told:?}");
    }
    let text = format!(
        "(Control an :default 0.0)\n(Sound y :file \"b.wav\" :preload :on-use)\n{wall}\
         (if (< (control an) 0.5) (seconds 9.0) (duration y))"
    );
    let told = folder.performed_by(Some(&mut Slow), &text, LONG, |told, lines, _| {
        if let Some(Told::Tick { .. }) = told.last() {
            match (values(told).len(), states(told, "y").len()) {
                (5, _) => lines.send(Ok("an 1.0".to_string())).unwrap(),
                (_, 2) => {
                    let _ = lines.send(Ok(END.to_string()));
                }
                _ => {}
            }
        }
    });
    assert!(
        has_gone_on(&told) && states(&told, "y").len() == 2,
        "{told:?}"
    );
}

/// MEDIA-05: such a line is read as each expression is, whatever stands between its words. While the program plays, no one
/// can type one for a film that is unpacked: which of its pictures are ready no line can say, and the recording would show
/// another picture than the evening did (ZS-10).
#[test]
fn a_line_for_a_late_picture() {
    let folder = Folder::new("late-typed");
    folder.write("a.mp4", "Video 2 2 25 100");
    let text = "(Video x :file \"a.mp4\")\n[(texture x)]";
    let of = |line: &str| {
        let film = "\n;; @ 0 x (Video :fps 25 :duration 4.0 :size 2 2)";
        rehearsed(&format!("{text}{film}\n;; @ 6 x {line}"), 5)
    };
    let as_usual = of(":late 1 :shows 0");
    assert_ne!(as_usual, of(":late 90 :shows 0"));
    assert_eq!(as_usual, of(":late\t1  :shows\t0"));
    let told = folder.performed_with(text, LONG, |told, lines, _| match told.last() {
        Some(Told::Tick { .. }) if values(told).len() == 5 => {
            lines.send(Ok("x :late 9 :shows 3".to_string())).unwrap();
        }
        Some(Told::Took { .. } | Told::Refused { .. }) => {
            lines.send(Ok(END.to_string())).unwrap();
        }
        _ => {}
    });
    assert!(told.iter().any(|of| matches!(of, Told::Refused { .. })));
    is_as_recorded(text, &told);
}

/// What stands in a file that comes while the program plays is read from the tick behind it on (FILE-65). So a film counts
/// one tick or two of `show` until `main` reads it, whichever tick it came in, and it can tell when no one does.
#[test]
fn a_film_counts_the_ticks_in_which_it_can_be_read() {
    let folder = Folder::new("counts");
    const FILMS: usize = 16;
    // One that is written anew again and again, and some that are read on use and take differently long.
    folder.write("a.mp4", "Video 2 2 25 99");
    let of = |k: usize| {
        (
            format!("(Video x{k} :file \"{k}.mp4\" :preload :on-use)"),
            k,
        )
    };
    let films = (0..FILMS).map(of).map(|(film, k)| {
        folder.write(
            &format!("{k}.mp4"),
            &format!("Video 2 2 25 100 takes {}", 5 * k),
        );
        film
    });
    let films: String = films.collect();
    let reads: String = (0..FILMS).map(|k| format!("(texture x{k})")).collect();
    let on_use = format!("{films}\n[{reads}]");
    let mut texts = vec!["(Video x :file \"a.mp4\")\n[(texture x)]", &on_use];
    let begun = Instant::now();
    while let Some(text) = texts.pop() {
        folder.media.waited.lock().unwrap().clear();
        let mut done = 0;
        let told = folder.performed_with(text, LONG, |told, lines, _| {
            let count = folder.media.waited.lock().unwrap().len();
            if let (Some(Told::Tick { .. }), true) = (told.last(), count > done) {
                done = count;
                match done {
                    FILMS => lines.send(Ok(END.to_string())).unwrap(),
                    _ => folder.write("a.mp4", &format!("Video 2 2 25 {}", 100 + done)),
                }
            }
        });
        let waited = folder.media.waited.lock().unwrap();
        assert_eq!(done, FILMS);
        // Where a tick of `main` takes long on a busy computer, `show` goes on meanwhile, and the next one reads it later
        // (LAG-29).
        let later = told.iter().map(|of| match of {
            Told::Lasted { line, .. } => {
                let seconds: f64 = line.rsplit(' ').next().unwrap().parse().unwrap();
                (seconds / begins_at(1).as_secs_f64()).ceil() as u64
            }
            _ => 0,
        });
        // What one has left over the next one has to do as well.
        let most = 2 + later.sum::<u64>();
        let is_so = |most| waited.iter().all(|of| (1..=most).contains(of));
        if !is_so(most) {
            // One more passes without a line for that where the tick that reads it ends before the next one is due. Then it plays
            // once more: on a computer that keeps up the next time is the first one without.
            let can_be_so = is_so(most + 1) && begun.elapsed() < Duration::from_secs(60);
            assert!(can_be_so, "{waited:?}, at most {most}");
            texts.push(text);
        }
    }
}

/// FILE-02: a film whose file is replaced while the program plays goes by the clock where the version does that plays,
/// also where the one before it did not, and the film was not opened anew for that.
#[test]
fn a_film_that_comes_anew_goes_as_the_version_that_plays_reads_it() {
    let folder = Folder::new("goes");
    folder.write("a.mp4", "Video 2 2 25 100");
    let [by_the_clock, at_a_time] = ["", " (seconds 1.0)"]
        .map(|time| format!("(Video x :file \"a.mp4\")\n[(texture x{time})]"));
    for (versions, goes) in [
        ([&by_the_clock, &at_a_time], false),
        ([&at_a_time, &by_the_clock], true),
    ] {
        folder.media.films.lock().unwrap().clear();
        let mut stage = 0;
        folder.performed_with(versions[0], LONG, |told, lines, changes| {
            let films = || folder.media.films.lock().unwrap().clone();
            match (stage, told.last()) {
                (0, Some(Told::Tick { .. })) => {
                    changes.send(folder.version(versions[1])).unwrap();
                }
                (1, Some(Told::Swapped { .. })) => {
                    assert!(films().iter().all(|of| *of == (!goes, false)));
                    folder.write(
                        "a.mp4",
                        if goes {
                            "Video 2 2 25 99"
                        } else {
                            "Video 2 2 25 98"
                        },
                    );
                }
                (2, Some(Told::Heard { .. })) => {
                    assert_eq!(films().last(), Some(&(goes, true)));
                    lines.send(Ok(END.to_string())).unwrap();
                }
                _ => return,
            }
            stage += 1;
        });
        assert_eq!(stage, 3);
    }
}

/// FILE-40: with `:preload :on-use` a file is loaded when the program reads it, and not before.
#[test]
fn a_file_is_loaded_on_use() {
    let folder = Folder::new("on-use");
    folder.write("a.wav", "Sound 1.5");
    let text = "(Control an :default 0.0)\n(Sound x :file \"a.wav\" :preload :on-use)\n\
                (if (< (control an) 0.5) (seconds 9.0) (duration x))";
    let opened = || folder.media.opened.load(Ordering::Relaxed);
    let mut before = 0;
    let told = folder.performed_with(text, LONG, |told, lines, _| match told.last() {
        Some(Told::Tick { .. }) if values(told).len() == 5 => {
            before = opened();
            lines.send(Ok("an 1.0".to_string())).unwrap();
        }
        Some(Told::Heard { .. }) => lines.send(Ok(END.to_string())).unwrap(),
        _ => {}
    });
    // For the hint before the show it is read once.
    assert_eq!((before, opened()), (1, 2));
    let states = states(&told, "x");
    assert!(matches!(states[..], [State::Open(_), State::Open(_)]));
}

/// LINE-16 to LINE-18: a clip plays what stands in its file, as `texture` and `audio` read it.
#[test]
fn a_clip_plays_its_file() {
    let folder = Folder::new("clip");
    folder.write("a.mp4", "Video 2 2 25 100");
    folder.write("a.wav", "Sound 1.5");
    for (source, of_the_clip, of_the_source) in [
        (
            "(Video x :file \"a.mp4\")",
            "[(texture t.a (seconds 0.5))]",
            "[(texture x (seconds 1.25))]",
        ),
        (
            "(Sound x :file \"a.wav\")",
            "[(audio t.a (seconds 0.5))]",
            "[(audio x (seconds 1.25))]",
        ),
    ] {
        let text =
            |reads| format!("{source}\n(Timeline t (Track a (Clip x 0:00.25 :from 1)))\n{reads}");
        let told = folder.performed(&text(of_the_clip), 2);
        assert_eq!(
            values(&told),
            values(&folder.performed(&text(of_the_source), 2))
        );
        assert_ne!(values(&told), rehearsed(&text(of_the_clip), 2));
        is_as_recorded(&text(of_the_clip), &told);
    }
}

/// LINE-15, FILE-40: with `:preload :on-use` the file of a clip is loaded once the clip holds, and not before.
#[test]
fn the_file_of_a_clip_is_loaded_on_use() {
    let folder = Folder::new("clip-on-use");
    folder.write("a.wav", "Sound 1.5");
    let text = "(Control an :default 0.0)\n(Sound x :file \"a.wav\" :preload :on-use)\n\
                (Timeline t (Track a (Clip x 0:01)))\n[(audio t.a (seconds (control an)))]";
    let opened = || folder.media.opened.load(Ordering::Relaxed);
    let mut before = 0;
    let told = folder.performed_with(text, LONG, |told, lines, _| match told.last() {
        Some(Told::Tick { .. }) if values(told).len() == 5 => {
            before = opened();
            lines.send(Ok("an 1.0".to_string())).unwrap();
        }
        Some(Told::Heard { .. }) => lines.send(Ok(END.to_string())).unwrap(),
        _ => {}
    });
    // For the hint before the show it is read once.
    assert_eq!((before, opened()), (1, 2));
    assert!(matches!(
        states(&told, "x")[..],
        [State::Open(_), State::Open(_)]
    ));
}

/// The outputs that were opened and closed, one after the other.
fn outputs(folder: &Folder) -> Vec<String> {
    folder.media.outputs.lock().unwrap().clone()
}

/// FILE-12: what the program gives to an output comes there tick by tick, also over a swap that changes neither the
/// output nor what it gives there, and a voice that is given no more is there no more.
#[test]
fn an_output_gets_the_voices_of_each_tick() {
    let folder = Folder::new("voices");
    folder.write("a.wav", "Sound 30.0");
    let head =
        "(Sound a :file \"a.wav\")\n(AudioOut boxen :device \"Pult\" :channels 1 :rate 44100)\n";
    let versions = [
        "(output boxen (* 0.5 (audio a)))",
        "(let [x 1] (output boxen (* 0.25 (audio a))))",
        "(output boxen (silence))",
        "1",
    ];
    let versions = versions.map(|version| format!("{head}{version}"));
    let mut next = versions[1..].iter();
    let told = folder.performed_with(&versions[0], LONG, |told, lines, changes| {
        let swaps = told.iter().filter(|of| matches!(of, Told::Swapped { .. }));
        let is_due = values(told).len() >= 6 * (4 - next.len()) && swaps.count() == 3 - next.len();
        if let (Some(Told::Tick { .. }), true) = (told.last(), is_due) {
            match next.next() {
                Some(version) => changes.send(folder.version(version)).unwrap(),
                None => {
                    let _ = lines.send(Ok(END.to_string()));
                }
            }
        }
    });
    assert!(matches!(states(&told, "boxen")[..], [State::Open(says)] if says == "Pult 1 44100"));
    assert_eq!(outputs(&folder), ["Pult 1 44100", "closed Pult 1 44100"]);
    let played = folder.media.played.lock().unwrap();
    // The ticks lie one behind the other, and none is missing but behind one that has taken long on a busy computer.
    let ends = |of: &Played| of.at + of.lasts;
    assert!(played.windows(2).all(|two| two[1].at >= ends(&two[0])));
    let missing = played.windows(2).filter(|two| two[1].at > ends(&two[0]));
    let is_long = |of: &&Told| matches!(of, Told::Lasted { .. });
    assert!(missing.count() <= told.iter().filter(is_long).count());
    let sounding: Vec<_> = played.iter().filter_map(|of| of.voices.first()).collect();
    assert_eq!(sounding[0].does, Does::Waits);
    assert!(sounding[1..].iter().all(|of| of.does == Does::Plays));
    assert!(
        sounding
            .iter()
            .all(|of| of.voice == sounding[0].voice && of.of.is_some())
    );
    // FILE-23: how loud it is goes on where it was.
    assert!(
        sounding
            .windows(2)
            .all(|two| two[0].factor[1] == two[1].factor[0])
    );
    let mut loud: Vec<f32> = sounding.iter().map(|of| of.factor[1]).collect();
    loud.dedup();
    assert_eq!(loud.len(), 2);
    assert!(played.last().unwrap().voices.is_empty());
}

/// DEVICE-76: what an island in the clock of samples computes comes there without a gap, in the clock of the show.
#[test]
fn an_output_gets_the_samples_of_an_island() {
    let folder = Folder::new("samples");
    let text = "\
(AudioOut boxen :device \"Pult\")
(defisland klang :tick 6000 :block 32
  (let [n (+ (prev n 0) 1)] (output boxen (float (mod n 7)))))";
    let told = folder.performed(text, 30);
    assert!(matches!(states(&told, "boxen")[..], [State::Open(_)]));
    let samples = folder.media.samples.lock().unwrap();
    let of_all = |of: &Samples| of.samples.len() as i128;
    assert!(samples.iter().map(of_all).sum::<i128>() >= 6_000 / 2);
    assert!(samples.iter().all(|of| of.rate == 6_000 && !of.is_silent));
    assert!(
        samples
            .windows(2)
            .all(|two| two[1].at == two[0].at + of_all(&two[0]) * SECOND / 6_000)
    );
}

/// How many ticks the island `klang` of the next tests has in a second.
const TICKS: u32 = 6_000;

/// What an island gives to an output that reads a sound so, each sample with the number of its tick.
fn read_in_an_island(folder: &Folder, sources: &str, reads: &str) -> Vec<(i128, [f32; 2])> {
    folder.media.samples.lock().unwrap().clear();
    let text = format!(
        "{sources}\n(AudioOut boxen)\n(defisland klang :tick {TICKS} :block 32 (output boxen {reads}))"
    );
    folder.performed(&text, 30);
    let given = folder.media.samples.lock().unwrap();
    let ticks = given.iter().flat_map(|of| {
        let first = of.at * i128::from(TICKS) / SECOND;
        (first..).zip(of.samples.iter().map(|of| of.expect("each tick gives one")))
    });
    ticks.collect()
}

/// FILE-02, FILE-07, FILE-19: such an island reads in each tick the sample that lies at its time, FILE-13: where there is
/// none, silence, and FILE-05 from the begin on again behind the end of a loop.
#[test]
fn an_island_reads_the_samples_of_a_file() {
    let folder = Folder::new("sampled");
    folder.write("a.wav", "Sound 0.1");
    folder.write("a.mp4", "Video 2 2 10 1");
    let rate = TICKS as f32;
    let whole = i128::from(TICKS / 10);
    for file in ["(Sound a :file \"a.wav\"", "(Video a :file \"a.mp4\""] {
        let [once, again] = ["", " :loop true"].map(|more| format!("{file}{more})"));
        let read = read_in_an_island(&folder, &once, "(audio a)");
        assert!(read.len() as i128 > 2 * whole);
        for (tick, sample) in read {
            let is_there = tick < whole;
            let expected = if is_there {
                [tick as f32, rate]
            } else {
                [0.0; 2]
            };
            assert_eq!(sample, expected, "{file} {tick}");
        }
        for (tick, sample) in read_in_an_island(&folder, &again, "(audio a)") {
            assert_eq!(sample, [(tick % whole) as f32, rate], "{file} {tick}");
        }
        // Every tick reads the same one where the time stands still, and of two the earlier one.
        let still = format!("(audio a (seconds {}))", 100.75 / rate);
        let still = read_in_an_island(&folder, &once, &still);
        assert!(still.iter().all(|of| of.1 == [100.0, rate]));
    }
}

/// MEDIA-01: over a swap an island goes on in a sound where it is, without a tick that reads nothing.
#[test]
fn an_island_reads_on_over_a_swap() {
    let folder = Folder::new("sampled-over");
    folder.write("a.wav", "Sound 60.0");
    let versions = ["1.0", "2.0", "0.5"].map(|factor| {
        format!(
            "(Sound a :file \"a.wav\")\n(AudioOut boxen)\n\
             (defisland klang :tick {TICKS} :block 32 (output boxen (* {factor} (audio a))))\n1"
        )
    });
    performed_over(&folder, &versions);
    let given = folder.media.samples.lock().unwrap();
    let rate = TICKS as f32;
    let mut factors = Vec::new();
    let mut next = 0;
    for of in given.iter() {
        assert_eq!(of.at * i128::from(TICKS) / SECOND, next);
        for sample in &of.samples {
            let [left, right] = sample.expect("each tick gives one");
            let factor = right / rate;
            assert_eq!(left, factor * next as f32, "{next}");
            factors.push(factor);
            next += 1;
        }
    }
    factors.dedup();
    assert_eq!(factors, [1.0, 2.0, 0.5]);
}

/// LINE-16, LINE-18: such an island reads of a track what its clips play, each at its time, and where two of them hold,
/// both, as loud as they are there.
#[test]
fn an_island_reads_the_samples_of_a_track() {
    let folder = Folder::new("sampled-track");
    folder.write("a.wav", "Sound 0.1");
    folder.write("b.wav", "Sound 60.0");
    let rate = TICKS as f32;
    let reads = "(audio t.s (playhead t))";
    let a = "(Sound a :file \"a.wav\")";
    let track = format!("{a}\n(Timeline t (Track s (Clip a 0:00)))");
    let read = read_in_an_island(&folder, &track, reads);
    assert!(read == read_in_an_island(&folder, a, "(audio a)"));
    let track = format!(
        "{a}\n(Sound b :file \"b.wav\")\n\
         (Timeline t (Track s (Clip a 0:00) (Clip b 0:00 :from 10 :fade-in 0.05)))"
    );
    let mut before = 0.0;
    for (tick, [left, right]) in read_in_an_island(&folder, &track, reads) {
        // In a tick they are 60 000 samples from each other, so what is heard says how loud each of them is.
        let b = (left - tick as f32 * right / rate) / 60_000.0;
        let a = right / rate - b;
        let holds = tick < i128::from(TICKS / 20);
        assert!(
            if holds {
                (0.0..1.001).contains(&a)
            } else {
                a.abs() < 1e-3
            },
            "{tick}: {a}"
        );
        assert!((before..1.001).contains(&b), "{tick}: {b} after {before}");
        before = b - 1e-3;
    }
    assert!(before > 0.99);
}

/// STEREO-52, STEREO-54, STEREO-62: a voice goes on where a `pan` comes, moves or goes, and its factors from where they
/// were; with a single channel both sides have its factors as they are without one.
#[test]
fn a_voice_goes_on_with_and_without_a_place() {
    let folder = Folder::new("places");
    folder.write("a.wav", "Sound 30.0");
    let ticks = 24;
    folder.performed(
        "(Sound a :file \"a.wav\")\n(AudioOut boxen)
         (let [t (+ (prev t 0) 1) x (audio a) p (/ (float (mod t 4)) 4.0)]
           (output boxen (cond ((= (mod t 6) 0) x) ((= (mod t 6) 1) (pan x p)) ((= (mod t 6) 2) (pan (pan x p) -1.0)) :else (pan (+ x x) p))))",
        ticks,
    );
    let played = folder.media.played.lock().unwrap();
    let first: Vec<_> = played.iter().filter_map(|of| of.voices.first()).collect();
    assert_eq!(first.len(), ticks);
    assert!(first.iter().all(|of| of.voice == first[0].voice));
    assert!(first[1..].iter().all(|of| of.does == Does::Plays));
    for is_mono in [true, false] {
        let sides: Vec<_> = first.iter().map(|of| of.sides(is_mono)).collect();
        assert!(sides.windows(2).all(|two| two[0][1] == two[1][0]));
        let is_at_no_place = |of: &&Sounding| of.places[1].is_empty();
        for voice in first.iter().copied().filter(is_at_no_place) {
            assert_eq!(voice.sides(is_mono)[1], [[1.0, 0.0], [0.0, 1.0]]);
        }
        assert!(sides.iter().any(|of| of[0] != of[1]));
    }
    let counts: Vec<usize> = first.iter().map(|of| of.places[1].len()).collect();
    assert!(
        [0, 1, 2].iter().all(|count| counts.contains(count)),
        "{counts:?}"
    );
    // A `pan` puts each voice of a sum at its place.
    let both = played.iter().filter(|of| of.voices.len() == 2);
    let is_one = |of: &Played| of.voices[0].places[1] == of.voices[1].places[1];
    assert!(both.clone().count() > 2 && both.clone().all(is_one));
}

/// Under `Panic` an output for sound gets the same voices, each of which goes on where it is, and none is heard (CUE-49,
/// CUE-50).
#[test]
fn panic_silences_every_voice() {
    let folder = Folder::new("panic");
    folder.write("a.wav", "Sound 30.0");
    let text = "(Sound a :file \"a.wav\")\n(AudioOut boxen)\n(output boxen (* 0.5 (audio a)))";
    let is_on = |tick: &Told| matches!(tick, Told::Tick { shown, .. } if shown.is_dark);
    let told = folder.performed_with(text, LONG, |told, lines, _| {
        let line = match told
            .iter()
            .filter(|of| matches!(of, Told::Tick { .. }))
            .count()
        {
            4 | 9 => "(Panic)",
            14 => END,
            _ => return,
        };
        if matches!(told.last(), Some(Told::Tick { .. })) {
            lines.send(Ok(line.to_string())).unwrap();
        }
    });
    let dark: Vec<bool> = told
        .iter()
        .filter(|of| matches!(of, Told::Tick { .. }))
        .map(is_on)
        .collect();
    assert_eq!(dark.chunk_by(|a, b| a == b).count(), 3, "{dark:?}");
    let played = folder.media.played.lock().unwrap();
    let voices: Vec<_> = played.iter().map(|of| &of.voices[0]).collect();
    // In its first tick the voice only waits.
    assert!(
        voices[1..]
            .iter()
            .all(|of| of.does == Does::Plays && of.voice == voices[0].voice)
    );
    let mut goes_on = voices[1..].windows(2);
    assert!(goes_on.all(|two| two[1].place > two[0].place));
    let silent: Vec<bool> = voices.iter().map(|of| of.factor[1] == 0.0).collect();
    // From the tick of `show` on in which the line comes, which may lie between two of `main`.
    assert_eq!(silent.chunk_by(|a, b| a == b).count(), 3, "{silent:?}");
}

/// DEVICE-98, FILE-23: in a tick in which one voice has a factor that is not finite all of them become silent, and
/// louder again behind it, as they do where the program says so.
#[test]
fn a_factor_that_is_not_finite_is_silence() {
    let begun = Instant::now();
    let ticks_of = |loud: &str, quiet: &str| loop {
        let folder = Folder::new("not-finite");
        folder.write("a.wav", "Sound 30.0");
        let text = format!(
            "(Sound a :file \"a.wav\")\n(AudioOut boxen :channels 1)
             (let [t (+ (prev t 0) 1) fails (= (mod t 5) 0)]
               (output boxen (+ (* (if fails {loud} 0.5) (audio a)) (* (if fails {quiet} 0.25) (audio a)))))"
        );
        let told = folder.performed(&text, 40);
        // Where a tick has taken long there are none for a while, and it plays once more.
        let is_long = told.iter().any(|of| matches!(of, Told::Lasted { .. }));
        if is_long && begun.elapsed() < Duration::from_secs(60) {
            continue;
        }
        let played = folder.media.played.lock().unwrap();
        let of_each = |of: &Played| {
            let voices = of.voices.iter();
            let voices: Vec<_> = voices.map(|of| (of.voice, of.does, of.factor)).collect();
            (of.at, voices)
        };
        break played.iter().map(of_each).collect::<Vec<_>>();
    };
    let silent = ticks_of("0.0", "0.0");
    let factors = silent.iter().flat_map(|(_, voices)| voices);
    let factors: Vec<_> = factors.map(|(_, _, factor)| *factor).collect();
    for fades in [[0.5, 0.0], [0.0, 0.5], [0.25, 0.0], [0.0, 0.25]] {
        assert!(factors.contains(&fades), "{factors:?}");
    }
    for bad in ["(/ 0.0 0.0)", "(/ 1.0 0.0)", "(/ -1.0 0.0)"] {
        assert_eq!(ticks_of(bad, "0.25"), silent, "{bad}");
        assert_eq!(ticks_of("0.5", bad), silent, "{bad}");
    }
}

/// DEVICE-52, DEVICE-54: an output that is not there is tried again, also one that goes away while it plays.
#[test]
fn an_output_that_is_gone_is_opened_again() {
    let folder = Folder::new("gone");
    folder.media.is_mute.store(true, Ordering::Relaxed);
    let text = "(AudioOut boxen)\n[(ok? boxen)]";
    let mut stage = 0;
    let told = folder.performed_with(text, LONG, |told, lines, _| {
        let states = states(told, "boxen").len();
        if !matches!(told.last(), Some(Told::Tick { .. })) || states <= stage {
            return;
        }
        match stage {
            0 => folder.media.is_mute.store(false, Ordering::Relaxed),
            1 => *folder.media.problem.lock().unwrap() = Some("pulled out".to_string()),
            2 => {}
            _ => {
                let _ = lines.send(Ok(END.to_string()));
            }
        }
        stage += 1;
    });
    let states = states(&told, "boxen");
    assert!(matches!(
        states[..],
        [State::Gone(first), State::Open(_), State::Gone(then), State::Open(_)]
            if first == "no such output" && then == "pulled out"
    ));
    assert_eq!(
        outputs(&folder)[..3],
        ["- 2 48000", "closed - 2 48000", "- 2 48000"]
    );
    is_as_recorded(text, &told);
}

/// Whoever tries to open an output gives up once the program does not want it any more.
#[test]
fn an_output_that_no_one_wants_is_not_tried_again() {
    let folder = Folder::new("unwanted");
    folder.media.is_mute.store(true, Ordering::Relaxed);
    folder.performed("(AudioOut boxen)\n1", 2);
    // It is tried once in a second.
    std::thread::sleep(Duration::from_millis(1100));
    let tried = folder.media.tried.load(Ordering::Relaxed);
    std::thread::sleep(Duration::from_millis(1500));
    assert_eq!(folder.media.tried.load(Ordering::Relaxed), tried);
}

/// DEVICE-18, DEVICE-19: once a microphone has begun, each tick of `show` has a level, and the recording has them too
/// (ZS-10).
#[test]
fn a_microphone_says_how_loud_it_is_in_each_tick() {
    let folder = Folder::new("hums");
    folder.media.hums.store(HALF, Ordering::Relaxed);
    let text = "(AudioIn mic :device \"Pult\" :channels 2 :rate 44100)\n(port mic level)";
    // Those that come late, behind a standstill of the computer, come many at once.
    let on_time = |told: &[Told]| {
        let is_on_time = |of: &&Told| matches!(of, Told::Tick { late: None, .. });
        told.iter().filter(is_on_time).count()
    };
    let told = folder.performed_with(text, LONG, |told, lines, _| match on_time(told) {
        60 => folder.media.hums.store(HALF / 2, Ordering::Relaxed),
        120 => drop(lines.send(Ok(END.to_string()))),
        _ => {}
    });
    assert!(matches!(states(&told, "mic")[..], [State::Open(says)] if says == "Pult 2 44100"));
    let levels = told.iter().filter_map(|of| match of {
        Told::Heard { at, line, .. } => Some((*at, line.strip_prefix("mic level ")?)),
        _ => None,
    });
    let levels: Vec<(u64, f32)> = levels
        .map(|(at, level)| (at, level.parse().unwrap()))
        .collect();
    assert!(levels.windows(2).all(|two| two[1].0 == two[0].0 + 1));
    // As loud as it hums, and in the tick in which that changes something in between.
    assert_eq!([levels[0].1, levels.last().unwrap().1], [0.5, 0.25]);
    assert!(levels.windows(2).all(|two| two[1].1 <= two[0].1));
    let between = levels.iter().filter(|of| ![0.5, 0.25].contains(&of.1));
    assert!(between.count() <= 2, "{levels:?}");
    is_as_recorded(text, &told);
}

/// DEVICE-20: what a microphone hears goes through an island and comes out at an output, while `level` says how loud it is.
#[test]
fn an_island_hears_a_microphone() {
    let folder = Folder::new("through");
    folder.media.hums.store(HALF, Ordering::Relaxed);
    let text = "\
(AudioIn mic :channels 2)
(AudioOut boxen)
(defisland klang :tick 6000 :block 32 :in [(audio Stereo :from mic)] (output boxen audio))
(port mic level)";
    let told = folder.performed(text, 30);
    assert_eq!(values(&told).last(), Some(&"0.5"));
    let samples = folder.media.samples.lock().unwrap();
    let all: Vec<_> = samples.iter().flat_map(|of| &of.samples).collect();
    assert!(all.len() >= 6_000 / 2);
    assert!(all.iter().all(|of| **of == Some([0.5, -0.5])));
}

/// DEVICE-18: also what is hardly to be heard has a level, and the recording has it.
#[test]
fn a_microphone_hears_what_is_quiet() {
    let folder = Folder::new("quiet");
    folder.media.hums.store(5_000, Ordering::Relaxed);
    let text = "(AudioIn mic)\n(port mic level)";
    let told = folder.performed(text, 30);
    assert_ne!(values(&told).first(), values(&told).last());
    assert_eq!(useless(&told), 0, "{told:?}");
    is_as_recorded(text, &told);
}

/// DEVICE-54: what the microphone of the version before still heard is not for the new one. Where a line says that one
/// is gone that hears on, the command says once that its levels are of no use, and not in each tick.
#[test]
fn a_level_is_for_the_microphone_that_heard_it() {
    let folder = Folder::new("swapped");
    let text = "(AudioIn mic)\n(port mic level)";
    let told = folder.performed_with(text, 40, |told, _, changes| {
        if let (10, Some(Told::Tick { .. })) = (values(told).len(), told.last()) {
            let version = folder.version(&text.replace("mic", "ohr"));
            changes.send(version).unwrap();
        }
    });
    assert!(matches!(states(&told, "ohr")[..], [State::Open(_)]));
    assert_eq!(useless(&told), 0, "{told:?}");

    let told = folder.performed_with(text, 40, |told, lines, _| {
        if let (10, Some(Told::Tick { .. })) = (values(told).len(), told.last()) {
            lines.send(Ok("mic :gone".to_string())).unwrap();
        }
    });
    assert_eq!(useless(&told), 1, "{told:?}");
}

/// How often the command says that something that has come in is of no use.
fn useless(told: &[Told]) -> usize {
    let useless = |of: &&Told| matches!(of, Told::Missed { .. } | Told::Refused { .. });
    told.iter().filter(useless).count()
}

/// DEVICE-43, DEVICE-52: at a microphone that is gone it is as loud as before the first level.
#[test]
fn a_microphone_that_is_gone_is_silent() {
    let folder = Folder::new("silent");
    folder.media.hums.store(HALF, Ordering::Relaxed);
    let text = "(AudioIn mic)\n[(port mic level) (if (ok? mic) 1.0 0.0)]";
    let told = folder.performed_with(text, LONG, |told, lines, _| {
        let is_gone = told
            .iter()
            .any(|of| matches!(of, Told::Heard { line, .. } if line == "mic :gone"));
        match (values(told).len(), is_gone) {
            (30, false) => {
                folder.media.is_mute.store(true, Ordering::Relaxed);
                *folder.media.problem.lock().unwrap() = Some("pulled out".to_string());
            }
            (45, true) => drop(lines.send(Ok(END.to_string()))),
            _ => {}
        }
    });
    assert!(matches!(
        states(&told, "mic")[..],
        [State::Open(_), State::Gone(then), State::Gone(still)]
            if then == "pulled out" && still == "no such microphone"
    ));
    let untouched = rehearsed(&format!("{text}\n;; @ 0 mic :gone"), 1);
    assert_eq!(values(&told).last(), Some(&untouched[0].as_str()));
    is_as_recorded(text, &told);
}

/// What takes long to open holds up no tick.
#[test]
fn a_tick_waits_for_no_file() {
    let folder = Folder::new("late");
    folder.write("a.png", "Image 4 2");
    let text = "(Image x :file \"a.png\" :preload :on-use)\n(texture x)";
    let mut begun = None;
    folder.performed_with(text, 40, |told, _, _| {
        if let Some(Told::Tick { .. }) = told.last() {
            begun.get_or_insert_with(Instant::now);
            folder
                .media
                .holds
                .store(values(told).len() < 40, Ordering::Relaxed);
        }
    });
    assert!(begun.unwrap().elapsed() < Duration::from_secs(5));
}
