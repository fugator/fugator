//! `fugator run` with several files, with pictures and with data as its answer, and what it rests on:
//! a run tick by tick, a program out of files, and a command that answers with data. What a program
//! gives is not stated here (AGENTS.md rule 30): each answer is held against that of `run`.

use std::io::Write;
use std::ops::ControlFlow;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::time::Duration;

use fugator::command::{Answer, At, Placed, Rehearsal, as_text, in_short, rehearse};
use fugator::picture::Picture;
use fugator::project::{File, Project};
use fugator::shown::{shortened_value, shown_value};
use fugator::typeface::Faces;
use fugator::{Outcome, Place, Program, Recording, Size, Texels, Tick, Value, run, run_each};

/// Programs with values and effects, islands, a script and several versions, with records of a
/// module, with an error, a warning and a stop, one that stops in a later tick, and one that leaves the finite numbers.
const TEXTS: &[&str] = &[
    "",
    "(let [n (+ (prev n 0) 1)] n)",
    "(send 1.5 -> somewhere)\n(send 2 -> elsewhere)",
    "(defisland a :tick 240 :out [(e (Events Float))]\n  (let [c (+ (prev c 0.0) 0.1)] (send c -> e)))\n(port a e)",
    "(Control k :default 0.5)\n(control k)\n;; @ 3 k 0.25",
    "(let [n (+ (prev n 0) 1)] n)\n;; === swap 2\n(let [n (+ (prev n 0) 2)] n)",
    "(module a)\n(use b)\n[(P :x 1)]\n;; ---\n(module b)\n(defrecord P (x Int))",
    "(generate (rel 1.0) (fn [p] p.uv.x))",
    "(not 1)\n(not 2)",
    "(let [t (+ (prev t 0) 1)]\n  (reset-when (= t 6) (every 2 t)))",
    "(",
    "(Pen)",
    "(defrecord V (pos Vec2) (color Color))\n(draw (mesh [(V :pos (vec2 -1.0 -1.0) :color (rgb 1.0 0.5 0.0)) (V :pos (vec2 1.0 -0.5) :color (rgb 0.0 0.5 1.0)) (V :pos (vec2 0.0 1.0) :color (rgba 0.0 1.0 0.0 0.5))]))",
    "(let [n (+ (prev n 0) 1)] (count (range (if (< 2 n) 2000000000 n))))",
    "(let [n (+ (prev n 0) 1)] (/ 1.0 (- 3.0 (float n))))",
];

const SIZE: Size = Size::Of(5, 3);

fn program(text: &str) -> Program<'_> {
    Program { text, size: SIZE }
}

/// What a run gives tick by tick, broken off after this many ticks.
fn each(text: &str, ticks: usize, most: usize) -> (Vec<Tick>, Outcome) {
    let mut given = Vec::new();
    let recording = Recording::of_block(text, ticks);
    let outcome = run_each(
        &program(text),
        &Faces::default(),
        &recording,
        None,
        &mut |tick| {
            given.push(tick);
            match given.len() < most {
                true => ControlFlow::Continue(()),
                false => ControlFlow::Break(()),
            }
        },
    );
    (given, outcome)
}

/// A run gives the same ticks whether it gives them one by one or all together, and those before a
/// stop are the ones of a shorter run.
#[test]
fn a_run_tick_by_tick_gives_the_same() {
    let mut later = 0;
    for text in TEXTS {
        let whole = run(&program(text), &Recording::of_block(text, 6));
        let (given, outcome) = each(text, 6, usize::MAX);
        match (&whole, outcome) {
            (
                Outcome::Values { findings, ticks },
                Outcome::Values {
                    findings: same,
                    ticks: none,
                },
            ) => {
                assert_eq!((findings, ticks), (&same, &given), "{text:?}");
                assert!(none.is_empty());
            }
            (Outcome::Stop { .. }, outcome) => {
                assert_eq!(whole, outcome, "{text:?}");
                if !given.is_empty() {
                    later += 1;
                    let shorter = Recording::of_block(text, given.len());
                    let Outcome::Values { ticks, .. } = run(&program(text), &shorter) else {
                        panic!("a shorter run of {text:?} stops too");
                    };
                    assert_eq!(ticks, given, "{text:?}");
                }
            }
            (_, outcome) => {
                assert_eq!(whole, outcome, "{text:?}");
                assert!(given.is_empty(), "{text:?}");
            }
        }
    }
    assert!(later > 0, "no text stops in a later tick");
}

#[test]
fn a_run_ends_where_it_is_broken_off() {
    for text in TEXTS {
        let whole = each(text, 6, usize::MAX).0;
        for most in 1..=6 {
            let given = each(text, 6, most).0;
            assert_eq!(given, whole[..most.min(whole.len())], "{text:?}");
        }
    }
}

