//! `fugator run PROGRAM [--ticks N]` prints what the engine says to a program and nothing else, and
//! refuses a wrong call. What a program gives is not stated here (AGENTS.md rule 30): each answer is
//! held against that of `run`.

use std::io::Write;
use std::process::{Command, Output, Stdio};

use fugator::shown::readable_value;
use fugator::unfinished::{Unfinished, unfinished};
use fugator::{Finding, Outcome, Place, Program, Recording, run};

/// Programs with values and effects, with findings beside values, with errors, with a stop, and with something unfinished
/// beside each of these.
const PROGRAMS: &[&str] = &[
    "(let [n (+ (prev n 0) 1)] n)",
    "(send 1.5 -> somewhere)\n(send 2 -> elsewhere)",
    "(prev (+ 1 2) 0)",
    "(not 1)\n(not 2)",
    "(",
    "(foo 1)",
    "",
    "(let [a _\n b 2]\n (send (+ a 1) -> somewhere) b)",
    "(defenum Light (On) (Off))\n(match (On) ((On) 1))",
    "(+ _\n (if 1 _ 2))",
    "(foo _)",
];

fn fugator(args: &[&str], input: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_fugator"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the command starts");
    let mut stdin = child.stdin.take().expect("it has an input");
    // A call that is refused ends without reading its input.
    let _ = stdin.write_all(input.as_bytes());
    drop(stdin);
    child.wait_with_output().expect("the command ends")
}

/// What the engine says to a program, as the command writes it down: a line for each finding and for each thing that is
/// unfinished (HOLE-02), then one for each tick with its value and its effects in their order, or one for the reason to
/// stop with its place.
fn lines(program: &str, ticks: usize) -> Vec<String> {
    let outcome = run(&Program::new(program), &Recording::of_block(program, ticks));
    let of = |findings: &[Finding]| -> Vec<String> {
        let line = |f: &Finding| format!("finding  {} line {}", f.code, f.line);
        let unfinished = unfinished(&Program::new(program)).unwrap_or_default();
        let lacks = unfinished
            .iter()
            .map(|Unfinished { line, what }| format!("unfinished  line {line}: {what}"));
        findings.iter().map(line).chain(lacks).collect()
    };
    match outcome {
        Outcome::Error { findings } => of(&findings),
        Outcome::Stop {
            reason,
            findings,
            at,
        } => {
            let mut out = of(&findings);
            let at = at.map_or(String::new(), |Place { word, line }| {
                let word = word.map_or(String::new(), |word| format!(": {word}"));
                format!("{word}, line {line}")
            });
            out.push(format!("stops    {reason}{at}"));
            out
        }
        Outcome::Values { findings, ticks } => {
            let mut out = of(&findings);
            for (k, tick) in ticks.iter().enumerate() {
                let shown = |value| readable_value(value, usize::MAX);
                let value = tick.value.as_ref().map_or("no value".to_string(), shown);
                let mut line = format!("tick {}   {value}", k + 1);
                for effect in &tick.effects {
                    line += &format!("   {} -> {}", shown(&effect.value), effect.target);
                }
                out.push(line);
            }
            out
        }
    }
}

fn printed(output: &Output) -> Vec<String> {
    let text = String::from_utf8(output.stdout.clone()).expect("it prints text");
    text.lines().map(str::to_string).collect()
}

/// The answers above are of every sort, so that each way of printing one is looked at.
#[test]
fn the_programs_have_answers_of_every_sort() {
    let outcomes: Vec<Outcome> = PROGRAMS
        .iter()
        .map(|p| run(&Program::new(p), &Recording::of_block(p, 4)))
        .collect();
    let any = |of: fn(&Outcome) -> bool| assert!(outcomes.iter().any(of), "{outcomes:?}");
    any(|o| matches!(o, Outcome::Error { findings } if findings.len() > 1));
    any(|o| matches!(o, Outcome::Stop { .. }));
    any(|o| matches!(o, Outcome::Values { findings, .. } if !findings.is_empty()));
    any(
        |o| matches!(o, Outcome::Values { ticks, .. } if ticks.iter().any(|t| t.effects.len() > 1)),
    );
    any(|o| matches!(o, Outcome::Values { ticks, .. } if ticks.iter().any(|t| t.value.is_none())));
    let with_holes = PROGRAMS.iter().zip(&outcomes);
    let with_holes = with_holes.filter(|(p, _)| p.contains('_')).map(|of| of.1);
    let any = |of: fn(&Outcome) -> bool| assert!(with_holes.clone().any(of), "{outcomes:?}");
    any(|o| matches!(o, Outcome::Error { .. }));
    any(|o| matches!(o, Outcome::Stop { .. }));
    any(|o| matches!(o, Outcome::Values { .. }));
}

#[test]
fn the_command_prints_what_the_engine_says() {
    for program in PROGRAMS {
        let output = fugator(&["run", "-"], program);
        // A program that gives nothing ends the command with 1.
        let outcome = run(&Program::new(program), &Recording::of_block(program, 4));
        let gives = matches!(outcome, Outcome::Values { .. });
        let code = output.status.code();
        assert_eq!(code, Some(if gives { 0 } else { 1 }), "{program:?}");
        assert_eq!(printed(&output), lines(program, 4), "{program:?}");
        assert!(output.stderr.is_empty(), "{program:?}");
    }
}

#[test]
fn it_computes_as_many_ticks_as_it_is_told() {
    let program = PROGRAMS[0];
    for ticks in [0, 1, 7] {
        let number = ticks.to_string();
        // The option may stand before, between and behind the words of the call.
        for args in [
            ["--ticks", &number, "run", "-"],
            ["run", "--ticks", &number, "-"],
            ["run", "-", "--ticks", &number],
        ] {
            let output = fugator(&args, program);
            assert!(output.status.success(), "{args:?}");
            assert_eq!(printed(&output), lines(program, ticks), "{args:?}");
        }
    }
}

#[test]
fn it_reads_a_file() {
    let file = std::env::temp_dir().join(format!("fugator-command-{}.fuga", std::process::id()));
    std::fs::write(&file, PROGRAMS[1]).expect("the file is written");
    let output = fugator(&["run", file.to_str().expect("a path that is text")], "");
    std::fs::remove_file(&file).expect("the file is removed");
    assert!(output.status.success());
    assert_eq!(printed(&output), lines(PROGRAMS[1], 4));
}

#[test]
fn a_wrong_call_prints_no_answer_and_says_what_is_wrong() {
    for args in [
        &[][..],
        &["run"],
        &["walk", "-"],
        &["run", "-", "-"],
        &["run", "-", "--ticks"],
        &["run", "-", "--ticks", "many"],
        &["run", "-", "--ticks", "-1"],
        &["run", "a file that is not there"],
    ] {
        let output = fugator(args, PROGRAMS[0]);
        assert_eq!(output.status.code(), Some(2), "{args:?}");
        assert!(output.stdout.is_empty(), "{args:?}");
        assert!(!output.stderr.is_empty(), "{args:?}");
    }
}
