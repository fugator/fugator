//! `fugator mcp`: the commands of the engine for a client of MCP. What a program gives is not stated here
//! (AGENTS.md rule 30): each answer is held against that of the command itself.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use fugator::command::{Rehearsal, Taken, in_short, rehearse};
use fugator::json::Json;
use fugator::mcp::{Apart, Server};
use fugator::project::{File, Project};
use fugator::{Recording, Size};

/// The answer to a request, without what names it.
fn asked(server: &mut Server, method: &str, params: &str) -> Json {
    let line =
        format!(r#"{{"jsonrpc": "2.0", "id": "a", "method": "{method}", "params": {params}}}"#);
    let answer = server.answer(&line).expect("a request has an answer");
    assert!(!answer.contains('\n'), "{answer}");
    let answer = Json::read(&answer).expect("an answer is JSON");
    assert_eq!(answer.get("jsonrpc").and_then(Json::text), Some("2.0"));
    assert_eq!(answer.get("id").and_then(Json::text), Some("a"));
    answer
}

/// What a tool gives: whether it is an error, its data or the text of the error, and its pictures.
fn called(server: &mut Server, tool: &str, arguments: Json) -> (bool, Json, Vec<String>) {
    let params = Json::object([("name", tool.into()), ("arguments", arguments)]);
    let answer = asked(server, "tools/call", &params.to_string());
    let result = answer.get("result").unwrap_or_else(|| panic!("{answer}"));
    let content = result.get("content").and_then(Json::items).unwrap();
    let text = content[0].get("text").and_then(Json::text).unwrap();
    let is_error = result.get("isError") == Some(&Json::Bool(true));
    let data = match result.get("structuredContent") {
        // It is there as text, too.
        Some(data) => {
            assert_eq!(Json::read(text).as_ref(), Some(data));
            data.clone()
        }
        None => Json::from(text),
    };
    let pictures = content[1..].iter().map(|of| {
        assert_eq!(of.get("type").and_then(Json::text), Some("image"));
        assert_eq!(of.get("mimeType").and_then(Json::text), Some("image/png"));
        of.get("data").and_then(Json::text).unwrap().to_string()
    });
    (is_error, data, pictures.collect())
}

fn given(server: &mut Server, tool: &str, arguments: Json) -> (Json, Vec<String>) {
    let (is_error, data, pictures) = called(server, tool, arguments);
    assert!(!is_error, "{tool}: {data}");
    (data, pictures)
}

fn problem(server: &mut Server, tool: &str, arguments: Json) -> String {
    let (is_error, data, _) = called(server, tool, arguments);
    assert!(is_error, "{tool}: {data}");
    data.text().expect("a problem is a text").to_string()
}

/// The ticks of an answer, each for itself: one entry stands for all that show the same one after the
/// other, and says how many they are.
fn each_tick(answer: &Json) -> Vec<Json> {
    let entries = answer.get("ticks").and_then(Json::items).unwrap();
    let mut ticks: Vec<Json> = Vec::new();
    for entry in entries {
        let Json::Object(of) = entry else {
            panic!("{answer}");
        };
        let of = of.iter().filter(|(name, _)| name != "times");
        let tick = Json::Object(of.cloned().collect());
        assert_ne!(ticks.last(), Some(&tick), "{answer}");
        let times = entry.get("times").map(|of| of.int().unwrap());
        assert!(times.is_none_or(|n| n > 1), "{answer}");
        ticks.resize(ticks.len() + times.unwrap_or(1) as usize, tick);
    }
    ticks
}

fn text(text: &str) -> Json {
    Json::from(text)
}

fn list(items: &[&str]) -> Json {
    Json::list(items, |of| Json::from(*of))
}

/// The bytes that a text in base64 stands for.
fn bytes(text: &str) -> Vec<u8> {
    let digit = |c: u8| match c {
        b'A'..=b'Z' => c - b'A',
        b'a'..=b'z' => c - b'a' + 26,
        b'0'..=b'9' => c - b'0' + 52,
        b'+' => 62,
        _ => 63,
    };
    let digits: Vec<u8> = text.bytes().filter(|&c| c != b'=').map(digit).collect();
    let mut out = Vec::new();
    for four in digits.chunks(4) {
        let of = |k: usize| four.get(k).map_or(0, |&digit| u32::from(digit)) << (18 - 6 * k);
        let bits = of(0) | of(1) | of(2) | of(3);
        out.extend_from_slice(&bits.to_be_bytes()[1..four.len()]);
    }
    out
}

const PICTURES: &str =
    "(let [n (+ (prev n 0) 1)] (generate (rel 1.0) (fn [p] (/ p.uv.x (float n)))))";
const COUNTS: &str = "(Trigger flash)\n(let [n (+ (prev n 0) (count (port show flash)))] n)";

/// A program from its text gives what the command gives, and the picture of each tick that is asked for.
#[test]
fn run_answers_as_the_command_does() {
    let mut server = Server::default();
    let long = format!("{COUNTS}\n;; @ 2 flash");
    let of_whole_numbers = "(generate (rel 1.0) (fn [p] 1))";
    for program in [
        PICTURES,
        of_whole_numbers,
        &long,
        "(",
        "(sequence)",
        "(not 1)",
        "(send 1 -> a)",
        "(+ 1 _)",
    ] {
        let file = File {
            name: "program".to_string(),
            text: program.to_string(),
        };
        let project = Project::new(file, Vec::new()).unwrap();
        for wanted in [None, Some(vec![]), Some(vec![2, 5, 9]), Some(vec![1])] {
            let mut pictures = Vec::new();
            let mut keep = |number: usize, picture: Taken| {
                let is_wanted = match &wanted {
                    Some(wanted) => wanted.contains(&(number as i64)),
                    None => number == 5,
                };
                Ok(is_wanted.then(|| {
                    pictures.push(picture.seen().png());
                    format!("image {}", pictures.len())
                }))
            };
            let rehearsal = Rehearsal {
                ticks: 5,
                size: Size::Of(5, 3),
                limit: None,
            };
            let answer = rehearse(&project, rehearsal, None, in_short, Some(&mut keep)).unwrap();
            let mut arguments = vec![
                ("program", text(program)),
                ("size", text("5x3")),
                ("ticks", Json::Int(5)),
            ];
            let numbers = wanted.as_ref().map(|of| Json::list(of, |&n| Json::Int(n)));
            arguments.extend(numbers.map(|of| ("pictures", of)));
            let (data, images) = given(&mut server, "run", Json::object(arguments));
            let whole = answer.json();
            for name in ["findings", "unfinished", "stops", "where"] {
                assert_eq!(data.get(name), whole.get(name), "{program}");
            }
            // What a program with a hole lacks stands beside its ticks (HOLE-02), and at no other one.
            let is_unfinished = data.get("unfinished").is_some();
            assert_eq!(is_unfinished, program.contains('_'), "{program}");
            let ticks = each_tick(&data);
            let of_the_command = whole.get("ticks").and_then(Json::items).unwrap();
            assert_eq!(ticks.len(), of_the_command.len(), "{program}");
            for (number, (tick, whole)) in (1..).zip(ticks.iter().zip(of_the_command)) {
                for name in ["value", "effects", "picture"] {
                    assert_eq!(tick.get(name), whole.get(name), "{program}");
                }
                // Why there is no picture stands where one is wanted, and else at a raster that is none.
                let is_said = match &wanted {
                    Some(wanted) => wanted.contains(&number),
                    None => whole
                        .get("value")
                        .and_then(Json::text)
                        .is_some_and(|of| of.contains('x')),
                };
                let why = whole.get("no_picture").filter(|_| is_said);
                assert_eq!(tick.get("no_picture"), why, "{program}");
            }
            let images: Vec<Vec<u8>> = images.iter().map(|image| bytes(image)).collect();
            assert_eq!(images, pictures, "{program}");
            assert!(program != PICTURES || images.iter().all(|png| png.starts_with(b"\x89PNG")));
        }
    }
    let four = given(&mut server, "run", Json::object([("program", text("1"))])).0;
    assert_eq!(each_tick(&four).len(), 4);
}

/// A program plays beside the server: lines go in, what it gives now can be asked for, and it ends.
#[test]
fn a_program_plays_beside_the_server() {
    let folder = folder("beside");
    let mut server = Server::default().within(&folder).unwrap();
    let none = || Json::object([]);
    for tool in ["look", "stop"] {
        assert!(problem(&mut server, tool, none()).contains("no program plays"));
    }
    let begun = Instant::now();
    for k in 0.. {
        let evening = format!("evening-{k}.fuga");
        let play = || Json::object([("program", text(COUNTS)), ("record", text(&evening))]);
        let (data, _) = given(&mut server, "play", play());
        assert_eq!(data.get("plays"), Some(&Json::Bool(true)));
        assert!(
            data.get("findings")
                .and_then(Json::items)
                .unwrap()
                .is_empty()
        );
        // One plays at a time.
        assert!(problem(&mut server, "play", play()).contains("stop it first"));
        let lines = Json::object([("lines", list(&["flash", "flush", "flash"]))]);
        let (data, _) = given(&mut server, "send", lines);
        let lines = data.get("lines").and_then(Json::items).unwrap();
        let under = |name: &str| {
            let texts = lines.iter().map(|of| of.get(name).and_then(Json::text));
            texts.collect::<Vec<_>>()
        };
        assert_eq!(under("took"), [Some("flash"), None, Some("flash")]);
        assert_eq!(under("refused"), [None, Some("flush"), None]);
        // `show` has two ticks for each of the program, and the first of them comes before it.
        let taken = [&lines[0], &lines[2]].map(|of| {
            let count = |name: &str| of.get(name).and_then(Json::int).unwrap();
            (count("at"), count("after"))
        });
        assert!(taken.iter().all(|(at, after)| (at + 1) / 2 >= *after));
        if taken.iter().all(|(at, after)| (at + 1) / 2 == *after) {
            break;
        }
        // Where the computer stood still, the program has left out ticks, as its recording says, and it plays once more.
        given(&mut server, "stop", none());
        let recording = std::fs::read_to_string(folder.join(&evening)).unwrap();
        let has_stood = recording.contains(" :stands ") || recording.contains(" :takes ");
        let has_time = begun.elapsed() < Duration::from_secs(60);
        assert!(has_stood && has_time, "{taken:?}\n{recording}");
    }
    let number = |data: &Json| data.get("tick").and_then(Json::int).unwrap();
    // Time goes on without anyone asking.
    let first = given(&mut server, "look", none()).0;
    let mut later = first.clone();
    while number(&later) < number(&first) + 3 {
        std::thread::sleep(Duration::from_millis(5));
        later = given(&mut server, "look", none()).0;
    }
    let (last, _) = given(&mut server, "stop", none());
    assert!(number(&last) >= number(&later));
    assert_eq!(last.get("plays"), Some(&Json::Bool(false)));
    // It has counted both, as a rehearsal does.
    let recording = format!("{COUNTS}\n;; @ 0 flash\n;; @ 0 flash");
    let program = fugator::Program::new(&recording);
    let fugator::Outcome::Values { ticks, .. } =
        fugator::run(&program, &Recording::of_block(&recording, 3))
    else {
        panic!();
    };
    let value = in_short(&ticks[2].value.clone().unwrap());
    assert_eq!(last.get("value").and_then(Json::text), Some(value.as_str()));
    assert!(problem(&mut server, "look", none()).contains("no program plays"));
    std::fs::remove_dir_all(folder).unwrap();
}

/// A line for a program of several modules names what is in one of them by its name (MOD-21), also in the version that
/// a swap brings. A module without a point in its name keeps that, whatever another one is called.
#[test]
fn a_line_names_what_is_in_a_module() {
    let mut server = Server::default();
    let program = |of: &str| {
        let block = format!(
            "(module a)\n(use b.c b-c d)\n(Control k :default 0.0)\n(control k)\n;; ---\n(module b.c)\n\
             ;; ---\n(module b-c)\n(defop {of} [] -> Float 0.25)\n;; ---\n(module d)"
        );
        Json::object([("program", text(&block))])
    };
    for (tool, of) in [("play", "viertel"), ("swap", "teil")] {
        let (data, _) = given(&mut server, tool, program(of));
        assert!(data.get("kept").is_none(), "{data}");
        // The module of the Control sees it, and `achtel` nobody (ADR-0186).
        let lines = [&format!("b-c/{of}"), of, "achtel"].map(|name| format!("k ({name})"));
        let lines = lines.each_ref().map(String::as_str);
        let (data, _) = given(&mut server, "send", Json::object([("lines", list(&lines))]));
        let answers = data.get("lines").and_then(Json::items).unwrap();
        let took = answers.iter().map(|of| of.get("took").is_some());
        assert_eq!(took.collect::<Vec<_>>(), [true, true, false], "{data}");
    }
    given(&mut server, "stop", Json::object([]));
}

/// Another version takes the place of the one that plays, or the answer says why not. The recording
/// gives the same run again.
#[test]
fn a_program_changes_while_it_plays() {
    let folder = folder("changes");
    let mut server = Server::default().within(&folder.join("show")).unwrap();
    // The recording lies in that folder, too, and is none of its modules.
    let version =
        |program: &str| Json::object([("program", text(program)), ("others", list(&["."]))]);
    let one = "(let [n (+ (prev n 0) 1)] n)";
    let two = "(let [n (+ (prev n 0) 1)] (* 1000 n))";
    assert!(problem(&mut server, "swap", version(two)).contains("no program plays"));
    let play = [("program", text(one)), ("record", text("evening.fuga"))];
    given(&mut server, "play", Json::object(play));

    let (data, _) = given(&mut server, "swap", version("(+ 1 true)"));
    assert!(data.get("kept").is_some(), "{data}");
    let findings = data.get("findings").and_then(Json::items).unwrap();
    assert_eq!(findings[0].get("error"), Some(&Json::Bool(true)));
    assert_eq!(data.get("plays"), Some(&Json::Bool(true)));

    let (data, _) = given(&mut server, "swap", version(two));
    let from = data.get("swapped").and_then(Json::int).unwrap();
    assert!(from > 1);

    // What would get lost needs a word, and what cannot stand in the recording is no version of it.
    let (data, _) = given(&mut server, "swap", version("7"));
    assert!(data.get("kept").is_some(), "{data}");
    let (data, _) = given(&mut server, "swap", version("\"\n;; === swap 1\n\""));
    assert!(data.get("kept").is_some(), "{data}");
    problem(&mut server, "swap", version("\"\n;; @ 0 k\n\""));
    let last = given(&mut server, "look", Json::object([])).0;
    let sure = [("program", text("7")), ("confirm", Json::Bool(true))];
    let (data, _) = given(&mut server, "swap", Json::object(sure));
    let until = data.get("swapped").and_then(Json::int).unwrap();
    let number = last.get("tick").and_then(Json::int).unwrap();
    given(&mut server, "stop", Json::object([]));
    // Where the computer stood still, the program has left out ticks, which count for the place of a swap only.
    let recording = std::fs::read_to_string(folder.join("show/evening.fuga")).unwrap();
    let has_stood = recording.contains(" :stands ") || recording.contains(" :takes ");
    let is_there = number < until && (number >= from || has_stood);
    assert!(is_there, "{from} {number} {until}\n{recording}");

    let run = [("file", text("evening.fuga")), ("ticks", Json::Int(until))];
    let (data, _) = given(&mut server, "run", Json::object(run));
    let ticks = each_tick(&data);
    assert_eq!(ticks[number as usize - 1].get("value"), last.get("value"));
    std::fs::remove_dir_all(folder).unwrap();
}

/// The picture is that of the tick that the data show.
#[test]
fn a_picture_belongs_to_its_tick() {
    let mut server = Server::default();
    let play = [("program", text(PICTURES)), ("size", text("5x3"))];
    given(&mut server, "play", Json::object(play));
    for _ in 0..5 {
        let (data, images) = given(&mut server, "look", Json::object([]));
        assert_eq!(data.get("picture").and_then(Json::text), Some("image 1"));
        let number = data.get("tick").unwrap().clone();
        let run = [
            ("program", text(PICTURES)),
            ("size", text("5x3")),
            ("ticks", number),
        ];
        let (_, expected) = given(&mut server, "run", Json::object(run));
        assert_eq!(images, expected);
    }
    // Why there is none it says of a raster, and of no other value.
    for (program, is_a_raster) in [("(generate (rel 1.0) (fn [p] 1))", true), ("1", false)] {
        given(&mut server, "stop", Json::object([]));
        let play = [("program", text(program)), ("size", text("5x3"))];
        given(&mut server, "play", Json::object(play));
        let (data, images) = given(&mut server, "look", Json::object([]));
        assert!(images.is_empty());
        assert!(data.get("value").is_some());
        assert_eq!(data.get("no_picture").is_some(), is_a_raster, "{data}");
    }
}

/// CUE-49: as long as Panic is on, the picture is black, whatever its tick gives.
#[test]
fn panic_makes_the_picture_black() {
    let mut server = Server::default();
    let play = [("program", text(PICTURES)), ("size", text("5x3"))];
    given(&mut server, "play", Json::object(play));
    let mut seen = Vec::new();
    for is_on in [true, false, true] {
        let panic = Json::object([("lines", list(&["(Panic)"]))]);
        given(&mut server, "send", panic);
        let ends = Instant::now() + Duration::from_secs(60);
        let (data, images) = loop {
            let (data, images) = given(&mut server, "look", Json::object([]));
            assert!(data.get("plays").is_some(), "{data}");
            if data.get("dark").is_some() == is_on {
                break (data, images);
            }
            assert!(Instant::now() < ends, "{data}");
        };
        assert_eq!(data.get("picture").and_then(Json::text), Some("image 1"));
        seen.push(images);
    }
    assert_eq!(seen[0], seen[2]);
    assert_ne!(seen[0], seen[1]);
}

/// A program with an error, or one that the engine cannot go on with, plays no more, and says why; then
/// another one can play.
#[test]
fn a_program_that_ends_by_itself_says_why() {
    let mut server = Server::default();
    let later = "(let [n (+ (prev n 0) 1)] (count (flatten [(range (if (< n 3) 1 2000000000))])))";
    for (program, name) in [("(", "findings"), ("(Pen)", "stops"), (later, "stops")] {
        let play = Json::object([("program", text(program))]);
        let mut data = given(&mut server, "play", play).0;
        // Sent to nobody.
        let lines = Json::object([("lines", list(&["a 1", "b 2"]))]);
        while data.get("plays") == Some(&Json::Bool(true)) {
            data = given(&mut server, "send", lines.clone()).0;
        }
        let of = data
            .get(name)
            .unwrap_or_else(|| panic!("{program}: {data}"));
        assert!(of.items().is_none_or(|findings| findings.len() == 1));
    }
}

/// An empty folder for a test, with a link out of it where there are links.
fn folder(name: &str) -> PathBuf {
    let folder = std::env::temp_dir().join(format!("fugator-{}-mcp-{name}", std::process::id()));
    std::fs::create_dir_all(folder.join("show/lib")).unwrap();
    std::fs::write(folder.join("secret.fuga"), "1").unwrap();
    std::fs::write(
        folder.join("show/a.fuga"),
        "(use b)\n(+ (f 1) (control k))\n(Control k :default 0)",
    )
    .unwrap();
    std::fs::write(
        folder.join("show/lib/b.fuga"),
        "(module b)\n(defop f [(x Int)] -> Int x)",
    )
    .unwrap();
    folder
}

/// Files are named in the folder of the server, and nothing outside of it is read or written.
#[test]
fn files_lie_in_the_folder_of_the_server() {
    let folder = folder("files");
    let show = folder.join("show");
    let mut server = Server::default().within(&show).unwrap();
    let files = |file: &str, others: &[&str]| {
        Json::object([("file", text(file)), ("others", list(others))])
    };
    for others in [&["lib"][..], &["lib/b.fuga"], &["lib/../lib", "a.fuga"]] {
        let (data, _) = given(&mut server, "run", files("a.fuga", others));
        assert!(
            data.get("findings")
                .and_then(Json::items)
                .unwrap()
                .is_empty(),
            "{data}"
        );
        assert_eq!(each_tick(&data).len(), 4);
    }
    let secret = folder.join("secret.fuga");
    let mut lies_outside = |name: &str| {
        for files in [files(name, &[]), files("a.fuga", &[name])] {
            let problem = problem(&mut server, "run", files);
            assert!(
                problem.contains("there is none in the folder"),
                "{name}: {problem}"
            );
        }
    };
    lies_outside("../secret.fuga");
    lies_outside(secret.to_str().unwrap());
    lies_outside("lib/../../secret.fuga");
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(&secret, show.join("link.fuga")).unwrap();
        lies_outside("link.fuga");
        // One that a folder holds is not read either.
        std::fs::create_dir(show.join("links")).unwrap();
        std::os::unix::fs::symlink(&secret, show.join("links/c.fuga")).unwrap();
        let links = problem(&mut server, "run", files("a.fuga", &["links"]));
        assert!(links.contains("there is none in the folder"), "{links}");
    }
    let no_file = problem(&mut server, "run", files("c.fuga", &[]));
    assert!(no_file.starts_with("c.fuga: "), "{no_file}");
    // Whether a file is there that lies outside, the client does not learn.
    let nowhere = problem(&mut server, "run", files("../nowhere.fuga", &[]));
    let elsewhere = problem(&mut server, "run", files("../secret.fuga", &[]));
    assert_eq!(nowhere.replace("nowhere", "secret"), elsewhere);
    // A finding names its file as the client can.
    std::fs::write(show.join("lib/d.fuga"), "(not 1)").unwrap();
    let (data, _) = given(&mut server, "run", files("lib/d.fuga", &[]));
    let findings = data.get("findings").and_then(Json::items).unwrap();
    let file = findings[0].get("file").and_then(Json::text).unwrap();
    assert_eq!(Path::new(file), Path::new("lib/d.fuga"));

    // A recording is a new file there, and gives the same run again.
    let record = |name: &str| {
        Json::object([
            ("file", text("a.fuga")),
            ("others", list(&["lib"])),
            ("record", text(name)),
        ])
    };
    for name in [
        "../new.fuga",
        "new.txt",
        "a.fuga",
        "",
        "..",
        "no/new.fuga",
        ".fuga/",
    ] {
        problem(&mut server, "play", record(name));
    }
    given(&mut server, "play", record("lib/new.fuga"));
    let lines = Json::object([("lines", list(&["k 7", "k 8.0"]))]);
    given(&mut server, "send", lines);
    let mut last = given(&mut server, "look", Json::object([])).0;
    while last.get("tick").and_then(Json::int) < Some(20) {
        last = given(&mut server, "look", Json::object([])).0;
    }
    let last = given(&mut server, "stop", Json::object([])).0;
    let again = Json::object([
        ("file", text("lib/new.fuga")),
        ("ticks", last.get("tick").unwrap().clone()),
    ]);
    let again = given(&mut server, "run", again).0;
    let ticks = again.get("ticks").and_then(Json::items).unwrap();
    assert_eq!(ticks.last().unwrap().get("value"), last.get("value"));
    let written = std::fs::read_to_string(show.join("lib/new.fuga")).unwrap();
    // On a busy computer it also has a line for each time in which that has stood still, or in which a tick has taken long.
    let lines = written.lines().filter(|line| line.starts_with(";; @ "));
    let is_of_the_time = |line: &&str| line.contains(" :stands ") || line.contains(" :takes ");
    let of_the_client = lines.filter(|line| !is_of_the_time(line));
    assert_eq!(of_the_client.count(), 1, "{written}");
    assert!(!folder.join("new.fuga").exists());

    // Without a folder there are no files.
    let mut server = Server::default();
    problem(&mut server, "run", files("a.fuga", &[]));
    problem(
        &mut server,
        "play",
        Json::object([("program", text("1")), ("record", text("n.fuga"))]),
    );
    assert!(Server::default().within(&folder.join("nowhere")).is_err());
    std::fs::remove_dir_all(folder).unwrap();
}

