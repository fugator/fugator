//! `fugator-gpu`: the command of the engine with the GPU. What a program gives is not stated here
//! (AGENTS.md rule 30): the CPU gives the same.

use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};
use std::sync::mpsc::channel;

use fugator::Size;
use fugator::command::{Changed, END, Performance, Rehearsal, Told, in_short, perform, rehearse};
use fugator::files::Record;
use fugator::json::Json;
use fugator::kernel::Device;
use fugator::project::{File, Project};
use fugator_gpu::Gpu;

/// Whole numbers and sums of powers of two, which every GPU rounds alike.
const PROGRAMS: [&str; 3] = [
    "(let [n (+ (prev n 0) 1)] (generate (rel 1.0) (fn [p] (+ (* 7 p.px.x) (* n p.px.y)))))",
    "(let [none (generate (rel 1.0) (fn [p] 0.0))
           r (generate (rel 1.0) (fn [p] (+ 0.25 (* 0.5 (texel (prev r none) p.px)))))]
       (* r 2.0))",
    "(let [xs (pool Float :capacity 5 :init (fn [i] (- 1.5 (float i))) :domain :gpu)]
       (for-each [x xs] (+ (prev x 0.0) (* 0.5 x))))",
];

/// So many ticks are more than any test here waits for.
const LONG: usize = 3600;

/// The file of a test, which goes with it.
struct Written(PathBuf);

impl Written {
    fn new(name: &str, text: &str) -> Written {
        let name = format!("fugator-gpu-{}-{name}.fuga", std::process::id());
        let path = std::env::temp_dir().join(name);
        std::fs::write(&path, text).unwrap();
        Written(path)
    }
}

impl Drop for Written {
    fn drop(&mut self) {
        std::fs::remove_file(&self.0).expect("the file of a test can be taken away");
    }
}

fn called(args: &[&str]) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_fugator-gpu"));
    command.args(args).output().expect("the command starts")
}

fn said(bytes: &[u8]) -> String {
    String::from_utf8(bytes.to_vec()).expect("it prints text")
}

/// The answer of the CPU, as data.
fn on_the_cpu(path: &str, text: &str) -> String {
    let file = File {
        name: path.to_string(),
        text: text.to_string(),
    };
    let rehearsal = Rehearsal {
        ticks: 3,
        size: Size::Of(5, 3),
        limit: None,
    };
    let project = Project::new(file, Vec::new()).unwrap();
    let answer = rehearse(&project, rehearsal, None, in_short, None).unwrap();
    assert_eq!((answer.ticks.len(), &answer.stops), (3, &None), "{text}");
    format!("{}\n", answer.json())
}

/// The command gives what the CPU gives, and says beside it which GPU has computed it.
#[test]
fn the_command_computes_on_the_gpu() {
    let gpu = Gpu::best(|_| {}).expect("this computer has a GPU, if only one made of software");
    let (gpu, is_software) = (gpu.name(), gpu.is_software());
    for (k, text) in PROGRAMS.iter().enumerate() {
        let file = Written::new(&k.to_string(), text);
        let path = file.0.display().to_string();
        let args = ["run", "--json", "--size", "5x3", "--ticks", "3", &path];
        let output = called(&args);
        assert!(output.status.success(), "{output:?}");
        assert_eq!(said(&output.stdout), on_the_cpu(&path, text));
        let device = said(&output.stderr);
        assert!(device.contains(&gpu), "{device}");
        assert_eq!(device.contains("no graphics card"), is_software, "{device}");
        // One that plays says the same of each tick, one line for each.
        let output = called(&["play", "--size", "5x3", "--ticks", "3", &path]);
        let played = said(&output.stdout);
        let rehearsed = said(&called(&["run", "--size", "5x3", "--ticks", "3", &path]).stdout);
        assert_eq!(played, rehearsed, "{output:?}");
        assert_eq!(played.lines().count(), 3);
        assert!(said(&output.stderr).contains(&gpu), "{output:?}");
    }
}

