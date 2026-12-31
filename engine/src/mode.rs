//! The mode in which a program performs, as far as something here hangs on it: whether an output for a picture leaves
//! the last one (FALLBACK-09), whether a file is read anew when it changes (FILE-66, FILE-67), and whether something that
//! goes out may hang on what is unfinished in the program (MATCH-08).

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mode {
    /// Someone works on the program.
    #[default]
    Develop,
    Rehearsal,
    Show,
    /// It performs by itself, without anyone.
    Installation,
}

impl Mode {
    /// The words that name them, as a call takes them.
    pub const WORDS: [(&str, Mode); 4] = [
        ("develop", Mode::Develop),
        ("rehearsal", Mode::Rehearsal),
        ("show", Mode::Show),
        ("installation", Mode::Installation),
    ];

    /// The mode of this name, or what is wrong with it.
    pub fn read(word: &str) -> Result<Mode, String> {
        let mode = Mode::WORDS.into_iter().find(|(name, _)| *name == word);
        mode.map(|(_, mode)| mode).ok_or_else(|| {
            format!("--mode takes develop, rehearsal, show or installation, not {word}")
        })
    }

    /// The word that names it.
    pub fn word(self) -> &'static str {
        match self {
            Mode::Develop => "develop",
            Mode::Rehearsal => "rehearsal",
            Mode::Show => "show",
            Mode::Installation => "installation",
        }
    }

    /// Whether a file or a folder is read anew when it changes, with this word behind `:watch` or none.
    pub(crate) fn reads_anew(self, watch: Option<&str>) -> bool {
        match watch {
            Some("false") => false,
            Some("true") => true,
            _ => matches!(self, Mode::Develop | Mode::Rehearsal),
        }
    }
}