#[test]
fn a_tool_says_what_is_wrong_with_its_arguments() {
    let mut server = Server::default();
    let program = ("program", text("1"));
    for (tool, arguments, names) in [
        ("run", vec![], "either"),
        ("run", vec![program.clone(), ("file", text("a"))], "either"),
        (
            "run",
            vec![program.clone(), ("lines", list(&[]))],
            "\"lines\"",
        ),
        (
            "run",
            vec![program.clone(), ("ticks", Json::Int(0))],
            "\"ticks\"",
        ),
        (
            "run",
            vec![program.clone(), ("ticks", Json::Int(601))],
            "\"ticks\"",
        ),
        (
            "run",
            vec![program.clone(), ("ticks", text("4"))],
            "\"ticks\"",
        ),
        (
            "run",
            vec![program.clone(), ("pictures", list(&["1"]))],
            "\"pictures\"",
        ),
        (
            "run",
            vec![program.clone(), ("pictures", Json::list(1..10, Json::Int))],
            "\"pictures\"",
        ),
        ("run", vec![program.clone(), ("size", text("5"))], "size"),
        (
            "run",
            vec![program.clone(), ("size", text("2049x2048"))],
            "size",
        ),
        ("play", vec![program.clone(), ("size", text("1x0"))], "size"),
        (
            "run",
            vec![program.clone(), ("others", text("a"))],
            "\"others\"",
        ),
        ("run", vec![("program", Json::Int(1))], "\"program\""),
        ("send", vec![], "\"lines\""),
        (
            "send",
            vec![("lines", Json::list(1..2, Json::Int))],
            "\"lines\"",
        ),
        ("look", vec![program.clone()], "\"program\""),
        (
            "swap",
            vec![program.clone(), ("confirm", Json::Int(1))],
            "\"confirm\"",
        ),
        (
            "swap",
            vec![program.clone(), ("size", text("5x3"))],
            "\"size\"",
        ),
    ] {
        let problem = problem(&mut server, tool, Json::object(arguments));
        assert!(problem.contains(names), "{tool}: {problem}");
    }
    // The largest that is allowed.
    let most = Json::object([
        program,
        ("ticks", Json::Int(600)),
        ("pictures", Json::list(1..9, Json::Int)),
        ("size", text("2048x2048")),
    ]);
    let (data, _) = given(&mut server, "run", most);
    assert_eq!(each_tick(&data).len(), 600);
}

