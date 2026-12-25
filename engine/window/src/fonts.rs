//! The fonts of the window: those of the computer, as the ones that egui brings have licences that are not on the
//! list (ADR-0154, ADR-0083).

use std::path::{Path, PathBuf};
use std::sync::Arc;

use egui::{FontData, FontDefinitions, FontFamily};

/// The files for running text and for numbers and code, the best first: those that Windows, macOS and the usual
/// distributions of Linux bring.
const TEXT: &[&str] = &[
    "segoeui.ttf",
    "SFNS.ttf",
    "Inter-Regular.ttf",
    "NotoSans-Regular.ttf",
    "DejaVuSans.ttf",
    "LiberationSans-Regular.ttf",
    "Ubuntu-R.ttf",
    "Cantarell-Regular.otf",
    "FreeSans.ttf",
    "arial.ttf",
    "Arial.ttf",
];
const CODE: &[&str] = &[
    "consola.ttf",
    "SFNSMono.ttf",
    "Menlo.ttc",
    "NotoSansMono-Regular.ttf",
    "DejaVuSansMono.ttf",
    "LiberationMono-Regular.ttf",
    "UbuntuMono-R.ttf",
    "FreeMono.ttf",
    "cour.ttf",
];

/// The files with the bold letters of those for code, where a font has a file of its own for them.
const BOLD: &[(&str, &str)] = &[
    ("consola.ttf", "consolab.ttf"),
    ("NotoSansMono-Regular.ttf", "NotoSansMono-Bold.ttf"),
    ("DejaVuSansMono.ttf", "DejaVuSansMono-Bold.ttf"),
    ("LiberationMono-Regular.ttf", "LiberationMono-Bold.ttf"),
    ("UbuntuMono-R.ttf", "UbuntuMono-B.ttf"),
    ("FreeMono.ttf", "FreeMonoBold.ttf"),
    ("cour.ttf", "courbd.ttf"),
];

/// How deep the folders of fonts are read.
const DEPTH: usize = 6;

/// The bold letters for code; where the computer has none, they are the others.
pub fn bold_code() -> FontFamily {
    FontFamily::Name("bold".into())
}

/// The fonts of this computer, as egui takes them, or why there are none.
pub fn of_this_computer() -> Result<FontDefinitions, String> {
    let folders = folders();
    let mut files = Vec::new();
    for folder in &folders {
        gather(folder, DEPTH, &mut files);
    }
    files.sort();
    let text = chosen(&files, TEXT);
    let text = text.ok_or_else(|| {
        let folders: Vec<_> = folders.iter().map(|of| of.display().to_string()).collect();
        format!("there is no font in {}", folders.join(", "))
    })?;
    let code = chosen(&files, CODE).unwrap_or(text);
    let bold = BOLD.iter().find(|(of, _)| code.ends_with(of));
    let bold = bold.and_then(|(_, bold)| files.iter().find(|file| file.ends_with(bold)));
    let mut fonts = FontDefinitions::empty();
    let bold = bold.unwrap_or(code);
    for (name, file) in [("text", text), ("code", code), ("bold", bold)] {
        let read = std::fs::read(file).map_err(|e| format!("{}: {e}", file.display()))?;
        let read = Arc::new(FontData::from_owned(read));
        fonts.font_data.insert(name.to_string(), read);
    }
    let named = |names: &[&str]| names.iter().map(|of| of.to_string()).collect();
    let families = &mut fonts.families;
    families.insert(FontFamily::Proportional, named(&["text", "code"]));
    families.insert(FontFamily::Monospace, named(&["code", "text"]));
    families.insert(bold_code(), named(&["bold", "code", "text"]));
    Ok(fonts)
}

/// Where systems keep their fonts. Those that are not there hold none.
fn folders() -> Vec<PathBuf> {
    let from = |variable, folder| {
        std::env::var_os(variable).map(|of: std::ffi::OsString| Path::new(&of).join(folder))
    };
    let named = [
        from("WINDIR", "Fonts"),
        from("HOME", ".local/share/fonts"),
        from("HOME", ".fonts"),
        from("HOME", "Library/Fonts"),
    ];
    let fixed = [
        "/System/Library/Fonts",
        "/Library/Fonts",
        "/usr/share/fonts",
        "/usr/local/share/fonts",
        "/run/current-system/sw/share/X11/fonts",
    ];
    let named = named.into_iter().flatten();
    named.chain(fixed.map(PathBuf::from)).collect()
}

fn gather(folder: &Path, depth: usize, files: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return;
    };
    for path in entries.flatten().map(|entry| entry.path()) {
        if path.is_dir() {
            if depth > 0 {
                gather(&path, depth - 1, files);
            }
        } else if ends_in(&path, &["ttf", "otf", "ttc"]) {
            files.push(path);
        }
    }
}

/// The best of these files, or else the first that holds a single font.
fn chosen<'f>(files: &'f [PathBuf], best: &[&str]) -> Option<&'f PathBuf> {
    let has_name = |file: &&PathBuf, name: &str| file.ends_with(name);
    let mut best = best.iter();
    best.find_map(|name| files.iter().find(|file| has_name(file, name)))
        .or_else(|| files.iter().find(|file| ends_in(file, &["ttf", "otf"])))
}

fn ends_in(file: &Path, endings: &[&str]) -> bool {
    let ending = file.extension().and_then(|of| of.to_str());
    ending.is_some_and(|of| endings.iter().any(|ending| of.eq_ignore_ascii_case(ending)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_best_font_that_is_there_is_taken() {
        let files = [
            "/f/Aa.ttc",
            "/f/Bb.otf",
            "/f/DejaVuSans.ttf",
            "/f/arial.ttf",
        ];
        let files = files.map(PathBuf::from);
        assert_eq!(chosen(&files, TEXT), Some(&files[2]));
        assert_eq!(chosen(&files[..2], TEXT), Some(&files[1]));
        assert_eq!(chosen(&files[..1], TEXT), None);
    }
}
