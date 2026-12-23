//! The commands of the engine over MCP, the Model Context Protocol (ADR-0120 sentence 4), so that a
//! language model can run a program, look at its picture and play it.
//!
//! A client writes one message in each line and gets one line for each request. As the server of the
//! specification does (`model/mcp_server.py`), it speaks revision 2026-07-28 of the protocol, in which
//! every request stands alone, and still answers the handshake `initialize` of older clients. Requests
//! are answered one after the other; beside them one program can play.

mod performing;

use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::Size;
use crate::command::{Rehearsal, in_short, rehearse};
use crate::files::{Record, Root, files_of, gathered, told};
use crate::json::Json;
use crate::picture::Picture;
use crate::project::{File, Project};
use performing::Performing;

/// The revision it speaks, and those it answers after `initialize`.
const NOW: &str = "2026-07-28";
const BEFORE: [&str; 2] = ["2025-11-25", "2025-06-18"];
const VERSION: &str = "io.modelcontextprotocol/protocolVersion";
const SERVER: &str = "io.modelcontextprotocol/serverInfo";

/// The most ticks that one call computes, and how long it takes to begin with another one.
const TICKS: usize = 600;
const LIMIT: Duration = Duration::from_secs(20);
/// The most pictures in one answer, and how long a side of one is at most.
const PICTURES: usize = 8;
const SIDE: u32 = 4096;

const ABOUT: &str = "The engine of Fugator, which computes programs in the language Fuga. Do not \
guess what a program gives: run it and look at the picture. \"stops\" is no error of the program: \
there the engine lacks a part of the language. A picture is a raster of Float with two axes, in greys. \
What a finding means, the server of the specification says (model/mcp_server.py).";

/// A tool: its name, whether it leaves everything as it was, what it says, and what it takes.
struct Tool {
    name: &'static str,
    reads_only: bool,
    says: &'static str,
    takes: &'static [&'static str],
}

const TOOLS: [Tool; 5] = [
    Tool {
        name: "run",
        reads_only: true,
        says: "Checks a program and, if it has no error, computes it as fast as it goes. What happens \
               outside, the lines ;; @ of the program say, such as ;; @ 12 speed 1.5 for tick 12 of \
               the island show, which has 120 in a second. Gives \"findings\", and \"ticks\" with the \
               value and the effects of each tick, and pictures.",
        takes: &["program", "file", "others", "size", "ticks", "pictures"],
    },
    Tool {
        name: "play",
        reads_only: false,
        says: "Lets a program run on in time, 60 ticks in a second, until stop ends it. What happens \
               outside comes in with send. One program plays at a time.",
        takes: &["program", "file", "others", "size", "record"],
    },
    Tool {
        name: "send",
        reads_only: false,
        says: "Sends lines to the program that plays, each a Control with its value, such as speed \
               1.5, or a trigger. Gives which it took, with the tick of show, and which it refused, \
               with the reason.",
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
        "record" => text(
            "A new file *.fuga in that folder, for the program and what came in: run computes it \
             again.",
        ),
        _ => list("string", "The lines, in their order."),
    }
}

/// What a call gives: data, and the pictures that it names, each as a PNG.
struct Given {
    data: Json,
    pictures: Vec<Vec<u8>>,
}

/// The server, which knows what plays.
#[derive(Debug, Default)]
pub struct Server {
    /// The folder whose files the tools can name.
    folder: Option<PathBuf>,
    performing: Option<Performing>,
}

impl Server {
    /// A server whose tools can name the files of this folder, and without one no file.
    pub fn new(folder: Option<&Path>) -> std::io::Result<Server> {
        Ok(Server {
            folder: folder.map(Path::canonicalize).transpose()?,
            performing: None,
        })
    }

