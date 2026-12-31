//! `fugator::together`: one show on several computers, here on one, over real sockets. What a program gives is not stated
//! here (AGENTS.md rule 30): a follower is held against its leader, tick for tick (ZS-10).

use std::io::{Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream, UdpSocket};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex};
use std::thread::{JoinHandle, sleep};
use std::time::{Duration, Instant};

use fugator::command::{
    Changed, END, LOSS, Performance, State, Told, Watches, in_short, perform_and_look,
};
use fugator::figure::{Corner, Figure, Joint, Lie, Motion, Part};
use fugator::files::Record;
use fugator::media::{
    Camera, Input, Instruments, Media, Microphone, Opened, Opening, Output, Sight, Speaker, Synth,
};
use fugator::medium::{Fit, Inside, Medium, Onto, Picture, Placed};
use fugator::named::Named;
use fugator::pen::{Drawn, Mouse};
use fugator::play::{Seen, begins_at};
use fugator::project::{File, Project, Shelved};
use fugator::refresh::Refresh;
use fugator::together::{Follower, Leader, Together};
use fugator::touch::Place;
use fugator::{Outcome, Program, Recording, Size, run};

/// For a test that waits for something: it does not wait for ever.
const LONG: Duration = Duration::from_secs(60);

/// Holds a state of each sort that a tick leaves to the next one, and takes something from outside.
const SHOW: &str = "(Control speed :default 0.5)
(Trigger go)
(let [n (+ (prev n 0) 1)
      p (+ (prev p 0.0) (* 0.01 (control speed)))
      hits (+ (prev hits 0) (if (fired? go) 1 0))]
  [(float n) p (sin (* 7.0 p)) (float hits)])";

/// The same, but for what it gives in the end.
const NEXT: &str = "(Control speed :default 0.5)
(Trigger go)
(let [n (+ (prev n 0) 1)
      p (+ (prev p 0.0) (* 0.01 (control speed)))
      hits (+ (prev hits 0) (if (fired? go) 1 0))]
  [(* -1.0 (float n)) p (float hits)])";

fn project(text: &str) -> Project {
    let file = File {
        name: "show.fuga".to_string(),
        text: text.to_string(),
    };
    Project::new(file, Vec::new()).unwrap()
}

/// A performance on a thread of its own, as another computer has it.
struct Runs {
    project: Project,
    says: Sender<Result<String, String>>,
    changes: Sender<Changed>,
    told: Arc<Mutex<Vec<(Instant, Told)>>>,
    /// Whether someone looks into the program, what the expressions give and cost, and whether that was seen.
    looks: Arc<AtomicBool>,
    seen: Arc<[AtomicBool; 2]>,
    /// How many milliseconds it takes this computer to show a tick.
    takes: Arc<AtomicU64>,
    /// How long that really took, for each tick: a computer that has much else to do comes back late.
    took: Arc<Mutex<Vec<Duration>>>,
    thread: JoinHandle<Result<(), String>>,
}

impl Runs {
    fn begin(project: Project, size: Size, how: (bool, Option<usize>)) -> Runs {
        Runs::begin_slowly(project, size, how, Duration::ZERO)
    }

    /// The same where showing the first tick takes so long.
    fn begin_slowly(
        project: Project,
        size: Size,
        (keeps_up, ticks): (bool, Option<usize>),
        mut first: Duration,
    ) -> Runs {
        let (says, lines) = channel();
        let (changes, changes_in) = channel();
        let told = Arc::new(Mutex::new(Vec::new()));
        let hears = Arc::clone(&told);
        let performs = project.clone();
        let (looks, seen) = (Arc::new(AtomicBool::new(false)), Arc::default());
        let (wants, sees) = (Arc::clone(&looks), Arc::<[AtomicBool; 2]>::clone(&seen));
        let takes = Arc::new(AtomicU64::new(0));
        let lasts = Arc::clone(&takes);
        let took = Arc::new(Mutex::new(Vec::new()));
        let lasted = Arc::clone(&took);
        let thread = std::thread::spawn(move || {
            let performance = Performance {
                size,
                ticks,
                lines: &lines,
                writes: true,
                confirm: false,
                changes: Some(&changes_in),
                keeps_up,
            };
            let mut hear = |of: Told| {
                if is_a_tick(&of) {
                    let lasts = Duration::from_millis(lasts.load(Ordering::Relaxed));
                    let begun = Instant::now();
                    sleep(lasts + std::mem::take(&mut first));
                    lasted.lock().unwrap().push(begun.elapsed());
                }
                hears.lock().unwrap().push((Instant::now(), of));
                Ok(())
            };
            let mut look = |of: Seen| {
                sees[0].fetch_or(!of.values.is_empty(), Ordering::Relaxed);
                sees[1].fetch_or(of.costs.is_some(), Ordering::Relaxed);
            };
            let watches = Watches {
                look: Some(&mut look),
                values: Some(&wants),
                costs: Some(&wants),
                rests: true,
                ..Watches::default()
            };
            perform_and_look(&performs, &performance, None, in_short, watches, &mut hear)
        });
        Runs {
            project,
            says,
            changes,
            told,
            looks,
            seen,
            takes,
            took,
            thread,
        }
    }

    fn leads(project: Project, leader: &Leader) -> Runs {
        Runs::leads_slowly(project, leader, Duration::ZERO)
    }

    fn leads_slowly(project: Project, leader: &Leader, first: Duration) -> Runs {
        let project = project.with_together(Some(Together::Leads(leader.clone())));
        Runs::begin_slowly(project, Size::Of(8, 4), (true, None), first)
    }

    /// Follows the leader at this port, with the files that lie in the folder of this project.
    fn follows(port: u16, here: &Project) -> Runs {
        Runs::follows_for(port, here, None)
    }

    /// The same where this one is to have so many ticks.
    fn follows_for(port: u16, here: &Project, ticks: Option<usize>) -> Runs {
        let begun = Instant::now();
        let goes_on = |_: Option<&str>| begun.elapsed() < LONG;
        let joined = Follower::of(&format!("127.0.0.1:{port}")).waits(here, goes_on);
        let (project, size) = joined.unwrap().expect("a leader");
        Runs::begin(project, size, (true, ticks))
    }

    fn say(&self, line: &str) {
        self.says.send(Ok(line.to_string())).unwrap();
    }

    fn turns_into(&self, text: &str) {
        let project = Ok(project(text));
        let confirm = false;
        self.changes
            .send(Changed::Version { project, confirm })
            .unwrap();
    }

    /// Waits until something was told of which this holds, so many times.
    fn waits_for(&self, many: usize, is_it: impl Fn(&Told) -> bool) {
        let begun = Instant::now();
        while self.all().iter().filter(|(_, of)| is_it(of)).count() < many {
            assert!(begun.elapsed() < LONG, "{:?}", self.others());
            sleep(Duration::from_millis(5));
        }
    }

    /// Waits for so many more ticks.
    fn goes_on(&self, ticks: usize) {
        self.waits_for(self.ticks().len() + ticks, is_a_tick);
    }

    fn all(&self) -> Vec<(Instant, Told)> {
        self.told.lock().unwrap().clone()
    }

    fn others(&self) -> Vec<Told> {
        let all = self.all().into_iter().map(|(_, of)| of);
        all.filter(|of| !is_a_tick(of)).collect()
    }

    /// What each tick has given, and when.
    fn ticks(&self) -> Vec<(Instant, Option<String>)> {
        let ticks = self.all().into_iter().filter_map(|(at, of)| match of {
            Told::Tick { shown, .. } => Some((at, shown.value)),
            _ => None,
        });
        ticks.collect()
    }

    fn values(&self) -> Vec<Option<String>> {
        self.ticks().into_iter().map(|(_, value)| value).collect()
    }

