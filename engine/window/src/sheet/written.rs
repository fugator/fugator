//! The text behind the graph. A gesture changes it and writes it into its file, from which it performs like any other
//! version; the graph shows it at once, also while the version before plays on because this one has an error.

use std::path::{Path, PathBuf};

use fugator::edit::Change;
use fugator::files::{put_back, rewrite};
use fugator::project::{File, Project};

/// The program that the graph shows, and the one that performs.
#[derive(Default)]
pub(super) struct Written {
    shown: Option<Project>,
    /// Which of all those that the graph showed it is.
    version: usize,
    playing: Option<Project>,
    /// What a gesture has written last: the file, and what stands there since.
    last: Option<(PathBuf, String)>,
}

/// What one has back with a gesture.
pub(super) struct Before {
    project: Project,
    file: PathBuf,
    /// What stood in the file before, and behind it.
    was: String,
    is: String,
}

/// What comes with another program that performs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Comes {
    /// It is what the graph shows already.
    Shown,
    /// The graph shows a gesture that is on its way behind it.
    Behind,
    /// Someone has written it in another way, and the graph shows it from now on.
    Another,
}

impl Written {
    /// The program that the graph shows, with its number.
    pub fn shown(&self) -> Option<(&Project, usize)> {
        Some((self.shown.as_ref()?, self.version))
    }

    pub fn version(&self) -> usize {
        self.version
    }

    /// Whether the program that performs is the one that the graph shows.
    pub fn plays(&self) -> bool {
        matches!((&self.shown, &self.playing), (Some(a), Some(b)) if is_the_same(a, b))
    }

    /// Whether the graph shows a gesture that does not perform.
    pub fn is_ahead(&self) -> bool {
        self.last.is_some() && !self.plays()
    }

    /// What it is for the graph that this one performs.
    pub fn comes(&self, project: &Project) -> Comes {
        if (self.shown.as_ref()).is_some_and(|shown| is_the_same(shown, project)) {
            return Comes::Shown;
        }
        // The gesture stands in its file, but not in the one that performs.
        let is_behind = |(file, text): &(PathBuf, String)| {
            let of = |project: &Project| {
                let mut files = project.files();
                let own = files.find(|of| Path::new(&of.name) == file);
                own.map(|of| of.text.clone())
            };
            of(project) != self.shown.as_ref().and_then(of)
                && std::fs::read_to_string(file).is_ok_and(|now| now == *text)
        };
        match self.last.as_ref().is_some_and(is_behind) {
            true => Comes::Behind,
            false => Comes::Another,
        }
    }

    /// This one performs from now on.
    pub fn performs(&mut self, project: Project) -> Comes {
        let comes = self.comes(&project);
        match comes {
            Comes::Another => self.begins(project),
            Comes::Shown | Comes::Behind => self.playing = Some(project),
        }
        comes
    }

    /// This one performs from now on, and the graph shows it, whatever it showed before.
    pub fn begins(&mut self, project: Project) {
        self.playing = Some(project.clone());
        self.shows(project);
        self.last = None;
    }

    fn shows(&mut self, project: Project) {
        self.shown = Some(project);
        self.version += 1;
    }

    /// Writes a gesture into the file in which it changes something, and gives what one has back with it. Where that
    /// cannot be, all stays as it is, and the error says why. These files come into the program with it, and then the change
    /// counts in the text that has them.
    pub fn changes(
        &mut self,
        change: &mut Change,
        files: Option<&[File]>,
    ) -> Result<Before, String> {
        let project = self.shown.as_ref().ok_or("there is no program")?;
        project.can_change()?;
        let after = project.after_with(&change.splices, files);
        let after = after.ok_or("this would change several files at once")?;
        let file = project.files().nth(after.file).expect("it is one of them");
        let path = Path::new(&file.name);
        let (was, is) = rewrite(path, &file.text, &after.splices)?;
        let before = Before {
            project: project.clone(),
            file: path.to_path_buf(),
            was,
            is: is.clone(),
        };
        if files.is_some() {
            change.goes_into(after.project.written().to_string(), &after.moved);
        }
        self.last = Some((path.to_path_buf(), is));
        self.shows(after.project);
        Ok(before)
    }

    /// Takes a gesture back.
    pub fn has_back(&mut self, before: &Before) -> Result<(), String> {
        put_back(&before.file, &before.is, &before.was)?;
        self.last = Some((before.file.clone(), before.was.clone()));
        self.shows(before.project.clone());
        Ok(())
    }
}

/// Whether two programs are the same, each file for itself.
fn is_the_same(a: &Project, b: &Project) -> bool {
    a.files().eq(b.files())
}
