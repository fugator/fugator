//! The page on which one chooses a program: the window begins with it where the call names none, as at a double click.

use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use egui::{Button, Color32, RichText, Ui};
use fugator::files::SHELVES;
use fugator::project::parts;

/// How often it looks for new programs, in seconds.
const PAUSE: f64 = 1.0;

/// The page: the programs that lie beside the window, and why the last one did not begin.
pub struct Start {
    /// Where the programs lie, or folders of them.
    beside: Option<PathBuf>,
    groups: Vec<Group>,
    /// When it looked for them last.
    looked: Option<f64>,
    /// How their files were then, and whether it reads them once more although they look the same: one can change twice
    /// within what a clock tells apart.
    looks: Vec<Folder>,
    settles: bool,
    problem: Option<String>,
    /// What stands at the lower edge, such as the GPU.
    about: Vec<String>,
}

/// A folder with its files that can be programs.
#[derive(Debug, PartialEq, Eq)]
struct Folder {
    path: PathBuf,
    files: Vec<Look>,
}

/// How a file looks from outside: its path, its length and when it was written.
type Look = (PathBuf, Option<(u64, Option<SystemTime>)>);

/// The programs of one folder.
#[derive(Debug, PartialEq, Eq)]
struct Group {
    name: String,
    programs: Vec<Found>,
    /// The files that are modules of these programs, or all that lie on a shelf. One can open each by itself, too.
    parts: Vec<Found>,
    /// Whether every program finds what lies there.
    is_shelf: bool,
}

#[derive(Debug, PartialEq, Eq)]
struct Found {
    file: PathBuf,
    name: String,
    /// The comment in its first line.
    says: String,
}

impl Start {
    /// The page with the programs of this folder and of the folders in it.
    pub fn of(beside: Option<PathBuf>) -> Start {
        Start {
            beside,
            groups: Vec::new(),
            looked: None,
            looks: Vec::new(),
            settles: true,
            problem: None,
            about: Vec::new(),
        }
    }

    /// Shows why a program did not begin, until one does.
    pub fn trouble(&mut self, problem: Option<String>) {
        self.problem = problem;
    }

    /// Shows this line at the lower edge, once.
    pub fn about(&mut self, line: String) {
        if !self.about.contains(&line) {
            self.about.push(line);
        }
    }

    /// Shows the page, and gives the program that is chosen on it.
    pub fn show(&mut self, ui: &mut Ui) -> Option<PathBuf> {
        let now = ui.input(|of| of.time);
        if self.looked.is_none_or(|at| at + PAUSE <= now) {
            self.looked = Some(now);
            let looks = self.beside.as_deref().map(folders).unwrap_or_default();
            let is_changed = looks != self.looks;
            if is_changed || self.settles {
                let is_whole;
                (self.groups, is_whole) = groups(&looks);
                // One that could not be read is tried again, as nothing says when it can be.
                self.settles = is_changed || !is_whole;
            }
            self.looks = looks;
        }
        ui.ctx().request_repaint_after_secs(PAUSE as f32);
        egui::Panel::bottom("about").show(ui, |ui| {
            ui.add_space(4.0);
            for line in &self.about {
                ui.weak(line);
            }
            ui.add_space(4.0);
        });
        let page = egui::Frame::central_panel(ui.style()).inner_margin(24.0);
        let page = egui::CentralPanel::default().frame(page);
        page.show(ui, |ui| self.programs(ui)).inner
    }

    fn programs(&self, ui: &mut Ui) -> Option<PathBuf> {
        ui.label(RichText::new("Fugator").size(32.0).strong());
        ui.add_space(8.0);
        ui.label("Choose a program, or drop a file *.fuga on this window.");
        ui.label("While it plays, change its file in any editor and save it: it goes on as the new one, or says why not.");
        ui.add_space(8.0);
        if let Some(problem) = &self.problem {
            ui.colored_label(ui.visuals().error_fg_color, problem);
            ui.add_space(8.0);
        }
        let mut chosen = None;
        let all = egui::ScrollArea::vertical().auto_shrink(false);
        all.show(ui, |ui| {
            if self.groups.is_empty() {
                ui.weak("No program lies beside this one. In a zip that is so until everything in it is unpacked.");
            }
            for group in &self.groups {
                ui.add_space(8.0);
                ui.weak(&group.name);
                let grid = egui::Grid::new(&group.name).spacing([16.0, 8.0]);
                grid.show(ui, |ui| {
                    for program in &group.programs {
                        let name = RichText::new(&program.name).color(Color32::WHITE);
                        let button = Button::new(name).min_size(egui::vec2(160.0, 28.0));
                        if ui.add(button).clicked() {
                            chosen = Some(program.file.clone());
                        }
                        ui.label(&program.says);
                        ui.end_row();
                    }
                });
                if !group.parts.is_empty() {
                    ui.horizontal_wrapped(|ui| {
                        ui.weak(match group.is_shelf {
                            true => "modules for every program:",
                            false => "their modules:",
                        });
                        for part in &group.parts {
                            let name = RichText::new(&part.name).weak();
                            let mut button = ui.add(Button::new(name).frame(false));
                            if !part.says.is_empty() {
                                button = button.on_hover_text(&part.says);
                            }
                            if button.clicked() {
                                chosen = Some(part.file.clone());
                            }
                        }
                    });
                }
            }
        });
        chosen
    }
}