    fn has_told(&self, is_it: impl Fn(&Told) -> bool) -> bool {
        self.others().iter().any(is_it)
    }
}

fn is_a_tick(of: &Told) -> bool {
    matches!(of, Told::Tick { .. })
}

fn is_gone(of: &Told) -> bool {
    matches!(
        of,
        Told::Device {
            state: State::Gone(_),
            ..
        }
    )
}

fn is_swapped(of: &Told) -> bool {
    matches!(of, Told::Swapped { .. })
}

/// Which program performs from which tick on.
fn swaps(all: &[Told]) -> Vec<(usize, String)> {
    let swaps = all.iter().filter_map(|of| match of {
        Told::Swapped { from, project, .. } => Some((*from, project.text().to_string())),
        _ => None,
    });
    swaps.collect()
}

/// What has come in, with its tick.
fn taken(all: &[Told]) -> Vec<(u64, String)> {
    let taken = all.iter().filter_map(|of| match of {
        Told::Took { at, line, .. } | Told::Heard { at, line, .. } => Some((*at, line.clone())),
        _ => None,
    });
    taken.collect()
}

/// Ends the show at its leader, and holds against it what each of the others has computed, tick for tick to the bit.
fn end(leads: Runs, others: Vec<Runs>) {
    let _ = leads.says.send(Ok(END.to_string()));
    let begun = Instant::now();
    while !leads.thread.is_finished() || others.iter().any(|of| !of.thread.is_finished()) {
        let told: Vec<_> = others.iter().map(Runs::others).collect();
        assert!(begun.elapsed() < LONG, "it does not end: {told:?}");
        sleep(Duration::from_millis(5));
    }
    let (values, came) = (leads.values(), leads.others());
    // It has told of the findings right before it has begun, and shows no picture before its time, also none of the last ones.
    let all = leads.all();
    let begun = all.iter().find(|(_, of)| matches!(of, Told::Findings(_)));
    let begun = begun.expect("the findings").0;
    for (n, (at, _)) in leads.ticks().iter().enumerate() {
        let time = begins_at(2 * n as u64);
        assert!(
            *at >= begun + time,
            "tick {n} of {}: {:?}",
            values.len(),
            *at - begun
        );
    }
    leads.thread.join().unwrap().unwrap();
    for other in others {
        let own = other.values();
        // The leader says ahead when it ends, and goes on until then.
        assert_eq!(own.len(), values.len(), "{:?}", other.others());
        let differs = own
            .iter()
            .zip(&values)
            .position(|(own, there)| own != there);
        assert_eq!(differs, None, "{:?}", other.others());
        assert_eq!(swaps(&other.others()), swaps(&came));
        assert_eq!(taken(&other.others()), taken(&came));
        other.thread.join().unwrap().unwrap();
        // It ends with the show, and does not wait for the next one.
        assert!(!other.project.has_lost_the_leader());
    }
}

fn a_free_port() -> u16 {
    let own = UdpSocket::bind("127.0.0.1:0").unwrap();
    own.local_addr().unwrap().port()
}

/// `/a` with one Float.
fn an_osc_message(value: f32) -> Vec<u8> {
    [&b"/a\0\0,f\0\0"[..], &value.to_be_bytes()].concat()
}

fn leader() -> Leader {
    Leader::at(0).unwrap()
}

/// A folder that goes with its test.
struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Folder {
        let name = format!("fugator-{}-together-{name}", std::process::id());
        let folder = std::env::temp_dir().join(name);
        std::fs::create_dir(&folder).unwrap();
        Folder(folder)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// A figure of so many joints with a motion, a triangle and a picture of this grey.
fn figure(joints: usize, grey: f32) -> Figure {
    let lie = |k: usize| Lie {
        pos: [0.1 * k as f32, -0.0, 1.0e-9],
        rot: [0.6, 0.0, -0.8, 0.0],
        scale: 1.0 / 3.0,
    };
    let joint = |k: usize| Joint {
        name: format!("of {k}"),
        parent: k as i32 - 1,
        rest: lie(k),
    };
    let corner = |k: u8| Corner {
        pos: [f32::from(k % 2), f32::from(k / 2), 0.0],
        normal: [0.0, 0.0, 1.0],
        uv: [0.0; 2],
        joints: [0; 4],
        weights: [1.0, 0.0, 0.0, 0.0],
    };
    let onto = Onto {
        size: [2, 2],
        fit: Fit::Contain,
    };
    Figure {
        joints: (0..joints).map(joint).collect(),
        motions: vec![Motion {
            name: "goes".to_string(),
            postures: 2,
            poses: (0..2 * joints).map(lie).collect(),
        }],
        parts: vec![Part {
            corners: (0..3).map(corner).collect(),
            bind: (0..joints).map(lie).collect(),
            color: [0.1, 0.2, 0.3, 1.0],
            image: 0,
        }],
        images: vec![Arc::new(Placed::of(&Grey(grey), onto, 1))],
    }
}

/// Reads files with one number: a picture of that grey; and with two: a figure of so many joints, with a picture of that
/// grey. It waits as long as that is held up.
#[derive(Debug, Default)]
struct Greys {
    is_held_up: Arc<AtomicBool>,
}

#[derive(Debug)]
struct Grey(f32);

impl Picture for Grey {
    fn size(&self) -> [u32; 2] {
        [2, 2]
    }

    fn row(&self, _: u32, texels: &mut [[f32; 4]]) {
        texels.fill([self.0, self.0, self.0, 1.0]);
    }
}

impl Inside for Grey {
    fn stands(&self, number: usize, _: Onto, _: u64) -> Option<usize> {
        Some(number)
    }

    fn placed(&self, _: usize, onto: Onto) -> Option<Arc<Placed>> {
        Some(Arc::new(Placed::of(self, onto, 1)))
    }
}

impl Media for Greys {
    fn about(&self) -> &'static str {
        "files with one number"
    }

    fn opens(&self, of: &Opening<'_>) -> Result<Opened, String> {
        while self.is_held_up.load(Ordering::Relaxed) {
            sleep(Duration::from_millis(5));
        }
        let mut text = String::new();
        let read = of
            .lies
            .opens(None)
            .and_then(|mut file| file.read_to_string(&mut text));
        read.map_err(|e| e.to_string())?;
        if of.kind == "Model" {
            let (joints, grey) = text.split_once(' ').ok_or("it is no figure")?;
            let [joints, grey] = [joints, grey].map(|of| of.trim().parse().unwrap());
            return Ok(Opened {
                medium: Medium::figure(Arc::new(figure(joints as usize, grey))),
                unreadable: Vec::new(),
            });
        }
        let grey = text
            .trim()
            .parse()
            .map_err(|_| "it is no number".to_string())?;
        Ok(Opened {
            medium: Medium::image([2, 2], Arc::new(Grey(grey))),
            unreadable: Vec::new(),
        })
    }

    fn speaks(&self, _: &Output<'_>) -> Result<Box<dyn Speaker>, String> {
        Err("nothing sounds here".to_string())
    }

    fn listens(&self, _: &Input<'_>) -> Result<Box<dyn Microphone>, String> {
        Err("nothing is heard here".to_string())
    }

    fn looks(&self, _: &Sight<'_>) -> Result<Box<dyn Camera>, String> {
        Err("nothing is seen here".to_string())
    }

    fn is_played_on(&self, _: Option<&Named>) -> Result<Box<dyn Instruments>, String> {
        Err("nothing is played here".to_string())
    }

    fn plays_on(&self, _: &Named) -> Result<Box<dyn Synth>, String> {
        Err("nothing plays here".to_string())
    }
}

