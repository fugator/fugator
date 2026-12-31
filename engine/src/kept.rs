//! What the `Stored` of a program hold from one run to the next (STORE-16, STORE-18, STORE-20, STORE-28): the files of
//! text in which a host keeps it, and what a run makes of them.
//!
//! In a file stands for each `Stored` its name, a number that grows with every change, how its type is written, and the
//! value, much as a program writes it:
//!
//! ```text
//! (Stored werke :saved 12 :type "(List Werk)" :types ["(defrecord Werk (name String))"] :value [(Werk :name "A")])
//! ```
//!
//! No word in a value means something of the program, so that it can be read whatever the program defines, and a list
//! takes no longer to read than it is long.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fmt::Write;
use std::slice::from_ref;
use std::sync::Arc;

use crate::bytes::{In, InBytes, Out, Puts, in_bytes};
use crate::civil::{Civil, DAY};
use crate::device::{leaves_the_project, plain};
use crate::finite::is_finite;
use crate::identity::{Id, Made};
use crate::library::{BuiltIn, Generic, Vector};
use crate::message::written;
use crate::module::without_a_mark;
use crate::scope::{Declared, Geometry, Parts, Scoped, Spelling};
use crate::score::names_of_a_clip;
use crate::session::Version;
use crate::shown::shown_value;
use crate::stored::{Declarations, Held, Store, Stored};
use crate::{Value, carried};

/// Why a program does not play, or not go over to a version, whose `Stored` finds what it cannot take.
pub const UNREADABLE: &str = "what was saved in this Stored before cannot be read";
pub const ANOTHER_TYPE: &str = "what was saved in this Stored before is of another type";

/// How deep values may lie in one another: twice as deep as those that a program computes, as an `Id` holds more.
const DEEPEST: usize = 1 << 10;
/// How long the text of a value may be. An `Id` that is made of two others, again and again, has no end.
const LONGEST: usize = 1 << 28;
/// The greatest number that a file may give to what was saved: no program saves so often.
const LATEST: u64 = 1 << 62;

/// The first line of every file.
const HEAD: &str =
    ";; What a Stored holds, kept by fugator. Without this file it begins with its :else.\n";

/// Why a value has no text.
const TOO_LARGE: &str = "it is too large to be kept";
const NO_TEXT: &str = "the engine keeps no value of its type yet";

/// A file in the data folder of a project (STORE-10), or a folder in it that nobody can read.
#[derive(Clone, Debug, Default)]
pub struct File {
    /// Its path in that folder, with `/` between its parts; none for the data folder itself.
    pub path: String,
    /// What lies in each `Stored` of it, by its name.
    entries: BTreeMap<String, Entry>,
    /// Why nobody can read it.
    problem: Option<String>,
    is_a_folder: bool,
    /// The greatest number that stands in it: what is saved from now on is later, also than what someone repairs by hand.
    last: u64,
}

in_bytes!(File {
    path,
    entries,
    problem,
    is_a_folder,
    last
});

/// The numbers behind each `:saved` in a text that is no whole file.
fn numbers_in(text: &str) -> impl Iterator<Item = u64> {
    let behind = text.split(":saved").skip(1);
    let numbers = behind.filter_map(|text| text.split_whitespace().next()?.parse().ok());
    numbers.filter(|number| *number <= LATEST)
}

/// What lies in a `Stored`.
#[derive(Clone, Debug)]
struct Entry {
    /// Of two for one name the one with the greater number counts.
    number: u64,
    of: Arc<Spelling>,
    value: Arc<Value>,
}

/// What was saved in a `Stored`, for what a run leaves to the next one: a file is written once a second at most, and what
/// the islands do goes on from their last tick (STORE-28).
#[derive(Clone, Debug)]
pub(crate) struct Saved {
    /// The path of the file in which it is to lie, and its name there.
    path: String,
    name: String,
    entry: Entry,
}
in_bytes!(Saved { path, name, entry });

impl InBytes for Entry {
    fn puts(&self, out: &mut Out) -> Puts {
        self.number.puts(out)?;
        self.of.text.puts(out)?;
        let definitions: Vec<String> = self.of.definitions.iter().cloned().collect();
        definitions.puts(out)?;
        self.value.as_ref().puts(out)
    }

    fn takes(from: &mut In<'_>) -> Option<Entry> {
        let number = InBytes::takes(from)?;
        let text = InBytes::takes(from)?;
        let definitions: Vec<String> = InBytes::takes(from)?;
        let definitions = definitions.into_iter().collect();
        Some(Entry {
            number,
            of: Arc::new(Spelling { text, definitions }),
            value: Arc::new(InBytes::takes(from)?),
        })
    }
}

impl File {
    /// The file at this path with this text in it.
    pub fn read(path: String, text: &str) -> File {
        match (Text {
            left: text,
            line: 1,
        })
        .entries()
        {
            Ok(entries) => File {
                path,
                entries,
                ..File::default()
            },
            Err(problem) => File {
                last: numbers_in(text).max().unwrap_or(0),
                ..File::unreadable(path, problem)
            },
        }
    }

    /// The file at this path, which nobody can read for this reason.
    pub fn unreadable(path: String, problem: String) -> File {
        File {
            path,
            problem: Some(problem),
            ..File::default()
        }
    }

    /// The folder at this path, in which nobody can see for this reason what lies there.
    pub fn shut(path: String, problem: String) -> File {
        File {
            is_a_folder: true,
            ..File::unreadable(path, problem)
        }
    }

    /// Whether this is what lies at a path, or a folder on the way to it.
    fn is_on_the_way_to(&self, path: &str) -> bool {
        let behind = path.strip_prefix(&self.path);
        behind.is_some_and(|behind| match self.is_a_folder {
            true => self.path.is_empty() || behind.is_empty() || behind.starts_with('/'),
            false => behind.is_empty(),
        })
    }

    /// Whether the same lies in both: whatever is saved in a file gets a greater number than all before.
    pub fn is(&self, other: &File) -> bool {
        let last = |file: &File| file.entries.values().map(|entry| entry.number).max();
        self.path == other.path && last(self) == last(other)
    }

    /// What is to stand in it, or why it has no text.
    pub fn text(&self) -> Result<String, &'static str> {
        let mut out = HEAD.to_string();
        for (name, Entry { number, of, value }) in &self.entries {
            let text = |text: &String| shown_value(&Value::String(text.clone()));
            let types: Vec<String> = of.definitions.iter().map(text).collect();
            let (of, types) = (text(&of.text), types.join(" "));
            let _ = write!(
                out,
                "(Stored {name} :saved {number} :type {of} :types [{types}] :value "
            );
            writes(value, &mut out)?;
            out.push_str(")\n");
        }
        Ok(out)
    }
}

