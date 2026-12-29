//! What the window explains (`docs/texts/`, ADR-0191): that there is something to say about all that the engine finds and
//! offers, and that an example is one. What a program gives is not stated here (AGENTS.md rule 30).

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use fugator::graph::offers::names_of_the_library;
use fugator::{Outcome, Program, Recording, Size, run};
use fugator_window::texts::{Entries, entries, of_a_finding, of_a_node};

const FINDINGS: &str = include_str!("../../../docs/texts/findings.md");
const NODES: &str = include_str!("../../../docs/texts/nodes.md");

/// Each entry has both of its parts, no name stands there twice, and the signs around code come in pairs.
fn are_whole(file: &str) -> Entries {
    let found = entries(file);
    let headings = file.lines().filter(|line| line.starts_with("### "));
    assert_eq!(
        headings.count(),
        found.len(),
        "a name twice, or an empty one"
    );
    for (name, words) in &found {
        for part in [&words.says, &words.more] {
            assert!(!part.is_empty(), "{name}");
            assert_eq!(part.matches('`').count() % 2, 0, "{name}: {part}");
            let mut around = part.split('`').step_by(2);
            assert!(
                around.all(|of| !of.contains("[[")),
                "a link leads nowhere here: {name}"
            );
        }
    }
    found
}

/// The codes of findings in the Rust files of this folder.
fn codes(folder: &Path, found: &mut BTreeSet<String>) {
    for entry in std::fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            codes(&path, found);
        } else if path.extension().is_some_and(|of| of == "rs") {
            let text = std::fs::read_to_string(&path).unwrap();
            // A code is all of a string: `E-` or `W-`, capital letters, a hyphen and two digits.
            found.extend(
                text.split('"')
                    .filter(|of| is_a_code(of))
                    .map(str::to_string),
            );
        }
    }
}

fn is_a_code(of: &str) -> bool {
    let parts: Vec<&str> = of.split('-').collect();
    let [kind, topic, number] = parts[..] else {
        return false;
    };
    let is = |of: &str, f: fn(&u8) -> bool| !of.is_empty() && of.bytes().all(|sign| f(&sign));
    ["E", "W"].contains(&kind)
        && is(topic, u8::is_ascii_uppercase)
        && number.len() == 2
        && is(number, u8::is_ascii_digit)
}

#[test]
fn each_finding_of_the_engine_is_explained() {
    let explained = are_whole(FINDINGS);
    let mut found = BTreeSet::new();
    codes(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../src"),
        &mut found,
    );
    assert!(
        found.len() > 100,
        "the codes are written in another way now"
    );
    let lacks: Vec<&String> = found
        .iter()
        .filter(|of| !explained.contains_key(*of))
        .collect();
    assert!(
        lacks.is_empty(),
        "docs/texts/findings.md says nothing about {lacks:?}"
    );
    for reason in ["unknown-name", "loss"] {
        assert!(explained.contains_key(reason), "{reason}");
    }
    assert_eq!(of_a_finding("E-TYP-01"), explained.get("E-TYP-01"));
    assert_eq!(of_a_finding("E-NOBODY-01"), None);
}

/// Two findings with one sentence would leave one guessing.
#[test]
fn no_two_findings_say_the_same() {
    let mut names: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (name, words) in entries(FINDINGS) {
        names.entry(words.says).or_default().push(name);
    }
    names.retain(|_, of| of.len() > 1);
    assert!(names.is_empty(), "{names:#?}");
}

#[test]
fn each_node_of_the_list_is_explained() {
    let explained = are_whole(NODES);
    let names: BTreeSet<&str> = names_of_the_library().collect();
    let has: BTreeSet<&str> = explained.keys().map(String::as_str).collect();
    let differ: Vec<_> = names.symmetric_difference(&has).collect();
    assert!(differ.is_empty(), "docs/texts/nodes.md: {differ:?}");
    assert_eq!(of_a_node("mix"), explained.get("mix"));
}

/// An example is a program that performs, and its node stands in it.
#[test]
fn each_example_is_a_program() {
    let mut faults = Vec::new();
    for (name, words) in entries(NODES) {
        let example = words.more.trim_matches('`');
        let mut words =
            example.split(|sign: char| sign.is_whitespace() || "()[]{}.".contains(sign));
        let is_there = words.any(|of| of == name);
        // Outside of the window nobody knows how late it is.
        let text = format!("{example}\n;; @ 0 wall-clock 2026-12-22T18:30:00Z");
        let size = Size::Of(16, 9);
        let ran = run(
            &Program { text: &text, size },
            &Recording::of_block(&text, 2),
        );
        // What is a finding here is a hint, as an error ends it.
        if !is_there || example.contains('`') || !matches!(ran, Outcome::Values { .. }) {
            faults.push(format!("{name}: {example}: {ran:?}"));
        }
    }
    assert!(faults.is_empty(), "{faults:#?}");
}
