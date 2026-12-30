//! The commands of the engine over MCP, the Model Context Protocol (ADR-0120 sentence 4), so that a
//! language model can run a program, look at its picture and play it.
//!
//! A client writes one message in each line and gets one line for each request. As the server of the
//! specification does (`model/mcp_server.py`), it speaks revision 2026-07-28 of the protocol, in which
//! every request stands alone, and still answers the handshake `initialize` of older clients. Requests
//! are answered one after the other; beside them one program can play.
//!
//! A [`Server`] computes in its own process, and an [`Apart`] in others that it ends when they take too
//! long.

mod apart;
mod performing;
mod request;

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use crate::command::{Opens, Rehearsal, Taken, computes, in_short, rehearse};
use crate::files::{Record, Root, files_of, gathered};
use crate::json::Json;
use crate::media::Media;
use crate::picture::Picture;
use crate::project::{File, Project};
use crate::sight::{By, Question, beside};
use crate::{Size, Value};
use performing::Performing;
use request::{Given, Request};

pub use apart::Apart;

/// The most ticks that one call computes, and how long it takes to begin with another one.
const TICKS: usize = 600;
const LIMIT: Duration = Duration::from_secs(20);
/// The most pictures in one answer, the most texels of one, and the most characters of a value.
const PICTURES: usize = 8;
const TEXELS: u64 = 2048 * 2048;
const CHARACTERS: usize = 4000;

const ABOUT: &str = "The engine of Fugator, which computes programs in the language Fuga. Do not \
guess what a program gives: run it and look at the picture. \"stops\" is no error of the program: \
there the engine lacks a part of the language, or the time was over. \"where\" says at which word and \
line, if it is one place; a word that the language does not have is most likely misspelled. A picture is \
a raster of Float with two axes, in greys. What a finding means, the server of the specification says \
(model/mcp_server.py).";

/// What a server with a device says beside it.
const ON_THE_GPU: &str = " This server computes rasters and pools on the GPU, and never on the CPU in \
its place. So \"stops\" can also mean that only the GPU does not compute this, such as a body without a \
kernel or a raster that is too large for it: the server of the program fugator computes on the CPU.";

/// A tool: its name, whether it leaves everything as it was, what it says, and what it takes.
struct Tool {
    name: &'static str,
    reads_only: bool,
    says: &'static str,
    takes: &'static [&'static str],
}

const TOOLS: [Tool; 7] = [
    Tool {
        name: "run",
        reads_only: true,
        says: "Checks a program and, if it has no error, computes it as fast as it goes. What happens \
               outside, the lines ;; @ of the program say, such as ;; @ 12 speed 1.5 for tick 12 of \
               the island show, which has 120 in a second. Gives \"findings\", \"unfinished\" where the \
               program has holes (_) or a match lacks cases, with the type that the place of each hole \
               expects, and \"ticks\" with the value and the effects of each tick, _ where one hangs on a \
               hole, and pictures. An entry with \"times\" stands for so many \
               ticks one after the other whose entries read the same; where a value is cut short with …, \
               as that of a large raster is, what is left out can differ.",
        takes: &["program", "file", "others", "size", "ticks", "pictures"],
    },
    Tool {
        name: "play",
        reads_only: false,
        says: "Lets a program run on in time, 60 ticks in a second or as many as :rate says at the \
               first output it writes to, until stop ends it. What happens \
               outside comes in with send. It reads its files, from the folder in which the program lies, \
               and writes none. One program plays at a time.",
        takes: &["program", "file", "others", "size", "record"],
    },
    Tool {
        name: "swap",
        reads_only: false,
        says: "Lets the program that plays go on as another version of itself, without a stop: what the \
               new one has a place for, such as the value of a name with prev, goes on. Gives \
               \"swapped\" with the number of its first tick, or \"kept\" with the reason why the old \
               one plays on: an error, something that would get lost, or a part that the engine lacks.",
        takes: &["program", "file", "others", "confirm"],
    },
    Tool {
        name: "send",
        reads_only: false,
        says: "Sends lines to the program that plays, each a Control with its value, such as speed \
               1.5, a trigger, a cue, the next one of a list such as (Go main) or this one such as \
               (Go main :cue 3), a key such as Desk (key :space), or (Panic), which makes the \
               picture black and the sound silent, or brings both back. In a program of several \
               modules a value calls what one of them defines by its name, as in speed \
               (technik/half); the Control itself stands without one. Gives which it took, with the tick \"at\" of show, 120 in a second, and \
               \"after\", the number of the tick before it as look counts them; and \
               which it refused, with the reason.",
        takes: &["lines"],
    },
    Tool {
        name: "look",
        reads_only: true,
        says: "What the program that plays gives now: the number, the value, the effects and the \
               picture of its last tick, and by how many milliseconds it was late, if it was.",
        takes: &[],
    },
    Tool {
        name: "nodes",
        reads_only: true,
        says: "What the expressions of the program that plays give and what they cost, to find out where \
               its time goes: the program of play, or without one, or with window, the show that runs in the \
               window of Fugator on this computer, which one can only read. Gives \"tick\" with what a tick of \
               main takes and may take, and \"nodes\", one for each expression: \"file\" and \"line\", its value \
               in short under \"gives\", in how many \"places\" it runs, and per tick of main how long it takes \
               itself, with what it calls but without what stands in it, on the processor (cpu_ms), on the \
               graphics card (gpu_ms) and waiting for that (waits_ms), \"percent\" of the time that a tick may \
               take, whole_cpu_ms and whole_gpu_ms with all that stands in it, the \"bytes\" that it hands on, and \
               those that go to the graphics card and back. A time is a mean over the last second or so. Where \
               many expressions are computed at once, how the time is divided among them is an estimate, and \
               \"estimate\" or \"whole_estimate\" says so. cpu_beside_ms of the tick is in no expression. The program \
               measures only for some seconds after a call.",
        takes: &["window", "by", "most", "line"],
    },
    Tool {
        name: "stop",
        reads_only: false,
        says: "Ends the program that plays, and gives its last tick as look does.",
        takes: &[],
    },
];