/// What lies in the data folder while a program plays.
#[derive(Debug, Default)]
pub(crate) struct Kept {
    files: BTreeMap<String, File>,
    /// Those that nobody can read, and such folders.
    unreadable: Vec<File>,
    /// In which file each name lies, as it was saved last.
    lies: HashMap<String, String>,
    /// How often something was saved, over all runs.
    number: u64,
    /// The names of what [`Kept::takes`] has found saved the last time.
    pub(crate) news: Vec<String>,
    /// The paths of the files that lack what the run before has saved last.
    lack: BTreeSet<String>,
}

/// A `Stored` that finds what it cannot take.
pub(crate) struct Unfit {
    /// The node of its declaration.
    pub(crate) node: usize,
    pub(crate) reason: &'static str,
    /// The file, and what is wrong with it.
    pub(crate) file: String,
    pub(crate) why: String,
}

impl Kept {
    pub(crate) fn of(files: Vec<File>) -> Kept {
        let mut kept = Kept::default();
        for file in files {
            if file.problem.is_some() {
                kept.number = kept.number.max(file.last);
                kept.unreadable.push(file);
                continue;
            }
            for (name, entry) in &file.entries {
                kept.number = kept.number.max(entry.number);
                let is_later = match kept.lies.get(name) {
                    Some(path) => {
                        // Of two alike, such as a copy that someone has made, its own file counts.
                        let is_its_own = |path: &String| *path == path_of(name);
                        let last = kept.files[path].entries[name].number;
                        (entry.number, is_its_own(&file.path)) > (last, is_its_own(path))
                    }
                    None => true,
                };
                if is_later {
                    kept.lies.insert(name.clone(), file.path.clone());
                }
            }
            kept.files.insert(file.path.clone(), file);
        }
        kept
    }

    /// What was saved last under this name, and in which file it lies: of two alike in this one.
    fn last(&self, name: &str, own: &str) -> Option<(&str, &Entry)> {
        let of = |path: &str| {
            let (path, file) = self.files.get_key_value(path)?;
            Some((path.as_str(), file.entries.get(name)?))
        };
        let last = of(self.lies.get(name)?)?;
        let own = of(own).filter(|own| own.1.number == last.1.number);
        Some(own.unwrap_or(last))
    }

    /// In which file it lies what this `Stored` finds under this name, or is to lie from now on.
    pub(crate) fn file_of(&self, name: &str, of: &Stored) -> String {
        let own = of.path();
        self.last(name, &own)
            .map_or(own.clone(), |last| last.0.to_string())
    }

    /// The number of the run that begins now: no `Id` that lies here was made in it (ID-03).
    pub(crate) fn run(&self) -> u64 {
        match self.number {
            0 => 0,
            last => last + 1,
        }
    }

    /// The same for a run that goes on after this one, of which an `Id` can be somewhere, too.
    pub(crate) fn run_after(&mut self, before: u64) -> u64 {
        let run = self.run().max(before + 1);
        // What is saved in it gets a greater number, and so does the run that finds that.
        self.number = self.number.max(run);
        run
    }

    /// Lets the `Stored` of a version begin with what lies here, unless this run knows better, and says in which file each
    /// has found something.
    pub(crate) fn fills(
        &self,
        store: &mut Store,
        version: &Version<'_>,
    ) -> Result<Vec<(String, String)>, Unfit> {
        let mut found: Vec<(String, String)> = Vec::new();
        // In which file the names lay that come into the store now.
        let mut come: HashMap<&String, &str> = HashMap::new();
        for stored in &version.scoped.outside.stored.all {
            let unfit = |reason, file: &str, why: String| Unfit {
                node: stored.node,
                reason,
                file: file.to_string(),
                why,
            };
            let own = stored.path();
            let can_be_read = |path: &str| {
                let mut unreadable = self.unreadable.iter();
                let Some(file) = unreadable.find(|file| file.is_on_the_way_to(path)) else {
                    return Ok(());
                };
                let why = file.problem.clone().unwrap_or_default();
                Err(unfit(UNREADABLE, &file.path, why))
            };
            can_be_read(&own)?;
            // It reads the first of its names under which something is there (STORE-18).
            for name in [&stored.name].into_iter().chain(&stored.was) {
                if let Some(held) = store.held(name) {
                    let path = self.last(name, &own).map_or(own.as_str(), |last| last.0);
                    if held.of != stored.spelled {
                        let why = of_another_type(name, &held.of, &stored.spelled);
                        return Err(unfit(ANOTHER_TYPE, path, why));
                    }
                    let path = come.get(name);
                    found.extend(path.map(|path| (stored.name.clone(), path.to_string())));
                    break;
                }
                can_be_read(&path_of(name))?;
                let Some((path, entry)) = self.last(name, &own) else {
                    continue;
                };
                if entry.of != stored.on_disk {
                    let why = of_another_type(name, &entry.of, &stored.on_disk);
                    return Err(unfit(ANOTHER_TYPE, path, why));
                }
                // No `Save` leaves a number that is not finite (STORE-32).
                let value = fitted(&entry.value, &stored.of, &version.scoped).filter(is_finite);
                let Some(value) = value else {
                    let why = format!("{name} is no value of the type {}", entry.of.text);
                    return Err(unfit(UNREADABLE, path, why));
                };
                let held = Held {
                    of: Arc::clone(&stored.spelled),
                    value: Arc::new(value),
                };
                store.begins_with(name, held);
                come.insert(name, path);
                found.push((stored.name.clone(), path.to_string()));
                break;
            }
        }
        Ok(found)
    }

    /// What nobody can read, each with the reason.
    pub(crate) fn unreadable(&self) -> impl Iterator<Item = (&str, &str)> {
        let all = self.unreadable.iter();
        all.map(|file| (file.path.as_str(), file.problem.as_deref().unwrap_or("")))
    }

    /// What lies here under a name that no `Stored` of a version reads, each with its file.
    pub(crate) fn unread(&self, version: &Version<'_>) -> Vec<(String, String)> {
        let all = &version.scoped.outside.stored.all;
        let reads = |of: &Stored, name: &String| of.name == *name || of.was.contains(name);
        let names = self.lies.iter();
        let unread = names.filter(|(name, _)| !all.iter().any(|of| reads(of, name)));
        let mut unread: Vec<_> = unread
            .map(|(name, path)| (name.clone(), path.clone()))
            .collect();
        unread.sort_unstable();
        unread
    }