/// Hands everything on to a port, as a network does, until it is cut. While it is silent nothing goes on, and nobody is
/// told: as if a cable were pulled out.
struct Network {
    port: u16,
    is_silent: Arc<AtomicBool>,
    is_cut: Arc<AtomicBool>,
    /// So many more connections it takes.
    takes: Arc<AtomicUsize>,
    streams: Arc<Mutex<Vec<TcpStream>>>,
}

impl Network {
    fn to(port: u16) -> Network {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let network = Network {
            port: listener.local_addr().unwrap().port(),
            is_silent: Arc::default(),
            is_cut: Arc::default(),
            takes: Arc::new(AtomicUsize::new(usize::MAX)),
            streams: Arc::default(),
        };
        let takes = Arc::clone(&network.takes);
        let (is_cut, streams) = (Arc::clone(&network.is_cut), Arc::clone(&network.streams));
        let is_silent = Arc::clone(&network.is_silent);
        std::thread::spawn(move || {
            for one in listener.incoming().map_while(Result::ok) {
                let takes_one = |left: usize| left.checked_sub(1);
                let relaxed = Ordering::Relaxed;
                if is_cut.load(relaxed) || takes.try_update(relaxed, relaxed, takes_one).is_err() {
                    continue;
                }
                let Ok(other) = TcpStream::connect(("127.0.0.1", port)) else {
                    continue;
                };
                for (from, to) in [(&one, &other), (&other, &one)] {
                    let (mut from, mut to) = (from.try_clone().unwrap(), to.try_clone().unwrap());
                    let is_silent = Arc::clone(&is_silent);
                    std::thread::spawn(move || {
                        let mut bytes = [0; 1 << 12];
                        while let Ok(many @ 1..) = from.read(&mut bytes) {
                            while is_silent.load(Ordering::Relaxed) {
                                sleep(Duration::from_millis(5));
                            }
                            if to.write_all(&bytes[..many]).is_err() {
                                break;
                            }
                        }
                        let _ = to.shutdown(Shutdown::Both);
                    });
                }
                streams.lock().unwrap().extend([one, other]);
            }
        });
        network
    }

    fn is_cut(&self, is_cut: bool) {
        self.is_cut.store(is_cut, Ordering::Relaxed);
        if is_cut {
            for stream in self.streams.lock().unwrap().drain(..) {
                let _ = stream.shutdown(Shutdown::Both);
            }
        }
    }
}

/// A Control and a trigger at the leader and at a follower, one that comes late, and another version of the program.
#[test]
fn all_compute_the_same_show() {
    let leader = leader();
    let leads = Runs::leads(project(SHOW), &leader);
    let first = Runs::follows(leader.port(), &Project::empty());
    first.goes_on(10);
    leads.say("speed 1.7");
    leads.goes_on(10);
    leads.say("go");
    // What one says at a follower holds for all.
    first.say("speed 0.3");
    first.waits_for(3, |of| matches!(of, Told::Took { .. }));
    let late = Runs::follows(leader.port(), &Project::empty());
    leads.goes_on(10);
    leads.turns_into(NEXT);
    leads.waits_for(1, is_swapped);
    leads.say("go");
    leads.goes_on(20);
    let latest = Runs::follows(leader.port(), &Project::empty());
    leads.turns_into(SHOW);
    leads.waits_for(2, is_swapped);
    leads.goes_on(20);
    latest.waits_for(2, is_swapped);
    assert_eq!(leader.followers(), 3);
    end(leads, vec![first, late, latest]);
}

/// SRC-05, SRC-30: what the mouse draws at the leader comes to each computer, with the same curves, also to one that is
/// there only later. What it does at a follower nobody hears.
#[test]
fn all_get_what_the_mouse_draws() {
    let text = "(Pen stift)
        (let [here (for-each [e (port stift pen)] (match e ((Committed s) s)))
              all  (append (prev all (list PenStroke)) here)]
          [(float (count all)) (float (count (distinct (for-each [s all] s.id))))
           (fold 0.0 all (fn [n s] (fold n (points s.curve) (fn [n p] (+ n p.pos.x p.pressure)))))])";
    let (leader, mouse, other) = (leader(), Mouse::default(), Mouse::default());
    let leads = project(text).with_mouse(Some(mouse.clone()));
    let leads = Runs::leads(leads, &leader);
    let here = Project::empty().with_mouse(Some(other.clone()));
    let first = Runs::follows(leader.port(), &here);
    first.goes_on(5);
    let place = |x: f64| Place {
        at: [x, 2.0],
        size: [8, 4],
    };
    let draws = || {
        assert!(mouse.draws(Drawn::Down(place(1.0))));
        for k in 2..7 {
            leads.goes_on(5);
            mouse.draws(Drawn::Moves(place(f64::from(k))));
        }
        mouse.draws(Drawn::Up);
        leads.goes_on(5);
    };
    draws();
    assert!(!other.draws(Drawn::Down(place(1.0))));
    let late = Runs::follows(leader.port(), &Project::empty());
    draws();
    first.goes_on(5);
    let values = leads.values();
    let last = values.last().unwrap().as_deref().unwrap();
    assert!(!last.starts_with("[0.0"), "nothing came: {last}");
    end(leads, vec![first, late]);
}

/// CUE-49: Panic puts out the pictures at each computer, wherever it was pressed, also at one that comes later.
#[test]
fn panic_puts_out_the_pictures_everywhere() {
    let leader = leader();
    let leads = Runs::leads(project(SHOW), &leader);
    let first = Runs::follows(leader.port(), &Project::empty());
    first.goes_on(5);
    first.say("(Panic)");
    let is_off = |of: &Told| matches!(of, Told::PutOut { is_dark: true });
    let is_back = |of: &Told| matches!(of, Told::PutOut { is_dark: false });
    for of in [&leads, &first] {
        of.waits_for(1, is_off);
    }
    let late = Runs::follows(leader.port(), &Project::empty());
    late.waits_for(1, is_off);
    leads.say("(Panic)");
    for of in [&leads, &first, &late] {
        of.waits_for(1, is_back);
    }
    end(leads, vec![first, late]);
}

/// Whoever looks into the program sees what its expressions give and cost at each computer, and changes nothing with it.
#[test]
fn each_computer_shows_what_the_expressions_give_and_cost() {
    let leader = leader();
    let leads = Runs::leads(project(SHOW), &leader);
    let follows = Runs::follows(leader.port(), &Project::empty());
    follows.goes_on(5);
    for of in [&leads, &follows] {
        of.looks.store(true, Ordering::Relaxed);
        let begun = Instant::now();
        while !of.seen.iter().all(|of| of.load(Ordering::Relaxed)) {
            assert!(begun.elapsed() < LONG, "{:?}", of.seen);
            sleep(Duration::from_millis(5));
        }
    }
    end(leads, vec![follows]);
}

/// A module that every program finds, as one that comes with Fugator, lies at the leader and goes over the network, too.
#[test]
fn a_follower_gets_the_modules_from_everywhere() {
    let file = |name: &str, text: &str| File {
        name: name.to_string(),
        text: text.to_string(),
    };
    let shelved = |name: &str, text: &str| Shelved {
        file: file(name, text),
        problem: None,
    };
    let of = |text: &str| {
        let shelf = vec![
            shelved(
                "nodes/unread.fuga",
                "(module unread)\n(defop three [(x Int)] -> Int (* 3 x))",
            ),
            shelved(
                "nodes/more.fuga",
                "(module more)\n(defop twice [(x Int)] -> Int (* 2 x))",
            ),
        ];
        Project::with_shelves(file("show.fuga", text), Vec::new(), vec![shelf])
            .unwrap()
            .performing()
    };
    let leader = leader();
    let leads = Runs::leads(
        of("(use more)\n(let [n (+ (prev n 0) 1)] (twice n))"),
        &leader,
    );
    let follows = Runs::follows(leader.port(), &Project::empty());
    follows.goes_on(5);
    let project = Ok(of("(use more unread)\n(+ (three 5) (twice 4))"));
    let confirm = true;
    let version = Changed::Version { project, confirm };
    leads.changes.send(version).unwrap();
    leads.waits_for(1, is_swapped);
    follows.waits_for(1, is_swapped);
    end(leads, vec![follows]);
}

