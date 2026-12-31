//! Pictures, films, sounds and files (`87-files`): how the forms that read a source are written, what a
//! `Folder` takes, and what the checker finds on the declarations without types.
//!
//! The model is not determined at a read that is not written as its chapter says and at a word behind an option
//! that the chapter does not name ([`SIGNATURES`]), and at a `texture` that names no source (box `library`).

use std::collections::HashSet;

use super::device::{CALENDAR, is_a_type_of_the_library};
use super::timeline::Reader;
use super::{Context, Declared, Given, Role, Walk};
use crate::collection::Operation;
use crate::device::{self, Declaration, PATHS, Ports};
use crate::effect::SIGNATURES;
use crate::leaf::{self, Kind as Leaf};
use crate::library::Figured;
use crate::medium::Look;
use crate::part;
use crate::port::Read;

/// The words that an option takes at a source from a file or at a file that is written.
const CHOICES: [(&str, &[&str]); 7] = [
    (":loop", &["true", "false"]),
    (":watch", &["true", "false"]),
    (":time", &["true", "false"]),
    (":fit", &[":contain", ":cover", ":stretch"]),
    (":size", &[":original"]),
    (":preload", &[":at-start", ":on-cue", ":on-use"]),
    (":separator", &["\",\"", "\";\""]),
];

/// The types of one word that stand in a cell of a table (FILE-48), beside those of the calendar.
const IN_A_CELL: [&str; 4] = ["String", "Int", "Float", "Bool"];
/// The names of types that hold others, and how many of them.
const HOLDERS: [(&str, usize); 4] = [("List", 1), ("Option", 1), ("Result", 1), ("Map", 2)];
/// The types that no file gives though every program knows them.
const IN_NO_FILE: [&str; 6] = ["Keyword", "Unit", "Id", "Pair", "Events", "Pool"];

/// A finding of the walk: its code, and the node in whose line it is.
type Found = Vec<(&'static str, usize)>;

/// The words of a form, each with the node behind it.
type Options<'a> = Vec<(&'a str, usize)>;

/// No where one of them says no, else unknown where one is.
fn all(answers: impl Iterator<Item = Option<bool>>) -> Option<bool> {
    let answers: Vec<Option<bool>> = answers.collect();
    match answers.contains(&Some(false)) {
        true => Some(false),
        false => (!answers.contains(&None)).then_some(true),
    }
}

