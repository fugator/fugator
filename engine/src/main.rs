//! `fugator run`: what the engine says to one program, computed for some ticks, and its pictures.
//! `fugator play`: the same program running on in time, while values come in.

use std::io::{self, BufRead, Read, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::mpsc::{Receiver, sync_channel};

use fugator::command::{
    Answer, Keep, Performance, Placed, Rehearsal, Shown, Told, in_short, perform, rehearse,
};
use fugator::picture::Picture;
use fugator::play::{recorded, script_line};
use fugator::project::{File, Project};
use fugator::{Size, Value};

const USAGE: &str = "\
usage: fugator run PROGRAM [FILE | FOLDER]... [--ticks N] [--size WxH] [--pictures FOLDER] [--json]
       fugator play PROGRAM [FILE | FOLDER]... [--ticks N] [--size WxH] [--pictures FOLDER] [--json]
                    [--record FILE]

  run                computes a program as fast as it goes; what happens outside, its lines ;; @ say
  play               lets it run on in time; what happens outside comes in on standard input, one
                     line each: a Control with its value, as in speed 1.5, or a trigger
  PROGRAM            a file, or - for standard input, which only run can read
  FILE, FOLDER       where the modules lie that the program uses; of a folder its files *.fuga
  --ticks N          how many ticks to compute; without it run computes four, and play goes on
  --size WxH         how large the picture of the program is, as in 640x360
  --pictures FOLDER  writes the picture of each tick there, as 000001.png and so on
  --json             answers with data instead of lines of text; play with one line for each event
  --record FILE      writes the program and what came in to a new file, which run computes again";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match Call::of(&args).and_then(|call| call.answered()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(problem) => {
            eprintln!("{problem}");
            ExitCode::from(2)
        }
    }
}

/// How the command was called.
struct Call {
    plays: bool,
    program: String,
    others: Vec<PathBuf>,
    ticks: Option<usize>,
    size: Size,
    pictures: Option<PathBuf>,
    json: bool,
    record: Option<PathBuf>,
}

impl Call {
    /// Reads the arguments, or says what is wrong with them.
    fn of(args: &[String]) -> Result<Call, String> {
        let (mut ticks, mut size) = (None, Size::Unknown);
        let (mut pictures, mut json, mut record) = (None, false, None);
        let mut named = Vec::new();
        let mut args = args.iter();
        while let Some(arg) = args.next() {
            match arg.as_str() {
                "--ticks" => {
                    let n = args.next().ok_or(USAGE)?;
                    ticks = Some(
                        n.parse()
                            .map_err(|_| format!("--ticks takes a number, not {n}"))?,
                    );
                }
                "--size" => {
                    let sides_of = args.next().ok_or(USAGE)?;
                    size = sides(sides_of).ok_or_else(|| {
                        format!("--size takes a size such as 640x360, not {sides_of}")
                    })?;
                }
                "--pictures" => pictures = Some(PathBuf::from(args.next().ok_or(USAGE)?)),
                "--json" => json = true,
                "--record" => record = Some(PathBuf::from(args.next().ok_or(USAGE)?)),
                option if option.starts_with("--") => return Err(USAGE.to_string()),
                name => named.push(name),
            }
        }
        let (plays, program, others) = match named.as_slice() {
            ["run", program, others @ ..] if record.is_none() => (false, program, others),
            // What comes in stands on standard input.
            ["play", program, others @ ..] if *program != "-" => (true, program, others),
            _ => return Err(USAGE.to_string()),
        };
        Ok(Call {
            plays,
            program: program.to_string(),
            others: others.iter().map(PathBuf::from).collect(),
            ticks,
            size,
            pictures,
            json,
            record,
        })
    }