/// Where the leader is to have so many ticks, the others have as many, also where all leave out some, and nobody waits for
/// an end that is not said. One that is to have fewer has those.
#[test]
fn all_have_as_many_ticks_as_the_leader_wants() {
    for (ticks, millis) in [(91, 0), (30, 60)] {
        let leader = leader();
        let project = project(SHOW).with_together(Some(Together::Leads(leader.clone())));
        let leads = Runs::begin(project, Size::Of(8, 4), (true, Some(ticks)));
        leads.takes.store(millis, Ordering::Relaxed);
        let follows = Runs::follows(leader.port(), &Project::empty());
        let short = Runs::follows_for(leader.port(), &Project::empty(), Some(20));
        let begun = Instant::now();
        while [&leads, &follows, &short]
            .iter()
            .any(|of| !of.thread.is_finished())
        {
            assert!(begun.elapsed() < LONG, "{ticks}: {:?}", follows.others());
            sleep(Duration::from_millis(5));
        }
        assert_eq!(leads.values().len(), ticks);
        assert_eq!(short.values(), leads.values()[..20]);
        end(leads, vec![follows]);
    }
}

/// The ticks of all begin at the same time.
#[test]
fn all_show_it_at_the_same_time() {
    let leader = leader();
    let leads = Runs::leads(project(SHOW), &leader);
    leads.goes_on(60);
    let follows = Runs::follows(leader.port(), &Project::empty());
    follows.goes_on(240);
    let (mut from, begun) = (120, Instant::now());
    // Where the computer has so much else to do that most ticks are late, here or there, that says nothing of the clock. One
    // that goes wrong is so in the next ticks, too.
    loop {
        let (there, here) = (leads.ticks(), follows.ticks());
        let mut apart: Vec<Duration> = there
            .iter()
            .zip(&here)
            .skip(from)
            .map(|((a, _), (b, _))| {
                a.saturating_duration_since(*b)
                    .max(b.saturating_duration_since(*a))
            })
            .collect();
        from += apart.len();
        apart.sort();
        // The best ones are less than a tick of `show` apart.
        let (best, middle) = (apart[apart.len() / 10], apart[apart.len() / 2]);
        if best < Duration::from_millis(8) && middle < Duration::from_millis(100) {
            break;
        }
        assert!(begun.elapsed() < LONG, "{best:?} {middle:?}");
        for of in [&leads, &follows] {
            of.waits_for(from + 120, is_a_tick);
        }
    }
    end(leads, vec![follows]);
}

/// The recording of what this computer has performed gives the same ticks (ZS-10).
fn is_as_recorded(leads: &Runs) {
    let folder = Folder::new("record");
    let file = folder.0.join("show.fuga");
    let mut record = Record::of(&leads.project, &file).unwrap();
    let mut values = Vec::new();
    for (_, of) in leads.all() {
        record.hear(&of).unwrap();
        if let Told::Tick { shown, .. } = of {
            values.push(shown.value);
        }
    }
    let text = std::fs::read_to_string(&file).unwrap();
    let ticks = Recording::of_block(&text, values.len());
    let program = Program {
        text: &text,
        size: Size::Of(8, 4),
    };
    let Outcome::Values { ticks, .. } = run(&program, &ticks) else {
        panic!("{text}");
    };
    let again = ticks.iter().map(|of| of.value.as_ref().map(in_short));
    assert_eq!(again.collect::<Vec<_>>(), values, "{text}");
}

fn has_stood_still(of: &Told) -> bool {
    matches!(of, Told::Heard { line, .. } if line.contains(":stands"))
}

/// LAG-02, LAG-08, LAG-27, ZS-10: where the leader does not keep up, all of them leave out the same ticks, also where a
/// follower is slower than it, with what comes in meanwhile. So the show does not get later and later.
#[test]
fn all_leave_out_the_same_ticks() {
    let (leads, others) = is_slow(&[]);
    is_as_recorded(&leads);
    end(leads, others);
}

/// The same over changes of the program: nobody leaves out the tick with which one comes.
#[test]
fn all_leave_out_the_same_ticks_over_a_change() {
    let (leads, others) = is_slow(&[NEXT, SHOW, NEXT]);
    end(leads, others);
}

/// SWAP-05, LAG-27, ZS-10: a version comes only once all go on again, and none stands still any more once it is known when it
/// does: so the recording has a place for both. It has none for what someone moves between versions.
#[test]
fn a_version_comes_once_all_go_on() {
    let version = |k: usize| {
        format!(
            "(defisland w :tick 120 :out [(m Int :init 0)] (let [m (+ (prev m 0) 1)] (send m -> m)))
(let [n (+ (prev n 0) 1)] [(float n) (float (port w m)) (seconds now) {k}.0])"
        )
    };
    let leader = leader();
    let leads = Runs::leads(project(&version(0)), &leader);
    let follows = Runs::follows(leader.port(), &Project::empty());
    follows.goes_on(10);
    leads.takes.store(60, Ordering::Relaxed);
    leads.waits_for(1, has_stood_still);
    for k in 1..6 {
        leads.turns_into(&version(k));
        leads.waits_for(k, is_swapped);
        leads.goes_on(4 + k);
    }
    follows.waits_for(5, is_swapped);
    is_as_recorded(&leads);
    for of in [&leads, &follows] {
        let mut ticks = 0;
        for (_, of) in of.all() {
            match of {
                Told::Tick { .. } => ticks += 1,
                Told::Swapped { from, .. } => assert!(ticks > 1, "{from}"),
                of if has_stood_still(&of) => ticks = 0,
                _ => (),
            }
        }
    }
    end(leads, vec![follows]);
}

/// What still comes of a device counts for no version that opens it anew, however long all have stood still meanwhile.
#[test]
fn nothing_is_left_of_a_device_where_all_stand_still() {
    let ports = [(); 5].map(|()| a_free_port());
    let version = |k: usize| {
        let port = ports[k];
        format!("(OscIn s :port {port} :out [(a Float :init 0.0)])\n[{k}.0 (port s a)]")
    };
    // To the port of each version goes a number of its own, also when the next one comes.
    let to = Arc::new(AtomicU64::new(0));
    let (now, is_over) = (Arc::clone(&to), Arc::new(AtomicBool::new(false)));
    let ends = Arc::clone(&is_over);
    let sends = std::thread::spawn(move || {
        let out = UdpSocket::bind("127.0.0.1:0").unwrap();
        while !ends.load(Ordering::Relaxed) {
            let k = now.load(Ordering::Relaxed);
            let _ = out.send_to(
                &an_osc_message(k as f32 + 0.5),
                ("127.0.0.1", ports[k as usize]),
            );
            sleep(Duration::from_millis(2));
        }
    });
    let is_of = |k: usize| {
        let number = format!("s a {k}.5");
        move |of: &Told| matches!(of, Told::Heard { line, .. } if *line == number)
    };
    let leader = leader();
    let leads = Runs::leads(project(&version(0)), &leader);
    let follows = Runs::follows(leader.port(), &Project::empty());
    follows.goes_on(10);
    leads.takes.store(60, Ordering::Relaxed);
    leads.waits_for(1, has_stood_still);
    for k in 1..ports.len() {
        leads.waits_for(1, is_of(k - 1));
        leads.goes_on(4 + k);
        leads.turns_into(&version(k));
        leads.waits_for(k, is_swapped);
        leads.goes_on(8);
        to.store(k as u64, Ordering::Relaxed);
    }
    is_over.store(true, Ordering::Relaxed);
    sends.join().unwrap();
    let mut performs = 0;
    for of in leads.others() {
        if is_swapped(&of) {
            performs += 1;
        }
        let is_of_before = (0..performs).any(|k| is_of(k)(&of));
        assert!(!is_of_before, "{performs}: {of:?}");
    }
    end(leads, vec![follows]);
}