/// What a tool can take, with the schema of each.
fn schema(name: &str) -> Json {
    let text = |says: &str| Json::object([("type", "string".into()), ("description", says.into())]);
    let list = |of: &str, says: &str| {
        Json::object([
            ("type", "array".into()),
            ("items", Json::object([("type", of.into())])),
            ("description", says.into()),
        ])
    };
    match name {
        "program" => text("The text of the program. Either this or file."),
        "file" => text("The file of the program, in the folder that the server was started with."),
        "others" => list(
            "string",
            "Files with modules that the program uses, or folders of such files, there too.",
        ),
        "size" => text("How large the picture of the program is, as in 640x360."),
        "ticks" => Json::object([
            ("type", "integer".into()),
            ("minimum", Json::Int(1)),
            ("maximum", Json::Int(TICKS as i64)),
            ("default", Json::Int(4)),
            ("description", "How many ticks to compute.".into()),
        ]),
        "pictures" => list(
            "integer",
            "The numbers of the ticks whose picture to give, counted from 1, at most eight. Without \
             them the picture of the last tick.",
        ),
        "confirm" => Json::object([
            ("type", "boolean".into()),
            ("default", Json::Bool(false)),
            (
                "description",
                "Whether what the program holds may get lost where the new one has no place for it. \
                 Whoever plays the program decides that."
                    .into(),
            ),
        ]),
        "window" => Json::object([
            ("type", "boolean".into()),
            ("default", Json::Bool(false)),
            (
                "description",
                "Whether to look at the show in the window, also where a program of play runs.".into(),
            ),
        ]),
        "by" => Json::object([
            ("type", "string".into()),
            ("enum", Json::list(By::NAMES, Json::from)),
            ("default", By::default().name().into()),
            (
                "description",
                "Which expressions come first: those that take longest themselves, those that take longest with \
                 all that stands in them, those with the most bytes, or as they stand in the text."
                    .into(),
            ),
        ]),
        "most" => Json::object([
            ("type", "integer".into()),
            ("minimum", Json::Int(1)),
            ("maximum", Json::Int(Question::MOST as i64)),
            ("default", Json::Int(Question::default().most as i64)),
            ("description", "How many expressions to give at most.".into()),
        ]),
        "line" => Json::object([
            ("type", "integer".into()),
            ("minimum", Json::Int(1)),
            (
                "description",
                "Only the expressions that begin in this line of a file.".into(),
            ),
        ]),
        "record" => text(
            "A new file *.fuga in that folder, for the program and what came in: run computes it \
             again. In a folder that others names, a later call takes it for a module.",
        ),
        _ => list("string", "The lines, in their order."),
    }
}

