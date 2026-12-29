//! What one copies out of a graph and puts in again (`fugator::edit::Clip`). The texts here are what the text is to be
//! afterwards; what a program gives is stated nowhere (AGENTS.md rule 30).

use std::collections::BTreeSet;
use std::ops::Range;

use fugator::edit::{Change, Refusal};
use fugator::graph::{End, Graph, Kind, Node, of_text};
use specs::programs;

#[path = "shared/specs.rs"]
mod specs;

/// The text without the signs around what is chosen in it, and the bytes between them.
fn marked(text: &str, [begins, ends]: [char; 2]) -> (String, Vec<Range<usize>>) {
    let mut out = String::new();
    let (mut open, mut ranges) = (Vec::new(), Vec::new());
    for c in text.chars() {
        match c {
            c if c == begins => open.push(out.len()),
            c if c == ends => ranges.push(open.pop().expect("a sign before it")..out.len()),
            _ => out.push(c),
        }
    }
    (out, ranges)
}

fn node(graph: &Graph, range: &Range<usize>) -> usize {
    let mut nodes = graph.nodes.iter();
    let node = nodes.position(|node| node.range == *range && node.kind != Kind::Main);
    node.unwrap_or_else(|| panic!("no node is {range:?}"))
}

/// Copies what stands between « and » in one text and puts it into the region of this name in another one.
fn put(from: &str, into: &str, region: &str) -> Result<String, Refusal> {
    let (text, ranges) = marked(from, ['«', '»']);
    let graph = of_text(&text).unwrap();
    let nodes: Vec<usize> = ranges.iter().map(|range| node(&graph, range)).collect();
    let (clip, _) = graph.copy(&text, &nodes)?;
    let graph = of_text(into).unwrap();
    let region = graph.nodes.iter().position(|of| of.title == region);
    let change = graph.paste(into, region.expect("the region"), &clip)?;
    holds(into, &change);
    Ok(change.text)
}

/// What a change says of the text before it is so, and what it has put in is there.
fn holds(old: &str, change: &Change) -> Graph {
    let (mut again, mut at) = (String::new(), 0);
    for splice in &change.splices {
        assert!(at <= splice.range.start, "{:?}", change.splices);
        again.push_str(&old[at..splice.range.start]);
        again.push_str(&splice.text);
        at = splice.range.end;
    }
    again.push_str(&old[at..]);
    assert_eq!(again, change.text, "the splices are not the change");
    // Nothing of the old text goes.
    let kept: usize = change.kept.iter().map(|of| of.from.len()).sum();
    let blank = |text: &str| text.chars().filter(|c| c.is_whitespace()).count();
    assert!(
        kept + blank(old) >= old.len(),
        "{old}\nbecomes\n{}",
        change.text
    );
    let after = of_text(&change.text).unwrap_or_else(|why| panic!("{why:?} in\n{}", change.text));
    let copies = after.copies(change);
    for (number, of) in &change.put {
        // What does nothing is no node, and neither is a `do` beside those that stand in it.
        let is_seen = copies.iter().any(|(copied, _)| copied == number);
        let text = &change.text[of.clone()];
        assert!(
            is_seen || text == "(nothing)" || text.starts_with("(do "),
            "{text} in\n{}",
            change.text
        );
    }
    after
}

fn assert_put(from: &str, region: &str, wanted: &str) {
    let (into, _) = marked(from, ['«', '»']);
    assert_eq!(put(from, &into, region).unwrap(), wanted);
}

