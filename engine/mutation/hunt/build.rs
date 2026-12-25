//! The hunt takes every module of the comparison as it is: those that `../../conformance/src/main.rs` names.

use std::{env, fs, path::Path};

fn main() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformance/src");
    let main = folder.join("main.rs");
    println!("cargo::rerun-if-changed={}", main.display());
    let modules: String = fs::read_to_string(main)
        .unwrap()
        .lines()
        .filter_map(|line| line.strip_prefix("mod ")?.strip_suffix(';'))
        .map(|name| {
            let file = folder.join(name).with_extension("rs");
            format!("#[path = {file:?}]\nmod {name};\n")
        })
        .collect();
    let written = Path::new(&env::var("OUT_DIR").unwrap()).join("modules.rs");
    fs::write(written, modules).unwrap();
}