/// The server, which knows what plays. It computes everything itself, so that a program can take all its
/// time and all memory; [`Apart`] keeps it from that.
#[derive(Debug)]
pub struct Server {
    /// The name it gives itself.
    name: &'static str,
    /// The folder whose files the tools can name; without one they can name none.
    folder: Option<PathBuf>,
    /// After how long a `run` begins no further tick.
    limit: Duration,
    /// Where the rasters and pools of the programs compute; without it on the CPU.
    device: Option<Opens>,
    /// What reads their pictures, films, sounds and fonts.
    media: Option<Arc<dyn Media>>,
    performing: Option<Performing>,
    /// Where the windows of this computer write down how to see what they show.
    windows: Option<PathBuf>,
}

impl Default for Server {
    fn default() -> Server {
        Server {
            name: "fugator",
            folder: None,
            limit: LIMIT,
            device: None,
            media: None,
            performing: None,
            windows: None,
        }
    }
}

impl Server {
    /// It is the server of the program with this name.
    pub fn named(self, name: &'static str) -> Server {
        Server { name, ..self }
    }

    /// Its tools can name the files of this folder.
    pub fn within(self, folder: &Path) -> std::io::Result<Server> {
        let folder = Some(folder.canonicalize()?);
        Ok(Server { folder, ..self })
    }

    /// Its `run` begins no further tick after this time.
    pub fn limited(self, limit: Duration) -> Server {
        Server { limit, ..self }
    }

    /// The rasters and pools of its programs compute on this device, which each of them opens anew.
    pub fn on(self, device: Option<Opens>) -> Server {
        Server { device, ..self }
    }

    /// This reads the pictures, films, sounds and fonts of its programs, and plays their sound.
    pub fn reading(self, media: Option<Arc<dyn Media>>) -> Server {
        Server { media, ..self }
    }

    /// It can see the shows of the windows that write down in this folder how to do so ([`beside`]).
    pub fn beside(self, windows: Option<PathBuf>) -> Server {
        Server { windows, ..self }
    }

    /// The answer to one line of the client, if it gets one: a notification does not.
    pub fn answer(&mut self, line: &str) -> Option<String> {
        match Request::read(line) {
            Ok(request) => Some(self.answered(&request)),
            Err(answer) => answer,
        }
    }

    fn answered(&mut self, request: &Request) -> String {
        let tool = TOOLS.iter().find(|tool| Some(tool.name) == request.tool());
        let Some(tool) = tool else {
            return request.answered(self, || Json::list(&TOOLS, Tool::json));
        };
        let given = &request.arguments;
        let result = tool.check(given).and_then(|()| self.done(tool.name, given));
        request.given(self, result)
    }

    /// What it tells a client before the first call.
    fn about(&self) -> String {
        match self.device {
            Some(_) => format!("{ABOUT}{ON_THE_GPU}"),
            None => ABOUT.to_string(),
        }
    }

    fn done(&mut self, tool: &str, given: &Json) -> Result<Given, String> {
        match tool {
            "run" => self.run(given),
            "play" => {
                if self.performing.as_ref().is_some_and(Performing::goes_on) {
                    return Err("a program plays already: stop it first".to_string());
                }
                let project = self.project(given)?.performing();
                let record = given.get("record").and_then(Json::text);
                let record = record.map(|name| self.new_file(name)).transpose()?;
                let record = record.map(|to| Record::of(&project, &to)).transpose()?;
                let device = self.device.map(|opens| opens()).transpose()?;
                let performing = Performing::begin(project, size(given)?, device, record);
                Ok(self.performing.insert(performing).begun())
            }
            "swap" => {
                let project = self.project(given)?.performing();
                let confirm = given.get("confirm") == Some(&Json::Bool(true));
                self.playing()?.swapped(project, confirm)
            }
            "send" => {
                let lines = given.get("lines").and_then(Json::items).unwrap_or_default();
                let lines = lines.iter().filter_map(Json::text).map(str::to_string);
                self.playing()?.sent(lines.collect())
            }
            "look" => Ok(self.playing()?.looked_at()),
            "nodes" => {
                let question = Question::read(given)?;
                let wants_the_window = given.get("window") == Some(&Json::Bool(true));
                let performing = self.performing.as_ref().filter(|_| !wants_the_window);
                if let Some(performing) = performing.filter(|of| of.goes_on()) {
                    return performing.asked(&question);
                }
                let windows = self.windows.as_ref();
                let windows = windows.ok_or("no program plays: begin with play")?;
                let data = beside::asks(windows, &question)?;
                Ok(Given {
                    data,
                    pictures: Vec::new(),
                })
            }
            _ => {
                let performing = self.playing()?;
                performing.stop();
                let given = performing.looked_at();
                self.performing = None;
                Ok(given)
            }
        }
    }