/// A copy stands behind what is there, under a name of its own. What it reads it goes on to read, but where that was
/// copied, too, it reads the copy.
#[test]
fn a_copy_stands_beside_it() {
    for (from, wanted) in [
        (
            "(let [a (sin 0.5) b «(cos a)»] (+ a b))",
            "(let [a (sin 0.5) b (cos a) b2 (cos a)] (+ a b))",
        ),
        (
            "(let [a «(sin 0.5)» b «(cos a)»] (+ a b))",
            "(let [a (sin 0.5) b (cos a) a2 (sin 0.5) b2 (cos a2)] (+ a b))",
        ),
        // One that looks back at itself, and one that looks back at the one behind it.
        (
            "(let [n «(+ (prev n 0) 1)»] n)",
            "(let [n (+ (prev n 0) 1) n2 (+ (prev n2 0) 1)] n)",
        ),
        (
            "(let [a «(+ (prev b 0) 1)»\n      b «(* a.x 2)»]\n  b)",
            "(let [a (+ (prev b 0) 1)\n      b (* a.x 2)\n      a2 (+ (prev b2 0) 1)\n      b2 (* a2.x 2)]\n  b)",
        ),
        // One without a name is called by what it does, and takes along what stands in it.
        (
            "(let [a 1] «(+ a (sin a))»)",
            "(let [a 1 add1 (+ a (sin a))] (+ a (sin a)))",
        ),
        (
            "(let [a 1] (+ a «(sin a)»))",
            "(let [a 1 sin1 (sin a)] (+ a (sin a)))",
        ),
        ("(+ 1 «(sin 2)»)", "(let [sin1 (sin 2)] (+ 1 (sin 2)))"),
        // The names of a pair.
        (
            "(let [[a b] «(split x)»\n      c «(+ a b)»]\n  c)",
            "(let [[a b] (split x)\n      c (+ a b)\n      [a2 b2] (split x)\n      c2 (+ a2 b2)]\n  c)",
        ),
        // A stage takes along the chain before it.
        (
            "(let [a (|> 1 «(+ 2)» (* 3))] a)",
            "(let [a (|> 1 (+ 2) (* 3)) add1 (|> 1 (+ 2))] a)",
        ),
        // Its lines stand to each other as they did, and what is said in it stays.
        (
            "(let [a (sin 1)\n      lang «(+ a ; so\n              (cos\n                a))»]\n  a)",
            "(let [a (sin 1)\n      lang (+ a ; so\n              (cos\n                a))\n      lang2 (+ a ; so\n               (cos\n                 a))]\n  a)",
        ),
    ] {
        assert_put(from, "main", wanted);
    }
}

/// What does something comes behind the others that do, and reads the copies.
#[test]
fn an_effect_happens_twice() {
    assert_put(
        "(let [a «(sin 0.5)»]\n  «(send aus {:a a})»\n  (+ a 1))",
        "main",
        "(let [a (sin 0.5)\n      a2 (sin 0.5)]\n  (send aus {:a a})\n  (send aus {:a a2})\n  (+ a 1))",
    );
}

/// In another region a wire that came from outside goes on to come from there where the name is seen, and leaves a hole
/// where it is not. A name that nothing has there stays.
#[test]
fn a_copy_goes_somewhere_else() {
    let from = "(let [a (sin 0.5)\n      b «(cos a)»\n      c «(+ a.x (prev a 0) b)»]\n  c)";
    for (into, region, wanted) in [
        (
            "(defop zwei [(a Float)] (* a 2))\n(zwei 1)",
            "defop zwei",
            "(defop zwei [(a Float)] (let [b (cos a) c (+ a.x (prev a 0) b)] (* a 2)))\n(zwei 1)",
        ),
        (
            "(defop zwei [(b Float)]\n  (let [c 1]\n    (* b c)))\n(zwei 1)",
            "defop zwei",
            "(defop zwei [(b Float)]\n  (let [c 1\n        b2 (cos _)\n        c2 (+ _ (prev _ 0) b2)]\n    (* b c)))\n(zwei 1)",
        ),
    ] {
        assert_eq!(put(from, into, region).unwrap(), wanted);
    }
}

/// A definition gets another name, also where it calls itself, and so does a declaration. What calls the one before goes on
/// to do so.
#[test]
fn a_definition_is_copied() {
    assert_put(
        "(Control fader :range [0 1])\n\n«(defop halb [(x Float)] (* x 0.5))»\n\n(let [a «(halb fader)»] a)",
        "main",
        "(Control fader :range [0 1])\n\n(defop halb [(x Float)] (* x 0.5))\n\n(defop halb2 [(x Float)] (* x 0.5))\n\n(let [a (halb fader) a2 (halb fader)] a)",
    );
    assert_put(
        "«(Control fader :range [0 1])»\nfader",
        "main",
        "(Control fader :range [0 1])\n(Control fader2 :range [0 1])\nfader",
    );
}