/// A version that is the first to read the wall clock finds it set with its first tick, also where all stand still.
#[test]
fn the_wall_clock_is_set_where_all_stand_still() {
    let clock =
        "(let [n (+ (prev n 0) 1) t wall-clock] [n t.time.hour t.time.minute t.time.second])";
    // What the wall clock is does not come to one that means something of its own by the name.
    let none = "(Control wall-clock :default 0.5)\n(let [n (+ (prev n 0) 1)] [n 0 0 0])";
    let leader = leader();
    let leads = Runs::leads(project(none), &leader);
    let follows = Runs::follows(leader.port(), &Project::empty());
    follows.goes_on(10);
    leads.takes.store(60, Ordering::Relaxed);
    leads.waits_for(1, has_stood_still);
    for (k, text) in (1..=8).zip([clock, none].into_iter().cycle()) {
        leads.turns_into(text);
        leads.waits_for(k, is_swapped);
        leads.goes_on(3 + k);
    }
    follows.waits_for(8, is_swapped);
    for of in [&leads, &follows] {
        let all: Vec<Told> = of.all().into_iter().map(|(_, of)| of).collect();
        let is_set =
            |of: &Told| matches!(of, Told::Heard { line, .. } if line.starts_with("wall-clock "));
        let versions = all.split(is_swapped).skip(1).step_by(2);
        for (k, of) in versions.enumerate() {
            let first = of.iter().position(is_a_tick).unwrap();
            assert!(of[..first].iter().any(is_set), "{k}: {:?}", &of[..first]);
        }
    }
    end(leads, vec![follows]);
}

/// A performance that leaves nothing out does so with others, too.
#[test]
fn one_that_leaves_nothing_out_stands_never_still() {
    let leader = leader();
    let together = Some(Together::Leads(leader.clone()));
    let leads = project(SHOW).with_together(together);
    let leads = Runs::begin(leads, Size::Of(8, 4), (false, None));
    let follows = Runs::follows(leader.port(), &Project::empty());
    follows.goes_on(10);
    leads.takes.store(60, Ordering::Relaxed);
    leads.goes_on(20);
    assert!(!leads.has_told(has_stood_still));
    leads.takes.store(0, Ordering::Relaxed);
    end(leads, vec![follows]);
}

/// A show whose leader needs longer for its pictures than it has, with two others, one of them slower still; while these
/// versions come, one after the other.
fn is_slow(versions: &[&str]) -> (Runs, Vec<Runs>) {
    let leader = leader();
    let leads = Runs::leads(project(SHOW), &leader);
    let others = [0, 1].map(|_| Runs::follows(leader.port(), &Project::empty()));
    let takes = |of: &Runs, millis: u64| of.takes.store(millis, Ordering::Relaxed);
    others[0].goes_on(10);
    takes(&leads, 60);
    takes(&others[1], 80);
    leads.waits_for(1, has_stood_still);
    for k in 0..3 {
        leads.say(&format!("speed 0.{k}"));
        if let Some(text) = versions.get(k) {
            leads.turns_into(text);
            leads.waits_for(k + 1, is_swapped);
        }
        leads.say("go");
        leads.goes_on(8);
    }
    let all = leads.all().into_iter().rev();
    let late = all.filter_map(|(_, of)| match of {
        Told::Tick { late, .. } => Some(late.unwrap_or_default()),
        _ => None,
    });
    // Without that it would be so by more than a second by now.
    let late = late.take(8).min().unwrap();
    assert!(late < Duration::from_millis(800), "{late:?}");
    // From now on only one picture takes long now and then.
    for of in [&leads, &others[1]] {
        takes(of, 0);
        of.goes_on(20);
    }
    for _ in 0..3 {
        takes(&leads, 150);
        leads.goes_on(1);
        takes(&leads, 0);
        leads.goes_on(20);
    }
    (leads, others.into())
}

/// LAG-02: a leader that keeps up leaves no picture out, also where one takes most of its time and others compute beside it.
#[test]
fn a_leader_that_keeps_up_shows_every_picture() {
    let text = "(Venue F (Output w :display 1))
(output w (generate (pixels 1 1) (fn [p] (rgb 0.0 0.0 0.0))))
(defisland s :tick 4800 :block 51 :out [(m Int :init 0)] (let [m (+ (prev m 0) 1)] (send m -> m)))
[(float (port s m)) (seconds now)]";
    let here = Refresh::default();
    here.is(Some(24_000), Vec::new());
    let leader = leader();
    let leads = Runs::leads(project(text).with_refresh(Some(here)), &leader);
    leads.takes.store(34, Ordering::Relaxed);
    leads.goes_on(150);
    let times = seconds_of(&leads);
    let took = leads.took.lock().unwrap().clone();
    // One may be missing behind pictures that took longer than they were to: then the leader does not keep up.
    let in_time = Duration::from_millis(36);
    let is_left_out = |(k, [a, b]): (usize, &[f64; 2])| {
        let before = &took[k.saturating_sub(1)..=k];
        (b - a) * 24.0 > 1.5 && before.iter().all(|took| *took < in_time)
    };
    let all: Vec<bool> = times.array_windows().enumerate().map(is_left_out).collect();
    // A computer that has much else to do does leave one out now and then, but not every fifth or so.
    let most = all
        .split(|is_left_out| *is_left_out)
        .map(<[bool]>::len)
        .max();
    assert!(most > Some(30), "{most:?}: {times:?} {took:?}");
    end(leads, vec![]);
}

/// When the ticks of a performance have begun, where that is the last thing that each gives.
fn seconds_of(of: &Runs) -> Vec<f64> {
    let ticks = of.ticks().into_iter().map(|(_, value)| {
        let value = value.unwrap();
        let time = value.trim_end_matches(']').split('|').next_back();
        time.unwrap().parse().expect(&value)
    });
    ticks.collect()
}

/// LAG-21, LAG-28, ZS-10: `main` has as many ticks a second everywhere as the screen of the leader shows pictures.
#[test]
fn all_go_by_the_screen_of_the_leader() {
    let text = "(Venue F (Output w :display 1))
(output w (generate (pixels 1 1) (fn [p] (rgb 0.0 0.0 0.0))))
(let [n (+ (prev n 0) 1)] [(float n) (seconds now)])";
    let [here, there] = [Refresh::default(), Refresh::default()];
    here.is(Some(48_000), Vec::new());
    there.is(Some(75_000), Vec::new());
    let leader = leader();
    let leads = project(text).with_refresh(Some(here.clone()));
    let leads = leads.with_together(Some(Together::Leads(leader.clone())));
    // It leaves nothing out, also where the computer has much else to do.
    let leads = Runs::begin(leads, Size::Of(8, 4), (false, None));
    let its_own = Project::empty().with_refresh(Some(there));
    let follows = Runs::follows(leader.port(), &its_own);
    let shows = |of: &Told| matches!(of, Told::Heard { line, .. } if line.contains(":shows"));
    follows.goes_on(20);
    here.is(Some(24_000), Vec::new());
    for of in [&leads, &follows] {
        of.waits_for(2, shows);
        of.goes_on(10);
        let ticks = seconds_of(of);
        let lasts = ticks.array_windows().map(|[a, b]| b - a);
        let lasts: Vec<f64> = lasts.collect();
        for (rate, lasts) in [(48.0, &lasts[..10]), (24.0, &lasts[lasts.len() - 5..])] {
            let is_right = |of: &f64| (of * rate - 1.0).abs() < 0.01;
            assert!(lasts.iter().all(is_right), "{rate}: {lasts:?}");
        }
    }
    is_as_recorded(&leads);
    end(leads, vec![follows]);
}

