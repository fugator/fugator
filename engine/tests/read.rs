//! Relations the reader keeps, whatever the text (AGENTS.md rule 30): what a program gives is not
//! stated here.

use fugator::leaf::{Kind, kind};
use fugator::read::{Bracket, Failure, Item, Tree, read};
use fugator::{Outcome, Program, Recording, run};

/// Texts put together by chance from the pieces that reading tells apart, the same ones each time.
fn texts() -> Vec<String> {
    const PIECES: &[&str] = &[
        "(",
        ")",
        "[",
        "]",
        "{",
        "}",
        " ",
        " ",
        "\t",
        "\n",
        "\r",
        "\r\n",
        "\"",
        "\\",
        ";",
        ";; ---",
        ";; === swap 1",
        ";; @",
        "a",
        "let",
        "+",
        "-",
        "1",
        ".",
        ":",
        "_",
        "true",
        "π",
        "²",
        "١",
        "\u{A0}",
        "\u{E000}",
        "\u{378}",
        "\u{301}",
    ];
    let mut state: u64 = 1;
    let mut chance = |n: usize| {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        (state >> 33) as usize % n
    };
    let mut texts = vec![String::new()];
    for _ in 0..20_000 {
        let length = chance(14);
        texts.push((0..length).map(|_| PIECES[chance(PIECES.len())]).collect());
    }
    texts
}

/// The tree written out again, with each leaf as it stands and one space between two nodes.
fn written(tree: &Tree<'_>) -> String {
    fn write(tree: &Tree<'_>, node: usize, out: &mut String) {
        match &tree.nodes()[node].item {
            Item::Leaf(text) => out.push_str(text),
            Item::Seq { bracket, children } => {
                let (open, close) = match bracket {
                    Bracket::Round => ('(', ')'),
                    Bracket::Square => ('[', ']'),
                    Bracket::Curly => ('{', '}'),
                };
                out.push(open);
                for &child in children {
                    write(tree, child, out);
                    out.push(' ');
                }
                out.push(close);
            }
        }
    }
    let mut out = String::new();
    for &top in tree.tops() {
        write(tree, top, &mut out);
        out.push(' ');
    }
    out
}

/// READ-01: every node has one place, the places come in the order of reading, lines never go back,
/// and the counters of size and depth agree with the tree (ADR-0053 sentence 5).
#[test]
fn places_lines_and_counters_agree_with_the_tree() {
    for text in texts() {
        let Ok(tree) = read(&text) else { continue };
        let places: Vec<Vec<usize>> = (0..tree.size()).map(|k| tree.place(k)).collect();
        assert!(places.windows(2).all(|w| w[0] < w[1]), "{text:?}");
        assert!(
            tree.nodes().windows(2).all(|w| w[0].line <= w[1].line),
            "{text:?}"
        );
        assert_eq!(tree.size(), tree.nodes().len());
        assert_eq!(
            tree.depth(),
            places.iter().map(Vec::len).max().unwrap_or(0),
            "{text:?}"
        );
        let lines = 1 + text.matches('\n').count();
        for node in tree.nodes() {
            assert!(node.line >= 1 && node.line as usize <= lines, "{text:?}");
        }
    }
}

/// READ-01, READ-05, READ-16: a tree written out again reads to the same nodes at the same places.
#[test]
fn a_tree_written_out_reads_to_the_same_tree() {
    for text in texts() {
        let Ok(tree) = read(&text) else { continue };
        let again = written(&tree);
        let second = read(&again).unwrap_or_else(|f| panic!("{text:?} -> {again:?}: {f:?}"));
        assert_eq!(written(&second), again, "{text:?}");
        assert_eq!(second.size(), tree.size(), "{text:?}");
        assert_eq!(second.depth(), tree.depth(), "{text:?}");
    }
}

/// READ-04, READ-17, READ-19: an error names a line of the text; the engine reports no other
/// finding than the one of reading.
#[test]
fn findings_are_of_reading_and_name_a_line_of_the_text() {
    for text in texts() {
        let lines = 1 + text.matches('\n').count();
        if let Err(Failure::Error { line } | Failure::Unicode { line }) = read(&text) {
            assert!(line >= 1 && line as usize <= lines, "{text:?}");
        }
        let outcome = run(&Program::new(&text), &Recording::ticks(4));
        assert_eq!(outcome, run(&Program::new(&text), &Recording::ticks(4)));
        let findings = match outcome {
            Outcome::Error { findings } => findings,
            Outcome::Stop { findings, .. } => findings,
            Outcome::Values { .. } => panic!("{text:?}: values from an engine that computes none"),
        };
        for finding in findings {
            assert_eq!(finding.code, "E-READ-01", "{text:?}");
            assert!(finding.line >= 1 && finding.line as usize <= lines);
        }
    }
}

/// READ-03, READ-05 to READ-09, READ-13: every leaf has its kind, and a leaf that is a name or a
/// field path differs from the others by its point only.
#[test]
fn every_leaf_has_a_kind() {
    for text in texts() {
        let Ok(tree) = read(&text) else { continue };
        for node in tree.nodes() {
            let Item::Leaf(leaf) = node.item else {
                continue;
            };
            assert!(!leaf.is_empty());
            match kind(leaf) {
                Kind::Name => assert!(!leaf.contains('.'), "{leaf:?}"),
                Kind::FieldPath => assert!(leaf.contains('.'), "{leaf:?}"),
                Kind::String => assert!(leaf.len() > 1 && leaf.ends_with('"'), "{leaf:?}"),
                _ => {}
            }
        }
    }
}

/// READ-04: however deeply brackets nest, the reader neither fails nor bounds it; depth and size
/// are only counted (ADR-0053 sentence 5).
#[test]
fn deep_nesting_is_read() {
    const DEEP: usize = 1_000_000;
    let text = "(".repeat(DEEP) + &")".repeat(DEEP);
    let tree = read(&text).expect("balanced brackets");
    assert_eq!((tree.size(), tree.depth()), (DEEP, DEEP));
    assert!(read(&"[".repeat(DEEP)).is_err());
}
