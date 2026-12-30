//! `fugator-window`: programs that perform in a window, their rasters and pools computed on a GPU, with their pictures,
//! films and sounds.

// Windows opens no console beside the window. The tests are a program of the console as ever.
#![cfg_attr(all(windows, not(test)), windows_subsystem = "windows")]

use std::panic::catch_unwind;
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;

use fugator::Size;
use fugator::lighting::sends_the_last_light;
use fugator::media::Media;
use fugator::mode::Mode;
use fugator::sight::beside::windows;
use fugator_media::Files;
use fugator_window::{Parts, Wish, report, show};

const USAGE: &str = "\
usage: fugator-window [PROGRAM [FILE | FOLDER]...] [--size WxH] [--record FILE] [--confirm]
                      [--mode MODE]

  PROGRAM        a file; it performs until the window is closed, and when one of its files is saved, it goes
                 on as the new program, with what it holds; without one the window shows the programs that lie
                 beside it, to choose from
  FILE, FOLDER   where the modules lie that the program uses; of a folder its files *.fuga; without any the
                 folder of the program; each program finds those in my-nodes and nodes beside this one, too
  --size WxH     how large the picture of the program is, else 1280x720; the window shows it as large as it fits
  --record FILE  writes the program and what came in to a new file, which fugator run computes again
  --confirm      lets go what a new program has no place for; without it such a program waits for a word
  --mode MODE    develop, rehearsal, show or installation, else develop, where the last picture stays when nothing
                 new comes; elsewhere it gives way to what stands behind :fallback, in an installation without one
                 after 30 seconds to black; in a show and an installation only files with :watch true are read anew";

/// How large the picture of a program is where the call does not say it.
const SIZE: Size = Size::Of(1280, 720);

fn main() -> ExitCode {
    if sends_the_last_light() {
        return ExitCode::SUCCESS;
    }
    report::keep_panics();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let shown = called(&args).and_then(|wish| {
        let parts = Parts {
            device: Some(|| fugator_gpu::open_telling(report::tell)),
            media: Some(|| Arc::new(Files::default()) as Arc<dyn Media>),
            beside: Some(windows),
        };
        let shown = catch_unwind(|| show(wish, parts));
        shown.unwrap_or_else(|_| Err(format!("Fugator broke down: {}", report::last_panic())))
    });
    match shown {
        Ok(()) => ExitCode::SUCCESS,
        Err(problem) => {
            report::fails(&problem);
            ExitCode::from(2)
        }
    }
}

/// Reads the arguments, or says what is wrong with them.
fn called(args: &[String]) -> Result<Wish, String> {
    let usage = || USAGE.to_string();
    let (mut size, mut record, mut confirm) = (SIZE, None, false);
    let mut mode = Mode::default();
    let mut named = Vec::new();
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--size" => {
                let sides = args.next().ok_or_else(usage)?;
                size = Size::read(sides)
                    .ok_or_else(|| format!("--size takes a size such as 640x360, not {sides}"))?;
            }
            "--record" => record = Some(PathBuf::from(args.next().ok_or_else(usage)?)),
            "--confirm" => confirm = true,
            "--mode" => mode = Mode::read(args.next().ok_or_else(usage)?)?,
            option if option.starts_with("--") => return Err(usage()),
            name => named.push(PathBuf::from(name)),
        }
    }
    let mut named = named.into_iter();
    Ok(Wish {
        program: named.next(),
        others: named.collect(),
        size,
        record,
        confirm,
        mode,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn call(line: &str) -> Result<Wish, String> {
        let words = line.split_whitespace().map(str::to_string);
        called(&words.collect::<Vec<_>>())
    }

    #[test]
    fn a_call_is_read() {
        let expected = Wish {
            program: Some(PathBuf::from("a.fuga")),
            others: vec![PathBuf::from("b"), PathBuf::from("c.fuga")],
            size: Size::Of(640, 360),
            record: Some(PathBuf::from("r")),
            confirm: true,
            mode: Mode::Show,
        };
        let line = "a.fuga --size 640x360 b --record r --mode show c.fuga --confirm";
        assert_eq!(call(line), Ok(expected));
        assert_eq!(call("a.fuga").unwrap().size, SIZE);
        assert_eq!(call("a.fuga").unwrap().mode, Mode::Develop);
        assert_eq!(call("--size 64x36").unwrap().program, None);
    }

    #[test]
    fn a_wrong_call_says_so() {
        for line in ["--size", "--record", "--mode", "--other"].map(|of| format!("a.fuga {of}")) {
            let line = line.as_str();
            assert_eq!(call(line), Err(USAGE.to_string()), "{line}");
        }
        assert!(call("a.fuga --size 640").unwrap_err().contains("not 640"));
        assert!(call("a.fuga --mode live").unwrap_err().contains("not live"));
    }
}
