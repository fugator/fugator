//! The nodes that come with Fugator as files of Fuga, and the small shows that present them.

use std::path::{Path, PathBuf};

use fugator::files::{Root, gathered};
use fugator::project::Project;

/// How often each show is computed: enough for what remembers the tick before.
pub const TICKS: usize = 3;

/// The files of a folder of `package/`, by their names.
pub fn files(folder: &str) -> Vec<PathBuf> {
    let above = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors();
    let package = above.map(|of| of.join("package")).find(|of| of.is_dir());
    let folder = package
        .expect("the folder package lies in engine")
        .join(folder);
    let entries = std::fs::read_dir(folder).unwrap();
    let mut files: Vec<PathBuf> = entries.map(|of| of.unwrap().path()).collect();
    files.retain(|of| of.extension().is_some_and(|of| of == "fuga"));
    files.sort();
    files
}

/// The name of a file without its ending.
pub fn stem(file: &Path) -> String {
    file.file_stem().unwrap().to_string_lossy().into_owned()
}

/// A show with the nodes it uses, as one text.
fn text(show: &Path) -> String {
    let project = gathered(Root::Path(show.to_path_buf()), &files("nodes"), None, None);
    project.map(|of: Project| of.text().to_string()).unwrap()
}

/// What the names of the files with simulations begin with. They are made for a graphics card, and the CPU needs seconds for
/// a few of their ticks.
pub const SIMULATION: &str = "sim-";

/// Every show as it is, and with each of its Controls at both ends of its range from the first tick on, the others as they
/// are, but those of a simulation all at once: the name of the show, what is moved, and the text.
pub fn shows() -> Vec<(String, String)> {
    let mut found = Vec::new();
    for file in files("beispiele-nodes") {
        let text = text(&file);
        found.push((stem(&file), text.clone()));
        if stem(&file).starts_with(SIMULATION) {
            for (end, called) in ["below", "above"].into_iter().enumerate() {
                let moved = controls(&text).into_iter();
                let lines = moved.map(|(name, ends)| format!(";; @ 0 {name} {}\n", ends[end]));
                let lines: String = lines.collect();
                found.push((format!("{} all {called}", stem(&file)), lines + &text));
            }
            continue;
        }
        for (name, ends) in controls(&text) {
            for end in ends {
                let line = format!(";; @ 0 {name} {end}\n");
                found.push((format!("{} {name} {end}", stem(&file)), line + &text));
            }
        }
    }
    found
}

/// The Controls of a text with the ends of their ranges.
fn controls(text: &str) -> Vec<(String, Vec<String>)> {
    let of_a_line = |line: &str| {
        let name = line.strip_prefix("(Control ")?.split_whitespace().next()?;
        let range = line.split(":range [").nth(1)?.split(']').next()?;
        let ends = range.split_whitespace().map(str::to_string).collect();
        Some((name.to_string(), ends))
    };
    text.lines().filter_map(of_a_line).collect()
}
