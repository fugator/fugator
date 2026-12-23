//! What goes over the line: a request of the client, and the answers it can get.

use super::Server;
use crate::json::Json;

/// The revision of the protocol it speaks, and those it answers after `initialize`.
const NOW: &str = "2026-07-28";
const BEFORE: [&str; 2] = ["2025-11-25", "2025-06-18"];
const VERSION: &str = "io.modelcontextprotocol/protocolVersion";
const SERVER: &str = "io.modelcontextprotocol/serverInfo";

/// What a call gives: data, and the pictures that it names, each as a PNG.
pub(super) struct Given {
    pub(super) data: Json,
    pub(super) pictures: Vec<Vec<u8>>,
}

/// A message that gets an answer.
pub(super) struct Request {
    id: Json,
    method: String,
    params: Json,
    /// What a tool is called with.
    pub(super) arguments: Json,
    /// It says itself which revision it speaks, and no handshake came before it.
    names_its_revision: bool,
}

impl Request {
    /// Reads one line of the client. The error is the answer to what is no request that can be handled;
    /// a notification gets none, whatever it holds.
    pub(super) fn read(line: &str) -> Result<Request, Option<String>> {
        if line.trim().is_empty() {
            return Err(None);
        }
        let refused = |id: &Json, code, says: &str| Err(Some(refusal(id, code, says, None)));
        let Some(asked) = Json::read(line) else {
            return refused(&Json::Null, -32700, "Parse error");
        };
        let is_known = |id: &&Json| match id {
            Json::Text(_) | Json::Int(_) => true,
            // Some client counts with more digits than an `i64` has.
            Json::Number(digits) => !digits.contains(['.', 'e', 'E']),
            _ => false,
        };
        let id = asked.get("id");
        let known = id.filter(is_known);
        let method = asked.get("method").and_then(Json::text);
        let Some(method) = method.filter(|_| id.is_none() || known.is_some()) else {
            return refused(known.unwrap_or(&Json::Null), -32600, "Invalid request");
        };
        let Some(id) = known else {
            return Err(None);
        };
        let params = object(asked.get("params"));
        let within = |name: &str| params.as_ref().and_then(|params| object(params.get(name)));
        let (Some(meta), Some(arguments)) = (within("_meta"), within("arguments")) else {
            return refused(id, -32602, "params, _meta and arguments are objects");
        };
        let revision = meta.get(VERSION);
        if let Some(of) = revision.filter(|of| of.text() != Some(NOW)) {
            let data = [
                ("supported", Json::list([NOW], Json::from)),
                ("requested", of.clone()),
            ];
            let says = "Unsupported protocol version";
            return Err(Some(refusal(id, -32022, says, Some(Json::object(data)))));
        }
        Ok(Request {
            id: id.clone(),
            method: method.to_string(),
            names_its_revision: revision.is_some(),
            params: params.unwrap_or(Json::Null),
            arguments,
        })
    }

    /// The name of the tool that it calls, where it calls one.
    pub(super) fn tool(&self) -> Option<&str> {
        let name = self.params.get("name").and_then(Json::text);
        (self.method == "tools/call").then(|| name.unwrap_or_default())
    }

    /// What a tool gives; what it cannot do is an answer too, marked as an error.
    pub(super) fn given(&self, server: &Server, given: Result<Given, String>) -> String {
        let text =
            |text: String| Json::object([("type", "text".into()), ("text", Json::Text(text))]);
        let result = match given {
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
        };
        self.result(server, result)
    }

    /// The answer to what calls none of these tools.
    pub(super) fn answered(&self, server: &Server, tools: impl FnOnce() -> Json) -> String {
        let capabilities = || Json::object([("tools", Json::object([]))]);
        let result = match self.method.as_str() {
            "tools/call" => {
                let says = format!("Unknown tool: {}", self.tool().unwrap_or_default());
                return refusal(&self.id, -32602, &says, None);
            }
            "tools/list" => vec![("tools", tools())],
            "server/discover" => vec![
                ("supportedVersions", Json::list([NOW], Json::from)),
                ("capabilities", capabilities()),
                ("instructions", Json::Text(server.about())),
            ],
            "initialize" => {
                let wanted = self.params.get("protocolVersion").and_then(Json::text);
                let spoken = BEFORE.iter().find(|of| Some(**of) == wanted);
                vec![
                    ("protocolVersion", (*spoken.unwrap_or(&BEFORE[0])).into()),
                    ("capabilities", capabilities()),
                    ("serverInfo", itself(server)),
                    ("instructions", Json::Text(server.about())),
                ]
            }
            "ping" => Vec::new(),
            method => {
                let says = format!("Method not found: {method}");
                return refusal(&self.id, -32601, &says, None);
            }
        };
        self.result(server, result)
    }

    /// The answer with this result. A request that names its revision gets the fields that this one
    /// adds.
    fn result(&self, server: &Server, mut result: Vec<(&'static str, Json)>) -> String {
        if self.names_its_revision {
            result.push(("resultType", "complete".into()));
            result.push(("_meta", Json::object([(SERVER, itself(server))])));
            if matches!(self.method.as_str(), "server/discover" | "tools/list") {
                result.push(("ttlMs", Json::Int(3_600_000)));
                result.push(("cacheScope", "public".into()));
            }
        }
        reply(&self.id, ("result", Json::object(result)))
    }
}

/// The object that stands there; an empty one where nothing does, and none where something else does.
fn object(of: Option<&Json>) -> Option<Json> {
    match of {
        None | Some(Json::Null) => Some(Json::object([])),
        Some(Json::Object(_)) => of.cloned(),
        Some(_) => None,
    }
}

fn reply(id: &Json, of: (&str, Json)) -> String {
    Json::object([("jsonrpc", "2.0".into()), ("id", id.clone()), of]).to_string()
}

fn refusal(id: &Json, code: i64, says: &str, data: Option<Json>) -> String {
    let mut error = vec![("code", Json::Int(code)), ("message", says.into())];
    error.extend(data.map(|data| ("data", data)));
    reply(id, ("error", Json::object(error)))
}

fn itself(server: &Server) -> Json {
    Json::object([
        ("name", server.name.into()),
        ("version", env!("CARGO_PKG_VERSION").into()),
    ])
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
