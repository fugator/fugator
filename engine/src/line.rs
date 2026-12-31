//! The command line, for every program that is the engine: `fugator`, and `fugator-gpu` in `engine/gpu`.
//!
//! `run`: what the engine says to one program, computed for some ticks, and its pictures.
//! `play`: the same program running on in time, while values come in.
//! `mcp`: both for whoever speaks MCP, such as a language model.
//! `graph`: the graph of a program, drawn from its text.

use std::cell::Cell;
use std::io::{self, BufRead, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, channel, sync_channel};
use std::time::{Duration, Instant};

use crate::behind::in_ms;
use crate::command::{
    Answer, At, CONFIRM, Changed, END, Gap, Keep, LOSS, Opens, Performance, Placed, Reason,
    Rehearsal, Shown, State, Taken, Told, as_text, computes, in_short, perform, rehearse,
};
use crate::files::{Record, Root, Watched, gathered, told};
use crate::graph::draw;
use crate::kernel::Device;
use crate::lighting::sends_the_last_light;
use crate::mcp::{Apart, Server};
use crate::media::Media;
use crate::mode::Mode;
use crate::project::{File, Project};
use crate::sight::beside::windows;
use crate::together::{Follower, Leader, PORT, Together};
use crate::{Size, Value};

/// How `fugator` is called; another program puts its own name there.
const USAGE: &str = "\
usage: fugator run PROGRAM [FILE | FOLDER]... [--ticks N] [--size WxH] [--pictures FOLDER] [--json]
       fugator play PROGRAM [FILE | FOLDER]... [--ticks N] [--size WxH] [--pictures FOLDER] [--json]
                    [--record FILE] [--confirm] [--quiet] [--mode MODE] [--lead] [--port N]
       fugator play --follow ADDRESS [FOLDER] [--ticks N] [--pictures FOLDER] [--json] [--quiet]
       fugator mcp [FOLDER]
       fugator graph PROGRAM [GRAPH]

  run                computes a program as fast as it goes; what happens outside, its lines ;; @ say
  play               lets it run on in time; what happens outside comes in on standard input, one
                     line each: a Control with its value, as in speed 1.5, a trigger, a cue, the
                     next one of a list as in (Go main) or this one as in (Go main :cue 3), a key
                     as in Desk (key :space), or (Panic); it opens the devices OscIn, OscOut and
                     DmxOut of the program on the network and Serial at its port, and reads and
                     writes its files (File, CsvLog, Folder), which lie beside it; when the
                     program or a module is saved, it goes on as the new one, with what it holds;
                     the line ;; end ends it
  mcp                does both for a client that speaks MCP on standard input and output; the
                     client can name the files of the folder
  graph              draws the nodes and wires of a program beside its text, without computing it
  PROGRAM            a file, or - for standard input, which only run and graph can read
  GRAPH              the file for the graph: a page as .html, a picture as .svg or data as .json;
                     without it the page goes to standard output
  FILE, FOLDER       where the modules lie that the program uses; of a folder its files *.fuga;
                     each program finds those in my-nodes and nodes beside fugator, too
  --ticks N          how many ticks to compute; without it run computes four, and play goes on
  --size WxH         how large the picture of the program is, as in 640x360
  --pictures FOLDER  writes the picture of each tick there, as 000001.png and so on
  --json             answers with data instead of lines of text; play with one line for each event
  --record FILE      writes the program and what came in to a new file, which run computes again
  --confirm          lets go what a new program has no place for; without it such a program waits
                     until the line ;; confirm comes in
  --quiet            leaves out the ticks, but for data on one that is late or lacks its picture
  --mode MODE        develop, rehearsal, show or installation, else develop; only in develop something
                     may go out that hangs on a hole _ or on a match or an xfade that lacks a case, and
                     in the last two only a file with :watch true is read anew when it changes
  --lead             other computers can follow this one: they get the program from it, compute the same
                     show and show it at the same time, also when the program changes; what comes in here
                     counts for all of them, a moment (33 ms) later than without them; everyone in the
                     network can follow, so do this only in a network of your own
  --port N           at which port they reach it, else 7341
  --follow ADDRESS   follows the computer that leads there, as in 192.168.0.10 or 192.168.0.10:7341, and
                     waits for it; it has to be the same Fugator, and FOLDER, else the one it is called
                     in, has to hold the same pictures, films, sounds and fonts; light, sound and all
                     that is sent or written come from the leader alone