    /// The files that are to change after what was saved since the last time, each as a whole. What lies in another file from
    /// now on stays in the old one, too, where the later one counts: so it always lies somewhere, also where only one of the
    /// two can be written, and nothing goes that someone has laid there.
    pub(crate) fn takes(&mut self, stored: &Declarations, store: &mut Store) -> Vec<File> {
        let mut changed = std::mem::take(&mut self.lack);
        self.news.clear();
        let saved: HashSet<String> = store.news().map(|(name, _)| name.to_string()).collect();
        // After a swap the text can call the type of what lies here otherwise (SWAP-70).
        let has_come_over = std::mem::take(&mut store.has_come_over);
        let lies_here = |of: &&Stored| self.lies.get(&of.name) == Some(&of.path());
        let others = stored.all.iter().filter(|_| has_come_over);
        let others = others.filter(lies_here).map(|of| of.name.clone());
        let others: Vec<String> = others.filter(|name| !saved.contains(name)).collect();
        for name in saved.iter().chain(&others) {
            let (Some(of), Some(held)) = (stored.of(name), store.held(name)) else {
                continue;
            };
            let stored = &stored.all[of];
            let path = stored.path();
            let of = match held.of == stored.spelled {
                true => &stored.on_disk,
                false => &held.of,
            };
            let lies = self.lies.get(name).filter(|lies| **lies == path);
            let last = lies.map(|path| &self.files[path].entries[name]);
            if last.is_some_and(|last| last.of == *of && carried::same(&last.value, &held.value)) {
                continue;
            }
            self.number += 1;
            let entry = Entry {
                number: self.number,
                of: Arc::clone(of),
                value: Arc::clone(&held.value),
            };
            let file = self.files.entry(path.clone()).or_default();
            file.path.clone_from(&path);
            file.entries.insert(name.to_string(), entry);
            self.lies.insert(name.to_string(), path.clone());
            self.news.push(name.to_string());
            changed.insert(path);
        }
        let files = changed.iter().map(|path| self.files[path].clone());
        files.collect()
    }

    /// What was saved last under these names.
    pub(crate) fn saved<'n>(&self, names: impl Iterator<Item = &'n String>) -> Vec<Saved> {
        let saved = names.filter_map(|name| {
            let path = self.lies.get(name)?;
            Some(Saved {
                path: path.clone(),
                name: name.clone(),
                entry: self.files[path].entries.get(name)?.clone(),
            })
        });
        saved.collect()
    }

    /// The run before has saved this and may have broken off before it lay in its file: there it is to stand from the first
    /// tick on.
    pub(crate) fn comes_back(&mut self, saved: Vec<Saved>) {
        for Saved { path, name, entry } in saved {
            let lies = self.lies.get(&name).map(|path| &self.files[path]);
            let is_there = lies.is_some_and(|file| entry.number <= file.entries[&name].number);
            let mut unreadable = self.unreadable.iter();
            if is_there || unreadable.any(|file| file.is_on_the_way_to(&path)) {
                continue;
            }
            self.number = self.number.max(entry.number);
            let file = self.files.entry(path.clone()).or_default();
            file.path.clone_from(&path);
            file.entries.insert(name.clone(), entry);
            self.lies.insert(name, path.clone());
            self.lack.insert(path);
        }
    }
}

/// Why a `Stored` of this type cannot take what was saved under this name.
fn of_another_type(name: &str, was: &Spelling, is: &Spelling) -> String {
    match was.text == is.text {
        true => format!(
            "{name} was saved with another definition of its type {}",
            was.text
        ),
        false => format!("{name} is a value of the type {} there", was.text),
    }
}

impl Stored {
    /// The file in which it lies (STORE-10).
    fn path(&self) -> String {
        match &self.file {
            // Who writes it says that it is none.
            Some(file) if leaves_the_project(file) => file.clone(),
            Some(file) => plain(file),
            None => path_of(&self.name),
        }
    }
}

/// The file of the `Stored` of this name that names none: on every system one that no other name has, also where capital
/// and small letters are alike.
fn path_of(name: &str) -> String {
    // What Windows takes for a device, whatever stands behind the point.
    let is_reserved = match name {
        "con" | "prn" | "aux" | "nul" => true,
        _ => name
            .strip_prefix("com")
            .or(name.strip_prefix("lpt"))
            .is_some_and(|of| of.len() == 1 && of.bytes().all(|byte| byte.is_ascii_digit())),
    };
    let mut path = String::new();
    for (k, byte) in name.bytes().enumerate() {
        match byte {
            b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' if k > 0 || !is_reserved => {
                path.push(char::from(byte));
            }
            _ => {
                let _ = write!(path, "%{byte:02X}");
            }
        }
    }
    path + ".fuga"
}

/// What is still to write of a value.
enum Step<'v> {
    /// A value in so many others, with a blank before it or without.
    Value(&'v Value, usize, bool),
    /// The name of a field.
    Field(&'v str),
    Closes(char),
}

/// Writes a value, or says why it has no text. It holds what is left in a list, so that a thread with a small stack writes
/// a deep value, too.
fn writes(value: &Value, out: &mut String) -> Result<(), &'static str> {
    let mut left = vec![Step::Value(value, 0, false)];
    while let Some(step) = left.pop() {
        match step {
            Step::Value(value, depth, has_a_blank) => {
                if depth > DEEPEST || out.len() > LONGEST {
                    return Err(TOO_LARGE);
                }
                if has_a_blank {
                    out.push(' ');
                }
                begins(value, depth + 1, out, &mut left)?;
            }
            Step::Field(name) => {
                let _ = write!(out, " :{name}");
            }
            Step::Closes(closes) => out.push(closes),
        }
    }
    Ok(())
}

