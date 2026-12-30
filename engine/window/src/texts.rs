//! What Fugator explains to whoever uses it: a sentence for each finding, and what one can do about it, and for each node
//! of the library a sentence and an example. Nothing of that stands here: the vault says it, in `docs/texts/` (ADR-0191,
//! ADR-0055 sentence 2). Files of the same names in the folder [`BESIDE`] beside the program go before what is built in, so
//! that one can change a sentence without building.

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::OnceLock;

use egui::text::{LayoutJob, TextFormat};
use egui::{Color32, FontId};
use fugator::command::{LOSS, Reason, UNKNOWN};

/// The folder beside the program with files that one can change.
pub const BESIDE: &str = "texte";

/// The files, as they are when this is built.
const FINDINGS: (&str, &str) = (
    "findings.md",
    include_str!("../../../docs/texts/findings.md"),
);
const NODES: (&str, &str) = ("nodes.md", include_str!("../../../docs/texts/nodes.md"));

/// What the reasons are called there for which the engine stops without a finding.
const REASONS: [(&str, &str); 2] = [(UNKNOWN, "unknown-name"), (LOSS, "loss")];

/// What stands under a heading: a sentence or two, and in the paragraph below what one can do, or an example. Between two
/// `` ` `` stands what is code.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Words {
    pub says: String,
    pub more: String,
}

/// The entries of a file, by their headings.
pub type Entries = BTreeMap<String, Words>;

/// All that is explained.
struct Texts {
    findings: Entries,
    nodes: Entries,
}

/// What there is to say about a finding with this code.
pub fn of_a_finding(code: &str) -> Option<&'static Words> {
    texts().findings.get(code)
}

/// These codes, and behind them what is wrong, for a place where only a line is free: where that is too short, the codes
/// are still there (ADR-0191 sentence 3).
pub fn in_a_line(codes: &[&str]) -> String {
    let says = codes.iter().filter_map(|code| of_a_finding(code));
    let says = says.map(|of| plain(&of.says));
    let parts = std::iter::once(codes.join(", ")).chain(says);
    parts.collect::<Vec<_>>().join("  ")
}

/// What there is to say about this reason why a program does not perform.
pub fn of_a_reason(reason: &Reason) -> Option<&'static Words> {
    let (_, name) = REASONS.iter().find(|(says, _)| *says == reason.says)?;
    texts().findings.get(*name)
}

/// What there is to say about the node of the library with this name.
pub fn of_a_node(name: &str) -> Option<&'static Words> {
    texts().nodes.get(name)
}

/// Reads the files that lie beside the program, once and for all.
pub fn read() {
    texts();
}

fn texts() -> &'static Texts {
    static TEXTS: OnceLock<Texts> = OnceLock::new();
    TEXTS.get_or_init(|| {
        let itself = std::env::current_exe().ok();
        let beside = itself.and_then(|file| Some(file.parent()?.join(BESIDE)));
        let of = |file| all(file, beside.as_deref());
        Texts {
            findings: of(FINDINGS),
            nodes: of(NODES),
        }
    })
}

/// The entries that are built in, and in their place those of the file of the same name in this folder, if there is one.
fn all((name, built_in): (&str, &str), beside: Option<&Path>) -> Entries {
    let mut all = entries(built_in);
    let own = beside.and_then(|folder| std::fs::read(folder.join(name)).ok());
    if let Some(own) = own {
        // An editor may have saved it in another way: what can be read of it counts.
        all.extend(entries(&String::from_utf8_lossy(&own)));
    }
    all
}