/// The nodes that lie in a region and could be copied together.
fn within(graph: &Graph, region: usize) -> Vec<usize> {
    let inner = graph.nodes[region].inner.iter().copied();
    inner.filter(|&node| graph.is_one_to_choose(node)).collect()
}

/// In every program of the specification one can copy all nodes of a region and put them in beside themselves and into the
/// other regions. The text can be read then and holds all that it held, each copy is what it was copied from, and the wires
/// between the copies are those between the nodes.
#[test]
fn copies_are_joined_as_the_nodes_are() {
    let (mut put, mut others, mut wires) = (0, 0, 0);
    let mut wrong: Vec<String> = Vec::new();
    for text in programs().iter().step_by(3) {
        let Ok(graph) = of_text(text) else { continue };
        for region in 0..graph.nodes.len() {
            let nodes = within(&graph, region);
            if nodes.is_empty() {
                continue;
            }
            let Ok((clip, order)) = graph.copy(text, &nodes) else {
                continue;
            };
            for goal in 0..graph.nodes.len() {
                if !graph.nodes[goal].region || goal != region && (goal + region) % 3 != 0 {
                    continue;
                }
                let Ok(change) = graph.paste(text, goal, &clip) else {
                    continue;
                };
                let after = holds(text, &change);
                // Which copy is of which node.
                let whole = |number: usize| &graph.nodes[order[number]].range;
                others += usize::from(goal != region);
                put += 1;
                let joined = |graph: &Graph, number: &dyn Fn(usize) -> Option<usize>| {
                    let ends = graph.wires.iter().filter_map(|wire| {
                        let (End::Output(from), End::Input(to, _)) = (wire.from, wire.to) else {
                            return None;
                        };
                        // Where two of them read nothing any more, a region has one input less.
                        let ends = (number(from)?, number(to)?);
                        (ends.0 != ends.1).then_some(ends)
                    });
                    ends.collect::<BTreeSet<_>>()
                };
                let was = |node: usize| {
                    let is_one = graph.nodes[node].parent == Some(region);
                    let is_it = |&number: &usize| whole(number) == &graph.nodes[node].range;
                    (0..order.len()).find(|number| is_one && is_it(number))
                };
                let copies = after.copies(&change);
                let is = |node: usize| {
                    let copy = copies.iter().find(|(_, copy)| *copy == node);
                    copy.map(|(number, _)| *number)
                };
                let (was, is) = (joined(&graph, &was), joined(&after, &is));
                if was != is {
                    wrong.push(format!("{was:?} {is:?}\n{text}\nbecomes\n{}", change.text));
                }
                wires += was.len();
                for (number, copy) in copies {
                    let mut of = graph.nodes.iter().filter(|of| of.range == *whole(number));
                    let copy = &after.nodes[copy];
                    // At the head of a call can stand a name that was copied, too, or that nothing has here. A branch
                    // stands for what is in it, and a function says for which input it is.
                    let bare = |of: &Node| {
                        let title = of.title.trim_end_matches(char::is_numeric);
                        title.split_whitespace().collect::<Vec<_>>().join(" ")
                    };
                    let is_it = |of: &Node| match of.kind {
                        Kind::Branch => true,
                        // What a `let` gives a keyword has a node without a word.
                        Kind::Value if of.title.is_empty() => true,
                        Kind::Function => copy.kind == of.kind,
                        _ => bare(of) == bare(copy) || copy.title == "_",
                    };
                    let is_one = of.any(is_it);
                    if !is_one {
                        let of = graph.nodes.iter().filter(|of| of.range == *whole(number));
                        let of: Vec<_> = of.collect();
                        wrong.push(format!("{of:?}\n{copy:?} in\n{}", change.text));
                    }
                }
            }
        }
    }
    let some = wrong.iter().step_by(wrong.len().div_ceil(8).max(1));
    let some: Vec<&str> = some.map(String::as_str).collect();
    assert!(
        wrong.is_empty(),
        "{}: {}",
        wrong.len(),
        some.join("\n----\n")
    );
    assert!(
        put > 300 && others > 50 && wires > 100,
        "{put} {others} {wires}"
    );
}