    /// The answer to one line of the client, if it gets one: a notification does not.
    pub fn answer(&mut self, line: &str) -> Option<String> {
        if line.trim().is_empty() {
            return None;
        }
        let (id, reply) = match Json::read(line) {
            None => (Json::Null, Err((-32700, "Parse error".to_string()))),
            Some(asked) => {
                let id = asked.get("id");
                let known = id.filter(|id| matches!(id, Json::Text(_) | Json::Int(_)));
                match asked.get("method").and_then(Json::text) {
                    Some(_) if id.is_none() => return None,
                    Some(method) if known.is_some() => {
                        (known.cloned()?, self.handled(method, &asked))
                    }
                    _ => {
                        let id = known.cloned().unwrap_or(Json::Null);
                        (id, Err((-32600, "Invalid request".to_string())))
                    }
                }
            }
        };
        let reply = match reply {
            Ok(result) => ("result", result),
            Err((code, message)) => {
                let error = [("code", Json::Int(code)), ("message", Json::Text(message))];
                ("error", Json::object(error))
            }
        };
        Some(Json::object([("jsonrpc", "2.0".into()), ("id", id), reply]).to_string())
    }

    /// The result of a request, or the code and the text of an error of the protocol.
    fn handled(&mut self, method: &str, asked: &Json) -> Result<Json, (i64, String)> {
        let nothing = Json::object([]);
        let params = asked.get("params").unwrap_or(&nothing);
        let revision = params.get("_meta").and_then(|meta| meta.get(VERSION));
        if revision.is_some_and(|of| of.text() != Some(NOW)) {
            return Err((-32022, format!("Unsupported protocol version; it is {NOW}")));
        }
        let capabilities = || Json::object([("tools", Json::object([]))]);
        let mut result = match method {
            "tools/call" => {
                let name = params.get("name").and_then(Json::text).unwrap_or_default();
                let tool = TOOLS.iter().find(|tool| tool.name == name);
                let tool = tool.ok_or_else(|| (-32602, format!("Unknown tool: {name}")))?;
                self.called(tool, params.get("arguments").unwrap_or(&nothing))
            }
            "tools/list" => vec![("tools", Json::list(&TOOLS, Tool::json))],
            "server/discover" => vec![
                ("supportedVersions", Json::list([NOW], Json::from)),
                ("capabilities", capabilities()),
                ("instructions", ABOUT.into()),
            ],
            "initialize" => {
                let wanted = params.get("protocolVersion").and_then(Json::text);
                let spoken = BEFORE.iter().find(|of| Some(**of) == wanted);
                vec![
                    ("protocolVersion", (*spoken.unwrap_or(&BEFORE[0])).into()),
                    ("capabilities", capabilities()),
                    ("serverInfo", itself()),
                    ("instructions", ABOUT.into()),
                ]
            }
            "ping" => Vec::new(),
            _ => return Err((-32601, format!("Method not found: {method}"))),
        };
        // A request that names its revision gets the fields that this one adds.
        if revision.is_some() {
            result.push(("resultType", "complete".into()));
            result.push(("_meta", Json::object([(SERVER, itself())])));
            if matches!(method, "server/discover" | "tools/list") {
                result.push(("ttlMs", Json::Int(3_600_000)));
                result.push(("cacheScope", "public".into()));
            }
        }
        Ok(Json::object(result))
    }

    /// The answer of a tool; what it cannot do is an answer too, marked as an error.
    fn called(&mut self, tool: &Tool, given: &Json) -> Vec<(&'static str, Json)> {
        let text =
            |text: String| Json::object([("type", "text".into()), ("text", Json::Text(text))]);
        match tool.check(given).and_then(|()| self.done(tool.name, given)) {
            Err(problem) => vec![
                ("content", Json::List(vec![text(problem)])),
                ("isError", Json::Bool(true)),
            ],
            Ok(Given { data, pictures }) => {
                let mut content = vec![text(data.to_string())];
                content.extend(pictures.iter().map(|png| {
                    Json::object([
                        ("type", "image".into()),
                        ("data", Json::Text(base64(png))),
                        ("mimeType", "image/png".into()),
                    ])
                }));
                vec![
                    ("content", Json::List(content)),
                    ("structuredContent", data),
                    ("isError", Json::Bool(false)),
                ]
            }
        }
    }

