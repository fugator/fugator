//! `fugator graph`: the graph of one file.

use std::io::{self, Read, Write};
use std::path::Path;

use super::{Opened, Places, beside, json, of_text, page, svg};
use crate::files::told;
use crate::read::Failure;

/// Writes the graph of a program into a file, whose ending says as what: a page (`.html`), a picture
/// (`.svg`) or data (`.json`). A file that is there already is replaced, as the graph follows from
/// the text. Without a file the page goes to standard output, and `-` reads the program from
/// standard input.
pub fn draw(program: &str, to: Option<&str>) -> Result<(), String> {
    let form = match to {
        None => "html",
        Some(to) => ["html", "svg", "json"]
            .into_iter()
            .find(|form| Path::new(to).extension().is_some_and(|is| is == *form))
            .ok_or_else(|| format!("{to}: a graph is written as .html, .svg or .json"))?,
    };
    let mut text = String::new();
    match program {
        "-" => {
            let read = io::stdin().read_to_string(&mut text);
            read.map_err(|e| format!("standard input: {e}"))?;
        }
        path => {
            let path = Path::new(path);
            text = std::fs::read_to_string(path).map_err(|e| told(path, &e))?;
        }
    }
    let graph = of_text(&text).map_err(|failure| match failure {
        Failure::Error { line } => format!("{program}: the text cannot be read at line {line}"),
        Failure::Lines => format!("{program}: the text has more lines than the engine counts"),
    })?;
    // Where one has put its nodes says a file beside it, which holds nothing up.
    let places = match program {
        "-" => Places::default(),
        path => Places::of(&beside(Path::new(path))).unwrap_or_else(|problem| {
            eprintln!("{problem}");
            Places::default()
        }),
    };
    let layout = Opened::of(&graph, &places).seen;
    let name = Path::new(program).file_name().unwrap_or_default();
    let out = match form {
        "svg" => svg(&graph, &layout),
        "json" => format!("{}\n", json(&graph, &layout)),
        _ => page(&name.to_string_lossy(), &text, &graph, &layout),
    };
    match to {
        Some(to) => std::fs::write(to, out).map_err(|e| told(Path::new(to), &e)),
        None => {
            let mut stdout = io::stdout().lock();
            let written = stdout.write_all(out.as_bytes());
            let written = written.and_then(|()| stdout.flush());
            written.map_err(|e| format!("standard output: {e}"))
        }
    }
}
