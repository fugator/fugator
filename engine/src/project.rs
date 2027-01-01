//! A program out of several files.
//!
//! Which file holds which module, and which is the root, the project says and not the language
//! (ADR-0073, P9). Here whoever asks says it: one file is the program, and each of the others is one
//! module, which a `use` finds by the name in its `(module …)`, as the driver of the corpus does
//! (ADR-0075 sentence 2). The program and the modules it reaches in this way become one block
//! (ADR-0075 sentence 1), and each line of that block is a line of one of the files.
//!
//! The program may itself be a block of several modules. In the other files a line that would divide a
//! block is the comment that it is for Fuga (READ-02).

use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::block;
use crate::edit::Splice;
use crate::files::Around;
use crate::keys::Keyboard;
use crate::leaf::{self, Kind};
use crate::lighting::Lighting;
use crate::media::Media;
use crate::mode::Mode;
use crate::module::{self, InAFile, Named};
use crate::pen::Mouse;
use crate::read::is_space;
use crate::refresh::Refresh;
use crate::together::Together;
use crate::touch::TouchScreen;
use crate::typeface::Face;

/// The line between two files, as between two modules of a block.
const BETWEEN: &str = "\n;; ---\n";

const BRACKETS: [char; 6] = ['(', ')', '[', ']', '{', '}'];

/// The module that reads what comes in, unless one of the program has this name.
const OUTSIDE: &str = "outside";

/// A file: what it is called, and its text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct File {
    /// What an answer calls it.
    pub name: String,
    pub text: String,
}

/// A file from a folder whose modules every program finds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shelved {
    pub file: File,
    /// Why its text is not the one that stands in it, where that is so. It counts only for a program that reaches it.
    pub problem: Option<String>,
}

/// A project after a gesture (`edit`).
#[derive(Clone, Debug)]
pub struct After {
    pub project: Project,
    /// The number of the file that is another one now, among the [files](Project::files) of the project.
    pub file: usize,
    /// What is replaced in the text of that file.
    pub splices: Vec<Splice>,
    /// Where each file stood in what is written behind the gesture alone, and where it begins now, if more has changed: a
    /// `use` can bring other files and another order.
    pub moved: Goes,
}

/// Pieces of a text, each with the place where it begins in another one.
pub type Goes = Vec<(Range<usize>, usize)>;

/// What reads the pictures, films, sounds and fonts of a project.
#[derive(Clone, Debug)]
struct MediaOf(Arc<dyn Media>);

impl PartialEq for MediaOf {
    fn eq(&self, other: &MediaOf) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

impl Eq for MediaOf {}

/// A program with the files it reaches.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Project {
    text: String,
    /// How long the part of the text is that its files hold.
    written: usize,
    /// The folder in which its files lie, if it has one.
    folder: Option<PathBuf>,
    is_confined: bool,
    media: Option<MediaOf>,
    keyboard: Option<Keyboard>,
    touch_screen: Option<TouchScreen>,
    refresh: Option<Refresh>,
    mouse: Option<Mouse>,
    lighting: Option<Lighting>,
    together: Option<Together>,
    mode: Mode,
    /// Where its files were looked for, and where more of them are.
    around: Option<Arc<Around>>,
    /// Each file, the program first, with the line of the block in which it begins.
    files: Vec<(u32, File)>,
}

impl Project {
    /// The program with every one of the others that is a module it reaches (MOD-33). The error says
    /// why they make no program.
    ///
    /// A file with several modules or versions, or with something before its `module`, as a recording, is none of them, and
    /// a file that cannot be read tells no name. Only where a `use` names a module that no file is, a file is taken for it
    /// that cannot be read and writes `module` before that name, or else one that has this module first of all: so its error
    /// is found, and not only that the module is missing.
    pub fn new(program: File, others: Vec<File>) -> Result<Project, String> {
        Project::with_shelves(program, others, Vec::new())
    }

