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
use fugator::together::{Follower, PORT};
use fugator_media::Files;
use fugator_window::{Parts, Wish, report, show};

const USAGE: &str = "\
usage: fugator-window [PROGRAM [FILE | FOLDER]...] [--size WxH] [--record FILE] [--confirm]
                      [--mode MODE] [--lead] [--port N]
       fugator-window --follow ADDRESS [FOLDER]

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
                 after 30 seconds to black; in a show and an installation only files with :watch true are read anew
  --lead         windows on other computers can follow this one: they get the program from it, compute the same
                 show and show it at the same time, also when the program changes; what comes in here counts
                 for all of them, a moment (33 ms) later than without them; everyone in the network can
                 follow, so do this only in a network of your own
  --port N       at which port they reach it, else 7341
  --follow ADDRESS
                 follows the computer that leads there, as in 192.168.0.10 or 192.168.0.10:7341, and waits
                 for it; it has to be the same Fugator, and FOLDER, else the one it is called in, has to hold
                 the same pictures, films, sounds and fonts; light, sound and all that is sent or written
                 come from the leader alone";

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
    let (mut size, mut record, mut confirm) = (None, None, false);
    let mut mode = None;
    let (mut leads, mut port, mut follow) = (false, None, None);
    let mut named = Vec::new();
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--size" => {
                let sides = args.next().ok_or_else(usage)?;
                let read = Size::read(sides);
                size =
                    Some(read.ok_or_else(|| {
                        format!("--size takes a size such as 640x360, not {sides}")
                    })?);
            }
            "--record" => record = Some(PathBuf::from(args.next().ok_or_else(usage)?)),
            "--confirm" => confirm = true,
            "--mode" => mode = Some(Mode::read(args.next().ok_or_else(usage)?)?),
            "--lead" => leads = true,
            "--port" => {
                let n = args.next().ok_or_else(usage)?;
                let number = n.parse();
                port = Some(number.map_err(|_| format!("--port takes a number, not {n}"))?);
            }
            "--follow" => follow = Some(Follower::of(args.next().ok_or_else(usage)?)),
            option if option.starts_with("--") => return Err(usage()),
            name => named.push(PathBuf::from(name)),
        }
    }
    // All of these the leader says.
    let says_it_itself = size.is_some() || record.is_some() || confirm || mode.is_some() || leads;
    if port.is_some() && !leads || follow.is_some() && (says_it_itself || named.len() > 1) {
        return Err(usage());
    }
    let mut named = named.into_iter();
    Ok(Wish {
        program: named.next(),
        others: named.collect(),
        size: size.unwrap_or(SIZE),
        record,
        confirm,
        mode: mode.unwrap_or_default(),
        lead: leads.then(|| port.unwrap_or(PORT)),
        follow,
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
            lead: Some(PORT),
            follow: None,
        };
        let line = "a.fuga --size 640x360 b --record r --mode show c.fuga --confirm --lead";
        assert_eq!(call(line), Ok(expected));
        assert_eq!(call("a.fuga").unwrap().size, SIZE);
        assert_eq!(call("a.fuga").unwrap().mode, Mode::Develop);
        assert_eq!(call("--size 64x36").unwrap().program, None);
        assert_eq!(call("a.fuga").unwrap().lead, None);
        assert_eq!(call("--lead --port 80").unwrap().lead, Some(80));
        let follows = call("--follow 10.0.0.7 bilder").unwrap();
        assert_eq!(follows.follow, Some(Follower::of("10.0.0.7:7341")));
        assert_eq!(follows.program, Some(PathBuf::from("bilder")));
    }

    #[test]
    fn a_wrong_call_says_so() {
        for line in ["--size", "--record", "--mode", "--other"].map(|of| format!("a.fuga {of}")) {
            let line = line.as_str();
            assert_eq!(call(line), Err(USAGE.to_string()), "{line}");
        }
        for line in [
            "--port 80",
            "--follow a --lead",
            "--follow a --size 64x36",
            "--follow a b c",
        ] {
            assert_eq!(call(line), Err(USAGE.to_string()), "{line}");
        }
        assert!(call("--lead --port x").unwrap_err().contains("not x"));
        assert!(call("a.fuga --size 640").unwrap_err().contains("not 640"));
        assert!(call("a.fuga --mode live").unwrap_err().contains("not live"));
    }
}