/// What a tool says it takes, it takes: a value of the type that its schema names, and no other.
#[test]
fn a_schema_says_what_a_tool_takes() {
    let mut server = Server::default();
    let listed = asked(&mut server, "tools/list", "{}");
    let tools = listed.get("result").and_then(|of| of.get("tools"));
    let mut says: Vec<(String, Json)> = Vec::new();
    for tool in tools.and_then(Json::items).unwrap() {
        let tool_name = tool.get("name").and_then(Json::text).unwrap();
        let properties = tool.get("inputSchema").and_then(|of| of.get("properties"));
        let Some(Json::Object(properties)) = properties else {
            panic!("{tool}");
        };
        // What it needs it asks for by name.
        let (_, data, _) = called(&mut server, tool_name, Json::object([]));
        let needs = properties.iter().filter(|(name, _)| {
            let asks = format!("it takes \"{name}\"");
            data.text().is_some_and(|of| of.starts_with(&asks))
        });
        let needs = Json::list(needs, |(name, _)| name.as_str().into());
        let required = tool.get("inputSchema").and_then(|of| of.get("required"));
        assert_eq!(required, Some(&needs), "{tool_name}");
        for (name, schema) in properties {
            let is = |schema: &Json, kind: &str| schema.get("type") == Some(&text(kind));
            let one_of = schema.get("enum").and_then(Json::items);
            let of = |schema: &Json| match is(schema, "string") {
                true => one_of.map_or(text("1"), |of| of[0].clone()),
                false if is(schema, "boolean") => Json::Bool(true),
                false => Json::Int(1),
            };
            let value = match schema.get("items") {
                Some(items) => Json::list([items], of),
                None => of(schema),
            };
            let others = [
                text("1"),
                Json::Int(1),
                list(&["1"]),
                Json::list([1], Json::Int),
                Json::Bool(true),
                Json::Null,
            ];
            let refused = format!("\"{name}\" is ");
            for other in others.into_iter().chain([value.clone()]) {
                let given = Json::object([(name.as_str(), other.clone())]);
                let (_, data, _) = called(&mut server, tool_name, given);
                let is_refused = data.text().is_some_and(|of| of.starts_with(&refused));
                assert!(data.text().is_none_or(|of| !of.contains('{')), "{data}");
                assert_eq!(is_refused, other != value, "{tool_name}: {name} {other}");
            }
            // Each thing is described once, and as itself.
            match says.iter().find(|(of, _)| of == name) {
                Some((_, before)) => assert_eq!(before, schema),
                None => {
                    assert!(says.iter().all(|(_, of)| of != schema), "{name}");
                    says.push((name.clone(), schema.clone()));
                }
            }
        }
    }
}