    /// The program as in [`Project::new`], with what lies on these shelves for every program. A `use` looks there only for
    /// a module that neither the others nor the library have, on one shelf after the other, and a file that is broken and
    /// writes `module` before that name keeps the place of its module: while someone types in it, no other module of this
    /// name comes instead.
    pub fn with_shelves(
        program: File,
        others: Vec<File>,
        shelves: Vec<Vec<Shelved>>,
    ) -> Result<Project, String> {
        // Each module with the number of its file, those of the program first.
        let mut modules: Vec<(usize, Named)> = Vec::new();
        let root = module::named(&program.text);
        let mut next = VecDeque::from_iter(root.is_some().then_some(0));
        modules.extend(root.into_iter().flatten().map(|of| (0, of)));
        let mut files = vec![program];
        let (mut broken, mut beside) = (Vec::new(), Vec::new());
        let mut problems = HashMap::new();
        // Which files are those of the program, and which lie on each shelf.
        let mut places = Vec::new();
        let others = others.into_iter().map(|file| (file, None)).collect();
        let shelves = shelves.into_iter().map(|shelf| {
            let files = shelf.into_iter().map(|of| (of.file, of.problem));
            files.collect::<Vec<_>>()
        });
        for of in [others].into_iter().chain(shelves) {
            let first = files.len();
            for (file, problem) in of {
                match module::in_a_file(&file.text) {
                    Some(of) if of.is_whole => modules.push((files.len(), of.named)),
                    Some(of) => beside.push((files.len(), of.named)),
                    None => broken.push(files.len()),
                }
                problems.extend(problem.map(|of| (files.len(), of)));
                files.push(file);
            }
            // The program itself stands among its own.
            let first = if places.is_empty() { 0 } else { first };
            places.push(first..files.len());
        }
        let mut reached = vec![0];
        let mut seen = vec![false; modules.len()];
        'modules: while let Some(k) = next.pop_front() {
            if std::mem::replace(&mut seen[k], true) {
                continue;
            }
            let (file, of) = &modules[k];
            if !reached.contains(file) {
                reached.push(*file);
            }
            for name in of.uses.clone() {
                let mut is_there = module::is_a_library(&name);
                for place in &places {
                    let is_it = |of: &(usize, Named)| {
                        place.contains(&of.0) && of.1.name.as_ref() == Some(&name)
                    };
                    let before = next.len();
                    next.extend((0..modules.len()).filter(|&k| is_it(&modules[k])));
                    is_there |= next.len() > before;
                    if is_there {
                        break;
                    }
                    let says_it =
                        |file: &&usize| place.contains(*file) && says(&files[**file].text, &name);
                    if let Some(&file) = broken.iter().find(says_it) {
                        // It stands last: its brackets may reach into what is behind it.
                        reached.push(file);
                        break 'modules;
                    }
                    if let Some(at) = beside.iter().position(is_it) {
                        next.push_back(modules.len());
                        modules.push(beside.remove(at));
                        seen.push(false);
                        is_there = true;
                        break;
                    }
                }
                // It may be in a file of which nothing at all could be read.
                let is_dark = |file: &usize| files[*file].text.is_empty();
                let dark = problems.keys().copied().filter(is_dark).min();
                if let Some(file) = dark.filter(|_| !is_there) {
                    return Err(problems.remove(&file).unwrap_or_default());
                }
            }
        }
        if let Some(problem) = reached.iter().find_map(|file| problems.remove(file)) {
            return Err(problem);
        }
        if reached.len() > 1 && !matches!(block::versions(&files[0].text), Ok(None)) {
            return Err(format!(
                "{}: a line ;; === divides whole programs, and none of them gets a module from \
                 another file",
                files[0].name
            ));
        }
        let mut project = Project {
            text: String::new(),
            written: 0,
            folder: None,
            is_confined: false,
            media: None,
            keyboard: None,
            touch_screen: None,
            refresh: None,
            mouse: None,
            lighting: None,
            together: None,
            mode: Mode::default(),
            around: None,
            files: Vec::new(),
        };
        let mut files: Vec<Option<File>> = files.into_iter().map(Some).collect();
        for mut file in reached.iter().filter_map(|&k| files[k].take()) {
            if !project.files.is_empty() {
                file = one_module(file)?;
            }
            project.has_one_more(file)?;
        }
        Ok(project)
    }

    /// Puts a file behind those that are there.
    fn has_one_more(&mut self, file: File) -> Result<(), String> {
        if !self.files.is_empty() {
            self.text += BETWEEN;
        }
        let before = self.text.matches('\n').count();
        let first = u32::try_from(before + 1).map_err(|_| "too many lines".to_string())?;
        self.text += &file.text;
        self.written = self.text.len();
        self.files.push((first, file));
        Ok(())
    }

    /// The file in which a piece of what is [written](Project::written) stands, and where it stands there; none where it is
    /// in several files or in none.
    pub fn placed(&self, piece: Range<usize>) -> Option<(&File, Range<usize>)> {
        self.files().zip(self.places()).find_map(|(file, own)| {
            let is_there = own.start <= piece.start && piece.end <= own.end;
            is_there.then(|| (file, piece.start - own.start..piece.end - own.start))
        })
    }

    /// Where a place of a file stands in what is [written](Project::written); none where the program has no such file, or
    /// that has no such place.
    pub fn written_at(&self, file: &str, at: usize) -> Option<usize> {
        let mut files = self.files().zip(self.places());
        let (_, own) = files.find(|(of, _)| of.name == file)?;
        (at <= own.len()).then_some(own.start + at)
    }

    /// Where each file stands in what is [written](Project::written).
    pub(crate) fn places(&self) -> impl Iterator<Item = Range<usize>> {
        let mut begins = 0;
        self.files().map(move |file| {
            let own = begins..begins + file.text.len();
            begins = own.end + BETWEEN.len();
            own
        })
    }

    /// The project after a gesture that replaces these pieces of what is [written](Project::written); none where they
    /// stand in several files or in none.
    pub fn after(&self, splices: &[Splice]) -> Option<After> {
        self.after_with(splices, None)
    }

    /// The same, where a `use` in these pieces brings these modules to the program, which may have some of them already.
    pub fn after_with(&self, splices: &[Splice], more: Option<&[File]>) -> Option<After> {
        let first = splices.first()?.range.start;
        let own: Vec<Range<usize>> = self.places().collect();
        let file = own.partition_point(|own| own.end + BETWEEN.len() <= first);
        let own = own.get(file)?;
        // What comes behind the last line of a file stands before the line between it and the next one.
        let within = |at: usize| {
            let at = at.checked_sub(own.start)?;
            (at < own.len() + BETWEEN.len()).then_some(at.min(own.len()))
        };
        let splices = splices.iter().map(|of| {
            Some(Splice {
                range: within(of.range.start)?..within(of.range.end)?,
                text: of.text.clone(),
            })
        });
        let splices = splices.collect::<Option<Vec<_>>>()?;
        let files = self.files().enumerate().map(|(k, of)| match k == file {
            true => File {
                name: of.name.clone(),
                text: replaced(&of.text, &splices),
            },
            false => of.clone(),
        });
        let project = self.of(files)?;
        let (project, moved) = match more {
            None => (project, Vec::new()),
            Some(more) => project.with(more)?,
        };
        Some(After {
            project,
            moved,
            file,
            splices,
        })
    }

    /// The project with these modules beside its own, all in the order in which the `use`s reach them, and where each of its
    /// own stood in what is [written](Project::written) and where it stands then. None where they do not go together.
    fn with(&self, more: &[File]) -> Option<(Project, Goes)> {
        let others = self.files().skip(1).chain(more).cloned().collect();
        let all = Project::new(self.program().clone(), others).ok()?;
        let all = self.of(all.files().cloned())?;
        let moved = self.files().zip(self.places()).map(|(file, from)| {
            let mut there = all.files().zip(all.places());
            let (_, to) = there.find(|(of, _)| *of == file)?;
            Some((from, to.start))
        });
        let moved = moved.collect::<Option<_>>()?;
        Some((all, moved))
    }

    /// The same project, whose files were looked for there.
    pub(crate) fn among(self, around: Around) -> Project {
        let around = Some(Arc::new(around));
        Project { around, ..self }
    }

    pub(crate) fn around(&self) -> Option<&Around> {
        self.around.as_deref()
    }

    /// The modules that a `use` would bring to it from these files that it does not have yet: of two with one name that in
    /// the nearer place, and none where nobody can say which it is.
    pub(crate) fn usable(&self, others: Vec<File>, shelves: Vec<Vec<Shelved>>) -> Vec<File> {
        let own = self.files().filter_map(|of| module::in_a_file(&of.text));
        let mut taken: HashSet<String> = own.flat_map(|of| of.names).collect();
        let others = others.into_iter().map(|file| Shelved {
            file,
            problem: None,
        });
        let mut found = Vec::new();
        for (k, place) in [others.collect()].into_iter().chain(shelves).enumerate() {
            let (mut modules, mut broken) = (BTreeMap::<_, Vec<File>>::new(), Vec::new());
            for Shelved { file, problem } in place {
                match module::in_a_file(&file.text) {
                    Some(InAFile {
                        named:
                            Named {
                                name: Some(name), ..
                            },
                        is_whole: true,
                        ..
                    }) if problem.is_none() => modules.entry(name).or_default().push(file),
                    Some(of) => broken.extend(of.names),
                    None => broken.extend(said(&file.text).map(str::to_string)),
                }
            }
            for (name, mut files) in modules {
                let is_hidden = k > 0 && module::is_a_library(&name) || !taken.insert(name);
                let file = files.pop().filter(|_| !is_hidden && files.is_empty());
                found.extend(file.and_then(|file| one_module(file).ok()));
            }
            taken.extend(broken);
        }
        found
    }

    /// The project with these files instead of its own.
    fn of(&self, files: impl Iterator<Item = File>) -> Option<Project> {
        let mut project = Project {
            text: String::new(),
            files: Vec::new(),
            ..self.clone()
        };
        for file in files {
            project.has_one_more(file).ok()?;
        }
        let performs = self.text.len() > self.written;
        Some(if performs {
            project.performing()
        } else {
            project
        })
    }

    /// The project with other texts in its files, by their names, such as those that somebody types; which files it has stays
    /// as it is. None where a text can be in no program with others.
    pub fn with_texts<'t>(&self, text: impl Fn(&str) -> Option<&'t str>) -> Option<Project> {
        let files = self.files().enumerate().map(|(k, of)| {
            let file = File {
                name: of.name.clone(),
                text: text(&of.name).unwrap_or(&of.text).to_string(),
            };
            if k == 0 { Ok(file) } else { one_module(file) }
        });
        let files: Result<Vec<File>, String> = files.collect();
        self.of(files.ok()?.into_iter())
    }

    /// The project as it performs. What comes in is read by the last module of a text, behind which it stands in a
    /// recording (`72-sources`). Which one that is says only the order in which a `use` reaches them, and it does not
    /// see what another defines. So a program of several modules gets one more, which none of them uses: it sees each
    /// of the others that has a name behind that, `technik/Person`.
    pub fn performing(mut self) -> Project {
        let text = &self.text;
        if block::separators(text).is_empty() || !matches!(block::versions(text), Ok(None)) {
            return self;
        }
        // One that cannot be read stays as it is, so that the error stands where it stood.
        let Some(modules) = module::named(text) else {
            return self;
        };
        let names = reached(&modules).into_iter();
        let names = names.filter_map(|k| modules[k].name.as_deref());
        // What is written in the place of a name and is none, such as a bracket, has a finding (MOD-36).
        let is_name = |part: &str| !part.contains(BRACKETS) && leaf::kind(part) == Kind::Name;
        let mut names: Vec<&str> = names.filter(|name| name.split('.').all(is_name)).collect();
        // The prefix of a name without a point is that name, whatever the others are called.
        names.sort_by_key(|name| name.contains('.'));
        // A module that a `use` names and the program lacks has a finding, too (MOD-46).
        let named = modules.iter().flat_map(|of| of.name.iter().chain(&of.uses));
        let named: HashSet<&str> = named.map(String::as_str).collect();
        let is_taken = |name: &str| named.contains(name);
        let mut reader = format!("(module {})", unused(OUTSIDE, is_taken));
        let mut prefixes: Vec<String> = Vec::new();
        for name in names {
            // A prefix is one word, and what stands behind a point in it is a field (LET-07).
            let is_taken = |prefix: &str| prefixes.iter().any(|of| of == prefix);
            let prefix = unused(&name.replace('.', "-"), is_taken);
            reader += &format!("\n(use {name} :as {prefix})");
            prefixes.push(prefix);
        }
        self.text += BETWEEN;
        self.text += &reader;
        self
    }

    /// The project when its program had this text, as [`Project::text`] gave it: which files it had then, nobody knows any
    /// more, so that all of it stands in the one that is the program.
    pub(crate) fn as_it_was(&self, text: &str) -> Project {
        let of = |text: &str| {
            let name = self.program().name.clone();
            let text = text.to_string();
            Project {
                text: text.clone(),
                written: text.len(),
                files: vec![(1, File { name, text })],
                ..self.clone()
            }
        };
        let written = text.rfind(BETWEEN).map(|end| of(&text[..end]).performing());
        let written = written.filter(|written| written.text == text);
        written.unwrap_or_else(|| of(text))
    }

    /// The project with these files instead of its own, the program first, as it performs; none where they are no program.
    pub(crate) fn with_files(&self, files: Vec<File>) -> Option<Project> {
        let is_none = files.is_empty();
        let mut project = Project {
            text: String::new(),
            files: Vec::new(),
            ..self.clone()
        };
        for file in files {
            project.has_one_more(file).ok()?;
        }
        (!is_none).then(|| project.performing())
    }

    /// A project without a program, which one of another computer takes the place of ([`crate::together`]).
    pub fn empty() -> Project {
        let nothing = File {
            name: String::new(),
            text: String::new(),
        };
        Project::new(nothing, Vec::new()).expect("a text alone is a program")
    }

    /// The same project, whose show performs on several computers.
    pub fn with_together(self, together: Option<Together>) -> Project {
        Project { together, ..self }
    }

    /// Whether it is that of a leader whose show has gone on without this computer, so that it is to be joined anew.
    pub fn has_lost_the_leader(&self) -> bool {
        matches!(&self.together, Some(Together::Follows(joined)) if joined.has_lost_it())
    }

    /// Whether one can write into its files here, or why not: those of another computer lie there.
    pub fn can_change(&self) -> Result<(), String> {
        match &self.together {
            Some(Together::Follows(joined)) => Err(format!(
                "this program comes from {}, and changes only there",
                joined.address()
            )),
            _ => Ok(()),
        }
    }

    pub(crate) fn together(&self) -> Option<&Together> {
        self.together.as_ref()
    }

    /// The project of this folder: from it on count the paths in the program (FILE-74).
    pub fn in_folder(self, folder: &Path) -> Project {
        let here = folder.as_os_str().is_empty();
        let folder = if here { Path::new(".") } else { folder };
        Project {
            folder: Some(folder.to_path_buf()),
            ..self
        }
    }

    /// The same project, whose program reads and writes only what lies in the folder itself, and nothing to which a
    /// link in it leads elsewhere.
    pub fn confined(self) -> Project {
        Project {
            is_confined: true,
            ..self
        }
    }

    /// The same project, whose pictures, films, sounds and fonts this reads, and whose sound it plays. Without it, they
    /// are as ones that no one can read.
    pub fn with_media(self, media: Option<Arc<dyn Media>>) -> Project {
        Project {
            media: media.map(MediaOf),
            ..self
        }
    }

    /// The font in which its texts are set that name none (LETTER-02), if something brings one along.
    pub fn font(&self) -> Option<Face> {
        self.media()?.font()
    }

    pub(crate) fn media(&self) -> Option<&Arc<dyn Media>> {
        self.media.as_ref().map(|of| &of.0)
    }

    /// The same project, each `Keyboard` of which is the one of a window. Without it, none is there.
    pub fn with_keyboard(self, keyboard: Option<Keyboard>) -> Project {
        Project { keyboard, ..self }
    }

    pub(crate) fn keyboard(&self) -> Option<&Keyboard> {
        self.keyboard.as_ref()
    }

    /// The same project, each `Touch` of which is the touch screen of a window. Without it, none is there.
    pub fn with_touch_screen(self, touch_screen: Option<TouchScreen>) -> Project {
        Project {
            touch_screen,
            ..self
        }
    }

    /// The same project, whose outputs are seen on screens with these refresh rates. Without them, nobody sees them.
    pub fn with_refresh(self, refresh: Option<Refresh>) -> Project {
        Project { refresh, ..self }
    }

    pub(crate) fn refresh(&self) -> Option<&Refresh> {
        self.refresh.as_ref()
    }

    pub(crate) fn touch_screen(&self) -> Option<&TouchScreen> {
        self.touch_screen.as_ref()
    }

    /// The same project, each `Pen` of which gets what the mouse of a window draws. Without it, only lines say what they
    /// deliver.
    pub fn with_mouse(self, mouse: Option<Mouse>) -> Project {
        Project { mouse, ..self }
    }

    pub(crate) fn mouse(&self) -> Option<&Mouse> {
        self.mouse.as_ref()
    }

    /// The same project, whose light goes on when it has performed. Without it, its lamps hear then that no more comes.
    pub fn with_lighting(self, lighting: Option<Lighting>) -> Project {
        Project { lighting, ..self }
    }

    /// The same project, which performs in this mode.
    pub fn with_mode(self, mode: Mode) -> Project {
        Project { mode, ..self }
    }

    /// In which mode it performs.
    pub fn mode(&self) -> Mode {
        self.mode
    }

    pub(crate) fn lighting(&self) -> Option<&Lighting> {
        self.lighting.as_ref()
    }

    pub(crate) fn is_confined(&self) -> bool {
        self.is_confined
    }

    /// The folder in which the program reads and writes its files; without one it has none.
    pub fn folder(&self) -> Option<&Path> {
        self.folder.as_deref()
    }

    /// The text of the whole program: one block, each file a part of it.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// The part of that text that stands in the files, without the module of [`Project::performing`].
    pub fn written(&self) -> &str {
        &self.text[..self.written]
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

/// Which of the files with these texts, by their numbers, are only parts of a program among them: modules that a `use`
/// reaches from it (MOD-33). Of those that name one another in a circle each counts as a program, as nothing says which
/// one is. A file with several modules or versions in itself, as a recording, is no part and reaches no module of its own
/// elsewhere.
pub fn parts(texts: &[String]) -> Vec<usize> {
    let file = |text: &String| module::in_a_file(text).unwrap_or_else(|| by_its_words(text));
    let files: Vec<InAFile> = texts.iter().map(file).collect();
    let mut called: HashMap<&str, Vec<usize>> = HashMap::new();
    for (k, of) in files.iter().enumerate().filter(|(_, of)| of.is_whole) {
        let name = of.names.first().map_or("", String::as_str);
        called.entry(name).or_default().push(k);
    }
    called.remove("");
    let used = |(by, of): (usize, &InAFile)| -> Vec<usize> {
        let others = of.named.uses.iter().filter(|name| !of.names.contains(name));
        let files = others
            .filter_map(|name| called.get(name.as_str()))
            .flatten();
        files.copied().filter(|&k| k != by).collect()
    };
    let used: Vec<Vec<usize>> = files.iter().enumerate().map(used).collect();
    let reaches = |from: usize| {
        let mut found = vec![false; used.len()];
        let mut next = vec![from];
        while let Some(k) = next.pop() {
            if !std::mem::replace(&mut found[k], true) {
                next.extend(&used[k]);
            }
        }
        found
    };
    let reaches: Vec<Vec<bool>> = (0..used.len()).map(reaches).collect();
    let is_part = |&k: &usize| (0..used.len()).any(|of| reaches[of][k] && !reaches[k][of]);
    (0..used.len()).filter(is_part).collect()
}

/// What the words of a text say that cannot be read, as while somebody writes it.
fn by_its_words(text: &str) -> InAFile {
    let names: Vec<String> = said(text).map(str::to_string).collect();
    InAFile {
        is_whole: names.len() == 1 && words(text).next() == Some("module"),
        named: Named {
            name: names.first().cloned(),
            uses: said_to_use(text),
        },
        names,
    }
}

/// This name, or with the first number behind it that makes it one that is not taken.
fn unused(name: &str, is_taken: impl Fn(&str) -> bool) -> String {
    let numbered = (2_u64..).map(|k| format!("{name}{k}"));
    let mut names = [name.to_string()].into_iter().chain(numbered);
    names
        .find(|name| !is_taken(name))
        .expect("there are more numbers than names")
}

/// A text with these pieces of it replaced.
pub(crate) fn replaced(text: &str, splices: &[Splice]) -> String {
    let (mut out, mut at) = (String::new(), 0);
    for Splice { range, text: new } in splices {
        out += &text[at..range.start];
        out += new;
        at = range.end;
    }
    out + &text[at..]
}

/// The first module, which is the root, and those that a `use` reaches from it (MOD-33), in the order of the text.
fn reached(modules: &[Named]) -> Vec<usize> {
    let mut found = vec![false; modules.len()];
    let mut next: Vec<usize> = (0..modules.len().min(1)).collect();
    while let Some(k) = next.pop() {
        if std::mem::replace(&mut found[k], true) {
            continue;
        }
        let uses = &modules[k].uses;
        let is_used = |of: &usize| {
            let name = modules[*of].name.as_ref();
            name.is_some_and(|name| uses.contains(name))
        };
        next.extend((0..modules.len()).filter(is_used));
    }
    (0..modules.len()).filter(|&k| found[k]).collect()
}

/// The file as one module: each of its lines that would divide a block is a comment that does not. The
/// error names a string that has such a line in it.
fn one_module(file: File) -> Result<File, String> {
    let text = block::undivided(&file.text);
    if text.split('\n').any(block::divides) {
        return Err(format!(
            "{}: a string has a line that divides a block",
            file.name
        ));
    }
    Ok(File { text, ..file })
}

/// Whether a text that cannot be read has the word `module` with this name behind it, not in a
/// comment.
fn says(text: &str, name: &str) -> bool {
    said(text).any(|of| of == name)
}

/// The names that stand there behind the word `module`.
fn said(text: &str) -> impl Iterator<Item = &str> {
    let pairs = words(text).zip(words(text).skip(1));
    pairs.filter_map(|(word, name)| (word == "module").then_some(name))
}

/// What stands in a text between spaces, brackets and comments.
fn words(text: &str) -> impl Iterator<Item = &str> {
    let between = |c: char| is_space(c) || BRACKETS.contains(&c);
    let words = without_comments(text).flat_map(move |line| line.split(between));
    words.filter(|word| !word.is_empty())
}

/// The modules that a text which cannot be read names in a `use`.
fn said_to_use(text: &str) -> Vec<String> {
    let text: Vec<&str> = without_comments(text).collect();
    let text = text.join("\n");
    let forms = text.split('(').filter_map(|of| of.strip_prefix("use"));
    let forms = forms.filter(|of| of.starts_with(is_space));
    let names = forms.flat_map(|of| {
        let within = of.split(BRACKETS).next().unwrap_or_default();
        let words = within.split(is_space).filter(|word| !word.is_empty());
        words.take_while(|word| !word.starts_with(':'))
    });
    names.map(str::to_string).collect()
}

/// The lines of a text, each up to its comment.
fn without_comments(text: &str) -> impl Iterator<Item = &str> {
    text.lines().filter_map(|line| line.split(';').next())
}