/// Writes a value up to the first one in it, and leaves the rest as steps, the last one first.
fn begins<'v>(
    value: &'v Value,
    depth: usize,
    out: &mut String,
    left: &mut Vec<Step<'v>>,
) -> Result<(), &'static str> {
    let mut all = |(opens, word, closes): (char, &str, char), values: &'v [Value]| {
        out.push(opens);
        *out += word;
        left.push(Step::Closes(closes));
        let values = values.iter().enumerate().rev();
        left.extend(values.map(|(k, value)| Step::Value(value, depth, k > 0 || !word.is_empty())));
    };
    match value {
        Value::Int(_)
        | Value::Float(_)
        | Value::Bool(_)
        | Value::String(_)
        | Value::Keyword(_)
        | Value::Unit => *out += &written(value),
        Value::ShowTime(units) => one("show-time", units, out),
        Value::Duration(units) => one("duration", units, out),
        Value::Civil(of, count) => one(word_of(*of), count, out),
        Value::List(values) => all(('[', "", ']'), values),
        Value::Vector(values) => all(('(', of_a_vector(values), ')'), values),
        Value::Stereo(values) => all(('(', "stereo", ')'), values),
        Value::Curve(values) => all(('(', "curve", ')'), values),
        Value::Mesh(values) => all(('(', "mesh", ')'), values),
        Value::Anim(values) => all(('(', "anim", ')'), values),
        Value::Pair(parts) => all(('(', "pair", ')'), &parts[..]),
        Value::Score { clips, free, reach } => {
            let reach = reach.map_or_else(String::new, |reach| reach.to_string());
            all(('(', &format!("score {free} [{reach}]"), ')'), clips);
        }
        Value::Map(entries) => {
            out.push('{');
            left.push(Step::Closes('}'));
            for (k, (key, value)) in entries.iter().enumerate().rev() {
                left.push(Step::Value(value, depth, true));
                left.push(Step::Value(key, depth, k > 0));
            }
        }
        Value::Case { name, payload } => {
            // A keyword behind the name is that of a field.
            let is_a_field = matches!(payload.first(), Some(Value::Keyword(_)));
            let name = match is_plain(name) && !is_a_field {
                true => name.clone(),
                false => format!("case {}", shown_value(&Value::String(name.clone()))),
            };
            all(('(', &name, ')'), payload);
        }
        Value::Record { name, fields } => {
            out.push('(');
            match is_plain(name) && !fields.is_empty() {
                true => *out += name,
                false => {
                    *out += "record ";
                    *out += &shown_value(&Value::String(name.clone()));
                }
            }
            left.push(Step::Closes(')'));
            for (field, value) in fields.iter().rev() {
                left.push(Step::Value(value, depth, true));
                left.push(Step::Field(field));
            }
        }
        Value::Id(id) => {
            let (made, from) = id.parts();
            let made = made.map_or_else(String::new, |made| {
                let site = shown_value(&Value::String(made.site.clone()));
                format!("{} {site} {} {}", made.run, made.tick, made.elements)
            });
            all(('(', &format!("id [{made}]"), ')'), from);
        }
        Value::OscMessage { address, arguments } => {
            let address = shown_value(&Value::String(address.clone()));
            all(('(', &format!("osc {address}"), ')'), arguments);
        }
        // A picture lies on the GPU.
        Value::ToWrite { content, .. } if matches!(**content, Value::Raster { .. }) => {
            return Err(NO_TEXT);
        }
        Value::ToWrite { name, content } => {
            let name = shown_value(&Value::String(name.clone()));
            all(('(', &format!("write-text {name}"), ')'), from_ref(content));
        }
        Value::Pool { .. }
        | Value::Events(_)
        | Value::Size(_)
        | Value::Raster { .. }
        | Value::Layers(_)
        | Value::Audio(_)
        | Value::Layout(_)
        | Value::Medium(_) => return Err(NO_TEXT),
    }
    Ok(())
}

fn one(word: &str, number: impl std::fmt::Display, out: &mut String) {
    let _ = write!(out, "({word} {number})");
}

/// Whether a name stands for itself: what a module defines has a number behind it, which an `Id` keeps.
fn is_plain(name: &str) -> bool {
    name.starts_with(|c: char| !c.is_lowercase()) && !name.contains(is_an_end)
}

/// The word for a vector with these components.
fn of_a_vector(components: &[Value]) -> &'static str {
    match Vector::of_these(components).name() {
        "Vec2" => "vec2",
        "Vec3" => "vec3",
        "IVec2" => "ivec2",
        "IVec3" => "ivec3",
        // Its channels are multiplied with its opacity (RASTER-53).
        _ => "color",
    }
}

fn word_of(of: Civil) -> &'static str {
    match of {
        Civil::WallTime => "wall-time",
        Civil::Date => "date",
        Civil::TimeOfDay => "time-of-day",
    }
}

/// Whether this character parts words, as in a program.
fn is_blank(c: char) -> bool {
    matches!(c, ' ' | '\t' | '\n' | '\r')
}

/// Whether a word ends before this character.
fn is_an_end(c: char) -> bool {
    is_blank(c) || "()[]{}\";".contains(c)
}

/// What is left to read of a text, and in which line that begins.
#[derive(Clone, Copy)]
struct Text<'t> {
    left: &'t str,
    line: usize,
}

#[derive(Clone, Debug, PartialEq)]
enum Word<'t> {
    /// A bracket.
    Of(char),
    Quoted(String),
    Leaf(&'t str),
    /// The text is over.
    End,
}

impl<'t> Text<'t> {
    fn wrong(&self, why: &str) -> String {
        format!("line {}: {why}", self.line)
    }

