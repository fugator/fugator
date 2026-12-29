//! What one does with the nodes that are chosen in the graph (`fugator::graph`). The texts here are what the text is to be
//! afterwards; what a program gives is stated nowhere (AGENTS.md rule 30).

use std::collections::BTreeMap;
use std::ops::Range;

use fugator::edit::{Change, Refusal};
use fugator::graph::{Graph, Kind, of_text};
use specs::programs;

#[path = "shared/specs.rs"]
mod specs;

/// The text without the signs around what is chosen in it, and the nodes that stand there.
fn chosen(marked: &str) -> (String, Graph, Vec<usize>) {
    let mut text = String::new();
    let (mut open, mut ranges) = (Vec::new(), Vec::new());
    for c in marked.chars() {
        match c {
            '«' => open.push(text.len()),
            '»' => ranges.push(open.pop().expect("«")..text.len()),
            _ => text.push(c),
        }
    }
    let graph = of_text(&text).unwrap_or_else(|why| panic!("{why:?} in\n{text}"));
    let node = |of: &Range<usize>| {
        let mut nodes = graph.nodes.iter();
        let node = nodes.position(|node| node.range == *of && node.kind != Kind::Main);
        node.unwrap_or_else(|| panic!("no node is {} in\n{text}", &text[of.clone()]))
    };
    let nodes = ranges.iter().map(node).collect();
    (text, graph, nodes)
}

fn deleted(marked: &str, goes_on: bool) -> Result<String, Refusal> {
    let (text, graph, nodes) = chosen(marked);
    let change = graph.delete(&text, &nodes, goes_on)?;
    holds(&text, &change);
    Ok(change.text)
}

/// What a change says of the text before it is so.
fn holds(old: &str, change: &Change) {
    let (mut again, mut at) = (String::new(), 0);
    for splice in &change.splices {
        assert!(at <= splice.range.start, "{:?}", change.splices);
        again.push_str(&old[at..splice.range.start]);
        again.push_str(&splice.text);
        at = splice.range.end;
    }
    again.push_str(&old[at..]);
    assert_eq!(again, change.text, "the splices are not the change");
    let mut at = 0;
    for kept in &change.kept {
        assert!(at <= kept.to, "{:?}", change.kept);
        at = kept.to + kept.from.len();
        assert_eq!(old[kept.from.clone()], change.text[kept.to..at]);
    }
    let after = of_text(&change.text).unwrap_or_else(|why| panic!("{why:?} in\n{}", change.text));
    for of in &change.named {
        let is_bound = after.nodes.iter().any(|node| node.named_at.contains(of));
        assert!(is_bound, "{} in\n{}", &change.text[of.clone()], change.text);
    }
}

/// What is chosen goes, a hole stays where it was read, and what was nested in it and is not chosen stays.
#[test]
fn what_is_chosen_goes() {
    for (marked, after) in [
        (
            "(let [a (noise t) b «(blur a)»] (mix b b))",
            "(let [a (noise t)] (mix _ _))",
        ),
        (
            "(mix «(blur (noise t))» 2)",
            "(let [noise1 (noise t)] (mix _ 2))",
        ),
        ("(mix «(blur «(noise t)»)» 2)", "(mix _ 2)"),
        (
            "(let [a «(noise t)»\n      b «(blur a)»\n      c (tint b)] c)",
            "(let [c (tint _)] c)",
        ),
        (
            "(output wand a)\n«(output boden a)»\n(output decke a)",
            "(output wand a)\n(output decke a)",
        ),
        (
            "(output wand a)\n«(output boden a)»\n«(output decke a)»",
            "(output wand a)",
        ),
        (
            "(output wand (|> a (blur 2) «(tint b)» (fade 3)))",
            "(let [blur1 (|> a (blur 2))] (output wand (|> _ (fade 3))))",
        ),
    ] {
        assert_eq!(deleted(marked, false).as_deref(), Ok(after), "{marked}");
    }
}

/// What came in at the first wire goes on to where the node was read.
#[test]
fn what_came_in_goes_on() {
    for (marked, after) in [
        (
            "(let [a (noise t) b «(blur a)»] (mix b b.x))",
            "(let [a (noise t)] (mix a a.x))",
        ),
        ("(mix «(blur 2 (noise t))» 2)", "(mix (noise t) 2)"),
        ("(d «(c «(b (a))»)»)", "(d (a))"),
        (
            "(let [a (noise t)\n      b «(blur a)»\n      c «(tint b)»] (mix c 2))",
            "(let [a (noise t)] (mix a 2))",
        ),
        (
            "(|> a (blur 2) «(tint b)» (fade 3))",
            "(|> a (blur 2) (fade 3))",
        ),
        (
            "(let [b (|> (a) «(blur 2)»)] (mix b 2))",
            "(let [b (a)] (mix b 2))",
        ),
        (
            "(let [a (noise) b (|> a «(blur 2)»)] (mix b 2))",
            "(let [a (noise)] (mix a 2))",
        ),
        ("(mix «(noise)» 2)", "(mix _ 2)"),
        (
            "(let [a (noise t) b «a»] (mix b 2))",
            "(let [a (noise t)] (mix a 2))",
        ),
    ] {
        assert_eq!(deleted(marked, true).as_deref(), Ok(after), "{marked}");
    }
}

