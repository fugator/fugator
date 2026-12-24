//! `fugator-window`: a program that performs in a window, its rasters and pools computed on a GPU.

use std::path::PathBuf;
use std::process::ExitCode;

use fugator::Size;
use fugator_window::performer::Call;

const USAGE: &str = "\
usage: fugator-window PROGRAM [FILE | FOLDER]... [--size WxH] [--record FILE] [--confirm]

  PROGRAM        a file; it performs until the window is closed, and when one of its files is saved, it goes
                 on as the new program, with what it holds
  FILE, FOLDER   where the modules lie that the program uses; of a folder its files *.fuga
  --size WxH     how large the picture of the program is, else 1280x720; the window shows it as large as it fits
  --record FILE  writes the program and what came in to a new file, which fugator run computes again
  --confirm      lets go what a new program has no place for; without it such a program waits for a word";

/// How large the picture of a program is where the call does not say it.
const SIZE: Size = Size::Of(1280, 720);

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let shown = called(&args).and_then(|call| fugator_window::show(&call, Some(fugator_gpu::open)));
    match shown {
        Ok(()) => ExitCode::SUCCESS,
        Err(problem) => {
            eprintln!("{problem}");
            ExitCode::from(2)
        }
    }
}

/// Reads the arguments, or says what is wrong with them.
fn called(args: &[String]) -> Result<Call, String> {
    let usage = || USAGE.to_string();
    let (mut size, mut record, mut confirm) = (SIZE, None, false);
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
            option if option.starts_with("--") => return Err(usage()),
            name => named.push(PathBuf::from(name)),
        }
    }
    let mut named = named.into_iter();
    Ok(Call {
        program: named.next().ok_or_else(usage)?,
        others: named.collect(),
        size,
        record,
        confirm,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn call(line: &str) -> Result<Call, String> {
        called(
            &line
                .split_whitespace()
                .map(str::to_string)
                .collect::<Vec<_>>(),
        )
    }

    #[test]
    fn a_call_is_read() {
        let expected = Call {
            program: PathBuf::from("a.fuga"),
            others: vec![PathBuf::from("b"), PathBuf::from("c.fuga")],
            size: Size::Of(640, 360),
            record: Some(PathBuf::from("r")),
            confirm: true,
        };
        let line = "a.fuga --size 640x360 b --record r c.fuga --confirm";
        assert_eq!(call(line), Ok(expected));
        assert_eq!(call("a.fuga").unwrap().size, SIZE);
    }

    #[test]
    fn a_wrong_call_says_so() {
        for line in [
            "",
            "--size 640x360",
            "a.fuga --size",
            "a.fuga --record",
            "a.fuga --other",
        ] {
            assert_eq!(call(line), Err(USAGE.to_string()), "{line}");
        }
        assert!(call("a.fuga --size 640").unwrap_err().contains("not 640"));
    }
}