/// A raster with more texels than asked for is shown by its size alone, every other value as ever.
#[test]
fn a_large_raster_is_shown_by_its_size() {
    let text = "(generate (rel 1.0) (fn [p] p.uv.x))";
    let value = each(text, 1, 1).0.remove(0).value.expect("a raster");
    let whole = shown_value(&value);
    for (most, is_whole) in [(16, true), (15, true), (14, false), (0, false)] {
        let shown = shortened_value(&value, most);
        assert_eq!(shown == whole, is_whole, "{most}");
        assert_eq!(shown.ends_with("[…]"), !is_whole, "{most}");
        assert_eq!(shown.split('[').next(), whole.split('[').next());
    }
}

fn file(name: &str, text: &str) -> File {
    File {
        name: name.to_string(),
        text: text.to_string(),
    }
}

fn names(project: &Project) -> Vec<&str> {
    project.files().map(|file| file.name.as_str()).collect()
}

/// MOD-33: the program and every module that `use` reaches from it, over others too, each once; and
/// no file that nothing reaches, whether it can be read or not.
#[test]
fn a_project_takes_the_files_it_reaches() {
    let others = || {
        vec![
            file("e", "(module e)\n(use d)"),
            file("d", "(module d)\n(use b c)"),
            file("c", "(module c)\n(use b core d)"),
            file("b", "(module b)"),
            file("open", "(module open"),
            file("core", "(module core"),
            file("no name", "1"),
        ]
    };
    let project = |text: &str| Project::new(file("a", text), others()).unwrap();
    assert_eq!(names(&project("(use d)")), ["a", "d", "b", "c"]);
    assert_eq!(names(&project("(use b)\n(use c)")), ["a", "b", "c", "d"]);
    assert_eq!(names(&project("(use core show)")), ["a"]);
    assert_eq!(names(&project("(module b)")), ["a"]);
    assert_eq!(names(&project("(use d")), ["a"]);
    // The modules of one file lie in one file, and nobody holds two of them twice.
    let project = project("(use here)\n;; ---\n(module here)\n(use b)");
    assert_eq!(names(&project), ["a", "b"]);
}

/// MOD-33: what a module names that the program does not reach is no part of it either.
#[test]
fn a_module_that_is_not_reached_takes_no_file() {
    let others = vec![file("c", "(module c)"), file("open", "(module d")];
    let program = "(use a)\n;; ---\n(module a)\n;; ---\n(module b)\n(use c d)";
    let project = Project::new(file("a", program), others.clone()).unwrap();
    assert_eq!(names(&project), ["a"]);
    let project = Project::new(file("a", &program.replace("(use a)", "(use b)")), others).unwrap();
    assert_eq!(names(&project), ["a", "open"]);
}

/// READ-02: in a module of its own file, a line that would divide a block is a comment.
#[test]
fn a_file_is_one_module() {
    let text = "(module b)\n;; ---\n\n(defrecord P\n  ;; === swap 1\n  (x Int))\r\n;; =====\r\n(use c)\n;; @ 1 k 2";
    let program = file("a", "(use b)\n[(P :x 1)]");
    let project = Project::new(
        program.clone(),
        vec![file("b", text), file("c", "(module c)")],
    );
    let project = project.unwrap();
    assert_eq!(names(&project), ["a", "b", "c"]);
    let plain = text.replace(";; ---", ";").replace(";; ===", "; ");
    let same = Project::new(
        program.clone(),
        vec![file("b", &plain), file("c", "(module c)")],
    );
    let same = answer(&same.unwrap(), 2);
    assert_eq!(answer(&project, 2), same);
    assert_eq!(same.ticks.len(), 2);

    let text = "(module b)\n(defop f [] -> String \"\n;; ---\n\")";
    let problem = Project::new(program, vec![file("b", text)]).unwrap_err();
    assert!(problem.starts_with("b:"), "{problem}");
    assert!(Project::new(file("a", "1"), vec![file("b", text)]).is_ok());
}