    fn next(&mut self) -> Result<Word<'t>, String> {
        loop {
            let left = self.left.trim_start_matches(is_blank);
            let blank = &self.left[..self.left.len() - left.len()];
            self.line += blank.matches('\n').count();
            self.left = left;
            match left.starts_with(';') {
                true => self.left = &left[left.find('\n').unwrap_or(left.len())..],
                false => break,
            }
        }
        let Some(first) = self.left.chars().next() else {
            return Ok(Word::End);
        };
        if first == '"' {
            return self.quoted().map(Word::Quoted);
        }
        let end = match is_an_end(first) {
            true => first.len_utf8(),
            false => self.left.find(is_an_end).unwrap_or(self.left.len()),
        };
        let (word, left) = self.left.split_at(end);
        self.left = left;
        Ok(match is_an_end(first) {
            true => Word::Of(first),
            false => Word::Leaf(word),
        })
    }

    /// The text in quotes that begins here, as [`shown_value`] writes it.
    fn quoted(&mut self) -> Result<String, String> {
        let mut text = String::new();
        let mut signs = self.left.char_indices().skip(1);
        while let Some((at, sign)) = signs.next() {
            match sign {
                '"' => {
                    self.line += self.left[..at].matches('\n').count();
                    self.left = &self.left[at + 1..];
                    return Ok(text);
                }
                '\\' => text.push(match signs.next() {
                    Some((_, 'n')) => '\n',
                    Some((_, 'r')) => '\r',
                    Some((_, 't')) => '\t',
                    Some((_, sign @ ('"' | '\\'))) => sign,
                    _ => return Err(self.wrong("a sign behind a \\ that no text has")),
                }),
                sign => text.push(sign),
            }
        }
        Err(self.wrong("a text without an end"))
    }

    /// The next word, which is this one.
    fn expects(&mut self, word: &Word<'_>) -> Result<(), String> {
        let next = self.next()?;
        match next == *word {
            true => Ok(()),
            false => Err(self.wrong(&format!("{next:?} where {word:?} belongs"))),
        }
    }

    fn leaf(&mut self) -> Result<&'t str, String> {
        match self.next()? {
            Word::Leaf(leaf) => Ok(leaf),
            other => Err(self.wrong(&format!("{other:?} where a word belongs"))),
        }
    }

    fn text(&mut self) -> Result<String, String> {
        match self.next()? {
            Word::Quoted(text) => Ok(text),
            other => Err(self.wrong(&format!("{other:?} where a text belongs"))),
        }
    }

    fn number<N: std::str::FromStr>(&mut self) -> Result<N, String> {
        let leaf = self.leaf()?;
        let number = leaf.parse();
        number.map_err(|_| self.wrong(&format!("{leaf} is not the number that belongs there")))
    }

    /// Takes this bracket if it comes next.
    fn takes(&mut self, bracket: char) -> Result<bool, String> {
        let before = *self;
        let is_it = self.next()? == Word::Of(bracket);
        if !is_it {
            *self = before;
        }
        Ok(is_it)
    }

    /// Everything in a file.
    fn entries(&mut self) -> Result<BTreeMap<String, Entry>, String> {
        let mut entries = BTreeMap::new();
        loop {
            match self.next()? {
                Word::End => break,
                Word::Of('(') => {}
                other => return Err(self.wrong(&format!("{other:?} where a Stored belongs"))),
            }
            self.expects(&Word::Leaf("Stored"))?;
            let name = self.leaf()?.to_string();
            self.expects(&Word::Leaf(":saved"))?;
            let number = self.number()?;
            if number > LATEST {
                return Err(self.wrong("a number behind :saved that is too large"));
            }
            self.expects(&Word::Leaf(":type"))?;
            let text = self.text()?;
            self.expects(&Word::Leaf(":types"))?;
            self.expects(&Word::Of('['))?;
            let mut definitions = BTreeSet::new();
            while !self.takes(']')? {
                definitions.insert(self.text()?);
            }
            self.expects(&Word::Leaf(":value"))?;
            let value = Arc::new(self.value()?);
            self.expects(&Word::Of(')'))?;
            let of = Arc::new(Spelling { text, definitions });
            if let Some(_twice) = entries.insert(name, Entry { number, of, value }) {
                return Err(self.wrong("a second value for one Stored"));
            }
        }
        match entries.is_empty() {
            true => Err("there is nothing in it".to_string()),
            false => Ok(entries),
        }
    }

    /// The next value. What has begun waits in a list, so that a thread with a small stack reads a deep value, too.
    fn value(&mut self) -> Result<Value, String> {
        let mut open: Vec<Begun<'t>> = Vec::new();
        loop {
            if open.len() > DEEPEST {
                return Err(self.wrong("more values in one another than the engine reads"));
            }
            let word = self.next()?;
            let of_a_field = open.last_mut().filter(|begun| begun.waits_for_a_field());
            if let Some(begun) = of_a_field
                && word != Word::Of(')')
            {
                let field = match word {
                    Word::Leaf(leaf) => leaf.strip_prefix(':'),
                    _ => None,
                };
                let field = field.ok_or_else(|| self.wrong("a value where a field belongs"))?;
                begun.fields.push(field.to_string());
                continue;
            }
            let next = match word {
                Word::Quoted(text) => Next::Is(Value::String(text)),
                Word::Leaf(leaf) => Next::Is(self.plain(leaf)?),
                Word::Of('[') => Next::Begins(What::List),
                Word::Of('{') => Next::Begins(What::Map),
                Word::Of('(') => self.behind_a_bracket()?,
                other => match open.pop() {
                    Some(begun) if other == Word::Of(begun.what.closes()) => {
                        Next::Is(begun.whole().map_err(|why| self.wrong(why))?)
                    }
                    _ => return Err(self.wrong(&format!("{other:?} where a value belongs"))),
                },
            };
            match (next, open.last_mut()) {
                (Next::Begins(what), _) => open.push(Begun {
                    what,
                    values: Vec::new(),
                    fields: Vec::new(),
                }),
                (Next::Is(value), Some(begun)) => begun.values.push(value),
                (Next::Is(value), None) => return Ok(value),
            }
        }
    }

    fn plain(&self, leaf: &str) -> Result<Value, String> {
        let value = match leaf {
            "true" => Some(Value::Bool(true)),
            "false" => Some(Value::Bool(false)),
            _ if leaf.len() > 1 && leaf.starts_with(':') => Some(Value::Keyword(leaf.to_string())),
            _ if leaf.contains('.') => leaf.parse().ok().map(Value::Float),
            // Only in an `Id` and in a message numbers are not finite.
            "inf" | "-inf" | "NaN" => leaf.parse().ok().map(Value::Float),
            _ => leaf.parse().ok().map(Value::Int),
        };
        value.ok_or_else(|| self.wrong(&format!("{leaf} is no value")))
    }

    /// What stands in round brackets, up to the first value in it.
    fn behind_a_bracket(&mut self) -> Result<Next<'t>, String> {
        let word = match self.next()? {
            Word::Of(')') => return Ok(Next::Is(Value::Unit)),
            Word::Leaf(word) => word,
            other => return Err(self.wrong(&format!("{other:?} where a word belongs"))),
        };
        Ok(Next::Begins(match word {
            "show-time" => return self.one(Value::ShowTime),
            "duration" => return self.one(Value::Duration),
            "wall-time" => return self.civil(Civil::WallTime),
            "date" => return self.civil(Civil::Date),
            "time-of-day" => return self.civil(Civil::TimeOfDay),
            "vec2" | "vec3" | "ivec2" | "ivec3" | "color" => What::Vector(word),
            "stereo" => What::Stereo,
            "curve" => What::Curve,
            "mesh" => What::Mesh,
            "anim" => What::Anim,
            "pair" => What::Pair,
            "score" => {
                let free = self.number()?;
                self.expects(&Word::Of('['))?;
                let is_nowhere = self.takes(']')?;
                What::Score(free, (!is_nowhere).then(|| self.reach()).transpose()?)
            }
            "id" => What::Id(self.made()?),
            "osc" => What::Osc(self.text()?),
            "write-text" => What::ToWrite(self.text()?),
            "record" => What::Record(self.text()?),
            "case" => What::Case(self.text()?),
            name => {
                let mut ahead = *self;
                match ahead.next()? {
                    Word::Leaf(leaf) if leaf.starts_with(':') => What::Record(name.to_string()),
                    _ => What::Case(name.to_string()),
                }
            }
        }))
    }

    fn one<N: std::str::FromStr>(&mut self, of: impl Fn(N) -> Value) -> Result<Next<'t>, String> {
        let value = of(self.number()?);
        self.expects(&Word::Of(')'))?;
        Ok(Next::Is(value))
    }

    fn civil(&mut self, of: Civil) -> Result<Next<'t>, String> {
        let count: i64 = self.number()?;
        let is_one = match of {
            Civil::WallTime => true,
            // A day of which some point of time is.
            Civil::Date => count.unsigned_abs() <= (i64::MAX / DAY).unsigned_abs() + 1,
            Civil::TimeOfDay => (0..DAY).contains(&count),
        };
        if !is_one {
            return Err(self.wrong(&format!("{count} is no {}", of.name())));
        }
        self.expects(&Word::Of(')'))?;
        Ok(Next::Is(Value::Civil(of, count)))
    }

    /// How far `record` has written.
    fn reach(&mut self) -> Result<i64, String> {
        let reach = self.number()?;
        self.expects(&Word::Of(']'))?;
        Ok(reach)
    }

    /// Where an `Id` was made, if it was by `new-id`.
    fn made(&mut self) -> Result<Option<Made>, String> {
        self.expects(&Word::Of('['))?;
        if self.takes(']')? {
            return Ok(None);
        }
        let made = Made {
            run: self.number()?,
            site: self.text()?,
            tick: self.number()?,
            elements: self.number()?,
        };
        self.expects(&Word::Of(']'))?;
        Ok(Some(made))
    }
}