/// An answer has a bound: of a long value only how it begins, no picture that is too large, and no further
/// tick once the time is over.
#[test]
fn an_answer_stays_small() {
    let mut server = Server::default();
    let long = "(let [xs (range 5000)] (do (send xs -> a) xs))";
    let (data, _) = given(&mut server, "run", Json::object([("program", text(long))]));
    let whole = Project::new(
        File {
            name: String::new(),
            text: long.to_string(),
        },
        Vec::new(),
    );
    let rehearsal = Rehearsal {
        ticks: 4,
        size: Size::Unknown,
        limit: None,
    };
    let whole = rehearse(&whole.unwrap(), rehearsal, None, in_short, None).unwrap();
    let ticks = each_tick(&data);
    assert_eq!(ticks.len(), whole.ticks.len());
    for (tick, whole) in ticks.iter().zip(&whole.ticks) {
        let effects = tick.get("effects").and_then(Json::items).unwrap();
        for (brief, end, whole) in [
            (tick.get("value"), "…", whole.value.as_ref()),
            (effects.first(), "…->a", Some(&whole.effects[0].0)),
        ] {
            let brief = brief.and_then(Json::text).unwrap();
            let begins = brief.strip_suffix(end).unwrap();
            assert_eq!(begins.chars().count(), 4000);
            assert!(whole.unwrap().starts_with(begins));
        }
    }

    // A raster can be larger than the size that was asked for.
    let raster = |scale: &str| {
        Json::object([
            (
                "program",
                text(&format!("(generate (rel {scale}) (fn [p] 0.5))")),
            ),
            ("size", text("2048x1")),
            ("ticks", Json::Int(1)),
        ])
    };
    for (scale, count) in [("1.0", 1), ("46.0", 0)] {
        let (data, pictures) = given(&mut server, "run", raster(scale));
        assert_eq!(pictures.len(), count);
        let tick = &data.get("ticks").and_then(Json::items).unwrap()[0];
        let named = tick.get("picture").and_then(Json::text).unwrap();
        assert_eq!(named == "image 1", count == 1, "{named}");
    }

    let mut hurried = Server::default().limited(Duration::ZERO);
    let (data, _) = given(&mut hurried, "run", Json::object([("program", text("1"))]));
    assert_eq!(each_tick(&data).len(), 1);
    assert!(data.get("stops").is_some());
}

