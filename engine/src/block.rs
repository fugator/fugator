//! The lines of a block that Fuga reads as comments and that say how the block is to be taken:
//! `;; ---` between modules (ADR-0075 sentence 1), `;; === restart k` and `;; === swap k` between
//! versions (ADR-0076) and `;; @ k` of a script (ADR-0091).

use crate::read::is_space;

/// The words of a line, at white space.
fn words(line: &str) -> impl Iterator<Item = &str> {
    line.split(is_space).filter(|w| !w.is_empty())
}

/// The lines of the block, counted from 1, that divide two modules. A line with other white space at
/// its ends than the rule names counts too.
pub(crate) fn separators(text: &str) -> Vec<u32> {
    let lines = (1..).zip(text.split('\n'));
    let cuts = lines.filter(|(_, line)| line.trim_matches(is_space) == ";; ---");
    cuts.map(|(number, _)| number).collect()
}

/// The lines of a script in the block.
pub(crate) fn script(text: &str) -> impl Iterator<Item = &str> {
    let lines = text.split('\n');
    lines.filter(|line| words(line).take(2).eq([";;", "@"]))
}

/// Whether a line is meant to begin another version. A line such as `;; ===x` counts too: ADR-0076
/// rejects a line that begins so and is not written as it says, while the model reads it as a
/// comment, so the engine only stops there.
fn is_stage(line: &str) -> bool {
    let mut words = words(line);
    words.next() == Some(";;") && words.next().is_some_and(|w| w.starts_with("==="))
}

/// Whether the block has a line that begins another version.
pub(crate) fn has_versions(text: &str) -> bool {
    text.split('\n').any(is_stage)
}