    fn done(&mut self, tool: &str, given: &Json) -> Result<Given, String> {
        match tool {
            "run" => self.run(given),
            "play" => {
                if self.performing.as_ref().is_some_and(Performing::goes_on) {
                    return Err("a program plays already: stop it first".to_string());
                }
                let project = self.project(given)?;
                let record = given.get("record").and_then(Json::text);
                let record = record.map(|name| self.new_file(name)).transpose()?;
                let record = record.map(|to| Record::of(&project, &to)).transpose()?;
                let performing = Performing::begin(project, size(given)?, record);
                Ok(self.performing.insert(performing).begun())
            }
            "send" => {
                let lines = given.get("lines").and_then(Json::items).unwrap_or_default();
                let lines = lines.iter().filter_map(Json::text).map(str::to_string);
                self.playing()?.sent(lines.collect())
            }
            "look" => Ok(self.playing()?.looked_at()),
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
            limit: Some(LIMIT),
        };
        let wanted = given.get("pictures").and_then(Json::items);
        let wanted: Option<Vec<i64>> = wanted.map(|of| of.iter().filter_map(Json::int).collect());
        // Those that are wanted, or the last one.
        let mut kept: Vec<(usize, Picture)> = Vec::new();
        let mut keep = |number: usize, picture: Picture| {
            match &wanted {
                Some(wanted) if !wanted.contains(&(number as i64)) => return Ok(None),
                Some(_) => {}
                None => kept.clear(),
            }
            kept.push((number, picture));
            Ok(None)
        };
        let mut answer = rehearse(&project, rehearsal, in_short, Some(&mut keep))?;
        for (k, (number, _)) in kept.iter().enumerate() {
            answer.ticks[number - 1].picture = Some(named(k));
        }
        Ok(Given {
            data: answer.json(),
            pictures: kept.iter().map(|(_, picture)| picture.png()).collect(),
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
        let others = inside(files_of(&inside(others.collect())?)?)?;
        gathered(
            root,
            &others,
            self.folder.as_deref().unwrap_or(Path::new("")),
        )
    }

    /// The path of what lies in the folder under this name.
    fn inside(&self, name: &Path) -> Result<PathBuf, String> {
        let folder = self.folder.as_ref();
        let folder =
            folder.ok_or("the server was started without a folder, so it reads no file")?;
        let path = folder.join(name).canonicalize();
        let path = path.map_err(|e| told(name, &e))?;
        match path.starts_with(folder) {
            true => Ok(path),
            false => Err(format!(
                "{}: it does not lie in the folder of the server",
                name.display()
            )),
        }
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
                _ => value.text().is_some(),
            };
            if !is_right {
                return Err(format!("\"{name}\" is not {}", schema(name)));
            }
        }
        match self.takes.contains(&"lines") && given.get("lines").is_none() {
            true => Err("it takes \"lines\"".to_string()),
            false => Ok(()),
        }
    }
}

fn itself() -> Json {
    Json::object([
        ("name", "fugator".into()),
        ("version", env!("CARGO_PKG_VERSION").into()),
    ])
}

/// The size of the picture that a call names.
fn size(given: &Json) -> Result<Size, String> {
    let Some(text) = given.get("size").and_then(Json::text) else {
        return Ok(Size::Unknown);
    };
    match Size::read(text) {
        Some(Size::Of(width, height)) if width.max(height) <= SIDE => Ok(Size::Of(width, height)),
        _ => Err(format!(
            "size is one such as 640x360, with sides up to {SIDE}, not {text}"
        )),
    }
}

/// What the data call a picture of the answer, by its place among them.
fn named(k: usize) -> String {
    format!("image {}", k + 1)
}

/// The bytes as text (RFC 4648, 4).
fn base64(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for three in bytes.chunks(3) {
        let byte = |k: usize| three.get(k).copied().map_or(0, u32::from);
        let bits = byte(0) << 16 | byte(1) << 8 | byte(2);
        for k in 0..4 {
            out.push(match k <= three.len() {
                true => DIGITS[(bits >> (18 - 6 * k) & 63) as usize].into(),
                false => '=',
            });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::base64;

    #[test]
    fn writes_bytes_as_text() {
        // The examples of RFC 4648, 10.
        let texts = [
            "", "Zg==", "Zm8=", "Zm9v", "Zm9vYg==", "Zm9vYmE=", "Zm9vYmFy",
        ];
        for (length, text) in texts.iter().enumerate() {
            assert_eq!(base64(&b"foobar"[..length]), *text);
        }
        assert_eq!(base64(&[0xfb, 0xff, 0xbf]), "+/+/");
    }
}