    /// Does what the command asks for, and prints its answer.
    fn answered(&self) -> Result<(), String> {
        let project = self.project()?;
        let show = match self.json || self.pictures.is_some() {
            true => in_short,
            false => |value: &Value| format!("{value:?}"),
        };
        let mut write;
        let keep = match &self.pictures {
            Some(folder) => {
                std::fs::create_dir_all(folder).map_err(|e| told(folder, &e))?;
                write = |number: usize, picture: Picture| {
                    let path = folder.join(format!("{number:06}.png"));
                    std::fs::write(&path, picture.png()).map_err(|e| told(&path, &e))?;
                    Ok(path.display().to_string())
                };
                Some(&mut write as Keep<'_>)
            }
            None => None,
        };
        match self.plays {
            true => self.play(&project, show, keep),
            false => self.run(&project, show, keep),
        }
    }

    fn run(
        &self,
        project: &Project,
        show: fn(&Value) -> String,
        keep: Option<Keep<'_>>,
    ) -> Result<(), String> {
        let rehearsal = Rehearsal {
            ticks: self.ticks.unwrap_or(4),
            size: self.size,
        };
        let answer = rehearse(project, rehearsal, show, keep)?;
        match self.json {
            true => println!("{}", answer.json()),
            false => print!("{}", lines(&answer, project.files().count() > 1)),
        }
        Ok(())
    }

    /// As text, the ticks go to standard output, and what is told of the lines that come in and of late
    /// ticks to standard error, where it is not lost among them.
    fn play(
        &self,
        project: &Project,
        show: fn(&Value) -> String,
        keep: Option<Keep<'_>>,
    ) -> Result<(), String> {
        let many = project.files().count() > 1;
        let record = self.record.as_deref();
        let mut record = record.map(|to| Record::of(project, to)).transpose()?;
        let mut out = io::stdout().lock();
        let mut lateness = Lateness::default();
        let mut hear = |of: Told| {
            if let Some(record) = &mut record {
                record.hear(&of).map_err(|e| told(record.to, &e))?;
            }
            let printed = match (&of, self.json) {
                (_, true) => writeln!(out, "{}", of.json()),
                (Told::Findings(findings), _) => {
                    let lines = findings.iter().map(|of| finding(of, many));
                    write!(out, "{}", lines.collect::<String>())
                }
                (Told::Took { .. }, _) => Ok(()),
                (Told::Refused { line, reason }, _) => {
                    eprintln!("refused  {line}: {reason}");
                    Ok(())
                }
                (
                    Told::Tick {
                        number,
                        shown,
                        late,
                    },
                    _,
                ) => {
                    if let Some(late) = late.filter(|_| lateness.is_told(*number)) {
                        eprintln!("late     tick {number} by {} ms", late.as_millis());
                    }
                    write!(out, "{}", tick(*number, shown))
                }
                (Told::Stops(reason), _) => writeln!(out, "stops    {reason}"),
            };
            printed.map_err(|e| format!("standard output: {e}"))
        };
        let performance = Performance {
            size: self.size,
            ticks: self.ticks,
            lines: &incoming(),
        };
        perform(project, &performance, show, keep, &mut hear)
    }

    /// The program with the files that hold its modules.
    fn project(&self) -> Result<Project, String> {
        let mut paths = Vec::new();
        for path in &self.others {
            if path.is_dir() {
                paths.extend(programs_in(path).map_err(|e| told(path, &e))?);
            } else {
                paths.push(path.clone());
            }
        }
        // Each file once, whichever way it was named.
        let mut seen = Vec::new();
        let mut is_new = |path: &Path| {
            // What is no file, such as a pipe, has no such path.
            let real = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
            let new = !seen.contains(&real);
            seen.push(real);
            new
        };
        let program = if self.program == "-" {
            let mut text = String::new();
            io::stdin()
                .read_to_string(&mut text)
                .map_err(|e| format!("standard input: {e}"))?;
            File {
                name: self.program.clone(),
                text,
            }
        } else {
            let path = Path::new(&self.program);
            is_new(path);
            file(path)?
        };
        let mut others = Vec::new();
        for path in paths {
            if is_new(&path) {
                others.push(file(&path)?);
            }
        }
        Project::new(program, others)
    }
}

/// The two sides of a size such as `640x360`, neither of them 0.
fn sides(text: &str) -> Option<Size> {
    let side = |text: &str| text.parse().ok().filter(|&side| side > 0);
    let (width, height) = text.split_once('x')?;
    Some(Size::Of(side(width)?, side(height)?))
}

/// The files of a folder that hold Fuga, in the order of their names; a hidden one is none.
fn programs_in(folder: &Path) -> io::Result<Vec<PathBuf>> {
    let entries = std::fs::read_dir(folder)?.map(|entry| entry.map(|entry| entry.path()));
    let mut paths = entries.collect::<io::Result<Vec<_>>>()?;
    paths.retain(|path| {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        name.ends_with(".fuga") && !name.starts_with('.') && path.is_file()
    });
    paths.sort();
    Ok(paths)
}

fn file(path: &Path) -> Result<File, String> {
    let text = std::fs::read_to_string(path).map_err(|e| told(path, &e))?;
    Ok(File {
        name: path.display().to_string(),
        text,
    })
}

fn told(path: &Path, problem: &io::Error) -> String {
    format!("{}: {problem}", path.display())
}

/// The lines on standard input, as they come; of one that is no text what can be shown of it.
fn incoming() -> Receiver<Result<String, String>> {
    // Whoever sends more than the run takes in has to wait.
    let (send, lines) = sync_channel(10_000);
    std::thread::spawn(move || {
        for line in io::stdin().lock().split(b'\n') {
            // Nothing more comes in where it cannot be read.
            let Ok(mut line) = line else { break };
            line.pop_if(|end| *end == b'\r');
            let line = String::from_utf8(line);
            let line = line.map_err(|e| String::from_utf8_lossy(e.as_bytes()).into_owned());
            let is_empty = line.as_ref().is_ok_and(|line| line.trim().is_empty());
            if !is_empty && send.send(line).is_err() {
                break;
            }
        }
    });
    lines
}

/// A recording on its way into a file.
struct Record<'c> {
    to: &'c Path,
    /// What it begins with.
    program: String,
    /// The file, once something has come of the performance.
    file: Option<std::fs::File>,
}

