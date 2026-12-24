//! What the window still knows after a restart: where one has put its areas, for all programs on this computer.

use std::path::PathBuf;

use crate::areas::Areas;

/// A small text file, and what stands in it.
pub struct Kept {
    /// None where this computer has no place for it.
    file: Option<PathBuf>,
    text: Option<String>,
}

impl Kept {
    /// What was kept in this file, if there is one.
    pub fn of(file: Option<PathBuf>) -> Kept {
        let text = file
            .as_ref()
            .and_then(|of| std::fs::read_to_string(of).ok());
        Kept { file, text }
    }

    /// The areas as they were kept. Where nobody can read that, they lie as at first.
    pub fn areas(&self) -> Areas {
        let areas = self.text.as_deref().and_then(Areas::read);
        areas.unwrap_or_default()
    }

    /// Keeps where the areas are, if that is something new.
    pub fn keep(&mut self, areas: &Areas) {
        let text = areas.text();
        if text == self.text {
            return;
        }
        if let Some(file) = &self.file {
            let folder = file.parent().map_or(Ok(()), std::fs::create_dir_all);
            let kept = match &text {
                Some(text) => folder.and_then(|()| std::fs::write(file, text)),
                None => std::fs::remove_file(file),
            };
            if let Err(problem) = kept {
                eprintln!("{}: {problem}", file.display());
            }
        }
        self.text = text;
    }
}

/// Where the settings of programs lie on this system, and among them those of the window.
pub fn on_this_computer() -> Option<PathBuf> {
    let home = std::env::home_dir;
    let settings = if cfg!(windows) {
        std::env::var_os("APPDATA").map(PathBuf::from)
    } else if cfg!(target_os = "macos") {
        home().map(|of| of.join("Library/Application Support"))
    } else {
        let named = std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from);
        named.or_else(|| Some(home()?.join(".config")))
    };
    let settings = settings.filter(|of| of.is_absolute());
    settings.map(|of| of.join("fugator").join("areas.txt"))
}