/// What a word gives: a value, or one that has others in it.
enum Next<'t> {
    Is(Value),
    Begins(What<'t>),
}

enum What<'t> {
    List,
    Map,
    /// By its word.
    Vector(&'t str),
    Stereo,
    Curve,
    Mesh,
    Anim,
    Pair,
    /// With the number that is free, and how far `record` has written.
    Score(i32, Option<i64>),
    Case(String),
    Record(String),
    Id(Option<Made>),
    /// By its address.
    Osc(String),
    /// By the name of the file.
    ToWrite(String),
}

/// A value that waits for those in it.
struct Begun<'t> {
    what: What<'t>,
    values: Vec<Value>,
    /// The names of those of a record.
    fields: Vec<String>,
}

impl What<'_> {
    fn closes(&self) -> char {
        match self {
            What::List => ']',
            What::Map => '}',
            _ => ')',
        }
    }
}

impl Begun<'_> {
    fn waits_for_a_field(&self) -> bool {
        matches!(self.what, What::Record(_)) && self.fields.len() == self.values.len()
    }

    /// The value, as all of those in it are there.
    fn whole(self) -> Result<Value, &'static str> {
        let Begun {
            what,
            values,
            fields,
        } = self;
        Ok(match what {
            What::List => Value::List(values),
            What::Map => {
                if values.len() % 2 > 0 {
                    return Err("a key without a value");
                }
                let mut values = values.into_iter();
                let entries = std::iter::from_fn(|| Some((values.next()?, values.next()?)));
                Value::Map(entries.collect())
            }
            What::Vector(word) => {
                let is_number = |of: &Value| match word.starts_with('i') {
                    true => matches!(of, Value::Int(_)),
                    false => matches!(of, Value::Float(_)),
                };
                let is_one = (2..=4).contains(&values.len())
                    && values.iter().all(is_number)
                    && of_a_vector(&values) == word;
                match is_one {
                    true => Value::Vector(values),
                    false => return Err("a vector without the numbers that it has"),
                }
            }
            What::Stereo => match values[..] {
                [Value::Float(_), Value::Float(_)] => Value::Stereo(values),
                _ => return Err("a sample without its two sides"),
            },
            What::Curve => Value::Curve(values),
            What::Mesh => Value::Mesh(values),
            What::Anim => Value::Anim(values),
            What::Pair => {
                let parts = <[Value; 2]>::try_from(values);
                Value::Pair(Box::new(parts.map_err(|_| "a pair has two parts")?))
            }
            What::Score(free, reach) => Value::Score {
                clips: values,
                free,
                reach,
            },
            What::Case(name) => Value::Case {
                name,
                payload: values,
            },
            What::Record(name) => {
                if fields.len() > values.len() {
                    return Err("a field without a value");
                }
                Value::Record {
                    name,
                    fields: fields.into_iter().zip(values).collect(),
                }
            }
            What::Id(made) => Value::Id(Id::new(made, values)),
            What::Osc(address) => {
                let goes_out = |of: &Value| {
                    matches!(
                        of,
                        Value::Int(_) | Value::Float(_) | Value::Bool(_) | Value::String(_)
                    )
                };
                match values.iter().all(goes_out) {
                    true => Value::OscMessage {
                        address,
                        arguments: values,
                    },
                    false => return Err("a message with a value that OSC does not know"),
                }
            }
            What::ToWrite(name) => match <[Value; 1]>::try_from(values) {
                Ok([content @ Value::String(_)]) => Value::ToWrite {
                    name,
                    content: Box::new(content),
                },
                _ => return Err("a file without the text that belongs in it"),
            },
        })
    }
}

/// The value as one of this type, whose records and cases have the names that the program knows them by; none where it
/// is not of the type. The walk is as deep as the value.
pub(crate) fn fitted(value: &Value, of: &Declared, scoped: &Scoped) -> Option<Value> {
    let types = &scoped.types;
    let fit = |values: &[Value], of: &Declared| -> Option<Vec<Value>> {
        let values = values.iter().map(|value| fitted(value, of, scoped));
        values.collect()
    };
    let each = |values: &[Value], of: &[Declared]| -> Option<Vec<Value>> {
        let values = values.iter().zip(of);
        let fitted: Option<Vec<Value>> = values
            .map(|(value, of)| fitted(value, of, scoped))
            .collect();
        fitted.filter(|fitted| fitted.len() == of.len())
    };
    Some(match (of, value) {
        (Declared::List(of), Value::List(values)) => Value::List(fit(values, of)?),
        (Declared::Geometry(Geometry::Curve, of), Value::Curve(values)) => {
            Value::Curve(fit(values, of)?)
        }
        (Declared::Geometry(Geometry::Mesh, of), Value::Mesh(values)) => {
            Value::Mesh(fit(values, of)?)
        }
        (Declared::Geometry(Geometry::Anim, of), Value::Anim(values)) => {
            Value::Anim(fit(values, of)?)
        }
        (Declared::Pair(of), Value::Pair(parts)) => {
            let parts = <[Value; 2]>::try_from(each(&parts[..], &of[..])?);
            Value::Pair(Box::new(parts.ok()?))
        }
        (Declared::Map(of), Value::Map(entries)) => {
            let entries = entries.iter().map(|(key, value)| {
                Some((fitted(key, &of[0], scoped)?, fitted(value, &of[1], scoped)?))
            });
            Value::Map(entries.collect::<Option<_>>()?)
        }
        (Declared::Option(of), Value::Case { name, payload }) => {
            let payload = match Generic::of(name)? {
                Generic::Some => each(payload, from_ref(&**of))?,
                Generic::None => each(payload, &[])?,
                _ => return None,
            };
            case(name, payload)
        }
        (Declared::Result(of), Value::Case { name, payload }) => {
            let of = match Generic::of(name)? {
                Generic::Ok => &of[0],
                Generic::Err => &of[1],
                _ => return None,
            };
            case(name, each(payload, from_ref(of))?)
        }
        (Declared::Edit(_), Value::Case { name, payload }) => match Generic::of(name)?.case()? {
            (BuiltIn::Edit, number) => case(name, each(payload, of.held_in(number)?)?),
            _ => return None,
        },
        (Declared::Score(what), Value::Score { clips, free, reach }) => {
            let clip = Declared::clip(Declared::clone(what));
            let clips = fit(clips, &clip)?;
            if !are_of_a_score(&clips, *free) {
                return None;
            }
            Value::Score {
                clips,
                free: *free,
                reach: *reach,
            }
        }
        (Declared::Named(_) | Declared::Clip(_), Value::Record { name, fields }) => {
            let (names, held) = match of {
                Declared::Named(k) => match &types[*k].parts {
                    Parts::Record(held) => (&types[*k].names, &held[..]),
                    Parts::Enum(_) => return None,
                },
                _ => (names_of_a_clip(), of.args()),
            };
            let is_named_so = without_a_mark(&names.name) == without_a_mark(name)
                && fields.iter().map(|(field, _)| field).eq(&names.parts);
            let values: Vec<Value> = fields.iter().map(|(_, value)| value.clone()).collect();
            let values = each(&values, held).filter(|_| is_named_so)?;
            Value::Record {
                name: names.name.clone(),
                fields: names.parts.iter().cloned().zip(values).collect(),
            }
        }
        (Declared::Named(k), Value::Case { name, payload }) => {
            let of = &types[*k];
            let Parts::Enum(cases) = &of.parts else {
                return None;
            };
            let mut names = of.names.parts.iter();
            let number = names.position(|case| without_a_mark(case) == without_a_mark(name))?;
            case(&of.names.parts[number], each(payload, &cases[number])?)
        }
        (Declared::StrokeId, Value::Id(_)) => value.clone(),
        (Declared::Camera, Value::Record { fields, .. })
            if of.is_type_of_any(value, types) && fields.iter().all(fits_in_a_camera) =>
        {
            value.clone()
        }
        _ if of.is_type_of(value, types) => value.clone(),
        _ => return None,
    })
}