impl<'a> Walk<'_, 'a> {
    /// Whether a definition of the program has the name that stands here, of a field path the one before its first point.
    fn is_defined(&self, node: usize) -> bool {
        let text = self.leaf(node).unwrap_or_default();
        let name = text.split_once('.').map_or(text, |(name, _)| name);
        self.defined(node, name).is_some()
    }

    /// A form that reads a source from a file (FILE-76). None where `count` counts something else (COLL-18).
    pub(super) fn look_form(
        &mut self,
        node: usize,
        head: &str,
        children: &[usize],
        context: Context,
    ) -> Option<()> {
        let look = Look::of(head)?;
        let name = children.get(1).copied();
        let of_a_timeline = match look {
            Look::Texture => Some(Reader::Texture),
            Look::Audio => Some(Reader::Audio),
            _ => None,
        };
        if let Some(by) = of_a_timeline
            && name.is_some_and(|name| self.is_meant_on_a_timeline(name))
        {
            // Before it goes only a name that a `let` binds (ADR-0133); to the model a definition does, too.
            if name.is_some_and(|name| self.is_defined(name)) {
                self.nobody_knows_its_type(node, part::FAULT);
                return Some(());
            }
            self.reads_a_timeline(node, by, children, context);
            return Some(());
        }
        let written = self.look_parts(&children[1..]);
        let source = name.and_then(|name| self.name(name));
        let devices = &self.out.outside.sources.devices;
        let device = source.and_then(|name| devices.iter().position(|of| of.name == name));
        let kind = device.map(|of| devices[of].kind.name);
        let is_bound = source.is_none_or(|name| self.has_a_binding(name));
        match look {
            Look::Texture if is_bound => {
                self.nobody_knows_its_type(node, part::LIBRARY);
                return Some(());
            }
            Look::Count if is_bound || kind.is_none() => return None,
            // What stands behind a prefix is no folder.
            Look::Count if name.is_some_and(|name| self.has_a_prefix(name)) => return None,
            // The same goes for a source. What a list would be the model counts.
            Look::Texture | Look::Count if name.is_some_and(|name| self.is_defined(name)) => {
                if look == Look::Count {
                    self.unstated_at(node, part::FAULT);
                }
                self.nobody_knows_its_type(node, part::FAULT);
                return Some(());
            }
            _ => {}
        }
        let written = written.filter(|(args, options)| {
            source.is_some() && look.reads_well(kind, args.len(), options.iter().map(|of| of.0))
        });
        let Some((args, options)) = written else {
            if look != Look::Count {
                self.nobody_knows_its_type(node, SIGNATURES);
                return Some(());
            }
            // It takes one argument, as with a list (DEFOP-34).
            self.apart(node, &[], context);
            self.out.roles[node] = Role::Miscalled {
                args: Vec::new(),
                gives: Given::Of(Operation::Count),
                counts: false,
            };
            return Some(());
        };
        let of = device.filter(|_| kind.is_some_and(|kind| look.is_given_by(kind)));
        if of.is_none() {
            let (name, source) = name.zip(source).expect("it names a source");
            self.is_no_source(node, name, source);
        }
        let option = |word: &str| options.iter().find(|of| of.0 == word).map(|of| of.1);
        let args = args[1..].to_vec();
        let mut read = args.clone();
        read.extend(options.iter().map(|of| of.1));
        self.out.roles[node] = Role::Look {
            look,
            of,
            args,
            on: option(":on"),
            otherwise: option(":else"),
        };
        if let Some(of) = of.filter(|_| look == Look::File) {
            self.out.roles[node] = Role::Read(self.out.outside.reads.len());
            let output = self.out.outside.sources.devices[of].content;
            self.reads_from(Read {
                node,
                output,
                events: false,
                seen: false,
                init: None,
                offset: None,
                no_word: None,
                is_input: false,
            });
        }
        if option(":on").is_some() {
            self.site(node, context);
        }
        self.children(node, &read, context);
        Some(())
    }

    /// What stands behind the head of such a form: its arguments, then its options, no word twice.
    fn look_parts(&self, rest: &[usize]) -> Option<(Vec<usize>, Options<'a>)> {
        let mut words = rest.iter();
        let first = words.position(|&node| self.keyword(node).is_some());
        let (args, options) = rest.split_at(first.unwrap_or(rest.len()));
        let options = self.tree.pairs(options)?;
        let is_twice = (0..options.len()).any(|k| options[..k].iter().any(|o| o.0 == options[k].0));
        (!is_twice).then(|| (args.to_vec(), options))
    }

    /// A read of what gives nothing of that kind (FILE-76), unless nobody knows what the declaration brings.
    pub(super) fn is_no_source(&mut self, node: usize, name: usize, source: &str) {
        let is_known = self.out.outside.declared.get(source).copied();
        if is_known == Some(false) {
            // The model fails at the name of a `Venue`.
            self.open_at(node, part::FAULT);
        } else if !self.may_be_brought(name) {
            self.found("E-DATEI-03", self.line(node));
        }
    }

    /// `(silence)` (FILE-21).
    pub(super) fn silence_form(&mut self, node: usize, children: &[usize], context: Context) {
        let args = &children[1..];
        self.out.roles[node] = match args.is_empty() {
            true => Role::Silence,
            false => Role::miscalled(args),
        };
        self.children(node, args, context);
    }

    /// `(WriteText name text)` or `(WriteImage name picture)` (FILE-88).
    pub(super) fn file_to_write(&mut self, node: usize, children: &[usize], context: Context) {
        let is_a_picture = self.leaf(children[0]) == Some("WriteImage");
        let args = children[1..].to_vec();
        self.children(node, &args, context);
        self.out.roles[node] = Role::ToWrite { is_a_picture, args };
    }

    /// Whether another word stands behind an option of a file than the chapter names.
    pub(super) fn says_another_word(&self, of: &Declaration) -> bool {
        let known = |word: &str, node: usize| {
            let choice = CHOICES.iter().find(|choice| choice.0 == word);
            choice.is_none_or(|choice| self.leaf(node).is_some_and(|text| choice.1.contains(&text)))
        };
        of.kind.has_a_path() && !of.options.iter().all(|(word, node)| known(word, *node))
    }

    /// What the checker finds on the declarations of files. Whether the model finds more: it takes a name with two
    /// definitions for that of the record, or else for that of the first enum, and what hangs on one has no second finding
    /// (TYPE-33, TYPE-36).
    pub(super) fn files(&self, devices: &[Declaration], found: &mut Found) -> bool {
        let before = found.len();
        let tree = self.tree;
        let reading = self.reading_or_acting();
        for of in devices.iter().filter(|of| of.kind.has_a_path()) {
            let is_a = |name: &str| of.kind.name == name;
            let typ = of.option(":type");
            let otherwise = of.option(":else");
            // FILE-73.
            let paths = PATHS.iter().filter_map(|word| of.option(word));
            let is_a_string = |node: usize| {
                let text = tree.leaf(node);
                text.is_some_and(|text| leaf::kind(text) == Leaf::String)
            };
            let wrong = paths.filter(|&path| !is_a_string(path) && !self.holds_a_hole(path));
            found.extend(wrong.map(|_| ("E-FORM-03", of.node)));
            // FILE-74.
            let path = of.path(tree);
            if path.as_deref().is_some_and(device::leaves_the_project) {
                found.push(("E-DATEI-02", of.node));
            }
            // MODEL-02.
            let is_of_a_model = |path: &str| {
                let path = path.to_lowercase();
                [".fbx", ".glb", ".gltf"]
                    .iter()
                    .any(|of| path.ends_with(of))
            };
            if is_a("Model") && path.as_deref().is_some_and(|path| !is_of_a_model(path)) {
                found.push(("E-DATEI-01", of.node));
            }
            // LETTER-07.
            let is_of_a_font = |path: &str| path.ends_with(".ttf") || path.ends_with(".otf");
            if is_a("Font") && path.as_deref().is_some_and(|path| !is_of_a_font(path)) {
                found.push(("E-DATEI-01", of.node));
            }
            // FILE-68.
            if (is_a("File") || is_a("Images")) && of.option(":watch").is_none() {
                found.push(("W-HINWEIS-25", of.node));
            }
            // FILE-42, FILE-77.
            let is_a_log = of.kind.ports == Ports::Lines;
            if is_a("File") && otherwise.is_none() || (is_a("File") || is_a_log) && typ.is_none() {
                found.push(("E-FORM-03", of.node));
            }
            if is_a("File") {
                // PURE-58.
                if let Some(otherwise) = otherwise
                    && self.is_bound_outside(otherwise, &reading)
                {
                    found.push(("E-FREI-01", otherwise));
                }
                if let Some(typ) = typ {
                    self.type_from_a_file(of, typ, path.as_deref(), found);
                }
            }
            if let Some(typ) = typ.filter(|_| is_a_log) {
                // FILE-80.
                if self.fits_a_log(typ) == Some(false) && !self.holds_a_hole(typ) {
                    found.push(("E-DATEI-01", of.node));
                }
                // FILE-79.
                let says = |word: &str| of.says(tree, ":time", word);
                if self.has_a_second_time(typ) && !says("false") && !says("_") {
                    found.push(("E-DATEI-01", of.node));
                }
            }
        }
        // FILE-87.
        let logs = devices.iter().filter(|of| of.kind.ports == Ports::Lines);
        let logs = logs.filter_map(|of| Some((of.node, device::plain(&of.path(tree)?))));
        let logs: Vec<(usize, String)> = logs.collect();
        let is_shared = |(node, path): &&(usize, String)| {
            logs.iter()
                .any(|(other, there)| other != node && there == path)
        };
        let shared = logs.iter().filter(is_shared);
        found.extend(shared.map(|(node, _)| ("E-GERAET-04", *node)));
        let mut unsure = devices.iter().filter(|of| {
            let typ = of.option(":type").filter(|_| of.kind.has_a_path());
            typ.is_some_and(|typ| self.hangs_on_two_definitions(typ))
        });
        let found = &found[before..];
        unsure.any(|of| found.contains(&("E-DATEI-01", of.node)))
    }

    /// Whether a name with two definitions stands in this type, or in a type that it names.
    fn hangs_on_two_definitions(&self, typ: usize) -> bool {
        let (mut todo, mut met) = (vec![typ], HashSet::new());
        while let Some(typ) = todo.pop() {
            for node in typ..self.tree.end(typ) {
                let name = self.name(node);
                let Some(name) = name.filter(|name| leaf::begins_with_a_capital(name)) else {
                    continue;
                };
                if self.definitions.holes.get(name) == Some(&true) {
                    return true;
                }
                todo.extend(self.node_of_the_type(name).filter(|&of| met.insert(of)));
            }
        }
        false
    }

    /// What is wrong at the type of a `File` (FILE-48, FILE-50, FILE-51).
    fn type_from_a_file(
        &self,
        of: &Declaration,
        typ: usize,
        path: Option<&str>,
        found: &mut Found,
    ) {
        let fits = self.fits_a_file(typ, false, &mut Vec::new());
        if fits == Some(false) && !self.holds_a_hole(typ) {
            found.push(("E-DATEI-01", of.node));
        }
        let Some(path) = path.filter(|_| fits == Some(true)) else {
            return;
        };
        if self.leaf(typ) == Some("String") {
            return;
        }
        let is_a_table = path.ends_with(".csv");
        if !is_a_table && !path.ends_with(".json")
            || is_a_table && self.fits_a_table(typ) == Some(false)
        {
            found.push(("E-DATEI-01", of.node));
        }
    }

    /// Whether a value of this type stands in a file, or in a cell of a table (FILE-48); none where nobody knows a
    /// name in it.
    pub(super) fn fits_a_file(
        &self,
        of: usize,
        in_a_cell: bool,
        inside: &mut Vec<&'a str>,
    ) -> Option<bool> {
        let call = self.tree.call_of(of);
        let head = match call {
            Some(call) => self.leaf(call[0]),
            None => self.name(of),
        };
        let Some(head) = head else {
            return Some(false);
        };
        if let Some(fields) = self.fields_in_a_file(head) {
            if in_a_cell {
                return Some(false);
            }
            if inside.contains(&head) {
                return Some(true);
            }
            let Fields::Written(fields) = fields else {
                return Some(true);
            };
            inside.push(head);
            let fields = fields.into_iter();
            let fits: Vec<_> = fields
                .map(|(_, field)| self.fits_a_file(field, false, inside))
                .collect();
            inside.pop();
            return all(fits.into_iter());
        }
        if let Some(carries) = self.carries_something(head) {
            return Some(!carries);
        }
        if IN_A_CELL.contains(&head) || CALENDAR.contains(&head) {
            return Some(true);
        }
        if matches!(head, "Vec2" | "Vec3") && !in_a_cell {
            return Some(true);
        }
        let args = call.map_or(&[][..], |call| &call[1..]);
        // What is wrong with a file is an `Error`.
        if let ("Result", &[value, error]) = (head, args) {
            return match self.leaf(error) {
                Some("Error") => self.fits_a_file(value, in_a_cell, inside),
                _ => Some(false),
            };
        }
        if let Some((_, count)) = HOLDERS.iter().find(|holder| holder.0 == head) {
            if args.len() != *count {
                return None;
            }
            return match head {
                "Option" | "Result" => self.fits_a_file(args[0], in_a_cell, inside),
                "List" if !in_a_cell => self.fits_a_file(args[0], false, inside),
                "Map" if !in_a_cell => match self.leaf(args[0]) {
                    Some("String") => self.fits_a_file(args[1], false, inside),
                    _ => Some(false),
                },
                _ => Some(false),
            };
        }
        let is_known = IN_NO_FILE.contains(&head)
            || matches!(head, "Fn" | "Texture")
            || is_a_type_of_the_library(head);
        is_known.then_some(false)
    }

    /// Whether a table gives this type (FILE-51): a list of records, or of `Result` of one, whose fields stand in
    /// cells.
    fn fits_a_table(&self, of: usize) -> Option<bool> {
        let held = |of: usize, head: &str| match *self.tree.call_of(of)? {
            [first, one] if self.leaf(first) == Some(head) => Some(one),
            [first, one, _] if [head, self.leaf(first)?] == ["Result"; 2] => Some(one),
            _ => None,
        };
        let Some(row) = held(of, "List") else {
            return Some(false);
        };
        let row = held(row, "Result").unwrap_or(row);
        match self.leaf(row).and_then(|name| self.fields_in_a_file(name)) {
            Some(fields) => fields.all(|field| self.fits_a_file(field, true, &mut Vec::new())),
            None => self
                .fits_a_file(row, false, &mut Vec::new())
                .and(Some(false)),
        }
    }

    /// Whether a `CsvLog` takes values of this type (FILE-80).
    fn fits_a_log(&self, of: usize) -> Option<bool> {
        match self.leaf(of).and_then(|name| self.fields_in_a_file(name)) {
            Some(fields) => fields.all(|field| {
                let fits = self.fits_a_file(field, true, &mut Vec::new());
                let is_a_result = self.tree.head(field) == Some("Result");
                match fits {
                    Some(true) => Some(!is_a_result),
                    fits => fits,
                }
            }),
            None => self
                .fits_a_file(of, false, &mut Vec::new())
                .and(Some(false)),
        }
    }

    /// Whether this record has a field `time` that is no `WallTime` (FILE-79).
    fn has_a_second_time(&self, of: usize) -> bool {
        let fields = self.name(of).and_then(|name| self.fields_in_a_file(name));
        let Some(Fields::Written(fields)) = fields else {
            return false;
        };
        fields.iter().any(|&(name, typ)| {
            let name = self.leaf(name).unwrap_or_default();
            name.to_lowercase() == "time" && self.leaf(typ) != Some("WallTime")
        })
    }

    /// The type of what a `File` gives, and that of what a `CsvLog` takes: only where it can stand in a file the
    /// checker reads that of the first.
    pub(super) fn type_of_a_file(&mut self, of: &mut Declaration) {
        if Look::Model.is_given_by(of.kind.name)
            && let Some(content) = of.content
        {
            let of = Declared::Named(self.out.figured(Figured::Model));
            self.out.outside.outputs[content].declared = Some(of);
        }
        if let Some(entry) = &mut of.file
            && (self.fits_a_file(entry.of, false, &mut Vec::new()) != Some(false)
                || self.holds_a_hole(entry.of))
        {
            entry.declared = self.type_of_a_port(entry);
            let content = of.content.expect("a source has a content");
            self.out.outside.outputs[content].declared = Some(entry.declared.clone());
            self.out.outside.outputs[content].init = entry.init;
        }
        if of.kind.ports == Ports::Lines
            && let Some(typ) = of.option(":type").filter(|&typ| self.name(typ).is_some())
        {
            let mut entry = crate::port::Entry::of_a_file(of.node, typ, typ);
            entry.init = None;
            entry.declared = self.type_of_a_port(&entry);
            of.file = Some(entry);
        }
    }
}

