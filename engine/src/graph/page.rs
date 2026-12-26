//! The page that shows a text and its graph beside one another. It is one file that needs nothing
//! else, and any browser shows it: a click on a node lights its place in the text, and a click in
//! the text the node that stands there.

use std::fmt::Write;

use super::svg::{code, escaped};
use super::{Graph, Kind, Layout, Node, look, svg};
use crate::json::Json;

const STYLE: &str = include_str!("page.css");
const SCRIPT: &str = include_str!("page.js");

/// The page of a graph and the text it was made from, under the name of its file.
pub fn page(name: &str, text: &str, graph: &Graph, layout: &Layout) -> String {
    let drawn = |node: &&Node| !matches!(node.kind, Kind::Divider | Kind::Main | Kind::Card);
    let nodes = graph.nodes.iter().filter(drawn).count();
    let count = |n: usize, what: &str| format!("{n} {what}{}", if n == 1 { "" } else { "s" });
    let mut lines = String::new();
    for line in 1..=text.split('\n').count() {
        let _ = writeln!(lines, "{line}");
    }
    let name = escaped(name);
    let key =
        look::KEY.map(|(is, what)| format!("<span style=\"--is:{}\">{what}</span>", code(is)));
    let key = key.concat();
    let (ground, on, thick) = (code(look::GROUND), code(look::CHOSEN), look::THICK);
    format!(
        "<!DOCTYPE html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n\
         <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n\
         <title>{name}</title>\n<style>\n:root{{--ground:{ground};--on:{on};--thick:{thick}}}\n{STYLE}</style>\n</head>\n<body>\n\
         <header><h1>{name}</h1><span class=\"quiet\">{}, {}</span>\
         <span class=\"zoom\"><button id=\"less\" aria-label=\"smaller\">−</button>\
         <button id=\"more\" aria-label=\"larger\">+</button>\
         <button id=\"one\">100%</button><button id=\"whole\">whole</button></span></header>\n\
         <main><div id=\"text\"><pre class=\"lines\" aria-hidden=\"true\">\n{lines}</pre>\
         <pre class=\"text\">\n{}</pre></div>\n<div id=\"graph\">{}</div></main>\n\
         <footer><span id=\"said\">Click a node to see its text, or the text to see its node.</span>\
         <span class=\"key\">{key}</span></footer>\n\
         <script type=\"application/json\" id=\"places\">{}</script>\n\
         <script>\n{SCRIPT}</script>\n</body>\n</html>\n",
        count(nodes, "node"),
        count(graph.wires.len(), "wire"),
        // A browser makes one line end of two characters, and the places would be others.
        escaped(text).replace('\r', "&#13;"),
        svg(graph, layout),
        places(text, graph),
    )
}

/// What the script needs of each node: its place in the text, its wires and what is said of it. The names in
/// it are from the text, so a `<` stands as its number: nothing in it can end the element around it.
fn places(text: &str, graph: &Graph) -> String {
    // The script counts the text as browsers do, in units of UTF-16.
    let mut units = vec![0; text.len() + 1];
    let mut count = 0;
    for (byte, c) in text.char_indices() {
        units[byte] = count;
        count += c.len_utf16() as i64;
    }
    units[text.len()] = count;
    let nodes = Json::list(graph.nodes.iter().enumerate(), |(k, node)| {
        let wires = graph.wires_of(k);
        let title = match node.title.as_str() {
            "" => node.kind.word(),
            title => title,
        };
        let mut says = vec![format!("line {}: {title}", node.line)];
        says.extend(graph.says(k));
        Json::object([
            ("from", Json::Int(units[node.range.start])),
            ("to", Json::Int(units[node.range.end])),
            ("wires", Json::list(wires, |k| Json::Int(k as i64))),
            ("says", Json::Text(says.join(", "))),
        ])
    });
    nodes.to_string().replace('<', "\\u003c")
}