/// Whether a score can hold these clips, whose next free number is this one: each has a smaller one of its own, and they stand
/// in their order (SCORE-08, SCORE-34).
fn are_of_a_score(clips: &[Value], free: i32) -> bool {
    let places: Option<Vec<(i64, i32)>> = clips.iter().map(place_in_a_score).collect();
    places.is_some_and(|places| {
        let numbers: HashSet<i32> = places.iter().map(|&(_, number)| number).collect();
        let are_free = numbers.iter().all(|number| (0..free).contains(number));
        are_free && numbers.len() == clips.len() && places.is_sorted()
    })
}

/// When a clip begins, and its number.
fn place_in_a_score(clip: &Value) -> Option<(i64, i32)> {
    let Value::Record { fields, .. } = clip else {
        return None;
    };
    let field = |name: &str| fields.iter().find(|(field, _)| field == name);
    match (&field("at")?.1, &field("nr")?.1) {
        (&Value::Duration(at), &Value::Int(number)) => Some((at, number)),
        _ => None,
    }
}

/// Whether this field of a camera has a value of its type (CAM-03).
fn fits_in_a_camera((field, value): &(String, Value)) -> bool {
    match (field.as_str(), value) {
        ("eye" | "target" | "up", Value::Vector(parts)) => Vector::of_these(parts) == Vector::VEC3,
        ("fov" | "near" | "far", Value::Float(_)) => true,
        _ => false,
    }
}