/// A follower that loses the network waits, and goes on where it was once that is there again.
#[test]
fn a_connection_can_break() {
    let leader = leader();
    let network = Network::to(leader.port());
    let leads = Runs::leads(project(SHOW), &leader);
    let follows = Runs::follows(network.port, &Project::empty());
    follows.goes_on(10);
    network.is_cut(true);
    leads.say("speed 2.5");
    leads.turns_into(NEXT);
    leads.waits_for(1, is_swapped);
    follows.waits_for(1, is_gone);
    network.is_cut(false);
    follows.waits_for(1, |of| {
        matches!(
            of,
            Told::Device {
                state: State::Open(_),
                ..
            }
        )
    });
    follows.waits_for(1, is_swapped);
    // The leader knows again what this one has.
    leads.turns_into(SHOW);
    leads.waits_for(2, is_swapped);
    follows.waits_for(2, is_swapped);
    end(leads, vec![follows]);
}

/// One that has the program, but not what time the show has, says that nothing comes, and begins once it has that.
#[test]
fn a_follower_without_the_time_says_so() {
    let leader = leader();
    let network = Network::to(leader.port());
    // The show comes with the first connection, its time with the second one.
    network.takes.store(1, Ordering::Relaxed);
    let leads = Runs::leads(project(SHOW), &leader);
    // Else the leader could refuse the one connection.
    leads.goes_on(1);
    let follows = Runs::follows(network.port, &Project::empty());
    let is_open = |of: &Told| {
        matches!(
            of,
            Told::Device {
                state: State::Open(_),
                ..
            }
        )
    };
    follows.waits_for(1, is_gone);
    assert!(follows.ticks().is_empty() && !follows.has_told(is_open));
    network.takes.store(usize::MAX, Ordering::Relaxed);
    follows.waits_for(1, is_open);
    follows.goes_on(10);
    end(leads, vec![follows]);
}

/// A leader that only takes long for its first tick is there.
#[test]
fn a_leader_can_begin_late() {
    let leader = leader();
    let leads = Runs::leads_slowly(project(SHOW), &leader, Duration::from_secs(3));
    let follows = Runs::follows(leader.port(), &Project::empty());
    follows.goes_on(10);
    assert!(!follows.has_told(is_gone));
    end(leads, vec![follows]);
}

/// The leader does not wait for a follower that is gone without a word, and has it again once it is there.
#[test]
fn a_connection_can_fall_silent() {
    let leader = leader();
    let network = Network::to(leader.port());
    let leads = Runs::leads(project(SHOW), &leader);
    let follows = Runs::follows(network.port, &Project::empty());
    follows.goes_on(10);
    assert_eq!(leader.followers(), 1);
    network.is_silent.store(true, Ordering::Relaxed);
    let begun = Instant::now();
    while leader.followers() > 0 {
        assert!(begun.elapsed() < LONG);
        sleep(Duration::from_millis(5));
    }
    leads.turns_into(NEXT);
    leads.waits_for(1, is_swapped);
    network.is_silent.store(false, Ordering::Relaxed);
    follows.waits_for(1, is_swapped);
    end(leads, vec![follows]);
}

/// One that comes late finds the version that performs, also behind many that nobody could perform.
#[test]
fn a_late_one_passes_over_wrong_versions() {
    let leader = leader();
    let leads = Runs::leads(project(SHOW), &leader);
    // To read one of them takes longer than some ticks.
    let more: Vec<String> = (0..500).map(|k| format!("(def a{k} {k})")).collect();
    let wrong = format!("{}\n{SHOW}\nnowhere", more.join("\n"));
    let is_wrong = |of: &Told| matches!(of, Told::Kept { .. });
    for so_many in 1..=8 {
        leads.turns_into(&wrong);
        leads.waits_for(so_many, is_wrong);
    }
    leads.turns_into(NEXT);
    leads.waits_for(1, is_swapped);
    let late = Runs::follows(leader.port(), &Project::empty());
    late.waits_for(1, is_swapped);
    leads.turns_into(SHOW);
    late.waits_for(2, is_swapped);
    end(leads, vec![late]);
}

/// A version that would lose something, or that has an error, takes the place of none.
#[test]
fn all_stay_with_the_same_version() {
    let leader = leader();
    let leads = Runs::leads(project(SHOW), &leader);
    let follows = Runs::follows(leader.port(), &Project::empty());
    follows.goes_on(5);
    leads.turns_into("(");
    let is_kept = |of: &Told| matches!(of, Told::Kept { .. });
    leads.waits_for(1, is_kept);
    leads.turns_into("7");
    leads.waits_for(2, is_kept);
    follows.waits_for(2, is_kept);
    leads.turns_into(NEXT);
    leads.waits_for(1, is_swapped);
    assert!(follows.has_told(|of| matches!(of, Told::Kept { reason, .. } if reason.says == LOSS)));
    end(leads, vec![follows]);
}

/// The wall clock is that of the leader, and a version that is the first to read it finds it set.
#[test]
fn all_read_one_wall_clock() {
    let clock =
        "(let [n (+ (prev n 0) 1) t wall-clock] [n t.time.hour t.time.minute t.time.second])";
    let is_set =
        |of: &Told| matches!(of, Told::Heard { line, .. } if line.starts_with("wall-clock "));
    let leader = leader();
    let leads = Runs::leads(project(clock), &leader);
    let follows = Runs::follows(leader.port(), &Project::empty());
    follows.goes_on(20);
    assert!(follows.has_told(is_set));
    end(leads, vec![follows]);

    let leads = Runs::leads(project("(let [n (+ (prev n 0) 1)] [n 0 0 0])"), &leader);
    let follows = Runs::follows(leader.port(), &Project::empty());
    follows.goes_on(5);
    leads.turns_into(clock);
    leads.waits_for(1, is_swapped);
    leads.goes_on(20);
    follows.waits_for(1, is_swapped);
    let all = follows.others();
    let set = all.iter().position(is_set);
    assert!(set.is_some(), "{all:?}");
    end(leads, vec![follows]);
}

/// What the program has left the last time, and what stands in its files, lies at the leader alone (STORE-20, STORE-24).
#[test]
fn a_follower_has_what_lies_at_the_leader() {
    let folder = Folder::new("left");
    std::fs::write(folder.0.join("a.json"), "[3, 5]").unwrap();
    let text = "(File x :file \"a.json\" :type (List Int) :else [] :watch true)
(Stored s :type Int :else 0)
(defisland a :tick 60 :resume true :out [(o Int :init 0)]
  (let [n (+ (prev n 0) 1)] (send n -> o) (Save s (+ (stored s) 1))))
[(count (file x)) (stored s) (port a o)]";
    let there = project(text).in_folder(&folder.0);
    let leader = leader();
    for run in 0..2 {
        let leads = Runs::leads(there.clone(), &leader);
        let follows = Runs::follows(leader.port(), &Project::empty());
        follows.goes_on(20);
        std::fs::write(folder.0.join("a.json"), format!("[7, {run}]")).unwrap();
        let is_read = |of: &Told| matches!(of, Told::Heard { line, .. } if line.contains('7'));
        leads.waits_for(1, is_read);
        follows.waits_for(1, is_read);
        let is_resumed = |of: &Told| matches!(of, Told::Resumed { .. });
        for of in [&leads, &follows] {
            assert_eq!(of.has_told(is_resumed), run == 1, "{:?}", of.others());
        }
        end(leads, vec![follows]);
    }
}