/// The command that computes the programs of a server apart from it.
fn computes(args: &[&Path]) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_fugator"));
    command.args(["mcp", "--apart"]).args(args);
    command
}

/// A program whose island has so many ticks between two of `main` that nobody waits for the second.
const ENDLESS: &str = "(defisland a :tick 2147483647 :out [(n Int :init 0)] (send 1 -> n))\n1";

fn line_of(id: i64, tool: &str, arguments: Json) -> String {
    let params = Json::object([("name", tool.into()), ("arguments", arguments)]);
    let method = ("method", "tools/call".into());
    Json::object([("id", Json::Int(id)), method, ("params", params)]).to_string()
}

/// A server that computes in other processes answers as one that does not.
#[test]
fn programs_are_computed_apart_from_the_server() {
    let folder = folder("apart");
    let show = folder.join("show");
    let mut alone = Server::default().within(&show).unwrap();
    let mut apart = Apart::new(
        Server::default(),
        computes(&[&show]),
        Duration::from_secs(600),
    );
    let program =
        |text: &str| Json::object([("program", Json::from(text)), ("size", "5x3".into())]);
    for line in [
        line_of(1, "run", program(PICTURES)),
        line_of(2, "run", program("(")),
        line_of(
            3,
            "run",
            Json::object([("file", text("a.fuga")), ("others", list(&["lib"]))]),
        ),
        line_of(4, "run", Json::object([("file", text("../secret.fuga"))])),
        line_of(5, "run", Json::object([])),
        line_of(6, "look", Json::object([])),
        line_of(9, "swap", Json::object([("program", text("1"))])),
        line_of(7, "eat", Json::object([])),
        r#"{"id": 8, "method": "tools/list"}"#.to_string(),
        r#"{"method": "tools/call", "params": {"name": "run"}}"#.to_string(),
        "{".to_string(),
        String::new(),
    ] {
        assert_eq!(apart.answer(&line), alone.answer(&line), "{line}");
    }
    // What plays goes on beside a run, and can be followed by another one.
    let mut ask = |tool: &str, arguments: Json| {
        let answer = apart.answer(&line_of(1, tool, arguments)).unwrap();
        let answer = Json::read(&answer).unwrap();
        let data = answer.get("result").unwrap().get("structuredContent");
        data.cloned().unwrap_or(Json::Null)
    };
    let none = || Json::object([]);
    for _ in 0..2 {
        assert_eq!(
            ask("play", program(COUNTS)).get("plays"),
            Some(&Json::Bool(true))
        );
        ask("send", Json::object([("lines", list(&["flash"]))]));
        assert!(
            ask("swap", Json::object([("program", text(COUNTS))]))
                .get("swapped")
                .is_some()
        );
        assert!(ask("run", program("1")).get("ticks").is_some());
        let number = |data: &Json| data.get("tick").and_then(Json::int).unwrap();
        let first = number(&ask("look", none()));
        let mut last = ask("look", none());
        while number(&last) < first + 3 {
            last = ask("look", none());
        }
        assert_eq!(last.get("value"), ask("stop", none()).get("value"));
        assert_eq!(ask("look", none()), Json::Null);
    }
    std::fs::remove_dir_all(folder).unwrap();
}

