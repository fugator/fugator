//! The commands with a device that computes the rasters and pools (GPU-09, ADR-0119 sentence 2). What a
//! program gives is not stated here (AGENTS.md rule 30): the CPU without a device gives the same.

#[path = "shared/device.rs"]
mod device;

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::channel;
use std::thread::{available_parallelism, sleep};
use std::time::Duration;

use device::StepByStep;
use fugator::Size;
use fugator::command::{
    Answer, Changed, Opened, Performance, Rehearsal, Told, in_short, perform, rehearse,
};
use fugator::json::Json;
use fugator::kernel::{Device, Given, Kernel, Outside, Refusal};
use fugator::mcp::Server;
use fugator::project::{File, Project};

const SIZE: Size = Size::Of(5, 3);

/// A raster from state outside it, one that reads the one before, and a pool on the GPU.
const PROGRAMS: [&str; 3] = [
    "(let [n (+ (prev n 0) 1)] (generate (rel 1.0) (fn [p] (/ p.uv.x (float n)))))",
    "(let [none (generate (rel 1.0) (fn [p] 0.0))
           r (generate (rel 1.0) (fn [p] (+ p.uv.y (* 0.5 (texel (prev r none) p.px)))))]
       (* r 2.0))",
    "(let [xs (pool Float :capacity 5 :init (fn [i] (- 1.5 (float i))) :domain :gpu)]
       (for-each [x xs] (+ (prev x 0.0) (* 0.5 x))))",
];

fn project(text: &str) -> Project {
    let file = File {
        name: "a".to_string(),
        text: text.to_string(),
    };
    Project::new(file, Vec::new()).unwrap()
}