/// The pictures come from the files of each computer itself, also those that the next version reads under the same name; where
/// one is missing, the show goes on in the same way without it.
#[test]
fn each_reads_its_own_pictures() {
    let of = |name: &str| {
        let folder = Folder::new(name);
        std::fs::write(folder.0.join("a"), "0.25").unwrap();
        std::fs::write(folder.0.join("b"), "0.75").unwrap();
        folder
    };
    let (there, here, empty) = (of("there"), of("here"), Folder::new("empty"));
    let text = |file: &str| {
        format!(
            "(Image x :file \"{file}\")
(let [n (+ (prev n 0) 1) t (texture x)]
  (generate (pixels 2 2) (fn [p] (let [c (sample t p.uv)] (+ c.r (float n))))))"
        )
    };
    let media = || Some(Arc::new(Greys::default()) as Arc<dyn Media>);
    let in_folder = |of: Project, folder: &Folder| of.in_folder(&folder.0).with_media(media());
    let leader = leader();
    let leads = Runs::leads(in_folder(project(&text("a")), &there), &leader);
    let follows = Runs::follows(leader.port(), &in_folder(Project::empty(), &here));
    let lacks = Runs::follows(leader.port(), &in_folder(Project::empty(), &empty));
    follows.goes_on(5);
    leads.turns_into(&text("b"));
    leads.waits_for(1, is_swapped);
    for of in [&leads, &follows, &lacks] {
        of.waits_for(1, is_swapped);
        of.goes_on(5);
        // Of a picture one sees two texels in each of two rows.
        assert!(of.values().iter().flatten().all(|of| of.starts_with("2x2")));
    }
    let is_missing =
        |of: &Told| matches!(of, Told::Device { name, state: State::Gone(_) } if name == "x");
    assert!(lacks.has_told(is_missing) && !follows.has_told(is_missing));
    assert_eq!(swaps(&lacks.others()), swaps(&leads.others()));
    lacks.say(END);
    end(leads, vec![follows]);
    lacks.thread.join().unwrap().unwrap();
}

/// A picture that is another one than at the leader is told, and so is that it is the same again: it is the new one that is
/// shown then, whoever has it first.
#[test]
fn another_picture_is_told() {
    let (there, here) = (Folder::new("one"), Folder::new("other"));
    let write = |folder: &Folder, text: &str| std::fs::write(folder.0.join("a"), text).unwrap();
    write(&there, "0.25");
    write(&here, "0.5");
    let text = "(Image x :file \"a\" :watch true)
(let [t (texture x)] (generate (pixels 2 2) (fn [p] (sample t p.uv))))";
    let media = || Some(Arc::new(Greys::default()) as Arc<dyn Media>);
    let in_folder = |of: Project, folder: &Folder| of.in_folder(&folder.0).with_media(media());
    let leader = leader();
    let leads = Runs::leads(in_folder(project(text), &there), &leader);
    let follows = Runs::follows(leader.port(), &in_folder(Project::empty(), &here));
    let says = |of: &Told, word: &str| match of {
        Told::Device { name, state } if name == "x" => match state {
            State::Gone(why) => word == "another" && why.contains("another one"),
            State::Open(what) => word == "same" && what.contains("the same file"),
            State::Closed => false,
        },
        _ => false,
    };
    let shown = |of: &Runs| of.values().last().cloned().flatten();
    let show_the_same = || {
        let begun = Instant::now();
        while shown(&leads) != shown(&follows) {
            assert!(
                begun.elapsed() < LONG,
                "{:?} {:?}",
                shown(&leads),
                shown(&follows)
            );
            sleep(Duration::from_millis(5));
        }
    };
    follows.waits_for(1, |of| says(of, "another"));
    follows.goes_on(5);
    assert_ne!(shown(&leads), shown(&follows));
    write(&here, "0.25");
    follows.waits_for(1, |of| says(of, "same"));
    follows.goes_on(5);
    show_the_same();
    let before = shown(&leads);
    // It is saved at the leader first.
    write(&there, "0.75");
    follows.waits_for(2, |of| says(of, "another"));
    follows.goes_on(20);
    assert_ne!(shown(&leads), shown(&follows));
    write(&here, "0.75");
    follows.waits_for(2, |of| says(of, "same"));
    follows.goes_on(5);
    show_the_same();
    assert_ne!(shown(&leads), before);
    leads.say(END);
    for of in [leads, follows] {
        of.thread.join().unwrap().unwrap();
    }
}

/// A figure gives the same numbers everywhere, whatever lies at a follower: another one, or none. Whoever has another one is
/// told (ZS-10, MODEL-12).
#[test]
fn all_read_the_same_figure() {
    let folder = |name: &str, text: Option<&str>| {
        let folder = Folder::new(name);
        if let Some(text) = text {
            std::fs::write(folder.0.join("a.glb"), text).unwrap();
        }
        folder
    };
    let there = folder("figure", Some("3 0.25"));
    let (same, other) = (
        folder("same", Some("3 0.25")),
        folder("fewer", Some("2 0.25")),
    );
    let empty = folder("none", None);
    let text = "(Model x :file \"a.glb\" :watch true)
(let [m (model x)
      poses (or-else (at (for-each [b m.motions] b.poses) 0) (list (List Pose)))
      last (or-else (at poses 1) (list Pose))
      n (+ (prev n 0) (count m.joints))]
  [(for-each [j m.joints] (str n j.name j.parent j.rest.pos.x j.rest.rot.y j.rest.scale))
   (for-each [p last] (str p.pos.x p.pos.z p.rot.w))
   (for-each [p m.parts] (str p.color.b p.image (count p.bind)))
   [(str (count m.images))]])";
    let media = || Some(Arc::new(Greys::default()) as Arc<dyn Media>);
    let in_folder = |of: Project, folder: &Folder| of.in_folder(&folder.0).with_media(media());
    let leader = leader();
    let leads = Runs::leads(in_folder(project(text), &there), &leader);
    let follows = |folder| Runs::follows(leader.port(), &in_folder(Project::empty(), folder));
    let others = [&same, &other, &empty].map(follows);
    let is_gone =
        |of: &Told| matches!(of, Told::Device { name, state: State::Gone(_) } if name == "x");
    for of in &others[1..] {
        of.waits_for(1, is_gone);
    }
    assert!(!others[0].has_told(is_gone));
    std::fs::write(there.0.join("a.glb"), "14 0.25").unwrap();
    let is_new = |of: &Told| matches!(of, Told::Heard { line, .. } if line.contains("of 13"));
    for of in [&leads].into_iter().chain(&others) {
        of.waits_for(1, is_new);
        of.goes_on(5);
        assert!(of.values().iter().flatten().any(|of| of.contains("of 13")));
    }
    end(leads, others.into());
}

/// What a figure shows comes from the file of each computer itself, once that is the same.
#[test]
fn each_shows_its_own_skin() {
    let (there, here) = (Folder::new("skin"), Folder::new("own-skin"));
    std::fs::write(there.0.join("a.glb"), "3 0.75").unwrap();
    let text = "(Model x :file \"a.glb\" :watch true)
(let [m (model x)]
  (or-else (at m.images 0) (generate (pixels 1 1) (fn [p] (rgba 0.0 0.0 0.0 1.0)))))";
    let media = || Some(Arc::new(Greys::default()) as Arc<dyn Media>);
    let in_folder = |of: Project, folder: &Folder| of.in_folder(&folder.0).with_media(media());
    let leader = leader();
    let leads = Runs::leads(in_folder(project(text), &there), &leader);
    let follows = Runs::follows(leader.port(), &in_folder(Project::empty(), &here));
    follows.goes_on(5);
    let last = |of: &Runs| of.values().last().cloned().flatten();
    assert_ne!(last(&leads), last(&follows));
    std::fs::write(here.0.join("a.glb"), "3 0.75").unwrap();
    let begun = Instant::now();
    while last(&leads) != last(&follows) {
        assert!(begun.elapsed() < LONG, "{:?}", follows.others());
        sleep(Duration::from_millis(5));
    }
    leads.say(END);
    for of in [leads, follows] {
        of.thread.join().unwrap().unwrap();
    }
}