/// MOD-33: the module that reads what comes in is none that the program reaches, so it changes nothing about it. A
/// program of one module needs none, and a text that cannot be read or holds several versions gets none.
#[test]
fn a_program_performs_as_it_is() {
    let of = |text: &str, others: &[File]| {
        let project = Project::new(file("a", text), others.to_vec()).unwrap();
        (answer(&project, 3), project.clone().performing(), project)
    };
    let b = [file("b", "(module b)\n(use c)\n(defrecord P (x Int))")];
    for text in [
        "(use b)\n[(P :x 1)]",
        "(module b)\n(use b)\n1",
        "(module (a b))\n(use b)\n(P 1)",
        "(use b :only [Q])\n(prev 1 1)",
        // The name of a module that is not there stays free, so that its finding stays (MOD-46).
        "(use b)\n(use outside)\n1",
        "(use b)\n(use outside :only [x])\n1",
        "(use b)\n1\n;; ---\n(module c)\n(use outside)",
        "(use c)\n(let [n (+ (prev n 0) 1)] n)\n;; ---\n(module c)\n(use b)\n;; ---\n(module outside)",
    ] {
        let (before, performing, project) = of(text, &b);
        assert_ne!(performing, project, "{text}");
        assert!(performing.text().starts_with(project.text()), "{text}");
        assert_eq!(names(&performing), names(&project), "{text}");
        assert_eq!(answer(&performing, 3), before, "{text}");
    }
    for text in [
        "1",
        "(module b)\n1",
        "(use b",
        "(use c)\n;; ---\n(module c",
        "1\n;; === swap 1\n(use c)\n;; ---\n(module c)",
    ] {
        let (_, performing, project) = of(text, &b);
        assert_eq!(performing, project, "{text}");
    }
}

/// Two files with one name in their `(module …)` both belong to it, as MOD-41 finds that.
#[test]
fn a_project_takes_every_file_with_the_name() {
    let others = vec![file("one", "(module b)"), file("two", "(module b)")];
    let project = Project::new(file("a", "(use b)"), others).unwrap();
    assert_eq!(names(&project), ["a", "one", "two"]);
}

/// A file that cannot be read is taken where a `use` names what it says it is and no other file is
/// that, and nothing stands behind it, so that its error is found in it.
#[test]
fn a_project_shows_the_file_that_cannot_be_read() {
    let broken = "\n( module\tb)\n)\n(defop";
    let others = vec![
        file("other", "(module x)\n)\n; as (module b) does"),
        file("broken", broken),
        file("c", "(module c)"),
    ];
    let project = Project::new(file("a", "(use b c)"), others.clone()).unwrap();
    assert_eq!(names(&project), ["a", "broken"]);
    let Outcome::Error { findings } = run(&program(project.text()), &Recording::ticks(1)) else {
        panic!("a text with a bracket too many can be read");
    };
    let Outcome::Error { findings: alone } = run(&program(broken), &Recording::ticks(1)) else {
        panic!("a text with a bracket too many can be read");
    };
    let (at, line) = project.place(findings[0].line);
    assert_eq!((at.name.as_str(), line), ("broken", alone[0].line));
    // With a file that can be read and has the name, it is not needed.
    let others = [others, vec![file("b", "(module b)")]].concat();
    let project = Project::new(file("a", "(use b c)"), others).unwrap();
    assert_eq!(names(&project), ["a", "b", "c"]);
}

/// ADR-0076: a line `;; ===` divides whole programs, so no file stands behind them.
#[test]
fn a_program_of_versions_stands_alone() {
    let versions = "(use b)\n1\n;; === restart 1\n";
    let alone = Project::new(file("a", versions), Vec::new()).unwrap();
    assert_eq!(alone.text(), versions);
    let b = file("b", "(module b)");
    let problem = Project::new(file("a", versions), vec![b]).unwrap_err();
    assert!(problem.starts_with("a:"), "{problem}");
}

/// Each line of the block is that line of its file, whatever ends the file before it.
#[test]
fn a_line_of_the_program_is_one_of_a_file() {
    for end in ["", "\n", "\n\n", "\r\n"] {
        let texts = [
            format!("(use b)\n1{end}"),
            format!("(module b)\n(use c)\n{end}"),
            format!("(module c)\n\n;; the last{end}"),
        ];
        let others = vec![file("c", &texts[2]), file("b", &texts[1])];
        let project = Project::new(file("a", &texts[0]), others).unwrap();
        assert_eq!(names(&project), ["a", "b", "c"]);
        let mut lines = (1..).zip(project.text().split('\n'));
        for (name, text) in ["a", "b", "c"].iter().zip(&texts) {
            for (k, line) in (1..).zip(text.split('\n')) {
                let (number, of) = lines.next().unwrap();
                assert_eq!(of, line);
                let (at, place) = project.place(number);
                assert_eq!((at.name.as_str(), place), (*name, k), "{end:?}");
            }
            // The line between two files.
            lines.next();
        }
    }
}

fn answer(project: &Project, ticks: usize) -> Answer {
    let rehearsal = Rehearsal {
        ticks,
        size: SIZE,
        limit: None,
    };
    rehearse(project, rehearsal, None, in_short, None).unwrap()
}