fn case(name: &str, payload: Vec<Value>) -> Value {
    Value::Case {
        name: name.to_string(),
        payload,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A file with each of these values in a `Stored` of its own.
    fn file(values: Vec<Value>) -> File {
        let of = Arc::new(Spelling {
            text: "(List \"a\\\n)".to_string(),
            definitions: ["(defrecord A)", "(defenum B (C))"]
                .map(String::from)
                .into(),
        });
        let entries = values.into_iter().zip(1..).map(|(value, number)| {
            let (of, value) = (Arc::clone(&of), Arc::new(value));
            (format!("größe-{number}"), Entry { number, of, value })
        });
        File {
            path: "a/b".to_string(),
            entries: entries.collect(),
            ..File::default()
        }
    }

    fn case(name: &str, payload: Vec<Value>) -> Value {
        Value::Case {
            name: name.to_string(),
            payload,
        }
    }

    fn record(name: &str, fields: Vec<(&str, Value)>) -> Value {
        let fields = fields.into_iter();
        Value::Record {
            name: name.to_string(),
            fields: fields.map(|(name, of)| (name.to_string(), of)).collect(),
        }
    }

    /// Whether the same lies in each `Stored`, to the bit.
    fn hold_the_same(a: &File, b: &File) -> bool {
        let is_same = |((name, a), (other, b)): ((&String, &Entry), (&String, &Entry))| {
            let is_so = name == other && a.number == b.number && a.of == b.of;
            is_so && carried::same(&a.value, &b.value)
        };
        a.entries.len() == b.entries.len() && a.entries.iter().zip(&b.entries).all(is_same)
    }

    fn all() -> Vec<Value> {
        let text = |text: &str| Value::String(text.to_string());
        let keyword = || Value::Keyword(":a.b/c-ä\u{2003}".to_string());
        let vector = |of: &[f32]| Value::Vector(of.iter().copied().map(Value::Float).collect());
        let message = |address: &str, arguments: Vec<Value>| Value::OscMessage {
            address: address.to_string(),
            arguments,
        };
        let to_write = |name: &str, content: &str| Value::ToWrite {
            name: name.to_string(),
            content: Box::new(text(content)),
        };
        let texts = [
            "",
            "\"",
            "\\",
            "\\n",
            "a\nb\r\t\0\u{7f}\u{85}\u{2028}",
            "(;[{}])",
            "e\u{301}",
        ];
        let floats = [
            0.0,
            -0.0,
            0.1,
            1.0,
            f32::MIN,
            f32::MAX,
            f32::MIN_POSITIVE,
            f32::from_bits(1),
            16_777_216.0,
            1e10,
            f32::INFINITY,
            f32::NEG_INFINITY,
        ];
        let of_a_run = Made {
            run: u64::MAX,
            site: "a \"b\" 3".to_string(),
            tick: 7,
            elements: 0,
        };
        let clip = |number: i32, at: i64| {
            let fields = vec![
                ("nr", Value::Int(number)),
                ("what", keyword()),
                ("at", Value::Duration(at)),
                ("until", case("None", Vec::new())),
            ];
            record("Clip", fields)
        };
        let score = |clips: Vec<Value>, reach: Option<i64>| Value::Score {
            clips,
            free: 9,
            reach,
        };
        let mut all = vec![
            score(Vec::new(), None),
            score(Vec::new(), Some(-3)),
            score(vec![clip(7, -1), clip(2, 5)], Some(i64::MAX)),
            Value::Unit,
            Value::Bool(true),
            Value::Bool(false),
            Value::Int(i32::MIN),
            Value::Int(i32::MAX),
            keyword(),
            Value::ShowTime(i128::from(i64::MAX) * 1000),
            Value::Duration(-1),
            Value::Civil(Civil::WallTime, 1_797_965_241_123_000),
            Value::Civil(Civil::Date, -1),
            Value::Civil(Civil::TimeOfDay, 0),
            Value::List(Vec::new()),
            Value::Map(Vec::new()),
            Value::Map(vec![(text("a"), Value::Int(1)), (text(""), Value::Unit)]),
            vector(&[0.1, -0.0]),
            vector(&[1.0, 2.0, 3.0]),
            vector(&[1.0, 2.0, 3.0, 0.5]),
            Value::Stereo(vec![Value::Float(0.1), Value::Float(-0.0)]),
            Value::Vector(vec![Value::Int(1), Value::Int(-2)]),
            Value::Vector(vec![Value::Int(1), Value::Int(-2), Value::Int(0)]),
            Value::Curve(vec![vector(&[1.0, 2.0]); 4]),
            Value::Mesh(vec![vector(&[1.0, 2.0, 0.0]); 3]),
            Value::Anim(vec![record("K", vec![("t", Value::Duration(1))])]),
            case("None", Vec::new()),
            case("Some", vec![keyword()]),
            case("Some", vec![Value::Int(1), keyword()]),
            case("vec2", vec![Value::Int(1)]),
            case("a b", vec![case("Größe", Vec::new())]),
            record("Leer", Vec::new()),
            record("A{1}", vec![("x", keyword()), ("id", Value::Unit)]),
            record("id", vec![("x", record("B", vec![("y", Value::Int(1))]))]),
            Value::Id(Id::new(Some(of_a_run), Vec::new())),
            message("/cue/3/go", Vec::new()),
            message("", floats.map(Value::Float).into()),
            to_write("a \"b\".txt", "\\\n\0"),
            message(
                "/a \"b\"\n",
                vec![
                    Value::Float(-0.0),
                    Value::Int(-7),
                    Value::Bool(true),
                    text("ä"),
                ],
            ),
        ];
        all.extend(texts.map(text));
        all.extend(floats.map(Value::Float));
        let id = Id::new(None, all.clone());
        all.push(Value::Id(Id::new(None, vec![Value::Id(id), text("a")])));
        all.push(Value::Pair(Box::new([
            Value::List(all.clone()),
            Value::Unit,
        ])));
        all
    }

    /// STORE-20: every value is the same to the bit when it has been written and read, and so is its text.
    #[test]
    fn what_is_written_is_read_again() {
        for value in all() {
            let file = file(vec![value]);
            let text = file.text().unwrap();
            let again = File::read(file.path.clone(), &text);
            assert!(again.problem.is_none(), "{text}{:?}", again.problem);
            assert!(hold_the_same(&again, &file), "{text}{again:?}");
            assert_eq!(again.text().unwrap(), text);
        }
        let file = file(all());
        let again = File::read(file.path.clone(), &file.text().unwrap());
        assert!(hold_the_same(&again, &file));
        assert!(
            file.entries
                .iter()
                .all(|(name, of)| again.entries[name].number == of.number)
        );
    }

    /// What broke off, or what someone has changed, is no other value in silence and ends nothing.
    #[test]
    fn what_is_broken_is_said() {
        let whole = file(all()).text().unwrap();
        // One word after the other is missing, or stands there twice.
        let mut ends: Vec<usize> = whole.char_indices().map(|(at, _)| at).collect();
        ends.retain(|at| whole[*at..].starts_with([' ', ')', '"', ']', ':']));
        for (k, at) in ends.iter().enumerate() {
            // What is whole up to here is a file of its own.
            let is_whole = whole[..*at].ends_with(")\n");
            if k % 7 == 0 && !is_whole {
                let cut = File::read(String::new(), &whole[..*at]);
                assert!(
                    cut.problem.is_some() && cut.entries.is_empty(),
                    "{}",
                    &whole[..*at]
                );
            }
            let next = ends.get(k + 1).copied().unwrap_or(whole.len());
            let near = whole[..*at].rfind("(Stored").unwrap_or(0);
            let far = whole[next..]
                .find(")\n")
                .map_or(whole.len(), |far| next + far + 2);
            for changed in [
                format!("{}{}", &whole[near..*at], &whole[next..far]),
                format!("{}{}", &whole[near..next], &whole[*at..far]),
            ] {
                let read = File::read(String::new(), &changed);
                assert_eq!(read.problem.is_some(), read.entries.is_empty());
                if let Ok(text) = read.text() {
                    let again = File::read(String::new(), &text);
                    assert!(hold_the_same(&again, &read), "{changed}");
                }
            }
        }
        for text in [
            "",
            ";",
            "(",
            "()",
            "(Stored",
            "(Stored a :saved -1",
            "\"",
            "\\",
            "[[[",
        ] {
            assert!(File::read(String::new(), text).problem.is_some(), "{text}");
        }
        let of = |value: &str| format!("(Stored a :saved 1 :type \"A\" :types [] :value {value})");
        let read = |value: &str| File::read(String::new(), &of(value)).problem;
        assert_eq!(read("(osc \"/a\" 1)"), None);
        for value in [
            "(osc)",
            "(osc 1)",
            "(osc \"/a\" [1])",
            "(osc \"/a\" (osc \"/b\"))",
            "(write-text)",
            "(write-text \"a\")",
            "(write-text \"a\" 1)",
            "(write-text \"a\" \"b\" \"c\")",
        ] {
            assert!(read(value).is_some(), "{value}");
        }
    }

    /// Values may lie as deep in one another as those of a program, and deeper ones end nothing.
    #[test]
    fn a_deep_value_ends_nothing() {
        let deep = |many: usize| {
            let deep = (0..many).fold(Value::Int(1), |value, k| match k % 3 {
                0 => Value::List(vec![value]),
                1 => case("Some", vec![value]),
                _ => record("A", vec![("x", value)]),
            });
            file(vec![deep])
        };
        let last = deep(DEEPEST);
        let text = last.text().unwrap();
        assert!(hold_the_same(&File::read(String::new(), &text), &last));
        assert_eq!(deep(DEEPEST + 1).text(), Err(TOO_LARGE));
        for opens in [
            "[",
            "(Some ",
            "(A :x ",
            "(id [] ",
            "{",
            "(record \"\" :x ",
            "(curve ",
        ] {
            let text = text.replace(":value ", &format!(":value {}", opens.repeat(100_000)));
            assert!(File::read(String::new(), &text).problem.is_some());
        }
    }

    /// Each name has a file that no other has, whatever a system takes for the same.
    #[test]
    fn each_name_has_a_file() {
        let names = [
            "a", "A", "ä", "Ä", "a%41", "con", "CON", "com1", "com10", "nul", "lpt9", "a/b",
            "a\\b", "..", ".", "a:b", "a.fuga", "a*", "-", "_",
        ];
        let paths: BTreeSet<String> = names.map(|name| path_of(name).to_lowercase()).into();
        assert_eq!(paths.len(), names.len(), "{paths:?}");
        for path in paths {
            let is_plain = |c: char| c.is_ascii_alphanumeric() || "%-_".contains(c);
            let name = path.strip_suffix(".fuga").unwrap();
            assert!(name.chars().all(is_plain) && !["con", "nul", "com1", "lpt9"].contains(&name));
        }
    }
}
