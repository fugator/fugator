//! `switch FAULTS FROM TO ROOT PLACES`: writes the faults of a list into the Rust code of a folder, all at once,
//! each behind a switch that is off (`fault.rs`).
//!
//! FAULTS holds one fault of cargo-mutants in a line: number, file, genre, line, column and what it puts there,
//! with a tab between them. FROM is the folder with the code as it is, TO a copy of it whose files this
//! program writes anew, and ROOT the name of the crate that gets the module with the switch; its root is
//! `src/lib.rs`, and every other crate with a fault depends on it.
//!
//! PLACES then says where the faults stand, for errors of the compiler, with a tab between: a kind (`code::Kind`),
//! the file, the first byte there and the one after the last, and the numbers of the faults. It prints
//! those it left out: `never N` where the fault makes no Rust, and `alone N` where it has no form with a switch.

mod code;
// Compiled here too, so that the checks of this crate see it.
#[allow(dead_code)]
mod fault;
mod row;

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write;
use std::fs;
use std::path::Path;

use code::{Fault, Kind};
use proc_macro2::TokenStream;
use syn::spanned::Spanned;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [faults, from, to, root, places] = args.as_slice() else {
        eprintln!("usage: switch FAULTS FROM TO ROOT PLACES");
        std::process::exit(2);
    };
    let read = |path: &str| fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"));
    let write = |path: &str, text: &str| {
        fs::write(path, text).unwrap_or_else(|e| panic!("{path}: {e}"));
    };
    let mut files: BTreeMap<String, Vec<Fault>> = BTreeMap::new();
    for line in read(faults).lines() {
        let (file, fault) = fault_of(line).unwrap_or_else(|| panic!("no fault: {line:?}"));
        files.entry(file).or_default().push(fault);
    }
    let (mut named, mut in_macros) = (BTreeMap::new(), HashMap::new());
    names_below(Path::new(from), Path::new(from), &mut named, &mut in_macros);
    let mut list = String::new();
    let mut left: BTreeSet<u32> = BTreeSet::new();
    for (file, faults) in &files {
        let elsewhere = |name: &str, private: bool| {
            if in_macros.contains_key(name) {
                return true;
            }
            let others = named.iter().filter(|(other, _)| *other != file);
            let mut others = others.filter(|(other, _)| !private || is_below(other, file));
            others.any(|(_, names)| names.contains_key(name))
        };
        let switched = code::switched(&read(&format!("{from}/{file}")), faults, root, &elsewhere)
            .unwrap_or_else(|e| panic!("{file}: {e}"));
        write(&format!("{to}/{file}"), &switched.text);
        left.extend(faults.iter().map(|fault| fault.number));
        for place in switched.places {
            for number in &place.faults {
                left.remove(number);
            }
            let kind = match place.kind {
                Kind::Switch => "switch",
                Kind::Instead => "instead",
                Kind::Match => "match",
                Kind::Gives => "gives",
            };
            let numbers: Vec<String> = place.faults.iter().map(u32::to_string).collect();
            let (start, end, numbers) = (place.start, place.end, numbers.join(","));
            writeln!(list, "{kind}\t{file}\t{start}\t{end}\t{numbers}").unwrap();
        }
        for number in switched.never {
            left.remove(&number);
            println!("never {number}");
        }
    }
    write(places, &list);
    let lib = format!("{to}/src/lib.rs");
    let mut text = without_own_name(read(&lib), root).unwrap_or_else(|e| panic!("{lib}: {e}"));
    write!(
        text,
        "\n#[doc(hidden)]\npub mod __fault;\nextern crate self as {root};\n"
    )
    .unwrap();
    write(&lib, &text);
    write(&format!("{to}/src/__fault.rs"), include_str!("fault.rs"));
    for number in left {
        println!("alone {number}");
    }
}

/// The names in every file of Rust below a folder, by its path from the first one, and those in the macros of all.
fn names_below(
    first: &Path,
    folder: &Path,
    named: &mut BTreeMap<String, HashMap<String, usize>>,
    in_macros: &mut HashMap<String, usize>,
) {
    let entries = fs::read_dir(folder).unwrap_or_else(|e| panic!("{}: {e}", folder.display()));
    for path in entries.map(|entry| entry.expect("an entry of the folder").path()) {
        if path.is_dir() {
            if !path.ends_with("target") {
                names_below(first, &path, named, in_macros);
            }
        } else if path.extension().is_some_and(|end| end == "rs") {
            let text =
                fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
            let name = path.strip_prefix(first).expect("below the first");
            let names = named
                .entry(name.to_string_lossy().replace('\\', "/"))
                .or_default();
            let tokens: TokenStream = text
                .parse()
                .unwrap_or_else(|e| panic!("{}: {e}", path.display()));
            code::names_in_macros(tokens.clone(), in_macros);
            code::names(tokens, names);
        }
    }
}

/// Whether the module of `other` stands in that of `file`, and so sees what is private there.
fn is_below(other: &str, file: &str) -> bool {
    let (folder, name) = file.rsplit_once('/').unwrap_or(("", file));
    let folder = match name {
        "lib.rs" | "main.rs" | "mod.rs" => folder.to_string(),
        _ => file.trim_end_matches(".rs").to_string(),
    };
    other.starts_with(&format!("{folder}/"))
}

/// A crate may name itself already, perhaps only for its tests, and a second time is an error. Blanks stand there
/// instead, so that every other place stays where it is.
fn without_own_name(mut text: String, root: &str) -> syn::Result<String> {
    for item in syn::parse_file(&text)?.items {
        if let syn::Item::ExternCrate(item) = item
            && item.ident == "self"
            && item.rename.as_ref().is_some_and(|(_, name)| name == root)
        {
            let place = item.span().byte_range();
            text.replace_range(place.clone(), &" ".repeat(place.len()));
        }
    }
    Ok(text)
}

/// The file of a line of FAULTS, and the fault.
fn fault_of(line: &str) -> Option<(String, Fault)> {
    let mut parts = line.splitn(6, '\t');
    let number = parts.next()?.parse().ok()?;
    let file = parts.next()?.to_string();
    let genre = parts.next()?.to_string();
    let line = parts.next()?.parse().ok()?;
    let column = parts.next()?.parse().ok()?;
    let instead = parts.next()?.to_string();
    Some((
        file,
        Fault {
            number,
            genre,
            line,
            column,
            instead,
        },
    ))
}