/// A command says what the run says: the same findings, each in its line, and a value for each tick.
#[test]
fn a_rehearsal_answers_what_the_run_gives() {
    for text in TEXTS {
        let project = Project::new(file("a", text), Vec::new()).unwrap();
        let answer = answer(&project, 4);
        let given = each(text, 4, usize::MAX).0;
        let (findings, stops) = match run(&program(text), &Recording::of_block(text, 4)) {
            Outcome::Error { findings } | Outcome::Values { findings, .. } => (findings, None),
            Outcome::Stop {
                reason, findings, ..
            } => (findings, Some(reason)),
        };
        assert_eq!(answer.stops.map(|of| of.says), stops);
        assert_eq!(answer.ticks.len(), given.len());
        for (shown, tick) in answer.ticks.iter().zip(&given) {
            assert_eq!(shown.value, tick.value.as_ref().map(in_short));
            let effects = tick.effects.iter();
            let effects: Vec<_> = effects
                .map(|of| (in_short(&of.value), of.target.clone()))
                .collect();
            assert_eq!(shown.effects, effects);
            assert_eq!(shown.picture, None);
        }
        assert_eq!(answer.findings.len(), findings.len());
        for (placed, finding) in answer.findings.iter().zip(&findings) {
            assert_eq!((&placed.code, placed.line), (&finding.code, finding.line));
            assert_eq!(placed.file, "a");
            assert_eq!(placed.error, finding.is_error());
        }
    }
}

/// Where its time is over, a rehearsal gives the ticks of a shorter one, at least one, and says so.
#[test]
fn a_rehearsal_ends_when_its_time_is_over() {
    for text in TEXTS {
        let project = Project::new(file("a", text), Vec::new()).unwrap();
        for (ticks, limit) in [(4, 0), (1, 0), (4, 3600)] {
            let rehearsal = Rehearsal {
                ticks,
                size: SIZE,
                limit: Some(Duration::from_secs(limit)),
            };
            let limited = rehearse(&project, rehearsal, None, in_short, None).unwrap();
            let shorter = answer(&project, if limit == 0 { 1 } else { ticks });
            assert_eq!(limited.findings, shorter.findings);
            assert_eq!(limited.ticks, shorter.ticks);
            let is_over = limit == 0 && ticks > 1 && !shorter.ticks.is_empty();
            assert_eq!(limited.stops != shorter.stops, is_over, "{text}");
        }
    }
}

/// A finding stands in the file it is found in, in the line it has when that file is read alone.
#[test]
fn a_finding_names_its_file() {
    let wrong = "(module b)\n\n(use nowhere)";
    let alone = answer(&Project::new(file("b", wrong), Vec::new()).unwrap(), 1);
    let project = Project::new(file("a", "(use b)\n1"), vec![file("b", wrong)]).unwrap();
    let together = answer(&project, 1);
    assert!(!alone.findings.is_empty());
    assert_eq!(together.findings, alone.findings);
    assert_eq!(together.ticks, []);
}

/// ADR-0091: the script is that of the program and not that of a module it uses.
#[test]
fn a_rehearsal_takes_the_script_of_the_program() {
    let text = "(use b)\n(Control k :default 0.5)\n(control k)";
    let script = "\n;; @ 3 k 0.25";
    let of = |program: String, module: String| {
        let project = Project::new(file("a", &program), vec![file("b", &module)]).unwrap();
        answer(&project, 4).ticks
    };
    let without = of(text.to_string(), "(module b)".to_string());
    assert_eq!(without.len(), 4);
    let of_the_module = of(text.to_string(), format!("(module b){script}"));
    assert_eq!(of_the_module, without);
    let of_the_program = of(format!("{text}{script}"), "(module b)".to_string());
    assert_ne!(of_the_program, without);
}

/// A folder of its own for a test, taken away at its end.
struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Folder {
        let name = format!("fugator-{}-{name}", std::process::id());
        let path = std::env::temp_dir().join(name);
        std::fs::create_dir_all(&path).unwrap();
        Folder(path)
    }

    fn write(&self, name: &str, text: &str) -> String {
        let path = self.0.join(name);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, text).unwrap();
        path.display().to_string()
    }

    fn path(&self, name: &str) -> String {
        self.0.join(name).display().to_string()
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).expect("the folder of a test can be taken away");
    }
}

fn fugator(args: &[&str]) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_fugator"));
    command.args(args).output().expect("the command starts")
}

/// What a command prints that ends with this status.
fn ends_with(status: i32, args: &[&str]) -> String {
    let output = fugator(args);
    assert_eq!(output.status.code(), Some(status), "{args:?}: {output:?}");
    String::from_utf8(output.stdout).expect("it prints text")
}

fn printed(args: &[&str]) -> String {
    ends_with(0, args)
}

