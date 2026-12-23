//! `fugator run`: what the engine says to one program, computed for some ticks, and its pictures.

use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use fugator::command::{Answer, Keep, Rehearsal, in_short, rehearse};
use fugator::picture::Picture;
use fugator::project::{File, Project};
use fugator::{Size, Value};

const USAGE: &str = "\
usage: fugator run PROGRAM [FILE | FOLDER]... [--ticks N] [--size WxH] [--pictures FOLDER] [--json]

  PROGRAM            a file, or - for standard input
  FILE, FOLDER       where the modules lie that the program uses; of a folder its files *.fuga
  --ticks N          how many ticks to compute; four where none are named
  --size WxH         how large the picture of the program is, as in 640x360
  --pictures FOLDER  writes the picture of each tick there, as 000001.png and so on
  --json             answers with data instead of lines of text";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match Call::of(&args).and_then(|call| call.run()) {
        Ok(text) => {
            print!("{text}");
            ExitCode::SUCCESS
        }
        Err(problem) => {
            eprintln!("{problem}");
            ExitCode::from(2)
        }
    }
}

/// How the command was called.
struct Call {
    program: String,
    others: Vec<PathBuf>,
    rehearsal: Rehearsal,
    pictures: Option<PathBuf>,
    json: bool,
}

impl Call {
    /// Reads the arguments, or says what is wrong with them.
    fn of(args: &[String]) -> Result<Call, String> {
        let mut rehearsal = Rehearsal {
            ticks: 4,
            size: Size::Unknown,
        };
        let (mut pictures, mut json) = (None, false);
        let mut named = Vec::new();
        let mut args = args.iter();
        while let Some(arg) = args.next() {
            match arg.as_str() {
                "--ticks" => {
                    let n = args.next().ok_or(USAGE)?;
                    rehearsal.ticks = n
                        .parse()
                        .map_err(|_| format!("--ticks takes a number, not {n}"))?;
                }
                "--size" => {
                    let size = args.next().ok_or(USAGE)?;
                    rehearsal.size = sides(size).ok_or_else(|| {
                        format!("--size takes a size such as 640x360, not {size}")
                    })?;
                }
                "--pictures" => pictures = Some(PathBuf::from(args.next().ok_or(USAGE)?)),
                "--json" => json = true,
                option if option.starts_with("--") => return Err(USAGE.to_string()),
                name => named.push(name),
            }
        }
        let ["run", program, others @ ..] = named.as_slice() else {
            return Err(USAGE.to_string());
        };
        Ok(Call {
            program: program.to_string(),
            others: others.iter().map(PathBuf::from).collect(),
            rehearsal,
            pictures,
            json,
        })
    }

    /// Runs the command and gives what it prints.
    fn run(&self) -> Result<String, String> {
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
        let answer = rehearse(&project, self.rehearsal, show, keep)?;
        Ok(match self.json {
            true => format!("{}\n", answer.json()),
            false => lines(&answer, project.files().count() > 1),
        })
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

/// The answer as text: one line for each finding, then one for the value and the effects of each
/// tick or one for the stop. A finding names its file where the program has several. A tick with a
/// picture shows where that is and not its texels, also before a stop, as the picture is there.
fn lines(answer: &Answer, many: bool) -> String {
    let mut out = String::new();
    for of in &answer.findings {
        let file = if many {
            format!("{} ", of.file)
        } else {
            String::new()
        };
        out += &format!("finding  {} {file}line {}\n", of.code, of.line);
    }
    for (k, tick) in answer.ticks.iter().enumerate() {
        if answer.stops.is_some() && tick.picture.is_none() {
            continue;
        }
        let value = tick.picture.as_ref().or(tick.value.as_ref());
        out += &format!("tick {}   {}", k + 1, value.map_or("no value", |v| v));
        for (value, target) in &tick.effects {
            out += &format!("   {value} -> {target}");
        }
        out += "\n";
    }
    if let Some(reason) = &answer.stops {
        out += &format!("stops    {reason}\n");
    }
    out
}