impl<'c> Record<'c> {
    fn of(project: &Project, to: &'c Path) -> Result<Record<'c>, String> {
        let name = &project.program().name;
        let program = recorded(project.text())
            .ok_or_else(|| format!("{name}: a string of the program has a line ;; @ in it"))?;
        if to.exists() {
            return Err(format!("{}: there is a file already", to.display()));
        }
        Ok(Record {
            to,
            program,
            file: None,
        })
    }

    /// Writes down what is told, as far as it belongs in a recording: the program, in a file that was
    /// not there before, and each line that was taken, at once, so that all of them are there however
    /// the performance ends. A program that gives no tick leaves no file.
    fn hear(&mut self, of: &Told) -> io::Result<()> {
        if !matches!(of, Told::Took { .. } | Told::Tick { .. }) {
            return Ok(());
        }
        let file = match &mut self.file {
            Some(file) => file,
            none => {
                let mut file = std::fs::File::create_new(self.to)?;
                file.write_all(self.program.as_bytes())?;
                none.insert(file)
            }
        };
        if let Told::Took { at, line } = of {
            let line = script_line(*at, line).unwrap_or_default() + "\n";
            file.write_all(line.as_bytes())?;
        }
        Ok(())
    }
}

/// Which late ticks are told as text: one, and the next a second later at the earliest.
#[derive(Default)]
struct Lateness {
    /// The number of the first tick that may be told again.
    from: usize,
}

impl Lateness {
    fn is_told(&mut self, number: usize) -> bool {
        let is_told = number >= self.from;
        if is_told {
            self.from = number + 60;
        }
        is_told
    }
}

#[test]
fn a_late_tick_is_told_once_in_a_second() {
    let mut lateness = Lateness::default();
    let told: Vec<usize> = (13..200).filter(|&k| lateness.is_told(k)).collect();
    assert_eq!(told, [13, 73, 133, 193]);
    // One on time in between changes nothing.
    assert!(!lateness.is_told(252) && lateness.is_told(300) && !lateness.is_told(301));
}

/// The answer as text: one line for each finding, then one for the value and the effects of each
/// tick or one for the stop. A finding names its file where the program has several. A tick with a
/// picture shows where that is and not its texels, also before a stop, as the picture is there.
fn lines(answer: &Answer, many: bool) -> String {
    let mut out: String = answer.findings.iter().map(|of| finding(of, many)).collect();
    for (k, of) in answer.ticks.iter().enumerate() {
        if answer.stops.is_none() || of.picture.is_some() {
            out += &tick(k + 1, of);
        }
    }
    if let Some(reason) = &answer.stops {
        out += &format!("stops    {reason}\n");
    }
    out
}

fn finding(of: &Placed, many: bool) -> String {
    let file = match many {
        true => format!("{} ", of.file),
        false => String::new(),
    };
    format!("finding  {} {file}line {}\n", of.code, of.line)
}

fn tick(number: usize, of: &Shown) -> String {
    let value = of.picture.as_ref().or(of.value.as_ref());
    let mut out = format!("tick {number}   {}", value.map_or("no value", |v| v));
    for (value, target) in &of.effects {
        out += &format!("   {value} -> {target}");
    }
    out + "\n"
}