/// The answer with data is that of the rehearsal, wherever the files are named from: each on its own,
/// their folder, or both.
#[test]
fn the_command_answers_with_data() {
    let folder = Folder::new("data");
    let main = folder.write(
        "a.fuga",
        "(use b)\n(defop g [] -> Int (f 1))\n[(g) (prev 1 (g))]",
    );
    let b = folder.write("lib/b.fuga", "(module b)\n(defop f [(x Int)] -> Int x)");
    folder.write("lib/b.txt", "(module b)");
    folder.write("lib/._b.fuga", "(module b)");
    let read = |path: &str| file(path, &std::fs::read_to_string(path).unwrap());
    let project = Project::new(read(&main), vec![read(&b)]).unwrap();
    let expected = format!("{}\n", answer(&project, 3).json());
    let lib = folder.path("lib");
    let top = folder.path("");
    for others in [&[&b][..], &[&lib], &[&b, &lib], &[&top, &lib, &main]] {
        let mut args = vec!["run", "--json", "--size", "5x3", "--ticks", "3", &main];
        args.extend(others.iter().map(|path| path.as_str()));
        assert_eq!(printed(&args), expected);
    }
    let mut child = Command::new(env!("CARGO_BIN_EXE_fugator"))
        .args(["run", "--json", "--size", "5x3", "--ticks", "3", "-", &lib])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("the command starts");
    let mut stdin = child.stdin.take().expect("it has an input");
    stdin.write_all(project.program().text.as_bytes()).unwrap();
    drop(stdin);
    let output = child.wait_with_output().unwrap();
    let project = Project::new(file("-", &project.program().text), vec![read(&b)]).unwrap();
    let expected = format!("{}\n", answer(&project, 3).json());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), expected);
}

/// What has no path of its own, such as a pipe, can be read all the same.
#[cfg(unix)]
#[test]
fn the_command_reads_a_pipe() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_fugator"))
        .args(["run", "/dev/stdin"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("the command starts");
    let mut stdin = child.stdin.take().expect("it has an input");
    stdin.write_all(b"1").unwrap();
    drop(stdin);
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap().lines().count(), 4);
}

/// A picture for each tick in which the program gives one, as the file says it is, and the answer
/// names it; a tick without one has its value.
#[test]
fn the_command_writes_the_pictures() {
    let folder = Folder::new("pictures");
    let text = "(let [n (+ (prev n 0) 1)] (generate (rel 1.0) (fn [p] (* p.uv.x (float n)))))";
    let main = folder.write("a.fuga", text);
    let out = folder.path("some/where");
    let args = ["run", &main, "--pictures", &out, "--size", "5x3"];
    let lines = printed(&args);
    let given = each(text, 4, usize::MAX).0;
    assert_eq!(given.len(), 4);
    assert_eq!(lines.lines().count(), 4);
    let data = printed(&[&args[..], &["--json"]].concat());
    for (number, (tick, line)) in (1..).zip(given.iter().zip(lines.lines())) {
        let path = Path::new(&out).join(format!("{number:06}.png"));
        assert!(line.ends_with(&path.display().to_string()), "{line}");
        let name = format!("{number:06}.png\"}}");
        assert!(data.contains(&name), "{data}");
        let picture = tick.value.as_ref().and_then(|of| Picture::of(of).ok());
        let picture = picture.expect("the program gives a picture");
        assert_eq!(std::fs::read(&path).unwrap(), picture.png());
    }
    assert_eq!(std::fs::read_dir(&out).unwrap().count(), 4);

    let main = folder.write("b.fuga", "7");
    let out = folder.path("nothing");
    let args = ["run", &main, "--pictures", &out];
    // Why there is none stands there once, and not for each tick.
    let lines = printed(&args);
    let why: Vec<&str> = lines
        .lines()
        .filter(|of| of.starts_with("picture "))
        .collect();
    assert_eq!(why.len(), 1, "{lines}");
    assert!(why[0].contains("tick 1 ") && why[0].contains("no raster"));
    assert_eq!(lines.lines().count(), 5);
    let data = printed(&[&args[..], &["--json"]].concat());
    assert_eq!(data.matches("\"no_picture\": ").count(), 4, "{data}");
    assert_eq!(std::fs::read_dir(&out).unwrap().count(), 0);
    // Who asks for no picture hears of none.
    let asks = |more: &[&str]| printed(&[&["run", &main], more].concat());
    assert!(!asks(&[]).contains("picture") && !asks(&["--json"]).contains("picture"));
}

