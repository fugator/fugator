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

/// READ-04, READ-05, READ-10, READ-17, READ-19: an error of reading names a line of the text, and
/// the engine reports it as `E-READ-01` in that line and nothing else; a text it reads gets no
/// `E-READ-01` (ADR-0054 sentence 3). Blocks with versions (`;; ===`, ADR-0076) are left out: each of
/// their versions is read on its own.
#[test]
fn an_error_of_reading_is_the_error_of_the_program() {
    for text in texts().iter().filter(|t| !t.contains("===")) {
        let lines = 1 + text.matches('\n').count();
        let outcome = run(&Program::new(text), &Recording::ticks(4));
        assert_eq!(
            outcome,
            run(&Program::new(text), &Recording::ticks(4)),
            "{text:?}"
        );
        let unreadable = |findings: &[fugator::Finding]| {
            findings.iter().filter(|f| f.code == "E-READ-01").count()
        };
        match (read(text), &outcome) {
            (Err(Failure::Error { line }), Outcome::Error { findings }) => {
                assert!(line >= 1 && line as usize <= lines, "{text:?}");
                assert_eq!(findings.len(), 1, "{text:?}");
                assert_eq!(
                    (findings[0].code.as_str(), findings[0].line),
                    ("E-READ-01", line)
                );
            }
            (Err(_), _) => panic!("{text:?}: an unreadable text gives {outcome:?}"),
            (Ok(_), Outcome::Error { findings } | Outcome::Values { findings, .. }) => {
                assert_eq!(unreadable(findings), 0, "{text:?}");
            }
            (Ok(_), Outcome::Stop { findings, .. }) => {
                assert_eq!(unreadable(findings), 0, "{text:?}");
            }
        }
    }
}

/// READ-24, READ-25: an error of reading goes with the character at which the reading finds it, and what is
/// still open at the end of the text does not, however many lines follow.
#[test]
fn an_error_of_reading_stands_where_the_reading_finds_it() {
    let line = |text: &str| match read(text) {
        Err(Failure::Error { line }) => line,
        other => panic!("{text:?}: {other:?}"),
    };
    for lines in 0..4 {
        let between = "\n".repeat(lines);
        for (before, wrong) in [
            ("(", "]"),
            ("(+ 1 2)", ")"),
            ("\"a", "b\\q\""),
            ("[", "\u{A0}"),
        ] {
            let text = format!("{before}{between}{wrong}");
            let later = line(&text) - line(&format!("{before}{wrong}"));
            assert_eq!(later as usize, lines, "{text:?}");
        }
        for open in ["(", "[(", "(+ 1 (", "\"a", "(f \"a"] {
            for end in ["", " 2", "b\\"] {
                let text = format!("{open}{between}{end}");
                assert_eq!(line(&text), line(open), "{text:?}");
            }
        }
        // Of several brackets the innermost counts.
        let later = line(&format!("({between}(")) - line("((");
        assert_eq!(later as usize, lines);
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

/// READ-09, READ-13, READ-14, READ-22: beyond ASCII the first character after at most one minus sign
/// says whether a leaf is a name, whatever that sign is and whatever comes behind; anywhere else a
/// character says nothing about it.
#[test]
fn the_first_character_says_whether_a_leaf_is_a_name() {
    // The first two planes: the others hold ideographs and nothing seen, in few long runs.
    for c in ('\u{80}'..'\u{20000}').filter(|c| !c.is_whitespace()) {
        let of = kind(&c.to_string());
        assert!(
            matches!(of, Kind::Name | Kind::NoNumber | Kind::Unsure),
            "{c:?}"
        );
        let signed = ["-", "\u{2212}", "\u{FE63}", "\u{FF0D}"].map(|sign| format!("{sign}{c}"));
        for text in signed.into_iter().chain([format!("{c}1"), format!("{c}a")]) {
            // A minus sign that is none to Fuga begins a leaf like a letter (READ-14, READ-22).
            if !(text.ends_with('1') && "\u{2212}\u{FE63}\u{FF0D}".contains(c)) {
                assert_eq!(kind(&text), of, "{text:?}");
            }
        }
        let path = kind(&format!("{c}.a"));
        assert_eq!(path == Kind::FieldPath, of == Kind::Name, "{c:?}");
        assert_eq!(kind(&format!("a{c}")), Kind::Name, "{c:?}");
    }
}

/// READ-06, READ-14, READ-22: before a digit only `-` makes a number, and no minus sign a name.
#[test]
fn only_the_minus_of_ascii_makes_a_number() {
    for digit in '0'..='9' {
        assert_eq!(kind(&format!("-{digit}")), Kind::Number);
        for sign in ['\u{2212}', '\u{FE63}', '\u{FF0D}'] {
            assert_eq!(kind(&format!("{sign}{digit}")), Kind::NoNumber);
        }
    }
}

/// Where a leaf begins with a character of which the model does not know whether it is a digit, the
/// engine says nothing else than that it stops (box `unicode`, ADR-0054 sentence 4).
#[test]
fn an_unsure_leaf_stops_the_program() {
    let mut unsure = 0;
    for text in texts() {
        let Ok(tree) = read(&text) else { continue };
        let holds = |node: &fugator::read::Node| matches!(node.item, Item::Leaf(leaf) if kind(leaf) == Kind::Unsure);
        if tree.nodes().iter().any(holds) {
            unsure += 1;
            let outcome = run(&Program::new(&text), &Recording::ticks(1));
            assert!(
                matches!(&outcome, Outcome::Stop { findings, .. } if findings.is_empty()),
                "{text:?}"
            );
        }
    }
    assert!(unsure > 0);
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