/// A program changes while it plays on the GPU as the CPU computes it from the recording of that, a picture in a cell included,
/// and where a version cannot take its place, as a counter would be lost, it plays on as it was. On a slow computer `main`
/// leaves out ticks, and the recording says which.
#[test]
fn a_version_takes_its_place_on_the_gpu() {
    let mut gpu = Gpu::best(|_| {}).unwrap();
    let project = |text: &str| {
        let file = File {
            name: "show".to_string(),
            text: text.to_string(),
        };
        Project::new(file, Vec::new()).unwrap()
    };
    let changes = [
        (PROGRAMS[0], "(* 7 p.px.x)", "(* 5 p.px.x)", true),
        (PROGRAMS[0], "(+ (prev n 0) 1)", "3", false),
        (PROGRAMS[1], "(* r 2.0)", "(* r 4.0)", true),
        (PROGRAMS[2], "(* 0.5 x)", "(* 0.25 x)", true),
    ];
    for (text, from, to, is_taken) in changes {
        let other = text.replace(from, to);
        assert_ne!(other, text);
        let (send, versions) = channel();
        let version = Changed::Version {
            project: Ok(project(&other)),
            confirm: false,
        };
        send.send(version).unwrap();
        let (says, lines) = channel();
        let performance = Performance {
            size: Size::Of(5, 3),
            keeps_up: false,
            ticks: Some(LONG),
            lines: &lines,
            writes: false,
            confirm: false,
            changes: Some(&versions),
        };
        let show = project(text);
        let file = Written::new("recording", "");
        std::fs::remove_file(&file.0).unwrap();
        let mut record = Record::of(&show, &file.0).unwrap();
        // It plays until three ticks behind what becomes of the version.
        let (mut values, mut became) = (Vec::new(), None);
        let mut hear = |of: Told| {
            assert_eq!(record.hear(&of), Ok(None));
            match of {
                Told::Tick { shown, .. } => {
                    values.push(shown.value);
                    if became.is_some_and(|(at, _)| values.len() == at + 3) {
                        says.send(Ok(END.to_string())).unwrap();
                    }
                }
                Told::Swapped { .. } => became = Some((values.len(), true)),
                Told::Kept { .. } => became = Some((values.len(), false)),
                _ => {}
            }
            Ok(())
        };
        let device = Some(&mut gpu as &mut (dyn Device + 'static));
        perform(&show, &performance, device, in_short, None, &mut hear).unwrap();
        let (_, is_swapped) = became.expect("something becomes of the version");
        assert_eq!(is_swapped, is_taken, "{text}");
        let recording = std::fs::read_to_string(&file.0).unwrap();
        let rehearsal = Rehearsal {
            ticks: values.len(),
            size: Size::Of(5, 3),
            limit: None,
        };
        let answer = rehearse(&project(&recording), rehearsal, None, in_short, None).unwrap();
        let expected: Vec<_> = answer.ticks.into_iter().map(|tick| tick.value).collect();
        assert_eq!(values, expected, "{recording}");
    }
}

/// Without a GPU no command computes anything (GPU-09). Only for Vulkan can a test hide the drivers.
#[cfg(target_os = "linux")]
#[test]
fn without_a_gpu_nothing_is_computed() {
    let file = Written::new("hidden", PROGRAMS[0]);
    for command in ["run", "play"] {
        let mut called = Command::new(env!("CARGO_BIN_EXE_fugator-gpu"));
        called.args([command, "--ticks", "1", "--size", "5x3"]);
        for name in ["VK_DRIVER_FILES", "VK_ICD_FILENAMES"] {
            called.env(name, "/nowhere.json");
        }
        let output = called.arg(&file.0).output().expect("the command starts");
        assert_eq!(output.status.code(), Some(2), "{output:?}");
        assert!(output.stdout.is_empty(), "{output:?}");
        let says = said(&output.stderr);
        assert!(says.contains("nothing was computed"), "{says}");
    }
}

/// Over MCP the server goes by the name of the command, and each process that computes a program does it
/// on the GPU.
#[test]
fn a_client_of_mcp_gets_what_the_gpu_computes() {
    let gpu = Gpu::best(|_| {}).unwrap().name();
    let mut child = Command::new(env!("CARGO_BIN_EXE_fugator-gpu"))
        .arg("mcp")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the command starts");
    let mut stdin = child.stdin.take().expect("it has an input");
    writeln!(stdin, r#"{{"id": 0, "method": "initialize"}}"#).unwrap();
    for text in PROGRAMS {
        let arguments = [
            ("program", text.into()),
            ("size", "5x3".into()),
            ("ticks", Json::Int(3)),
        ];
        let arguments = ("arguments", Json::object(arguments));
        let params = ("params", Json::object([("name", "run".into()), arguments]));
        let method = ("method", "tools/call".into());
        writeln!(
            stdin,
            "{}",
            Json::object([("id", Json::Int(1)), method, params])
        )
        .unwrap();
    }
    drop(stdin);
    let output = child.wait_with_output().unwrap();
    let answers = said(&output.stdout);
    assert_eq!(answers.lines().count(), 1 + PROGRAMS.len(), "{output:?}");
    let mut answers = answers.lines();
    let itself = answers.next().expect("it answers the handshake");
    assert!(itself.contains(r#""name": "fugator-gpu""#), "{itself}");
    for (answer, text) in answers.zip(PROGRAMS) {
        let answer = Json::read(answer).unwrap();
        let given = answer
            .get("result")
            .unwrap()
            .get("structuredContent")
            .unwrap();
        let expected = Json::read(&on_the_cpu("program", text)).unwrap();
        // One entry stands for as many ticks as its `times` says.
        let value = |of: &Json| {
            let times = of.get("times").map_or(1, |of| of.int().unwrap());
            vec![of.get("value").cloned(); times as usize]
        };
        let values = |of: &Json| -> Vec<Option<Json>> {
            let ticks = of.get("ticks").and_then(Json::items).unwrap();
            ticks.iter().flat_map(value).collect()
        };
        assert_eq!(values(given), values(&expected), "{text}");
    }
    assert_eq!(said(&output.stderr).matches(&gpu).count(), PROGRAMS.len());
}

/// It takes a graphics card before one made of software, and one of those that there are.
#[test]
fn the_best_gpu_is_one_of_all() {
    // One after the other, as in the other tests.
    let best = Gpu::best(|_| {}).unwrap();
    let (name, is_software) = (best.name(), best.is_software());
    drop(best);
    let all: Vec<Gpu> = Gpu::all().into_iter().filter_map(Result::ok).collect();
    assert!(all.iter().any(|gpu| gpu.name() == name));
    assert_eq!(is_software, all.iter().all(Gpu::is_software));
}

/// The usage names the program that was called.
#[test]
fn the_usage_names_the_command() {
    for args in [
        &[][..],
        &["eat"],
        &["run"],
        &["run", "a", "--ticks"],
        &["mcp", "a", "b"],
    ] {
        let output = called(args);
        assert_eq!(output.status.code(), Some(2));
        let usage = said(&output.stderr);
        assert!(usage.starts_with("usage: fugator-gpu run"), "{usage}");
        assert!(!usage.contains("fugator run"), "{usage}");
    }
}
