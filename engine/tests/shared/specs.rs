//! The programs of the specification.

use std::path::Path;

/// The programs in the notes of the chapters of the specification, one text each.
pub fn programs() -> Vec<String> {
    let mut found = Vec::new();
    below(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../docs/spec"),
        &mut found,
    );
    found
}

/// Those in the notes below a folder.
fn below(folder: &Path, found: &mut Vec<String>) {
    let mut entries: Vec<_> = std::fs::read_dir(folder)
        .unwrap()
        .map(|of| of.unwrap().path())
        .collect();
    entries.sort();
    for of in entries {
        if of.is_dir() {
            below(&of, found);
        } else if of.extension().is_some_and(|of| of == "md") {
            let text = std::fs::read_to_string(&of).unwrap();
            let blocks = text.split("```fuga").skip(1);
            let blocks = blocks.filter_map(|of| of.split_once('\n')?.1.split_once("\n```"));
            found.extend(blocks.map(|(block, _)| block.to_string()));
        }
    }
}
