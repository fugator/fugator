//! The lines of a block that Fuga reads as comments and that say how the block is to be taken:
//! `;; ---` between modules (ADR-0075 sentence 1), `;; === restart k` and `;; === swap k` between
//! versions (ADR-0076) and `;; @ k` of a script (ADR-0091).

use crate::read::is_space;

/// The words of a line, at white space.
fn words(line: &str) -> impl Iterator<Item = &str> {
    line.split(is_space).filter(|w| !w.is_empty())
}

/// Whether a line of the block divides two modules. A line with other white space at its ends than
/// the rule names counts too: what the engine does with such a block is only to stop.
pub(crate) fn has_modules(text: &str) -> bool {
    text.split('\n')
        .any(|line| line.trim_matches(is_space) == ";; ---")
}

/// Whether the block has a line of a script.
pub(crate) fn has_script(text: &str) -> bool {
    text.split('\n')
        .any(|line| words(line).take(2).eq([";;", "@"]))
}

/// Whether a line is meant to begin another version.
fn is_stage(line: &str) -> bool {
    let mut words = words(line);
    words.next() == Some(";;") && words.next().is_some_and(|w| w.starts_with("==="))
}

/// Whether the block has a line that begins another version.
pub(crate) fn has_versions(text: &str) -> bool {
    text.split('\n').any(is_stage)
}

/// The tick after which a stage line begins its version, and whether it is a restart; none where
/// the line is not written as ADR-0076 says, with a tick after the one before.
fn stage(line: &str, before: u64) -> Option<(bool, u64)> {
    let words: Vec<&str> = words(line).collect();
    let (restart, tick) = match words.as_slice() {
        [_, "===", kind, tick] | [_, "===", kind, tick, "confirm"] => match *kind {
            "restart" => (true, *tick),
            "swap" => (false, *tick),
            _ => return None,
        },
        _ => return None,
    };
    if !tick.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let tick = tick.parse().ok()?;
    (tick > before).then_some((restart, tick))
}

/// The versions of a block, each with every line outside it left empty, so that each line keeps its
/// number. A restart with nothing under it runs the same version again, and equal versions are
/// given once. None where a stage line is written wrongly.
pub(crate) fn versions(text: &str) -> Option<Vec<String>> {
    let lines: Vec<&str> = text.split('\n').collect();
    // Where each version begins and ends, and whether a restart begins it.
    let mut parts = Vec::new();
    let (mut from, mut restart, mut tick) = (0, false, 0);
    for (k, line) in lines.iter().enumerate() {
        if is_stage(line) {
            parts.push((from, k, restart));
            (restart, tick) = stage(line, tick)?;
            from = k + 1;
        }
    }
    parts.push((from, lines.len(), restart));
    let mut versions: Vec<String> = Vec::new();
    for (from, to, restart) in parts {
        let part = &lines[from..to];
        let nothing = part.iter().all(|line| line.chars().all(is_space));
        if restart && nothing {
            continue;
        }
        let mut version = "\n".repeat(from);
        version.push_str(&part.join("\n"));
        version.push_str(&"\n".repeat(lines.len() - to));
        if !versions.contains(&version) {
            versions.push(version);
        }
    }
    Some(versions)
}