/// Pictures before a stop are there, and so the answer names them.
#[test]
fn the_command_names_the_pictures_before_a_stop() {
    let folder = Folder::new("stop");
    let text =
        "(let [n (+ (prev n 0) 1)] (generate (rel (/ 1.0 (- 3.0 (float n)))) (fn [p] p.uv.x)))";
    let main = folder.write("a.fuga", text);
    let out = folder.path("out");
    let lines = ends_with(1, &["run", &main, "--pictures", &out, "--size", "8x8"]);
    let count = std::fs::read_dir(&out).unwrap().count();
    assert!(count > 0, "{lines}");
    assert_eq!(lines.lines().count(), count + 1, "{lines}");
    let stops = lines.lines().last().unwrap();
    assert!(stops.starts_with("stops ") && stops.ends_with(&format!(", after tick {count}")));

    // Where those ticks have none, it says why.
    let main = folder.write("b.fuga", &text.replace("p.uv.x", "1"));
    let out = folder.path("none");
    let lines = ends_with(1, &["run", &main, "--pictures", &out, "--size", "8x8"]);
    let [why, stops] = lines.lines().collect::<Vec<_>>()[..] else {
        panic!("{lines}");
    };
    assert!(why.starts_with("picture  none from tick 1 on: "), "{lines}");
    assert!(stops.starts_with("stops "), "{lines}");
}

/// A finding names its file in a line of text where the program has several, and in none where it is
/// one.
#[test]
fn a_line_of_text_names_the_file_where_there_are_several() {
    let folder = Folder::new("text");
    let main = folder.write("a.fuga", "(use b)\n1");
    let b = folder.write("b.fuga", "(module b)\n\n(use nowhere)");
    let project = |of: &str, others: &[&str]| {
        let read = |path: &str| file(path, &std::fs::read_to_string(path).unwrap());
        let others = others.iter().map(|path| read(path)).collect();
        answer(&Project::new(read(of), others).unwrap(), 4)
    };
    let several = project(&main, &[&b]).findings;
    let one = project(&b, &[]).findings;
    assert!(!several.is_empty() && !one.is_empty());
    let lines = |findings: &[Placed], many: bool| -> String {
        let line = |of: &Placed| match many {
            true => format!("finding  {} {} line {}\n", of.code, of.file, of.line),
            false => format!("finding  {} line {}\n", of.code, of.line),
        };
        findings.iter().map(line).collect()
    };
    assert_eq!(ends_with(1, &["run", &main, &b]), lines(&several, true));
    assert_eq!(ends_with(1, &["run", &b]), lines(&one, false));
}

/// Programs at which the engine stops because of one place, with the word and the line of it.
const PLACES: &[(&str, &str, u32)] = &[
    // Names, the first of two, one in a later version, and a type.
    ("(+ 1\n   (hel 2))", "hel", 2),
    ("(generate (rel 1.0)\n  (fn [p] (* p.uv.x hel)))", "hel", 2),
    ("(+ (hal 1)\n   (hel 2))", "hal", 1),
    ("1\n;; === swap 2\n\n(hel 1)", "hel", 4),
    ("\n(defop f [(x Flaot)] -> Float x)", "Flaot", 2),
    // A form that the engine lacks, and an operator whose code it does not know.
    ("(+ 1\n   (Keep 2))", "Keep", 2),
    (
        "(+ 1 (f 1))\n(defnative f [(x Int)] -> Int\n  :crate \"a\" :symbol \"f\")",
        "f",
        2,
    ),
    // A name in a step that is a chain, which is written out before.
    (
        "(sequence\n  (wait 0.1)\n  (|> (hel 1)\n    (send -> p)))",
        "hel",
        3,
    ),
    // A score as a value, and a clip that computes.
    ("(+ 1\n  (count\n    (clips (score []))))", "clips", 3),
    (
        "(Timeline t\n  (Track licht\n    (Clip (fn [t] 0.5) 0:02)))\n(track t.licht (seconds 5.0) :else 0.0)",
        "Clip",
        3,
    ),
    // A call with state in a branch, beside another one, and events of which the text does not show whether they
    // are read.
    (
        "(defop z [] -> Int (let [n (+ (prev n 0) 1)] n))\n(+ (z)\n  (if true (z) 0))",
        "z",
        3,
    ),
    (
        "(defisland a :tick 60 :out [(e (Events Int))] (send 1 -> e))\n\
         (defop g [(x Int)] -> Int\n  (let [y (if true x 0)] (every-when true y)))\n(+ (count (port a e)) (g 1))",
        "every-when",
        3,
    ),
    // Lines of a script: one that is none, a value with an unknown name, and values that a fader, an input,
    // an input with `:from` and a device do not take, whenever their tick comes.
    (
        "(Control k :default 0.5)\n(control k)\n;; @ 0 k 0.7\n;; @ 4 k",
        ";; @ 4 k",
        4,
    ),
    (
        ";; @ 1 k 0.7\n;; @ 4 k hel\n(Control k :default 0.5)\n(control k)",
        ";; @ 4 k hel",
        2,
    ),
    (
        "(Control k :default 0.5)\n;; @ 0 k 0.7\n  ;; @ 4 k true\n(control k)",
        ";; @ 4 k true",
        3,
    ),
    (
        "(defisland w :tick 60 :in [(x Float :init 0.0)] :out [(y Float :init 0.0)] (send x -> y))\n\
         (Control k :default 0.5)\n(+ (control k) (port w y))\n;; @ 90000 k true\n;; @ 99999 w x true",
        ";; @ 99999 w x true",
        5,
    ),
    (
        "(defisland a :tick 60 :out [(x Int :init 0)] (send 1 -> x))\n\
         (defisland b :tick 60 :in [(x Int :from a)] x)\n;; @ 1 b x 5",
        ";; @ 1 b x 5",
        3,
    ),
    // Its readers give the Control its type (SRC-29); what a line of another type does there, the model leaves open.
    (
        "(Control k)\n(Control j)\n(+ (control k :init 0.0) (control j :init 0.0))\n;; @ 0 k true\n\
         ;; @ 0 k 0.5\n;; @ 1 j true",
        ";; @ 1 j true",
        6,
    ),
    (
        "(Pen stift)\n1\n;; @ 1 stift pen 3",
        ";; @ 1 stift pen 3",
        3,
    ),
    // A line that is none between versions, and one of a script beside them.
    ("1\n;; === swop 2\n2", ";; === swop 2", 2),
    ("1\n;; @ 0 k 1\n;; === swap 2\n2", ";; @ 0 k 1", 2),
];

