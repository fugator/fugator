//! The programs of the specification.

use std::path::Path;

/// The programs in the notes of the chapters of the specification, one text each, with a number that only this text says. A
/// test that takes one of so many goes by it, and one that chooses a node by chance: so a new example is one more that it can
/// take, and changes nothing of what it does with the others.
pub fn programs() -> Vec<(usize, String)> {
    let mut found = Vec::new();
    below(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../docs/spec"),
        &mut found,
    );
    let number = |text: &String| {
        let bytes = text.bytes().map(usize::from);
        bytes.fold(0_usize, |of, byte| of.wrapping_mul(31).wrapping_add(byte))
    };
    found
        .into_iter()
        .map(|text| (number(&text), text))
        .collect()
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
