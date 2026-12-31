//! The nodes that come with Fugator as files of Fuga (`package/nodes`), over the shows that present them. What they give is
//! not stated here (AGENTS.md rule 30), only that they are written as others can use them, and compute.

#[path = "shared/nodes.rs"]
mod nodes;

use std::path::PathBuf;

use fugator::{Outcome, Program, Recording, Size, Value, run};
use nodes::{SIMULATION, TICKS, files, shows, stem};

const SIZE: Size = Size::Of(16, 9);

/// The operators of a module that its head does not keep for itself, each with the line above it.
fn operators(text: &str) -> Vec<(String, String)> {
    let head = text.lines().find(|of| of.starts_with("(module ")).unwrap();
    let private = head.split(":private [").nth(1).unwrap_or_default();
    let private: Vec<&str> = private.trim_end_matches("])").split(' ').collect();
    let lines: Vec<&str> = text.lines().collect();
    let defined = lines.windows(2).filter_map(|of| {
        let name = of[1].strip_prefix("(defop ")?.split(' ').next()?;
        Some((name.to_string(), of[0].to_string()))
    });
    defined
        .filter(|(name, _)| !private.contains(&name.as_str()))
        .collect()
}

/// A file is found by the name of its module, says what it is for, and says so above each node, where the list of nodes in
/// the window takes it from. It declares nothing, as such a name holds in the whole program (MOD-15).
#[test]
fn each_file_says_what_it_is_for() {
    for file in files("nodes") {
        let (name, text) = (stem(&file), std::fs::read_to_string(&file).unwrap());
        assert!(text.starts_with("; "), "{name} says nothing");
        let head = format!("(module {}", name.replacen('-', ".", 1));
        let head = text.lines().any(|of| {
            let rest = of.strip_prefix(&head);
            rest.is_some_and(|of| of.starts_with(' ') || of == ")")
        });
        assert!(head, "{name} holds another module");
        let operators = operators(&text);
        assert!(!operators.is_empty(), "{name} has no node");
        for (operator, above) in operators {
            assert!(above.starts_with("; "), "{name}: {operator} says nothing");
        }
        for line in text.lines().filter(|of| of.starts_with('(')) {
            let is_free = [
                "(module ",
                "(use ",
                "(defop ",
                "(defrecord ",
                "(defenum ",
                "(derive ",
            ];
            assert!(
                is_free.iter().any(|of| line.starts_with(of)),
                "{name}: {line}"
            );
        }
    }
}

/// Each file has a show of its name that calls every one of its nodes. What a simulation is built from may also be called in
/// another show or file, as a part of what that shows.
#[test]
fn each_node_is_shown() {
    let shows = files("beispiele-nodes");
    let names = |files: &[PathBuf]| files.iter().map(|of| stem(of)).collect::<Vec<_>>();
    assert_eq!(names(&files("nodes")), names(&shows));
    let without_comments = |file: &PathBuf| {
        let text = std::fs::read_to_string(file).unwrap();
        let code = text.lines().map(|of| of.split(';').next().unwrap());
        code.collect::<Vec<_>>().join("\n")
    };
    let all: String = (files("nodes").iter())
        .chain(&shows)
        .map(without_comments)
        .collect();
    for file in files("nodes") {
        let of = |folder: &str| {
            let path = file.parent().unwrap().with_file_name(folder);
            std::fs::read_to_string(path.join(file.file_name().unwrap())).unwrap()
        };
        let show = of("beispiele-nodes");
        assert!(show.starts_with("; "), "{} says nothing", stem(&file));
        for (operator, _) in operators(&of("nodes")) {
            let calls = [format!("({operator} "), format!("({operator})")];
            assert!(
                calls.iter().any(|of| {
                    show.contains(of) || (stem(&file).starts_with(SIMULATION) && all.contains(of))
                }),
                "{} shows no {operator}",
                stem(&file)
            );
        }
    }
}

/// Every show gives a picture in each tick, wherever one of its Controls stands, and the same bits twice. A build for tests
/// needs minutes for the simulations: `gpu/tests/nodes.rs` computes them on the CPU as well.
#[test]
fn each_show_gives_pictures() {
    let are_quick = shows().into_iter();
    for (name, text) in are_quick.filter(|(name, _)| !name.starts_with(SIMULATION)) {
        let program = Program {
            text: &text,
            size: SIZE,
        };
        let recording = Recording::of_block(&text, TICKS);
        let outcome = run(&program, &recording);
        let Outcome::Values { findings, ticks } = &outcome else {
            panic!("{name}: {outcome:?}");
        };
        assert!(findings.is_empty(), "{name}: {findings:?}");
        assert_eq!(ticks.len(), TICKS, "{name}");
        for tick in ticks {
            let is_a_picture =
                matches!(&tick.value, Some(Value::Raster { size, .. }) if size == &[16, 9]);
            assert!(is_a_picture, "{name}");
        }
        assert_eq!(
            format!("{outcome:?}"),
            format!("{:?}", run(&program, &recording)),
            "{name}"
        );
    }
}