/// Programs that stop, but at none of their lines alone: in a tick.
const NO_PLACES: &[&str] = &[
    "(count (range 2000000000))",
    "(let [n (+ (prev n 0) 1)] (count (range (if (< 1 n) 2000000000 n))))",
];

/// Where a stop comes from one place, it says the word and the line there.
#[test]
fn a_stop_says_where() {
    let folder = Folder::new("where");
    for &(text, word, line) in PLACES {
        let outcome = run(&program(text), &Recording::of_block(text, 4));
        let Outcome::Stop { reason, at, .. } = outcome else {
            panic!("{text:?}: {outcome:?}");
        };
        let word = word.to_string();
        let place = Place {
            word: Some(word.clone()),
            line,
        };
        assert_eq!(at, Some(place), "{text:?}");
        // The command says it, in words and as data.
        let main = folder.write("a.fuga", text);
        let args = ["run", "--size", "5x3", &main];
        let said = ends_with(1, &args);
        let says = format!("stops    {reason}: {word}, line {line}");
        let said = said.lines().last().unwrap();
        assert!(said.starts_with(&says), "{said}");
        let data = ends_with(1, &[&args[..], &["--json"]].concat());
        let says = format!("\"where\": {{\"word\": \"{word}\", \"file\": ");
        assert!(data.contains(&says), "{data}");
        assert!(data.contains(&format!("\"line\": {line}}}")), "{data}");
    }
    let of_its_own = NO_PLACES.iter().map(|&text| (text, text));
    // A script that is not in the text has no place there.
    let control = "(Control k :default 0.5)\n;; @ 1 k 0.5";
    for (text, script) in of_its_own.chain([(control, ";; @ 0 hel")]) {
        let outcome = run(&program(text), &Recording::of_block(script, 4));
        assert!(
            matches!(outcome, Outcome::Stop { at: None, .. }),
            "{outcome:?}"
        );
    }
}

/// A text in quotes is no word of the program.
#[test]
fn a_stop_at_a_text_says_its_line() {
    let text = "(+ 1\n  (\"a{b}\nc\" 2))";
    let outcome = run(&program(text), &Recording::of_block(text, 1));
    let Outcome::Stop { at: Some(at), .. } = outcome else {
        panic!("{outcome:?}");
    };
    let line = 2;
    assert_eq!(at, Place { word: None, line });
}

/// The place of a stop is one in the file where it stands.
#[test]
fn a_stop_names_its_file() {
    let wrong = "(module b)\n(defop f [(x Flaot)] -> Float x)";
    let project = Project::new(file("a", "(use b)\n1"), vec![file("b", wrong)]).unwrap();
    let at = answer(&project, 1).stops.and_then(|of| of.at);
    let at_the_type = At {
        word: Some("Flaot".to_string()),
        file: "b".to_string(),
        line: 2,
    };
    assert_eq!(at, Some(at_the_type));
}