/// A program that takes all time, and an engine that breaks down, cost a call and not the server.
#[test]
fn a_program_costs_only_its_own_call() {
    let program = |text: &str| Json::object([("program", Json::from(text))]);
    let problem = |answer: Option<String>| {
        let answer = Json::read(&answer.unwrap()).unwrap();
        let result = answer.get("result").unwrap();
        assert_eq!(result.get("isError"), Some(&Json::Bool(true)), "{answer}");
        let text = result.get("content").and_then(Json::items).unwrap()[0].get("text");
        text.and_then(Json::text).unwrap().to_string()
    };
    let mut hurried = Apart::new(Server::default(), computes(&[]), Duration::from_millis(300));
    let mut broken = Apart::new(
        Server::default(),
        computes(&[Path::new("--no")]),
        Duration::from_secs(600),
    );
    let nowhere = Path::new(env!("CARGO_BIN_EXE_fugator")).with_file_name("nowhere");
    let mut missing = Apart::new(
        Server::default(),
        Command::new(nowhere),
        Duration::from_secs(600),
    );
    for (server, says) in [
        (&mut hurried, "no answer within 0.3 seconds"),
        (&mut broken, "broke down"),
        (&mut missing, "did not start"),
    ] {
        let run = problem(server.answer(&line_of(1, "run", program(ENDLESS))));
        assert!(run.contains(says) && !run.contains("plays"), "{run}");
        let play = problem(server.answer(&line_of(2, "play", program(ENDLESS))));
        assert!(play.contains(says), "{play}");
        let look = problem(server.answer(&line_of(3, "look", Json::object([]))));
        assert!(look.contains("no program plays"), "{look}");
    }
}

