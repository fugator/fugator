//! The nodes of modules that the module of a place does not use yet: those of the program, and those in files that a
//! `use` would find (`files::beside`). Who takes one gets the `use`, too.

use std::collections::HashSet;
use std::sync::Arc;

use super::own::{self, Module};
use super::{Item, trial};
use crate::edit::{Change, Gesture, change_at};
use crate::project::File;

/// What comes into a program with a node.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Brings {
    /// The `use` that its module gets.
    used: String,
    /// The files that hold the modules that the program lacks.
    pub files: Vec<File>,
}

impl Brings {
    /// The change with the `use` in the module in which this byte of the old text stands.
    pub fn with_the_use(&self, change: Change, text: &str, at: usize) -> Option<Change> {
        let text_of_it = self.used.clone();
        let used = change_at(text, at, &Gesture::Declare { text: text_of_it }).ok()?;
        used.splices.into_iter().try_fold(change, Change::and)
    }

    /// The text with the modules of the files behind it.
    pub fn with_the_files(&self, mut text: String) -> String {
        for file in &self.files {
            text += "\n;; ---\n";
            text += &file.text;
        }
        text
    }
}

/// These nodes, seen from the module in which this byte of the text stands. The files hold one module each.
pub(super) fn items(text: &str, at: usize, files: &[File]) -> Vec<Item> {
    let there = own::modules(text).unwrap_or_default();
    let Some(here) = there.iter().position(|(range, _)| {
        // The last one ends where the text does.
        range.start <= at && at <= range.end
    }) else {
        return Vec::new();
    };
    let read = files.iter().filter_map(|file| {
        let (_, module) = own::modules(&file.text)?.swap_remove(0);
        Some((file, module))
    });
    let read: Vec<(&File, Module<'_>)> = read.collect();
    let in_a_file = |name: &str| read.iter().position(|(_, of)| of.name == Some(name));
    let here = &there[here].1;
    // The files of all modules that come with one. None where one of them is missing, or uses the module of this place: an
    // operator could lead back to itself.
    let files_with = |name: &str| {
        let (mut reached, mut brought) = (vec![name.to_string()], Vec::new());
        let mut at = 0;
        while let Some(name) = reached.get(at).cloned() {
            at += 1;
            let mut there = there.iter().map(|(_, of)| of);
            let own = there.find(|of| of.name == Some(&name));
            let used = match (own, in_a_file(&name)) {
                _ if here.name == Some(&name) => return None,
                (Some(own), _) => own.uses(),
                (None, _) if crate::module::is_a_library(&name) => continue,
                (None, k) => {
                    brought.push(k?);
                    read[k?].1.uses()
                }
            };
            for of in used {
                if !reached.iter().any(|name| name == of.module) {
                    reached.push(of.module.to_string());
                }
            }
        }
        Some(brought)
    };
    let uses = here.uses();
    let used: HashSet<&str> = uses.iter().map(|of| of.module).collect();
    let mut known: HashSet<String> = trial::library().iter().map(|of| of.name.clone()).collect();
    let names = here.all_names().into_iter().chain(here.bound_names());
    known.extend(names.map(str::to_string));
    known.extend(own::names(text, at));
    let own = there.iter().map(|(_, of)| of);
    let others = read.iter().map(|(_, of)| of);
    let mut found = Vec::new();
    for module in own.chain(others) {
        let Some(name) = module.name.filter(|name| !used.contains(name)) else {
            continue;
        };
        let Some(brought) = files_with(name) else {
            continue;
        };
        let is_plain = module.names().iter().all(|name| !known.contains(*name));
        let prefix = match is_plain {
            true => None,
            false => Some(prefix(name, |of| {
                uses.iter().any(|used| used.prefix == format!("{of}/"))
            })),
        };
        let used = match &prefix {
            None => format!("(use {name})"),
            Some(prefix) => format!("(use {name} :as {prefix})"),
        };
        let files = brought.iter().map(|&k| read[k].0.clone()).collect();
        let brings = Arc::new(Brings { used, files });
        let private = module.private();
        let prefix = prefix.map_or(String::new(), |of| format!("{of}/"));
        let items = module.items(&prefix, |name| !private.contains(name));
        found.extend(items.into_iter().map(|item| Item {
            brings: Some(brings.clone()),
            ..item
        }));
    }
    found
}

/// What stands before the names of a module: the last part of its own name, or else all of it.
fn prefix(name: &str, is_taken: impl Fn(&str) -> bool) -> String {
    let last = name.rsplit('.').next().unwrap_or(name).to_string();
    let all = name.replace('.', "-");
    let numbered = (2_u32..).map(|k| format!("{all}{k}"));
    let mut names = [last, all.clone()].into_iter().chain(numbered);
    names.find(|of| !is_taken(of)).unwrap_or(all)
}
