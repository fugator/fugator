//! The commands with a device that computes the rasters and pools (GPU-09, ADR-0119 sentence 2). What a
//! program gives is not stated here (AGENTS.md rule 30): the CPU without a device gives the same.

#[path = "shared/device.rs"]
mod device;

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::channel;

use device::StepByStep;
use fugator::command::{Answer, Opened, Performance, Rehearsal, Told, in_short, perform, rehearse};
use fugator::json::Json;
use fugator::kernel::{Device, Kernel, Outside, Refusal};
use fugator::mcp::Server;
use fugator::project::{File, Project};
use fugator::{Size, Texels};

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

/// What is told of a performance, but for how late a tick was.
fn performed(text: &str, device: Option<&mut (dyn Device + 'static)>) -> Vec<Told> {
    let (_, lines) = channel();
    let performance = Performance {
        size: SIZE,
        ticks: Some(3),
        lines: &lines,
        changes: None,
    };
    let mut told = Vec::new();
    let mut hear = |mut of: Told| {
        if let Told::Tick { late, .. } = &mut of {
            *late = None;
        }
        told.push(of);
        Ok(())
    };
    let project = project(text);
    perform(&project, &performance, device, in_short, None, &mut hear).unwrap();
    told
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
        assert_eq!(performed(text, Some(&mut device)), performed(text, None));
        assert_eq!(device.kernels.len(), 2 * computed, "{text}");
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
    ) -> Result<Vec<Texels>, Refusal> {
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