fn rehearsed(text: &str, device: Option<&mut (dyn Device + 'static)>) -> Answer {
    let rehearsal = Rehearsal {
        ticks: 3,
        size: SIZE,
        limit: None,
    };
    rehearse(&project(text), rehearsal, device, in_short, None).unwrap()
}

/// ADR-0184 sentence 2: what a device does not draw the CPU draws, as this one draws nothing.
#[test]
fn what_a_device_does_not_draw_the_cpu_draws() {
    for text in [
        "(defrecord V (pos Vec2) (color Color))\n(draw (mesh [(V :pos (vec2 0.0 0.0) :color (rgb 1.0 1.0 1.0))]))",
        "(defrecord S (curve (Curve Vec2)) (width Float) (color Color))\n(draw-strokes (list S))",
    ] {
        let without = rehearsed(text, None);
        assert!(without.is_whole(), "{text}");
        let mut device = StepByStep::default();
        let answer = rehearsed(text, Some(&mut device));
        assert_eq!(answer, without, "{text}");
        assert!(device.kernels.is_empty(), "{text}");
    }
}

/// What is told of a performance, but for how late a tick was and how long it has computed, and whether none was late or
/// took long.
fn performed(text: &str, device: Option<&mut (dyn Device + 'static)>) -> (Vec<Told>, bool) {
    let (_, lines) = channel();
    let performance = Performance {
        size: SIZE,
        keeps_up: false,
        ticks: Some(3),
        lines: &lines,
        writes: false,
        confirm: false,
        changes: None,
    };
    let (mut told, mut is_on_time) = (Vec::new(), true);
    let mut hear = |mut of: Told| {
        match &mut of {
            Told::Lasted { .. } => {
                is_on_time = false;
                return Ok(());
            }
            Told::Tick { late, .. } => is_on_time &= late.take().is_none(),
            _ => {}
        }
        told.push(of);
        Ok(())
    };
    let project = project(text);
    perform(&project, &performance, device, in_short, None, &mut hear).unwrap();
    (told, is_on_time)
}

/// Both commands give on a device what they give without one, and leave it every raster.
#[test]
fn a_command_computes_on_its_device() {
    for text in PROGRAMS {
        let mut device = StepByStep::default();
        let answer = rehearsed(text, Some(&mut device));
        assert_eq!(answer, rehearsed(text, None), "{text}");
        assert_eq!((answer.ticks.len(), answer.stops), (3, None), "{text}");
        let computed = device.kernels.len();
        assert!(computed >= 3, "{text}: {computed}");
        let (told, is_on_time) = performed(text, Some(&mut device));
        assert_eq!(told, performed(text, None).0);
        let again = device.kernels.len() - computed;
        // Where a tick takes long, the one behind the last can have begun, which nobody hears of.
        assert!(
            again == computed || !is_on_time && again > computed,
            "{text}: {again}"
        );
    }
}

/// A device on which a picture takes longer than several ticks.
struct Slow;

impl Device for Slow {
    fn texels(
        &mut self,
        kernel: &Kernel,
        sides: &[u32],
        outside: Outside<'_>,
    ) -> Result<Given, Refusal> {
        sleep(Duration::from_millis(60));
        StepByStep::default().texels(kernel, sides, outside)
    }
}

/// A performance that does not keep up with the time computes each tick, however long the one before has taken, also where
/// another version comes meanwhile. One that does leaves out some then (LAG-08).
#[test]
fn what_does_not_keep_up_leaves_out_no_tick() {
    let [text, next] = ["0.0", "0.5"].map(|more| {
        format!("(let [n (+ (prev n 0) 1)] (generate (pixels 2 1) (fn [p] (+ (float n) {more}))))")
    });
    for keeps_up in [false, true] {
        let (_, lines) = channel();
        let (change, changes) = channel();
        let performance = Performance {
            size: SIZE,
            keeps_up,
            ticks: Some(12),
            lines: &lines,
            writes: false,
            confirm: false,
            changes: Some(&changes),
        };
        let (mut ticks, mut from, mut lasted) = (0, None, 0);
        let mut hear = |of: Told| {
            match of {
                Told::Tick { .. } => {
                    ticks += 1;
                    if ticks == 1 {
                        let version = Changed::Version {
                            project: Ok(project(&next)),
                            confirm: false,
                        };
                        change.send(version).unwrap();
                    }
                }
                Told::Swapped { from: at, .. } => from = Some((at, ticks + 1)),
                Told::Lasted { .. } => lasted += 1,
                _ => {}
            }
            Ok(())
        };
        let project = project(&text);
        perform(
            &project,
            &performance,
            Some(&mut Slow),
            in_short,
            None,
            &mut hear,
        )
        .unwrap();
        let (from, next) = from.expect("the version came");
        // With one processor all others wait for the picture.
        let is_alone = available_parallelism().is_ok_and(|of| of.get() < 2);
        assert_eq!(
            [from > next, lasted > 0],
            [keeps_up, keeps_up && !is_alone],
            "{from} {next} {lasted}"
        );
    }
}

/// How often a device was opened, and how often one computed.
static OPENED: AtomicUsize = AtomicUsize::new(0);
static COMPUTED: AtomicUsize = AtomicUsize::new(0);

#[derive(Default)]
struct Counted(StepByStep);

impl Device for Counted {
    fn texels(
        &mut self,
        kernel: &Kernel,
        sides: &[u32],
        outside: Outside<'_>,
    ) -> Result<Given, Refusal> {
        COMPUTED.fetch_add(1, Ordering::Relaxed);
        self.0.texels(kernel, sides, outside)
    }
}

fn open() -> Result<Opened, String> {
    OPENED.fetch_add(1, Ordering::Relaxed);
    Ok(Box::new(Counted::default()))
}

/// The result of a tool.
fn called(server: &mut Server, tool: &str, arguments: Json) -> Json {
    let params = Json::object([("name", tool.into()), ("arguments", arguments)]);
    let method = ("method", "tools/call".into());
    let line = Json::object([("id", Json::Int(1)), method, ("params", params)]);
    let answer = server.answer(&line.to_string());
    let answer = Json::read(&answer.expect("it is a request")).unwrap();
    answer.get("result").unwrap().clone()
}

/// The same over MCP, where each program that is computed opens a device of its own.
#[test]
fn a_server_computes_on_its_device() {
    let mut on_it = Server::default().on(Some(open));
    let mut without = Server::default();
    for text in PROGRAMS {
        let program = || Json::object([("program", text.into()), ("size", "5x3".into())]);
        let before = OPENED.load(Ordering::Relaxed);
        let computed = COMPUTED.load(Ordering::Relaxed);
        let answer = called(&mut on_it, "run", program());
        assert_eq!(answer, called(&mut without, "run", program()));
        assert_eq!(OPENED.load(Ordering::Relaxed), before + 1);
        let rehearsed = COMPUTED.load(Ordering::Relaxed);
        assert!(rehearsed > computed);
        let begun = called(&mut on_it, "play", program());
        let begun = begun.get("structuredContent").unwrap();
        assert_eq!(begun.get("plays"), Some(&Json::Bool(true)));
        assert!(COMPUTED.load(Ordering::Relaxed) > rehearsed);
        called(&mut on_it, "look", Json::object([]));
        called(&mut on_it, "stop", Json::object([]));
        assert_eq!(OPENED.load(Ordering::Relaxed), before + 2);
    }
}

/// Where no device opens, no program is computed, and each call says why.
#[test]
fn nothing_computes_in_the_place_of_a_device() {
    let mut server = Server::default().on(Some(|| Err("no such device".to_string())));
    for tool in ["run", "play"] {
        let result = called(&mut server, tool, Json::object([("program", "1".into())]));
        assert_eq!(result.get("isError"), Some(&Json::Bool(true)), "{tool}");
        assert_eq!(result.get("structuredContent"), None, "{tool}");
        assert!(result.to_string().contains("no such device"), "{tool}");
    }
    let looked = called(&mut server, "look", Json::object([]));
    assert!(looked.to_string().contains("no program plays"), "{looked}");
}

/// Computes like the CPU this many times, and is gone then.
struct Goes {
    device: StepByStep,
    after: usize,
    asked: usize,
}

impl Goes {
    fn after(after: usize) -> Goes {
        Goes {
            device: StepByStep::default(),
            after,
            asked: 0,
        }
    }
}

impl Device for Goes {
    fn texels(
        &mut self,
        kernel: &Kernel,
        sides: &[u32],
        outside: Outside<'_>,
    ) -> Result<Given, Refusal> {
        self.asked += 1;
        match self.asked > self.after {
            true => Err(Refusal::Lost("the driver broke down".to_string())),
            false => self.device.texels(kernel, sides, outside),
        }
    }
}

/// ADR-0054 sentence 2, GPU-09: where the device goes amid a run, the ticks before that are given, the
/// reason names it, and neither the CPU computes in its place nor is it asked again.
#[test]
fn a_device_that_goes_leaves_the_ticks_before() {
    for text in PROGRAMS {
        let all = rehearsed(text, None);
        let mut device = StepByStep::default();
        rehearsed(text, Some(&mut device));
        for after in 0..device.kernels.len() {
            let mut goes = Goes::after(after);
            let answer = rehearsed(text, Some(&mut goes));
            assert_eq!(answer.stops, Some("lost GPU".into()), "{text}");
            let done = answer.ticks.len();
            assert!(done < all.ticks.len(), "{text}");
            assert_eq!(answer.ticks, all.ticks[..done], "{text}");
            assert_eq!(goes.asked, after + 1, "{text}");
            // One that plays says the same, and that at the end.
            let mut told = performed(text, None).0;
            told.truncate(told.len() - (all.ticks.len() - done));
            told.push(Told::Stops("lost GPU".into()));
            assert_eq!(performed(text, Some(&mut Goes::after(after))).0, told);
        }
        let mut goes = Goes::after(device.kernels.len() - 1);
        assert!(!rehearsed(text, Some(&mut goes)).ticks.is_empty(), "{text}");
    }
}

/// Computes like the CPU, counts the ticks that ended, and is gone at the end of the one after so many.
#[derive(Default)]
struct Ends {
    device: StepByStep,
    ended: usize,
    after: Option<usize>,
}

impl Device for Ends {
    fn texels(
        &mut self,
        kernel: &Kernel,
        sides: &[u32],
        outside: Outside<'_>,
    ) -> Result<Given, Refusal> {
        self.device.texels(kernel, sides, outside)
    }

    fn end_a_tick(&mut self) -> Result<(), String> {
        if self.after == Some(self.ended) {
            return Err("the driver broke down".to_string());
        }
        self.ended += 1;
        Ok(())
    }
}

/// ADR-0054 sentence 2: a device learns once of the end of each tick. One that does its work only then and is gone
/// ends the program there: that tick is not given.
#[test]
fn a_device_learns_that_a_tick_has_ended() {
    for text in PROGRAMS {
        let all = rehearsed(text, None);
        let mut ends = Ends::default();
        assert_eq!(rehearsed(text, Some(&mut ends)), all, "{text}");
        assert_eq!(ends.ended, all.ticks.len(), "{text}");
        for after in 0..all.ticks.len() {
            let mut ends = Ends {
                after: Some(after),
                ..Ends::default()
            };
            let answer = rehearsed(text, Some(&mut ends));
            assert_eq!(answer.stops, Some("lost GPU".into()), "{text}");
            assert_eq!(answer.ticks, all.ticks[..after], "{text}");
        }
    }
}

/// The same over MCP.
#[test]
fn a_server_says_that_its_device_is_gone() {
    let mut on_it = Server::default().on(Some(|| Ok(Box::new(Goes::after(3)))));
    let mut without = Server::default();
    let program = || Json::object([("program", PROGRAMS[0].into()), ("size", "5x3".into())]);
    let ticks = |of: &Json| -> Vec<Option<Json>> {
        let of = of.get("structuredContent").and_then(|of| of.get("ticks"));
        let ticks = of.and_then(Json::items).unwrap().iter();
        ticks.map(|tick| tick.get("value").cloned()).collect()
    };
    let answer = called(&mut on_it, "run", program());
    let stops = answer.get("structuredContent").unwrap().get("stops");
    assert_eq!(stops, Some(&"lost GPU".into()), "{answer}");
    let all = ticks(&called(&mut without, "run", program()));
    let done = ticks(&answer);
    assert!(!done.is_empty() && done.len() < all.len(), "{answer}");
    assert_eq!(done, all[..done.len()]);
}

/// A client learns before its first call what computes, and by which name the server goes.
#[test]
fn a_server_says_that_it_has_a_device() {
    let about = |mut server: Server| {
        let line = r#"{"id": 1, "method": "initialize"}"#;
        let answer = Json::read(&server.answer(line).unwrap()).unwrap();
        let result = answer.get("result").unwrap();
        let name = result.get("serverInfo").unwrap().get("name").unwrap();
        let name = name.text().unwrap().to_string();
        (name, result.get("instructions").unwrap().to_string())
    };
    let (name, without) = about(Server::default());
    assert_eq!(name, "fugator");
    let (name, on_it) = about(Server::default().named("other").on(Some(open)));
    assert_eq!(name, "other");
    assert!(on_it.contains("GPU") && !without.contains("GPU"));
}