/// Whoever ends a follower does not have to wait until the leader has read its files.
#[test]
fn a_follower_ends_while_it_waits() {
    let folder = Folder::new("slow");
    std::fs::write(folder.0.join("a"), "0.5").unwrap();
    let is_held_up = Arc::new(AtomicBool::new(true));
    let greys = Greys {
        is_held_up: Arc::clone(&is_held_up),
    };
    let there = project("(Image x :file \"a\") (texture x)").in_folder(&folder.0);
    let there = there.with_media(Some(Arc::new(greys)));
    let leader = leader();
    // The leader looks into the file before its show begins, and once more then.
    let leads = Runs::leads(there, &leader);
    let port = leader.port();
    let joins = std::thread::spawn(move || Runs::follows(port, &Project::empty()));
    sleep(Duration::from_millis(100));
    is_held_up.store(false, Ordering::Relaxed);
    let follows = joins.join().unwrap();
    is_held_up.store(true, Ordering::Relaxed);
    follows.say(END);
    let project = follows.project.clone();
    follows.thread.join().unwrap().unwrap();
    assert!(!project.has_lost_the_leader());
    is_held_up.store(false, Ordering::Relaxed);
    leads.goes_on(5);
    end(leads, Vec::new());
}

/// Only the leader hears the devices, and only it sends something.
#[test]
fn a_follower_opens_no_device() {
    let port = a_free_port();
    let hears = UdpSocket::bind("127.0.0.1:0").unwrap();
    hears.set_read_timeout(Some(LONG)).unwrap();
    let to = hears.local_addr().unwrap().port();
    let text = |more: &str| {
        format!(
            "(OscIn s :port {port} :out [(a Float :init 0.0)])
(OscOut t :address \"127.0.0.1\" :port {to})
(let [n (+ (prev n 0) 1)] (send (osc \"/n\" n) -> t) [(float n) (port s a){more}])"
        )
    };
    let leader = leader();
    let leads = Runs::leads(project(&text("")), &leader);
    let follows = Runs::follows(leader.port(), &Project::empty());
    follows.goes_on(5);
    let out = UdpSocket::bind("127.0.0.1:0").unwrap();
    let message = an_osc_message(2.5);
    let is_heard = |of: &Told| matches!(of, Told::Heard { line, .. } if line.contains("2.5"));
    out.send_to(&message, ("127.0.0.1", port)).unwrap();
    follows.waits_for(1, is_heard);
    leads.turns_into(&text(" 1.0"));
    follows.waits_for(1, is_swapped);
    out.send_to(&message, ("127.0.0.1", port)).unwrap();
    follows.waits_for(2, is_heard);
    leads.waits_for(2, is_heard);
    let is_of = |name: &str| {
        let name = name.to_string();
        move |of: &Told| matches!(of, Told::Device { name: of, .. } if *of == name)
    };
    for name in ["s", "t"] {
        assert!(leads.has_told(is_of(name)) && !follows.has_told(is_of(name)));
    }
    end(leads, vec![follows]);
    // Of each tick at most one message has come.
    let (mut last, mut bytes) = (0, [0; 100]);
    hears.set_nonblocking(true).unwrap();
    while let Ok(many) = hears.recv(&mut bytes) {
        let n = i32::from_be_bytes(bytes[many - 4..many].try_into().unwrap());
        assert!(n > last, "{n} behind {last}");
        last = n;
    }
    assert!(last > 0);
}

/// Where another program performs at the leader, a follower does not go on with the one before, and joins that.
#[test]
fn a_follower_joins_the_next_show() {
    let leader = leader();
    let leads = Runs::leads(project(SHOW), &leader);
    let network = Network::to(leader.port());
    let here = Follower::of(&format!("127.0.0.1:{}", network.port));
    let begun = Instant::now();
    let waits = |_: Option<&str>| begun.elapsed() < LONG;
    let (joined, size) = here.waits(&Project::empty(), waits).unwrap().unwrap();
    assert_eq!((joined.text(), size), (SHOW, Size::Of(8, 4)));
    let follows = Runs::begin(joined.clone(), size, (true, None));
    follows.goes_on(5);
    assert!(!joined.has_lost_the_leader());
    network.is_cut(true);
    end(leads, Vec::new());
    let leads = Runs::leads(project(NEXT), &leader);
    leads.goes_on(5);
    network.is_cut(false);
    let begun = Instant::now();
    while !follows.thread.is_finished() && begun.elapsed() < LONG {
        sleep(Duration::from_millis(5));
    }
    assert!(follows.thread.join().unwrap().is_err() && joined.has_lost_the_leader());
    let (joined, _) = here.waits(&Project::empty(), waits).unwrap().unwrap();
    assert_eq!(joined.text(), NEXT);
    let follows = Runs::begin(joined, size, (true, None));
    follows.goes_on(5);
    end(leads, vec![follows]);
}

/// Whoever speaks otherwise gets nothing, and disturbs nobody.
#[test]
fn a_leader_speaks_only_with_its_like() {
    let leader = leader();
    let leads = Runs::leads(project(SHOW), &leader);
    let says = |bytes: &[u8]| {
        let mut stream = TcpStream::connect(("127.0.0.1", leader.port())).unwrap();
        stream.set_read_timeout(Some(LONG)).unwrap();
        stream.write_all(bytes).unwrap();
        let _ = stream.shutdown(Shutdown::Write);
        let mut answer = Vec::new();
        let _ = stream.read_to_end(&mut answer);
        String::from_utf8_lossy(&answer).into_owned()
    };
    assert_eq!(says(b"GET / HTTP/1.1\r\nHost: fugator\r\n\r\n"), "");
    assert_eq!(says(b""), "");
    // Another state of the engine computes another show.
    let another = [&b"fugator together"[..], &[b'0'; 1000]].concat();
    assert!(
        says(&another).contains("another version"),
        "{}",
        says(&another)
    );
    assert!(!says(&another).contains("speed"));
    let follows = Runs::follows(leader.port(), &Project::empty());
    follows.goes_on(5);
    end(leads, vec![follows]);
}

/// Without a leader a follower waits, and says why.
#[test]
fn a_follower_waits_for_its_leader() {
    let leader = leader();
    let follower = Follower::of(&format!("127.0.0.1:{}", leader.port()));
    let mut reasons = Vec::new();
    let waited = follower.waits(&Project::empty(), |why| {
        reasons.extend(why.map(str::to_string));
        reasons.is_empty()
    });
    assert_eq!(waited, Ok(None));
    assert_eq!(reasons.len(), 1);
    assert_eq!(Follower::of("saal").address(), "saal:7341");
    assert_eq!(Follower::of("10.0.0.7:80").address(), "10.0.0.7:80");
    // The one that waits has it once it begins.
    let port = leader.port();
    let waits = std::thread::spawn(move || Runs::follows(port, &Project::empty()));
    sleep(Duration::from_millis(100));
    let leads = Runs::leads(project(SHOW), &leader);
    let follows = waits.join().unwrap();
    follows.goes_on(5);
    end(leads, vec![follows]);
}
