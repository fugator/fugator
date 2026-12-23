//! A program out of several files.
//!
//! Which file holds which module, and which is the root, the project says and not the language
//! (ADR-0073, P9). Here whoever asks says it: one file is the program, and among the others a `use`
//! finds a module by the name in its `(module …)`, as the driver of the corpus does (ADR-0075
//! sentence 2). The program and the files it reaches in this way become one block (ADR-0075
//! sentence 1), and each line of that block is a line of one of them.

use std::collections::VecDeque;

use crate::block;
use crate::module::{self, Named};
use crate::read::is_space;

/// The line between two files, as between two modules of a block.
const BETWEEN: &str = "\n;; ---\n";

/// A file: what it is called, and its text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct File {
    /// What an answer calls it.
    pub name: String,
    pub text: String,
}

/// A program with the files it reaches.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Project {
    text: String,
    /// Each file, the program first, with the line of the block in which it begins.
    files: Vec<(u32, File)>,
}

impl Project {
    /// The program with every one of the others that holds a module it reaches. The error says why
    /// they make no program.
    ///
    /// A file that cannot be read tells no name. Where a `use` names a module that no file holds, and
    /// such a file writes `module` before that name, it is taken for that module, so that its error
    /// is found and not only that the module is missing.
    pub fn new(program: File, others: Vec<File>) -> Result<Project, String> {
        let files: Vec<File> = std::iter::once(program).chain(others).collect();
        let modules: Vec<_> = files.iter().map(|file| module::named(&file.text)).collect();
        let holding = |name: &str| -> Vec<usize> {
            let named = |of: &Named| of.name.as_deref() == Some(name);
            let holds = |k: &usize| modules[*k].iter().flatten().any(named);
            let found: Vec<usize> = (0..files.len()).filter(holds).collect();
            if !found.is_empty() || module::is_a_library(name) {
                return found;
            }
            let broken = |k: &usize| modules[*k].is_none() && names(&files[*k].text, name);
            (0..files.len()).find(broken).into_iter().collect()
        };
        let mut reached = Vec::new();
        let mut next = VecDeque::from([0]);
        while let Some(k) = next.pop_front() {
            if reached.contains(&k) {
                continue;
            }
            reached.push(k);
            match &modules[k] {
                Some(modules) => {
                    let uses = modules.iter().flat_map(|of| &of.uses);
                    next.extend(uses.flat_map(|name| holding(name)));
                }
                // Its brackets may reach into what stands behind it.
                None => break,
            }
        }
        let has_versions = |k: &&usize| !matches!(block::versions(&files[**k].text), Ok(None));
        if reached.len() > 1
            && let Some(&k) = reached.iter().find(has_versions)
        {
            let name = &files[k].name;
            return Err(format!(
                "{name}: a file with a line ;; === holds a whole program for each version, and no \
                 module comes to it from another file"
            ));
        }
        let mut project = Project {
            text: String::new(),
            files: Vec::new(),
        };
        let mut files: Vec<Option<File>> = files.into_iter().map(Some).collect();
        for file in reached.iter().filter_map(|&k| files[k].take()) {
            if !project.files.is_empty() {
                project.text += BETWEEN;
            }
            let before = project.text.matches('\n').count();
            let first = u32::try_from(before + 1).map_err(|_| "too many lines".to_string())?;
            project.text += &file.text;
            project.files.push((first, file));
        }
        Ok(project)
    }

    /// The text of the whole program: one block, each file a part of it.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// The file that is the program.
    pub fn program(&self) -> &File {
        &self.files[0].1
    }

    /// The files of the program, that one first.
    pub fn files(&self) -> impl Iterator<Item = &File> {
        self.files.iter().map(|(_, file)| file)
    }

    /// The file in which a line of the program stands, and which line of it that is.
    pub fn place(&self, line: u32) -> (&File, u32) {
        let behind = self.files.partition_point(|&(first, _)| first <= line);
        let (first, file) = &self.files[behind.saturating_sub(1)];
        (file, line - first + 1)
    }
}

/// Whether a text that cannot be read has the word `module` with this name behind it.
fn names(text: &str, name: &str) -> bool {
    let between = |c: char| is_space(c) || "()[]{}".contains(c);
    let words = || text.split(between).filter(|word| !word.is_empty());
    words()
        .zip(words().skip(1))
        .any(|pair| pair == ("module", name))
}