/// This folder and each folder that lies in it, by their names.
fn folders(folder: &Path) -> Vec<Folder> {
    let mut folders: Vec<PathBuf> = entries(folder).filter(|path| path.is_dir()).collect();
    folders.sort();
    folders.insert(0, folder.to_path_buf());
    let look = |path: PathBuf| {
        let of = std::fs::metadata(&path).ok();
        (path, of.map(|of| (of.len(), of.modified().ok())))
    };
    let of = |path: PathBuf| {
        let mut files: Vec<PathBuf> = entries(&path).filter(|path| is_program(path)).collect();
        files.sort();
        let files = files.into_iter().map(look).collect();
        Folder { path, files }
    };
    folders.into_iter().map(of).collect()
}

/// The programs in these folders, the shelves last, and whether each file could be read; a folder without any is left out.
fn groups(folders: &[Folder]) -> (Vec<Group>, bool) {
    let mut is_whole = true;
    let group = |Folder { path, files }: &Folder| {
        let text = |(file, _): &Look| {
            let text = std::fs::read_to_string(file);
            // What is no text will not become one until it is written.
            let is_no_text = |of: &std::io::Error| of.kind() == ErrorKind::InvalidData;
            is_whole &= text.as_ref().err().is_none_or(is_no_text);
            text.unwrap_or_default()
        };
        let texts: Vec<String> = files.iter().map(text).collect();
        let is_shelf = SHELVES.contains(&&*named(path.file_name()));
        let is_part = match is_shelf {
            true => (0..texts.len()).collect(),
            false => parts(&texts),
        };
        let (mut programs, mut parts) = (Vec::new(), Vec::new());
        for (k, ((file, _), text)) in files.iter().zip(&texts).enumerate() {
            match is_part.contains(&k) {
                true => parts.push(found(file.clone(), text)),
                false => programs.push(found(file.clone(), text)),
            }
        }
        Group {
            name: named(path.file_name()),
            programs,
            parts,
            is_shelf,
        }
    };
    let groups = folders.iter().map(group);
    let has_any = |of: &Group| !of.programs.is_empty() || of.is_shelf && !of.parts.is_empty();
    let mut groups: Vec<Group> = groups.filter(has_any).collect();
    groups.sort_by_key(|of| of.is_shelf);
    (groups, is_whole)
}

fn entries(folder: &Path) -> impl Iterator<Item = PathBuf> {
    let entries = std::fs::read_dir(folder).into_iter().flatten().flatten();
    entries.map(|entry| entry.path())
}

/// Whether this can be a program of Fuga, by its name.
pub fn is_program(path: &Path) -> bool {
    let is_fuga = path
        .extension()
        .is_some_and(|of| of.eq_ignore_ascii_case("fuga"));
    is_fuga && path.is_file()
}

fn found(file: PathBuf, text: &str) -> Found {
    let first = text.lines().next().unwrap_or_default();
    // Not a line `;; @` or `;; ===`, which says something to Fugator and nothing about the program.
    let says = first
        .strip_prefix(';')
        .map(|of| of.trim_start_matches(';').trim());
    let says = says.filter(|of| of.starts_with(|c: char| c.is_alphanumeric()));
    Found {
        name: named(file.file_stem()),
        says: says.unwrap_or_default().to_string(),
        file,
    }
}

fn named(of: Option<&std::ffi::OsStr>) -> String {
    of.unwrap_or_default().to_string_lossy().into_owned()
}