/// The fields of a record, as they are written, or of one of the library, each of which stands in a file.
enum Fields {
    Written(Vec<(usize, usize)>),
    /// `ControlChange` or `Error`, whose fields stand in cells, or `Body` or `TouchPoint`, of whose fields not each does.
    OfTheLibrary {
        in_cells: bool,
    },
}

impl Fields {
    fn all(self, fits: impl Fn(usize) -> Option<bool>) -> Option<bool> {
        match self {
            Fields::Written(fields) => all(fields.into_iter().map(|(_, field)| fits(field))),
            Fields::OfTheLibrary { in_cells } => Some(in_cells),
        }
    }
}

impl Walk<'_, '_> {
    /// Where the program defines the type of this name; none for one of the library. Of a record and an enum with one name
    /// that is the record.
    fn node_of_the_type(&self, name: &str) -> Option<usize> {
        let &first = self.definitions.types.get(name)?;
        let types = &self.out.types;
        let mut all = types.iter().filter(|of| of.names.name == name);
        let record = all.find(|of| of.node.is_some() && !of.is_an_enum());
        record.unwrap_or(&types[first]).node
    }

    /// The fields of the record of this name, of the program or of the library.
    fn fields_in_a_file(&self, name: &str) -> Option<Fields> {
        if let Some(node) = self.node_of_the_type(name) {
            if self.tree.head(node) != Some("defrecord") {
                return None;
            }
            let written = self.tree.record_parts(self.tree.children(node))?;
            let fields = written.parts.iter().map(|(name, of)| (*name, of[0]));
            return Some(Fields::Written(fields.collect()));
        }
        match name {
            "ControlChange" | "Error" => Some(Fields::OfTheLibrary { in_cells: true }),
            "Body" | "TouchPoint" => Some(Fields::OfTheLibrary { in_cells: false }),
            _ => None,
        }
    }

    /// Whether a case of the enum of this name carries something; none where it is no enum.
    fn carries_something(&self, name: &str) -> Option<bool> {
        if let Some(node) = self.node_of_the_type(name) {
            if self.tree.head(node) != Some("defenum") {
                return None;
            }
            let written = self.tree.enum_parts(self.tree.children(node))?;
            // Of two cases of one name the last counts, as in the model.
            let parts = &written.parts;
            let mut last = (0..parts.len()).filter(|&k| {
                let is_it =
                    |other: &(usize, Vec<usize>)| self.leaf(other.0) == self.leaf(parts[k].0);
                !parts[k + 1..].iter().any(is_it)
            });
            return Some(last.any(|k| !parts[k].1.is_empty()));
        }
        match name {
            "Weekday" => Some(false),
            "NoteEvent" => Some(true),
            _ => None,
        }
    }
}