/// The process that computes ends with its input, also amid a tick.
#[test]
fn a_process_ends_with_its_input() {
    let mut command = computes(&[]);
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut input = child.stdin.take().unwrap();
    let endless = Json::object([("program", text(ENDLESS))]);
    writeln!(input, "{}", line_of(1, "run", endless)).unwrap();
    std::thread::sleep(Duration::from_millis(200));
    assert!(child.try_wait().unwrap().is_none());
    drop(input);
    let output = child.wait_with_output().unwrap();
    assert!(
        output.status.success() && output.stdout.is_empty(),
        "{output:?}"
    );
}

/// The protocol: both ways to begin, what the tools say of themselves, and every kind of wrong message.
#[test]
fn it_speaks_the_protocol() {
    let mut server = Server::default();
    let revision = r#""_meta": {"io.modelcontextprotocol/protocolVersion": "2026-07-28"}"#;
    for (asks, speaks) in [
        ("2025-06-18", "2025-06-18"),
        ("2025-11-25", "2025-11-25"),
        ("1", "2025-11-25"),
    ] {
        let params = format!(r#"{{"protocolVersion": "{asks}"}}"#);
        let answer = asked(&mut server, "initialize", &params);
        let result = answer.get("result").unwrap();
        assert_eq!(
            result.get("protocolVersion").and_then(Json::text),
            Some(speaks)
        );
        assert!(result.get("serverInfo").is_some() && result.get("capabilities").is_some());
    }
    let discovered = asked(&mut server, "server/discover", &format!("{{{revision}}}"));
    let discovered = discovered.get("result").unwrap();
    assert_eq!(
        discovered.get("supportedVersions"),
        Some(&list(&["2026-07-28"]))
    );
    assert_eq!(discovered.get("resultType"), Some(&text("complete")));
    assert!(discovered.get("ttlMs").is_some());
    let called = asked(
        &mut server,
        "tools/call",
        &format!(r#"{{"name": "run", "arguments": {{"program": "1"}}, {revision}}}"#),
    );
    let called = called.get("result").unwrap();
    assert!(called.get("_meta").is_some() && called.get("ttlMs").is_none());

    let listed = asked(&mut server, "tools/list", "{}");
    let listed = listed.get("result").unwrap();
    assert!(listed.get("_meta").is_none());
    let tools = listed.get("tools").and_then(Json::items).unwrap();
    let names: Vec<_> = tools
        .iter()
        .map(|of| of.get("name").and_then(Json::text))
        .collect();
    assert_eq!(
        names,
        ["run", "play", "swap", "send", "look", "nodes", "stop"].map(Some)
    );
    for tool in tools {
        let schema = tool.get("inputSchema").unwrap();
        assert_eq!(schema.get("type"), Some(&text("object")));
        let Some(Json::Object(properties)) = schema.get("properties") else {
            panic!("{tool}");
        };
        assert!(
            properties
                .iter()
                .all(|(_, of)| of.get("description").is_some())
        );
        let needs = schema.get("required").and_then(Json::items).unwrap();
        assert!(needs.iter().all(|name| {
            properties
                .iter()
                .any(|(of, _)| Some(of.as_str()) == name.text())
        }));
    }
    assert_eq!(
        asked(&mut server, "ping", "{}").get("result"),
        Some(&Json::object([]))
    );

    let mut error = |line: &str| {
        let answer = Json::read(&server.answer(line).unwrap()).unwrap();
        let error = answer
            .get("error")
            .unwrap_or_else(|| panic!("{line}: {answer}"));
        assert!(error.get("message").and_then(Json::text).is_some());
        (
            answer.get("id").unwrap().clone(),
            error.get("code").and_then(Json::int).unwrap(),
        )
    };
    assert_eq!(error("{"), (Json::Null, -32700));
    assert_eq!(error("[]"), (Json::Null, -32600));
    assert_eq!(error(r#"{"id": 3}"#), (Json::Int(3), -32600));
    assert_eq!(
        error(r#"{"id": [], "method": "ping"}"#),
        (Json::Null, -32600)
    );
    assert_eq!(
        error(r#"{"id": 1, "method": "pong"}"#),
        (Json::Int(1), -32601)
    );
    let unknown = r#"{"id": 1, "method": "tools/call", "params": {"name": "eat"}}"#;
    assert_eq!(error(unknown), (Json::Int(1), -32602));
    let other = r#"{"id": 1, "method": "ping", "params": {"_meta": {"io.modelcontextprotocol/protocolVersion": "2"}}}"#;
    assert_eq!(error(other), (Json::Int(1), -32022));
    for no_object in [
        r#""params": []"#,
        r#""params": {"arguments": 1}"#,
        r#""params": {"_meta": "a"}"#,
    ] {
        let line = format!(r#"{{"id": 1, "method": "ping", {no_object}}}"#);
        assert_eq!(error(&line), (Json::Int(1), -32602));
    }
    assert_eq!(error(r#"{"id": 1.5, "method": "ping"}"#).0, Json::Null);
    let refused = Json::read(&server.answer(other).unwrap()).unwrap();
    let data = refused.get("error").and_then(|of| of.get("data")).unwrap();
    assert_eq!(data.get("supported"), Some(&list(&["2026-07-28"])));
    assert_eq!(data.get("requested"), Some(&text("2")));
    // An id comes back as it is, and nothing there is as good as null.
    for id in ["9223372036854775808", "-7", r#""ü""#] {
        let line = format!(r#"{{"id": {id}, "method": "ping", "params": null}}"#);
        let answer = Json::read(&server.answer(&line).unwrap()).unwrap();
        assert_eq!(answer.get("id"), Json::read(id).as_ref());
        assert!(answer.get("result").is_some());
    }
    let look =
        r#"{"id": 1, "method": "tools/call", "params": {"name": "look", "arguments": null}}"#;
    let look = server.answer(look).unwrap();
    assert!(look.contains("no program plays"), "{look}");
    for silent in [
        "",
        "  ",
        r#"{"method": "notifications/initialized"}"#,
        r#"{"method": "ping"}"#,
    ] {
        assert_eq!(server.answer(silent), None, "{silent}");
    }
}

/// The command answers each line with one, and ends with its input, also while a program plays.
#[test]
fn the_command_serves_until_the_input_ends() {
    let folder = folder("serves");
    let served = |args: &[&Path], input: &[u8]| {
        let mut command = Command::new(env!("CARGO_BIN_EXE_fugator"));
        let command = command.arg("mcp").args(args).stdin(Stdio::piped());
        let mut child = command
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        // One that ends at once may not read it.
        let _ = child.stdin.take().unwrap().write_all(input);
        child.wait_with_output().unwrap()
    };
    let input = concat!(
        r#"{"id": 1, "method": "tools/call", "params": {"name": "play", "arguments": "#,
        r#"{"file": "a.fuga", "others": ["lib"]}}}"#,
        "\n\n",
        r#"{"method": "notifications/initialized"}"#,
        "\r\n",
        r#"{"id": 2, "method": "ping"}"#
    );
    let mut input = input.as_bytes().to_vec();
    input.extend_from_slice(b"\n\xff\n");
    let output = served(&[&folder.join("show")], &input);
    assert!(output.status.success(), "{output:?}");
    let answers = String::from_utf8(output.stdout).unwrap();
    let ids: Vec<Json> = answers
        .lines()
        .map(|line| Json::read(line).unwrap().get("id").unwrap().clone())
        .collect();
    assert_eq!(ids, [Json::Int(1), Json::Int(2), Json::Null]);
    assert!(answers.contains(r#""plays": true"#), "{answers}");
    let nowhere = folder.join("nowhere");
    for args in [
        &[nowhere.as_path()][..],
        &[&folder, &folder],
        &[Path::new("--json")],
    ] {
        let refused = served(args, b"");
        assert_eq!(refused.status.code(), Some(2), "{args:?}");
        assert!(!refused.stderr.is_empty() && refused.stdout.is_empty());
        let says_how = String::from_utf8(refused.stderr)
            .unwrap()
            .starts_with("usage: ");
        assert_eq!(says_how, args != [nowhere.as_path()], "{args:?}");
    }
    std::fs::remove_dir_all(folder).unwrap();
}