/// A form on the sheet goes only where nothing reads it, and what is said of it goes with it.
#[test]
fn a_definition_goes_where_nothing_reads_it() {
    let read = |name: &str| Err(Refusal::Read(name.to_string()));
    for (marked, after) in [
        (
            ";; Licht\n(Control a :default 1)\n\n;; weich\n;; und mehr\n«(defop f [] -> Float 1.0)»   ; so\n\n(control a)",
            Ok(";; Licht\n(Control a :default 1)\n\n(control a)"),
        ),
        (
            ";; Licht\n«(Control a :default 1)»\n(sin 1)",
            Ok(";; Licht\n(sin 1)"),
        ),
        (
            "(defop f [] -> Float 1.0)\n«(Control a :default 1)»",
            Ok("(defop f [] -> Float 1.0)\n"),
        ),
        ("«(defop f [] -> Float 1.0)» (sin 1)", Ok("(sin 1)")),
        ("«(defop f [] -> Float 1.0)»\n(f)", read("f")),
        ("«(defop f [] -> Float 1.0)»\n(g «(f)»)", Ok("(g _)")),
        (
            "«(defop f [] -> Float 1.0)»\n«(defop g [] -> Float (f))»\n(sin 1)",
            Ok("(sin 1)"),
        ),
        ("«(defenum E (A) (B))»\n(is (A) :A)", read("A")),
        (
            "«(use farben)»\n(sin 1)",
            Err(Refusal::Stays("use".to_string())),
        ),
    ] {
        let after = after.map(str::to_string);
        assert_eq!(deleted(marked, false), after, "{marked}");
    }
}

struct Chance(u64);

impl Chance {
    fn below(&mut self, n: usize) -> usize {
        let next = self.0.wrapping_mul(6_364_136_223_846_793_005);
        self.0 = next.wrapping_add(1);
        (self.0 >> 33) as usize % n
    }
}

/// How often each word stands behind a bracket that opens.
fn heads(text: &str) -> BTreeMap<&str, usize> {
    let mut out = BTreeMap::new();
    for behind in text.split('(').skip(1) {
        let end = behind.find(|c: char| c.is_whitespace() || "()[]{}".contains(c));
        *out.entry(&behind[..end.unwrap_or(behind.len())])
            .or_default() += 1;
    }
    out
}

/// Over the programs of the specification, one node or several of each: they are gone in the graph of the new text, and every
/// other one is there that lies in none of them.
#[test]
fn no_other_node_goes() {
    let mut chance = Chance(3);
    let (mut gone, mut refused) = (0, 0);
    for text in programs().iter().step_by(3) {
        let Ok(graph) = of_text(text) else { continue };
        // A gesture knows one version of a program, and a branch or a method is a part of its form.
        let is_one = |&node: &usize| {
            let of = &graph.nodes[node];
            let is_a_part = of.parent.is_some() && of.kind == Kind::Definition;
            graph.is_one_to_choose(node) && of.kind != Kind::Branch && !is_a_part
        };
        let is_of_several = text.contains(";; ===");
        let ones: Vec<usize> = (0..graph.nodes.len()).filter(is_one).collect();
        let ones = if is_of_several { Vec::new() } else { ones };
        if ones.is_empty() {
            continue;
        }
        for goes_on in [false, true] {
            let count = 1 + chance.below(3);
            let nodes: Vec<usize> = (0..count).map(|_| ones[chance.below(ones.len())]).collect();
            let change = match graph.delete(text, &nodes, goes_on) {
                Ok(change) => change,
                // Something reads a form, or nobody can say who would miss it.
                Err(Refusal::Read(_) | Refusal::Stays(_)) => continue,
                Err(_) => {
                    refused += 1;
                    continue;
                }
            };
            holds(text, &change);
            let (before, after) = (heads(text), heads(&change.text));
            let is_within = |node: usize, others: &[usize]| {
                let of = &graph.nodes[node].range;
                let is_in = |&k: &usize| {
                    let outer = &graph.nodes[k].range;
                    outer.start <= of.start && of.end <= outer.end
                };
                others.iter().any(is_in)
            };
            // By the word at its head, as a node that has got a name can be another kind of one now.
            let is_a_call = |node: &usize| {
                let of = &graph.nodes[*node];
                let rest = text[of.range.clone()].strip_prefix('(');
                of.kind == Kind::Call
                    && of.title != "_"
                    && rest.is_some_and(|rest| rest.starts_with(&of.title))
            };
            let calls = (0..graph.nodes.len()).filter(is_a_call);
            let mut stay: BTreeMap<&str, usize> = BTreeMap::new();
            for node in calls.clone().filter(|&node| !is_within(node, &nodes)) {
                *stay.entry(graph.nodes[node].title.as_str()).or_default() += 1;
            }
            let says = || format!("{nodes:?} {goes_on} of\n{text}\n{}", change.text);
            // What called a function that is gone calls a hole now.
            let named = nodes.iter().flat_map(|&node| &graph.nodes[node].names);
            let named = named.flat_map(|of| of.split(['[', ']', ' ']));
            let named: Vec<&str> = named.collect();
            for (head, count) in stay.into_iter().filter(|(head, _)| !named.contains(head)) {
                assert!(
                    after.get(head).is_some_and(|&of| of >= count),
                    "{head} {}",
                    says()
                );
            }
            for node in calls.filter(|node| nodes.contains(node)) {
                let head = graph.nodes[node].title.as_str();
                assert!(after.get(head) < before.get(head), "{head} {}", says());
            }
            gone += 1;
        }
    }
    assert!(gone > 5000 && refused < 10, "{gone} {refused}");
}