    fn playing(&mut self) -> Result<&mut Performing, String> {
        let playing = self.performing.as_mut();
        playing.ok_or_else(|| "no program plays: begin with play".to_string())
    }

    fn run(&self, given: &Json) -> Result<Given, String> {
        let project = self.project(given)?;
        let ticks = given.get("ticks").and_then(Json::int);
        let rehearsal = Rehearsal {
            ticks: ticks.map_or(4, |n| n as usize),
            size: size(given)?,
            limit: Some(self.limit),
        };
        let wanted = given.get("pictures").and_then(Json::items);
        let wanted: Option<Vec<i64>> = wanted.map(|of| of.iter().filter_map(Json::int).collect());
        // Those that are wanted, or the last one.
        let mut kept: Vec<(usize, Picture)> = Vec::new();
        let mut keep = |number: usize, picture: Taken| {
            match &wanted {
                Some(wanted) if !wanted.contains(&(number as i64)) => return Ok(None),
                Some(_) => {}
                None => kept.clear(),
            }
            kept.push((number, picture.seen()));
            Ok(None)
        };
        let mut device = self.device.map(|opens| opens()).transpose()?;
        let device = computes(&mut device);
        let mut answer = rehearse(&project, rehearsal, device, in_brief, Some(&mut keep))?;
        for (number, tick) in (1..).zip(&mut answer.ticks) {
            match &wanted {
                Some(wanted) if wanted.contains(&number) => {}
                Some(_) => tick.no_picture = None,
                None => tick.hide_no_raster(),
            }
        }
        let mut pictures = Vec::new();
        for (number, picture) in &kept {
            answer.ticks[number - 1].picture = Some(named(&mut pictures, picture));
        }
        Ok(Given {
            data: answer.in_brief(),
            pictures,
        })
    }

    /// The program that a call names, with its modules.
    fn project(&self, given: &Json) -> Result<Project, String> {
        let text = |name: &str| given.get(name).and_then(Json::text);
        let root = match (text("program"), text("file")) {
            (Some(text), None) => Root::Text(File {
                name: "program".to_string(),
                text: text.to_string(),
            }),
            (None, Some(name)) => Root::Path(self.inside(Path::new(name))?),
            _ => return Err("it takes either \"program\" or \"file\"".to_string()),
        };
        let others = given
            .get("others")
            .and_then(Json::items)
            .unwrap_or_default();
        let others = others.iter().filter_map(Json::text).map(PathBuf::from);
        let inside = |paths: Vec<PathBuf>| {
            let paths = paths.iter().map(|path| self.inside(path));
            paths.collect::<Result<Vec<PathBuf>, String>>()
        };
        // A link in a folder can lead out of it.
        let record = self.performing.as_ref().and_then(Performing::record);
        let others = inside(files_of(&inside(others.collect())?, record)?)?;
        let project = gathered(root, &others, record, self.folder.as_deref())?;
        Ok(project.confined().with_media(self.media.clone()))
    }

    /// The path of what lies in the folder under this name.
    fn inside(&self, name: &Path) -> Result<PathBuf, String> {
        let folder = self.folder.as_ref();
        let folder =
            folder.ok_or("the server was started without a folder, so it reads no file")?;
        let path = folder.join(name).canonicalize();
        // Whether there is one elsewhere is not for the client to know.
        let path = path.ok().filter(|path| path.starts_with(folder));
        path.ok_or_else(|| {
            let name = name.strip_prefix(folder).unwrap_or(name).display();
            format!("{name}: there is none in the folder of the server")
        })
    }