/// The entries of such a file: each heading `###` with the first paragraph below it and the second. Further ones, and all
/// that stands elsewhere, are for those who read the file.
pub fn entries(text: &str) -> Entries {
    let mut found = Entries::new();
    // The name of the entry, and its paragraphs so far, the last of which is empty behind an empty line.
    let mut open: Option<(String, Vec<String>)> = None;
    let mut closes = |of: Option<(String, Vec<String>)>| {
        let Some((name, paragraphs)) = of else {
            return;
        };
        let mut paragraphs = paragraphs.into_iter().filter(|of| !of.is_empty());
        if let Some(says) = paragraphs.next() {
            let more = paragraphs.next().unwrap_or_default();
            found.insert(name, Words { says, more });
        }
    };
    for line in text.lines().map(str::trim) {
        if let Some(name) = line.strip_prefix("### ") {
            closes(open.replace((plain(name.trim()), vec![String::new()])));
        } else if line.starts_with("# ") || line.starts_with("## ") {
            closes(open.take());
        } else if let Some((_, paragraphs)) = &mut open {
            let last = paragraphs.last_mut().expect("there is one from the start");
            match (line, last.is_empty()) {
                ("", _) => paragraphs.push(String::new()),
                (_, true) => last.push_str(line),
                (_, false) => {
                    last.push(' ');
                    last.push_str(line);
                }
            }
        }
    }
    closes(open);
    found
}

/// The text without the signs around its code.
pub fn plain(text: &str) -> String {
    text.replace('`', "")
}

/// The text in this size and colour, its code in letters of one width.
pub fn written(text: &str, size: f32, colour: Color32) -> LayoutJob {
    let mut job = LayoutJob::default();
    for (k, piece) in text.split('`').enumerate() {
        let font = match k % 2 {
            0 => FontId::proportional(size),
            _ => FontId::monospace(size),
        };
        job.append(piece, 0.0, TextFormat::simple(font, colour));
    }
    job
}

#[cfg(test)]
mod tests {
    use super::*;

    const FILE: &str = "---\ntype: page\n---\n# All\n\nNot this.\n\n## Some\n\nNor this.\n\n### A-01\n\nIt is\nwrong.\n\n\
                        Do `(a b)`.\n\nNor this.\n\n### `*`\r\n\r\nOnly this.\r\n\n## More\n\nNor this.\n\n### B\n";

    fn words(says: &str, more: &str) -> Words {
        Words {
            says: says.to_string(),
            more: more.to_string(),
        }
    }

    #[test]
    fn an_entry_is_a_heading_with_two_paragraphs() {
        let found = entries(FILE);
        let names: Vec<&String> = found.keys().collect();
        assert_eq!(names, ["*", "A-01"]);
        assert_eq!(found["A-01"], words("It is wrong.", "Do `(a b)`."));
        assert_eq!(found["*"], words("Only this.", ""));
    }

    #[test]
    fn a_file_beside_the_program_goes_before() {
        let name = format!("fugator-window-texts-{}", std::process::id());
        let folder = std::env::temp_dir().join(name);
        std::fs::create_dir_all(&folder).unwrap();
        let built_in = ("own.md", FILE);
        assert_eq!(all(built_in, Some(&folder)), entries(FILE));
        // Also one that is not saved as UTF-8.
        std::fs::write(
            folder.join("own.md"),
            b"### B\n\nMine.\n\n### A-01\n\nF\xfcr.",
        )
        .unwrap();
        let found = all(built_in, Some(&folder));
        std::fs::remove_dir_all(&folder).unwrap();
        assert_eq!(found["B"], words("Mine.", ""));
        assert_eq!(found["A-01"], words("F\u{fffd}r.", ""));
        assert_eq!(found["*"], entries(FILE)["*"]);
        assert_eq!(all(built_in, None), entries(FILE));
    }

    #[test]
    fn code_stands_in_letters_of_one_width() {
        let job = written("a `b` c", 12.0, Color32::RED);
        assert_eq!(job.text, "a b c");
        let fonts = job.sections.iter().map(|of| of.format.font_id.clone());
        let [text, code] = [FontId::proportional(12.0), FontId::monospace(12.0)];
        assert_eq!(fonts.collect::<Vec<_>>(), [text.clone(), code, text]);
    }
}
