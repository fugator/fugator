//! `fugator run` with several files, with pictures and with data as its answer, and what it rests on:
//! a run tick by tick, a program out of files, and a command that answers with data. What a program
//! gives is not stated here (AGENTS.md rule 30): each answer is held against that of `run`.

use std::io::Write;
use std::ops::ControlFlow;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::time::Duration;

use fugator::command::{Answer, Placed, Rehearsal, in_short, rehearse};
use fugator::picture::Picture;
use fugator::project::{File, Project};
use fugator::shown::{shortened_value, shown_value};
use fugator::{Outcome, Program, Recording, Size, Tick, run, run_each};

/// Programs with values and effects, islands, a script and several versions, with records of a
/// module, with an error, a warning and a stop, and two that stop in a later tick.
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
    "(let [n (+ (prev n 0) 1)] (sqrt (- 2.0 (float n))))",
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
    let outcome = run_each(&program(text), &recording, None, &mut |tick| {
        given.push(tick);
        match given.len() < most {
            true => ControlFlow::Continue(()),
            false => ControlFlow::Break(()),
        }
    });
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
            Outcome::Stop { reason, findings } => (findings, Some(reason)),
        };
        assert_eq!(answer.stops, stops);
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

fn printed(args: &[&str]) -> String {
    let output = fugator(args);
    assert!(output.status.success(), "{args:?}: {output:?}");
    String::from_utf8(output.stdout).expect("it prints text")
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
        let picture = tick.value.as_ref().and_then(Picture::of);
        let picture = picture.expect("the program gives a picture");
        assert_eq!(std::fs::read(&path).unwrap(), picture.png());
    }
    assert_eq!(std::fs::read_dir(&out).unwrap().count(), 4);

    let main = folder.write("b.fuga", "7");
    let out = folder.path("nothing");
    let lines = printed(&["run", &main, "--pictures", &out, "--ticks", "1"]);
    assert_eq!(lines.lines().count(), 1);
    assert_eq!(std::fs::read_dir(&out).unwrap().count(), 0);
}

/// Pictures before a stop are there, and so the answer names them.
#[test]
fn the_command_names_the_pictures_before_a_stop() {
    let folder = Folder::new("stop");
    let text =
        "(let [n (+ (prev n 0) 1)] (generate (rel (/ 1.0 (- 3.0 (float n)))) (fn [p] p.uv.x)))";
    let main = folder.write("a.fuga", text);
    let out = folder.path("out");
    let lines = printed(&["run", &main, "--pictures", &out, "--size", "8x8"]);
    let count = std::fs::read_dir(&out).unwrap().count();
    assert!(count > 0, "{lines}");
    assert_eq!(lines.lines().count(), count + 1, "{lines}");
    assert!(lines.lines().last().unwrap().starts_with("stops "));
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
    assert_eq!(printed(&["run", &main, &b]), lines(&several, true));
    assert_eq!(printed(&["run", &b]), lines(&one, false));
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