MEDIA

It ends with 0, with 1 where the program has an error or the engine stops at it, and with 2 where it cannot
do what it was called for; play does so at the end of a show of which it could not write everything.";

/// How long a call over MCP may take: a rehearsal begins no further tick after two thirds of it.
const PATIENCE: Duration = Duration::from_secs(30);

/// A program that is the engine, called from the command line.
#[derive(Clone, Copy, Debug)]
pub struct Engine {
    /// The name it is called by.
    pub name: &'static str,
    /// Where its rasters and pools compute; without it on the CPU.
    pub device: Option<Opens>,
    /// What reads its pictures, films, sounds and fonts and plays its sound; without it nothing does.
    pub media: Option<fn() -> Arc<dyn Media>>,
}

impl Engine {
    /// Does what the arguments of this process ask for, and says how that went.
    pub fn called(self) -> ExitCode {
        if sends_the_last_light() {
            return ExitCode::SUCCESS;
        }
        let args: Vec<String> = std::env::args().skip(1).collect();
        let result = match args.as_slice() {
            [mcp, folder @ ..] if mcp == "mcp" => self.serve(folder).map(|()| true),
            [graph, program] if graph == "graph" => draw(program, None).map(|()| true),
            [graph, program, to] if graph == "graph" => draw(program, Some(to)).map(|()| true),
            _ => Call::of(&args)
                .map_err(|problem| problem.unwrap_or_else(|| self.usage()))
                .and_then(|call| call.answered(self)),
        };
        match result {
            Ok(true) => ExitCode::SUCCESS,
            Ok(false) => ExitCode::from(1),
            Err(problem) => {
                aside(&format!("{problem}\n"));
                ExitCode::from(2)
            }
        }
    }

    fn usage(self) -> String {
        let media = self.media.map(|media| media().about());
        let media = media.unwrap_or(
            "Pictures, films, sounds and fonts (Image, Images, Video, Sound, Font) are not read here, and no sound is played.",
        );
        let usage = USAGE.replace("fugator", self.name);
        usage.replace("MEDIA", media)
    }

    /// Answers the client of MCP until it closes the input. Each program is computed in a process of its
    /// own, which is this command with `--apart`.
    fn serve(self, args: &[String]) -> Result<(), String> {
        let (is_apart, folder) = match args {
            [apart, folder @ ..] if apart == "--apart" => (true, folder),
            folder => (false, folder),
        };
        let mut server = Server::default()
            .named(self.name)
            .on(self.device)
            .reading(self.media.map(|media| media()))
            .beside(windows());
        server = match folder {
            [] => server,
            [folder] if !folder.starts_with("--") => {
                let folder = Path::new(folder);
                server.within(folder).map_err(|e| told(folder, &e))?
            }
            _ => return Err(self.usage()),
        };
        if is_apart {
            return answer_each(requests_or_exit(), |line| server.answer(line));
        }
        let itself = std::env::current_exe().map_err(|e| format!("where the engine is: {e}"))?;
        let mut command = Command::new(itself);
        command.args(["mcp", "--apart"]).args(folder);
        let mut server = Apart::new(server, command, PATIENCE);
        let lines = io::stdin().lock().split(b'\n').map_while(Result::ok);
        answer_each(lines.map(|line| shown(&line)), |line| server.answer(line))
    }
}

/// What is no text in a line of the client is no JSON, or stands for itself in a text of it.
fn shown(line: &[u8]) -> String {
    String::from_utf8_lossy(line).into_owned()
}

fn answer_each(
    lines: impl IntoIterator<Item = String>,
    mut answer: impl FnMut(&str) -> Option<String>,
) -> Result<(), String> {
    for line in lines {
        if let Some(answer) = answer(&line) {
            let mut out = io::stdout().lock();
            let written = writeln!(out, "{answer}").and_then(|()| out.flush());
            written.map_err(|e| format!("standard output: {e}"))?;
        }
    }
    Ok(())
}