/// A person reads the same number, written as short as it can be, with pictures and without them.
#[test]
fn a_number_is_written_short() {
    let numbers = [0.6, 0.1, -0.0, 16_777_216.0, 1e10, 1e-7, f32::MIN_POSITIVE];
    for x in numbers {
        let short = as_text(&Value::Float(x));
        assert_eq!(short.parse::<f32>().unwrap().to_bits(), x.to_bits());
        assert!(short.len() <= in_short(&Value::Float(x)).len(), "{short}");
    }
    // Also where it stands in another value.
    let list = Value::List(numbers.map(Value::Float).to_vec());
    let raster = Value::Raster {
        size: vec![7, 1],
        texels: Texels::Float(numbers.to_vec()),
    };
    for (whole, short) in [&list, &raster].map(|of| (in_short(of), as_text(of))) {
        let mut rest = short.as_str();
        for x in numbers {
            let written = as_text(&Value::Float(x));
            let at = rest.find(&written);
            rest = &rest[at.unwrap_or_else(|| panic!("{short}: {written}")) + written.len()..];
        }
        assert!(short.len() < whole.len());
    }
    let folder = Folder::new("numbers");
    let main = folder.write("a.fuga", "(do (send 0.6 -> saal) 0.1)");
    let out = folder.path("out");
    let without = printed(&["run", &main]);
    let with = printed(&["run", &main, "--pictures", &out]);
    let played = printed(&["play", &main, "--ticks", "4"]);
    let rehearsal = Rehearsal {
        ticks: 4,
        size: Size::Unknown,
        limit: None,
    };
    let read = file("a", &std::fs::read_to_string(&main).unwrap());
    let project = Project::new(read, Vec::new()).unwrap();
    let answer = rehearse(&project, rehearsal, None, as_text, None).unwrap();
    let expected: Vec<String> = (1..)
        .zip(&answer.ticks)
        .map(|(k, tick)| {
            let (value, target) = &tick.effects[0];
            let own = tick.value.as_ref().unwrap();
            format!("tick {k}   {own}   {value} -> {target}")
        })
        .collect();
    assert_eq!(expected.len(), 4);
    for said in [without, with, played] {
        let ticks = said.lines().filter(|line| line.starts_with("tick "));
        assert_eq!(ticks.collect::<Vec<_>>(), expected);
    }
}

/// The status says whether the program was computed: 1 where it has an error or the engine stops at it.
#[test]
fn the_status_says_whether_it_was_computed() {
    let folder = Folder::new("status");
    for text in TEXTS {
        let main = folder.write("a.fuga", text);
        let outcome = run(&program(text), &Recording::of_block(text, 4));
        let status = match outcome {
            Outcome::Values { .. } => 0,
            Outcome::Error { .. } | Outcome::Stop { .. } => 1,
        };
        for more in [&[][..], &["--json"]] {
            ends_with(status, &[&["run", &main, "--size", "5x3"], more].concat());
        }
        // Versions follow one another only in a rehearsal, and there a line of the script counts.
        if !text.contains(";; ") {
            ends_with(status, &["play", &main, "--size", "5x3", "--ticks", "4"]);
        }
    }
}

/// A call that is not one says how to call it, and one that cannot be carried out what is wrong with
/// what: both end with the status 2 and without an answer.
#[test]
fn the_command_refuses_what_it_cannot_do() {
    let folder = Folder::new("refused");
    let main = folder.write("a.fuga", "(generate (rel 1.0) (fn [p] p.uv.x))");
    let missing = folder.path("missing.fuga");
    let on_a_file = format!("{main}/pictures");
    let usage = "usage: fugator";
    for (args, says) in [
        (&["run"][..], usage),
        (&["walk", &main], usage),
        (&["run", &main, "--size"], usage),
        (&["run", &main, "--size", "5"], "--size"),
        (&["run", &main, "--size", "0x3"], "--size"),
        (&["run", &main, "--size", "5x-3"], "--size"),
        (&["run", &main, "--ticks", "many"], "--ticks"),
        (&["run", &main, "--pictures"], usage),
        (&["run", &main, "--picture", &on_a_file], usage),
        (&["run", &main, "--more"], usage),
        (&["run", &missing], &missing),
        (&["run", &main, &missing], &missing),
        (
            &["run", &main, "--size", "5x3", "--pictures", &on_a_file],
            &on_a_file,
        ),
    ] {
        let output = fugator(args);
        assert_eq!(output.status.code(), Some(2), "{args:?}");
        assert!(output.stdout.is_empty(), "{args:?}");
        let problem = String::from_utf8(output.stderr).unwrap();
        assert!(problem.starts_with(says), "{args:?}: {problem}");
    }
}