    /// The path of a new file with this name in the folder.
    fn new_file(&self, name: &str) -> Result<PathBuf, String> {
        let path = Path::new(name);
        let wrong =
            || format!("{name}: a recording is a new file *.fuga in the folder of the server");
        let own = path.file_name().filter(|_| name.ends_with(".fuga"));
        let own = own.ok_or_else(wrong)?;
        let parent = path.parent().ok_or_else(wrong)?;
        Ok(self.inside(parent)?.join(own))
    }
}

impl Tool {
    fn json(&self) -> Json {
        let takes = self.takes.iter().map(|&name| (name, schema(name)));
        let needs = self.takes.iter().filter(|&&name| name == "lines");
        Json::object([
            ("name", self.name.into()),
            ("description", self.says.into()),
            (
                "annotations",
                Json::object([
                    ("readOnlyHint", Json::Bool(self.reads_only)),
                    ("openWorldHint", Json::Bool(false)),
                ]),
            ),
            (
                "inputSchema",
                Json::object([
                    ("type", "object".into()),
                    ("properties", Json::object(takes)),
                    ("required", Json::list(needs, |&name| name.into())),
                    ("additionalProperties", Json::Bool(false)),
                ]),
            ),
        ])
    }

    /// Whether the arguments are what the tool takes; the error says what is wrong with them.
    fn check(&self, given: &Json) -> Result<(), String> {
        let Json::Object(entries) = given else {
            return Err("the arguments are an object".to_string());
        };
        for (name, value) in entries {
            if !self.takes.contains(&name.as_str()) {
                return Err(format!("{} does not take \"{name}\"", self.name));
            }
            let is_list_of = |is_one: fn(&Json) -> bool| {
                value.items().is_some_and(|items| items.iter().all(is_one))
            };
            let is_right = match name.as_str() {
                "ticks" => value.int().is_some_and(|n| (1..=TICKS as i64).contains(&n)),
                "pictures" => {
                    is_list_of(|of| of.int().is_some())
                        && value.items().is_some_and(|of| of.len() <= PICTURES)
                }
                "others" | "lines" => is_list_of(|of| of.text().is_some()),
                "confirm" | "window" => matches!(value, Json::Bool(_)),
                // What they can be, the question says itself.
                "by" | "most" | "line" => true,
                _ => value.text().is_some(),
            };
            if !is_right {
                let wanted = match name.as_str() {
                    "ticks" => &format!("a number from 1 to {TICKS}, as one call computes no more"),
                    "pictures" => &format!("a list of at most {PICTURES} numbers of ticks"),
                    "others" => "a list of names",
                    "lines" => "a list of lines",
                    "confirm" | "window" => "true or false",
                    _ => "a text",
                };
                return Err(format!("\"{name}\" is {wanted}"));
            }
        }
        match self.takes.contains(&"lines") && given.get("lines").is_none() {
            true => Err("it takes \"lines\"".to_string()),
            false => Ok(()),
        }
    }
}

/// The size of the picture that a call names.
fn size(given: &Json) -> Result<Size, String> {
    let Some(text) = given.get("size").and_then(Json::text) else {
        return Ok(Size::Unknown);
    };
    match Size::read(text) {
        Some(Size::Of(width, height)) if is_small(width, height) => Ok(Size::Of(width, height)),
        _ => Err(format!(
            "size is one such as 640x360, of up to {TEXELS} texels, not {text}"
        )),
    }
}

/// Puts a picture behind the data, and gives what they call it.
fn named(pictures: &mut Vec<Vec<u8>>, picture: &Picture) -> String {
    let (width, height) = picture.size();
    if !is_small(width, height) {
        return format!("none, for {width}x{height} are more than {TEXELS} texels");
    }
    pictures.push(picture.png());
    format!("image {}", pictures.len())
}

fn is_small(width: u32, height: u32) -> bool {
    u64::from(width) * u64::from(height) <= TEXELS
}

/// A value as text, and of a long one only how it begins.
fn in_brief(value: &Value) -> String {
    let mut text = in_short(value);
    if let Some((end, _)) = text.char_indices().nth(CHARACTERS) {
        text.truncate(end);
        text.push('…');
    }
    text
}