/// The lines on standard input. Whoever closes it is gone, or wants no answer any more, so that the
/// process ends then, also amid a tick.
fn requests_or_exit() -> Receiver<String> {
    let (send, lines) = channel();
    std::thread::spawn(move || {
        for line in io::stdin().lock().split(b'\n').map_while(Result::ok) {
            if send.send(shown(&line)).is_err() {
                break;
            }
        }
        std::process::exit(0);
    });
    lines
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
    confirm: bool,
    quiet: bool,
    mode: Mode,
    /// The port at which others can follow, if they can.
    lead: Option<u16>,
    /// Where the leader is, if this one follows. The program is then the folder of the pictures, films and sounds.
    follow: Option<Follower>,
}

impl Call {
    /// Reads the arguments, or says what is wrong with one of them, or nothing where only the usage helps.
    fn of(args: &[String]) -> Result<Call, Option<String>> {
        let (mut ticks, mut size) = (None, Size::Unknown);
        let (mut pictures, mut json, mut record, mut confirm) = (None, false, None, false);
        let (mut quiet, mut mode) = (false, None);
        let (mut leads, mut port, mut follow) = (false, None, None);
        let mut has_a_size = false;
        let mut named = Vec::new();
        let mut args = args.iter();
        while let Some(arg) = args.next() {
            match arg.as_str() {
                "--ticks" => {
                    let n = args.next().ok_or(None)?;
                    let number = n.parse();
                    ticks =
                        Some(number.map_err(|_| Some(format!("--ticks takes a number, not {n}")))?);
                }
                "--size" => {
                    let sides_of = args.next().ok_or(None)?;
                    has_a_size = true;
                    size = Size::read(sides_of).ok_or_else(|| {
                        Some(format!(
                            "--size takes a size such as 640x360, not {sides_of}"
                        ))
                    })?;
                }
                "--pictures" => pictures = Some(PathBuf::from(args.next().ok_or(None)?)),
                "--json" => json = true,
                "--record" => record = Some(PathBuf::from(args.next().ok_or(None)?)),
                "--confirm" => confirm = true,
                "--quiet" => quiet = true,
                "--mode" => mode = Some(Mode::read(args.next().ok_or(None)?)?),
                "--lead" => leads = true,
                "--port" => {
                    let n = args.next().ok_or(None)?;
                    let number = n.parse();
                    port =
                        Some(number.map_err(|_| Some(format!("--port takes a number, not {n}")))?);
                }
                "--follow" => follow = Some(Follower::of(args.next().ok_or(None)?)),
                option if option.starts_with("--") => return Err(None),
                name => named.push(name),
            }
        }
        // All of these the leader says.
        let says_it_itself = has_a_size || record.is_some() || confirm || mode.is_some() || leads;
        if port.is_some() && !leads || follow.is_some() && says_it_itself {
            return Err(None);
        }
        let (plays, program, others) = match named.as_slice() {
            ["play"] if follow.is_some() => (true, &".", &[][..]),
            ["play", folder] if follow.is_some() => (true, folder, &[][..]),
            _ if follow.is_some() => return Err(None),
            ["run", program, others @ ..]
                if record.is_none() && !confirm && !quiet && mode.is_none() && !leads =>
            {
                (false, program, others)
            }
            // What comes in stands on standard input.
            ["play", program, others @ ..] if *program != "-" => (true, program, others),
            _ => return Err(None),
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
            confirm,
            quiet,
            mode: mode.unwrap_or_default(),
            lead: leads.then(|| port.unwrap_or(PORT)),
            follow,
        })
    }

    /// Does what the command asks for, and prints its answer. Gives whether the program has no error and
    /// the engine did not stop at it.
    fn answered(&self, engine: Engine) -> Result<bool, String> {
        let (project, watched) = match self.plays {
            true if self.follow.is_some() => {
                let folder = Path::new(&self.program);
                if !folder.is_dir() {
                    return Err(format!("{}: this is no folder", self.program));
                }
                (Project::empty().in_folder(folder), None)
            }
            true => {
                let program = Path::new(&self.program);
                let read = Watched::gathered(program, &self.others, self.record.as_deref())?;
                (read.0, Some(read.1))
            }
            false => (self.project()?, None),
        };
        let project = project.with_media(engine.media.map(|media| media()));
        let project = project.with_mode(self.mode);
        let leader = self.lead.map(Leader::at).transpose()?;
        if let Some(leader) = &leader {
            aside(&format!("others can follow at port {}\n", leader.port()));
        }
        let project = project.with_together(leader.map(Together::Leads));
        let mut device = engine.device.map(|opens| opens()).transpose()?;
        let show = if self.json { in_short } else { as_text };
        // Whether each picture that a tick had is in its file.
        let is_all_kept = Cell::new(true);
        let mut write;
        let keep = match &self.pictures {
            Some(folder) => {
                std::fs::create_dir_all(folder).map_err(|e| told(folder, &e))?;
                write = |number: usize, picture: Taken| {
                    let path = folder.join(format!("{number:06}.png"));
                    // What cannot be opened stays as it is, and half a picture is none.
                    let written = std::fs::File::create(&path).and_then(|mut file| {
                        let written = file.write_all(&picture.seen().png());
                        written.inspect_err(|_| {
                            let _ = std::fs::remove_file(&path);
                        })
                    });
                    written.map_err(|e| {
                        is_all_kept.set(false);
                        // A performance tells such a reason once, so it names no single file.
                        told(if self.plays { folder } else { &path }, &e)
                    })?;
                    Ok(Some(path.display().to_string()))
                };
                Some(&mut write as Keep<'_>)
            }
            None => None,
        };
        let device = computes(&mut device);
        match self.plays {
            true => self.play(&project, watched, device, show, keep, &is_all_kept),
            false => self.run(&project, device, show, keep),
        }
    }

    fn run(
        &self,
        project: &Project,
        device: Option<&mut (dyn Device + 'static)>,
        show: fn(&Value) -> String,
        keep: Option<Keep<'_>>,
    ) -> Result<bool, String> {
        let rehearsal = Rehearsal {
            ticks: self.ticks.unwrap_or(4),
            size: self.size,
            limit: None,
        };
        let answer = rehearse(project, rehearsal, device, show, keep)?;
        let text = match self.json {
            true => format!("{}\n", answer.json()),
            false => lines(&answer, project.files().count() > 1),
        };
        let printed = io::stdout().write_all(text.as_bytes());
        printed.map_err(|e| format!("standard output: {e}"))?;
        Ok(answer.is_whole())
    }

    fn play(
        &self,
        project: &Project,
        watched: Option<Watched>,
        mut device: Option<&mut (dyn Device + 'static)>,
        show: fn(&Value) -> String,
        mut keep: Option<Keep<'_>>,
        is_all_kept: &Cell<bool>,
    ) -> Result<bool, String> {
        let record = self.record.as_deref();
        let mut record = record.map(|to| Record::of(project, to)).transpose()?;
        let mut teller = Teller {
            out: Some(io::stdout().lock()),
            json: self.json,
            quiet: self.quiet,
            // A version to come can have other files than this one.
            many: project.files().count() > 1 || !self.others.is_empty(),
            records: record.is_some(),
            ticks: 0,
            lateness: Lateness::default(),
            pictures: Pictures::default(),
        };
        let mut is_whole = true;
        let mut hear = |of: Told| {
            is_whole &= match &of {
                Told::Findings(findings) => !findings.iter().any(|of| of.error),
                Told::Stops(_) => false,
                _ => true,
            };
            let record = record.as_mut().map(|record| record.hear(&of));
            teller.tell(&of);
            if let Some(lost) = record.transpose()?.flatten() {
                teller.tell(&lost);
            }
            Ok(())
        };
        let (send, changes) = channel();
        let mut performance = Performance {
            size: self.size,
            keeps_up: true,
            ticks: self.ticks,
            lines: &incoming(send.clone()),
            writes: true,
            confirm: self.confirm,
            changes: Some(&changes),
        };
        if let Some(watched) = watched {
            watched.tells(send, self.confirm);
        }
        match &self.follow {
            None => perform(project, &performance, device, show, keep, &mut hear)?,
            Some(leader) => loop {
                let waits = |why: Option<&str>| {
                    let told = why.map_or(Ok(()), |why| {
                        let state = State::Gone(why.to_string());
                        let name = leader.address().to_string();
                        hear(Told::Device { name, state })
                    });
                    for line in performance.lines.try_iter() {
                        let line = line.unwrap_or_else(|line| line);
                        if line.trim() == END {
                            return false;
                        }
                        let reason = "no show is there yet that could take it".to_string();
                        let _ = hear(Told::Refused { line, reason });
                    }
                    told.is_ok()
                };
                let Some((project, size)) = leader.waits(project, waits)? else {
                    break;
                };
                performance.size = size;
                let device = device.as_deref_mut();
                let keep = keep.as_mut().map(|keep| &mut **keep as Keep<'_>);
                let performed = perform(&project, &performance, device, show, keep, &mut hear);
                // The next show of the leader is another one, or this one from its beginning.
                if !project.has_lost_the_leader() {
                    performed?;
                    break;
                }
                if let Err(why) = performed {
                    aside(&format!("{why}\n"));
                }
            },
        }
        // What was told in between may be hours ago.
        let record = record.filter(Record::is_over);
        let record = record.map(|record| record.to().display().to_string());
        let ticks = teller.out.is_none().then(|| "standard output".to_string());
        let pictures = self.pictures.as_ref().filter(|_| !is_all_kept.get());
        let pictures = pictures.map(|folder| folder.display().to_string());
        let lacks: Vec<String> = [record, ticks, pictures].into_iter().flatten().collect();
        match lacks.is_empty() {
            true => Ok(is_whole),
            false => Err(format!("not everything is in {}", lacks.join(", "))),
        }
    }

    /// The program with the files that hold its modules.
    fn project(&self) -> Result<Project, String> {
        let root = if self.program == "-" {
            let mut text = String::new();
            io::stdin()
                .read_to_string(&mut text)
                .map_err(|e| format!("standard input: {e}"))?;
            Root::Text(File {
                name: self.program.clone(),
                text,
            })
        } else {
            Root::Path(PathBuf::from(&self.program))
        };
        gathered(root, &self.others, None, Some(Path::new("")))
    }
}

/// Says it on standard error. Where nobody reads that any more, nobody is told, and the program goes on; `eprint!` would
/// end it.
pub fn aside(text: &str) {
    let _ = io::stderr().write_all(text.as_bytes());
}

/// Tells a performance as it goes on. As text, the ticks go to standard output, and what is told of the lines and the
/// versions that come in and of late ticks to standard error, where it is not lost among them.
struct Teller<W> {
    /// Standard output, as long as it takes something.
    out: Option<W>,
    json: bool,
    /// Whether it leaves out the ticks.
    quiet: bool,
    /// Whether a place needs the name of its file.
    many: bool,
    /// Whether the performance is recorded.
    records: bool,
    /// The number of the last tick, counted from 1.
    ticks: usize,
    lateness: Lateness,
    pictures: Pictures,
}

impl<W: Write> Teller<W> {
    fn tell(&mut self, of: &Told) {
        self.says_all(of);
        if let Told::Tick { number, .. } = of {
            self.ticks = *number;
        }
    }

    fn says_all(&mut self, of: &Told) {
        let mut is_worth_it = !self.quiet;
        // What there is to say of a tick beside its line.
        let mut of_the_tick = String::new();
        if let Told::Tick {
            number,
            shown,
            late,
        } = of
        {
            if let Some(late) = late.filter(|_| self.lateness.is_told(*number)) {
                let late = late.as_millis();
                of_the_tick += &format!("late     tick {number} by {late} ms\n");
            }
            of_the_tick += &self.pictures.changes(*number, shown).unwrap_or_default();
            is_worth_it |= !of_the_tick.is_empty();
        }
        if self.json && self.out.is_some() {
            let is_a_tick = matches!(of, Told::Tick { .. });
            let is_nothing = matches!(of, Told::Begins) || is_a_tick && !is_worth_it;
            if is_nothing || self.prints(&format!("{}\n", of.json())) {
                return;
            }
        }
        aside(&of_the_tick);
        match of {
            Told::Tick { number, shown, .. } => {
                if !self.quiet {
                    self.prints(&tick(*number, shown));
                }
            }
            Told::Findings(findings) => self.says(&listed(findings, self.many)),
            Told::Stops(reason) => {
                self.says(&format!("stops    {}\n", with_its_place(reason, self.many)));
            }
            _ => aside(&self.beside(of)),
        }
    }

    /// What is told of it beside the ticks.
    fn beside(&self, of: &Told) -> String {
        match of {
            Told::Found { stored, file, line } => {
                let missing = match self.records && line.is_none() {
                    true => "; the recording does not have it",
                    false => "",
                };
                format!("found    {stored} in {file}{missing}\n")
            }
            Told::Resumed { island } => {
                let missing = match self.records {
                    true => "; the recording does not have its state",
                    false => "",
                };
                format!("resumed  {island} goes on where it was{missing}\n")
            }
            Told::Left { stored, file } => {
                format!("left     {stored} in {file}: no Stored of the program reads it\n")
            }
            Told::Device { name, state } => match state {
                State::Open(how) => format!("open     {name}: {how}\n"),
                State::Gone(reason) => format!("gone     {name}: {reason}\n"),
                State::Closed => format!("closed   {name}\n"),
            },
            Told::Behind(of) => {
                let mut says = format!("behind   {}\n", of.says());
                if let Some((At { word, file, line }, time)) = &of.dearest {
                    let word = word.as_deref().unwrap_or("what stands");
                    let file = match self.many {
                        true => format!("{file} "),
                        false => String::new(),
                    };
                    let time = in_ms(*time);
                    says +=
                        &format!("         {word} in {file}line {line} takes longest: {time} ms\n");
                }
                says
            }
            Told::KeepsUp { island } => format!("again    {island} keeps up\n"),
            Told::Missed {
                device,
                message,
                reason,
            } => format!("missed   {device} {message}: {reason}\n"),
            Told::Lost {
                name,
                after,
                reason,
            } => format!("lost     {name} behind tick {after}: {reason}\n"),
            Told::Dropped {
                expression,
                file,
                line,
            } => {
                let file = match self.many {
                    true => format!("{file} "),
                    false => String::new(),
                };
                format!("dropped  {file}line {line}: {expression}\n")
            }
            Told::Refused { line, reason } => format!("refused  {line}: {reason}\n"),
            Told::Swapped { from, findings, .. } => {
                format!(
                    "swapped  from tick {from} on\n{}",
                    listed(findings, self.many)
                )
            }
            Told::Kept { reason, findings } => {
                let way = match reason.says == LOSS {
                    true => format!("; the line {CONFIRM} takes it all the same"),
                    false => String::new(),
                };
                let reason = with_its_place(reason, self.many);
                format!("kept     {reason}{way}\n{}", listed(findings, self.many))
            }
            Told::Begins
            | Told::Took { .. }
            | Told::Heard { .. }
            | Told::Lasted { .. }
            | Told::Moved { .. }
            | Told::PutOut { .. }
            | Told::Tick { .. }
            | Told::Findings(_)
            | Told::Stops(_) => String::new(),
        }
    }

    /// Says it on standard output, and where that takes nothing any more on standard error.
    fn says(&mut self, text: &str) {
        if !self.prints(text) {
            aside(text);
        }
    }

    /// Whether standard output has taken it. Where it takes nothing any more, as its disk is full or nobody reads it,
    /// this says so once, and the ticks go nowhere from then on.
    fn prints(&mut self, text: &str) -> bool {
        let Some(out) = &mut self.out else {
            return false;
        };
        let written = out.write_all(text.as_bytes()).and_then(|()| out.flush());
        let Err(problem) = written else {
            return true;
        };
        self.out = None;
        aside(&self.beside(&Told::Lost {
            name: "standard output".to_string(),
            after: self.ticks,
            reason: problem.to_string(),
        }));
        false
    }
}

/// The lines on standard input, as they come; of one that is no text what can be shown of it. One that
/// confirms a loss goes to the changes.
fn incoming(changes: Sender<Changed>) -> Receiver<Result<String, String>> {
    // Whoever sends more than the run takes in has to wait.
    let (send, lines) = sync_channel(10_000);
    std::thread::spawn(move || {
        for line in io::stdin().lock().split(b'\n') {
            // Nothing more comes in where it cannot be read.
            let Ok(mut line) = line else { break };
            line.pop_if(|end| *end == b'\r');
            let line = String::from_utf8(line);
            let line = line.map_err(|e| String::from_utf8_lossy(e.as_bytes()).into_owned());
            let is = |other: &str| line.as_ref().is_ok_and(|line| line.trim() == other);
            let goes_on = if is(CONFIRM) {
                changes.send(Changed::Confirm(Instant::now())).is_ok()
            } else {
                is("") || send.send(line).is_ok()
            };
            if !goes_on {
                break;
            }
        }
    });
    lines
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

/// From when on ticks have no picture where one was asked for, and why: once, and again where it is another reason.
#[derive(Default)]
struct Pictures {
    why_none: Option<String>,
}

impl Pictures {
    /// The line that says why this tick has none, unless the one before it had none for the same reason, or that there
    /// is one again.
    fn changes(&mut self, number: usize, of: &Shown) -> Option<String> {
        if self.why_none == of.no_picture {
            return None;
        }
        self.why_none.clone_from(&of.no_picture);
        Some(match &self.why_none {
            Some(why) => format!("picture  none from tick {number} on: {why}\n"),
            None => format!("picture  again from tick {number} on\n"),
        })
    }
}

#[test]
fn a_reason_for_no_picture_is_told_once() {
    let shown = |why: Option<&str>| Shown {
        value: None,
        effects: Vec::new(),
        picture: None,
        no_picture: why.map(str::to_string),
        is_dark: false,
        given: None,
    };
    let mut pictures = Pictures::default();
    let ticks = [None, Some("a"), Some("a"), Some("b"), None, None, Some("b")];
    let said = (1..)
        .zip(ticks)
        .map(|(k, why)| pictures.changes(k, &shown(why)));
    let is_told: Vec<bool> = said.map(|of| of.is_some()).collect();
    assert_eq!(is_told, [false, true, false, true, true, false, true]);
}

/// The answer as text: one line for each finding and for each thing that is unfinished, then one for the value and the
/// effects of each tick or one for the stop. A finding names its file where the program has several. A tick with a
/// picture shows where that is and not its texels, also before a stop, as the picture is there.
fn lines(answer: &Answer, many: bool) -> String {
    let mut out = listed(&answer.findings, many);
    for Gap { file, line, lacks } in &answer.unfinished {
        let file = if many {
            format!("{file} ")
        } else {
            String::new()
        };
        out += &format!("unfinished  {file}line {line}: {lacks}\n");
    }
    let unlisted = answer.unlisted.iter();
    out.extend(unlisted.map(|why| format!("unfinished  not listed: {why}\n")));
    let mut pictures = Pictures::default();
    for (k, of) in answer.ticks.iter().enumerate() {
        out += &pictures.changes(k + 1, of).unwrap_or_default();
        if answer.stops.is_none() || of.picture.is_some() {
            out += &tick(k + 1, of);
        }
    }
    if let Some(reason) = &answer.stops {
        out += &format!("stops    {}", with_its_place(reason, many));
        if !answer.ticks.is_empty() {
            out += &format!(", after tick {}", answer.ticks.len());
        }
        out += "\n";
    }
    out
}

/// The reason as text, with the word and the line that give it, as in `unknown name: hel, line 2`.
fn with_its_place(of: &Reason, many: bool) -> String {
    let Some(At { word, file, line }) = &of.at else {
        return of.says.clone();
    };
    let word = word.as_ref().map(|word| format!(": {word}"));
    let file = match many {
        true => format!("{file} "),
        false => String::new(),
    };
    format!("{}{}, {file}line {line}", of.says, word.unwrap_or_default())
}

fn listed(findings: &[Placed], many: bool) -> String {
    findings.iter().map(|of| finding(of, many)).collect()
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

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicUsize, Ordering};

    use super::{Call, Engine};
    use crate::command::{Opened, Opens};
    use crate::kernel::{Device, Given, Kernel, Outside, Refusal};
    use crate::mode::Mode;
    use crate::together::{Follower, PORT};

    /// How often [`Refuses`] was asked.
    static ASKED: AtomicUsize = AtomicUsize::new(0);

    /// A device that computes nothing.
    struct Refuses;

    impl Device for Refuses {
        fn texels(&mut self, _: &Kernel, _: &[u32], _: Outside<'_>) -> Result<Given, Refusal> {
            ASKED.fetch_add(1, Ordering::Relaxed);
            Err(Refusal::TooLarge)
        }
    }

    /// The calls of `run` and `play` with a program that is a raster, and the new folder where all of it
    /// lies; the folders for their pictures are not there yet.
    fn calls(name: &str) -> (PathBuf, [Call; 2]) {
        let folder = format!("fugator-{}-line-{name}", std::process::id());
        let folder = std::env::temp_dir().join(folder);
        std::fs::create_dir(&folder).unwrap();
        let program = folder.join("a.fuga");
        std::fs::write(&program, "(generate (rel 1.0) (fn [p] p.uv.x))").unwrap();
        let calls = ["run", "play"].map(|command| {
            let pictures = folder.join(command).display().to_string();
            let args = [command, "--ticks", "1", "--size", "4x2"];
            let args = args.map(str::to_string).into_iter();
            let args = args.chain([
                "--pictures".to_string(),
                pictures,
                program.display().to_string(),
            ]);
            Call::of(&args.collect::<Vec<String>>()).unwrap()
        });
        (folder, calls)
    }

    /// The engine with this device.
    fn on(device: Option<Opens>) -> Engine {
        Engine {
            name: "fugator",
            device,
            media: None,
        }
    }

    #[test]
    fn a_program_plays_in_a_mode() {
        let call = |line: &str| {
            let args: Vec<String> = line.split(' ').map(str::to_string).collect();
            Call::of(&args)
        };
        assert_eq!(call("play a.fuga").unwrap().mode, Mode::Develop);
        for (word, mode) in Mode::WORDS {
            let line = format!("play --mode {word} a.fuga");
            assert_eq!(call(&line).unwrap().mode, mode);
        }
        for line in [
            "play --mode a.fuga",
            "play a.fuga --mode",
            "run --mode show a.fuga",
        ] {
            assert!(call(line).is_err(), "{line}");
        }
    }

    #[test]
    fn one_leads_or_follows() {
        let call = |line: &str| {
            let args: Vec<String> = line.split(' ').map(str::to_string).collect();
            Call::of(&args)
        };
        assert_eq!(call("play a.fuga").unwrap().lead, None);
        assert_eq!(call("play a.fuga --lead").unwrap().lead, Some(PORT));
        assert_eq!(call("play a.fuga --lead --port 80").unwrap().lead, Some(80));
        for (line, folder) in [
            ("play --follow saal --quiet", "."),
            ("play bilder --follow saal", "bilder"),
        ] {
            let call = call(line).unwrap();
            assert_eq!(call.follow, Some(Follower::of("saal")));
            assert_eq!(call.program, folder);
        }
        for line in [
            "run a.fuga --lead",
            "run a.fuga --follow saal",
            "play a.fuga --port 80",
            "play a.fuga --lead --port x",
            "play --follow",
            "play --follow saal --lead",
            "play --follow saal --mode show",
            "play --follow saal --size 4x2",
            "play --follow saal --confirm",
            "play --follow saal --record r",
            "play --follow saal a b",
        ] {
            assert!(call(line).is_err(), "{line}");
        }
    }

    /// Both leave a raster to the device that was opened, and compute it themselves only without one
    /// (GPU-09).
    #[test]
    fn a_command_asks_its_device() {
        let (folder, calls) = calls("asks");
        for (k, call) in calls.iter().enumerate() {
            let refused = call.answered(on(Some(|| Ok(Box::new(Refuses) as Opened))));
            assert_eq!(refused, Ok(false));
            assert_eq!(ASKED.load(Ordering::Relaxed), k + 1);
            let pictures = call.pictures.as_ref().unwrap();
            assert_eq!(pictures.read_dir().unwrap().count(), 0);
            assert_eq!(call.answered(on(None)), Ok(true));
            assert_eq!(ASKED.load(Ordering::Relaxed), k + 1);
            assert_eq!(pictures.read_dir().unwrap().count(), 1);
        }
        std::fs::remove_dir_all(folder).unwrap();
    }

    /// Where no device opens, a command says why and does nothing.
    #[test]
    fn a_command_without_its_device_does_nothing() {
        let (folder, calls) = calls("without");
        for call in calls {
            let answer = call.answered(on(Some(|| Err("no such device".to_string()))));
            assert_eq!(answer, Err("no such device".to_string()));
            assert!(!call.pictures.unwrap().exists());
        }
        std::fs::remove_dir_all(folder).unwrap();
    }
}
