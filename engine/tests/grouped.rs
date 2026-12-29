//! Nodes of a graph that one puts into a definition, and a call that one dissolves (`Graph::group`, `Graph::dissolve`). The
//! texts here are what the text is to be afterwards; what a program gives is stated nowhere (AGENTS.md rule 30): here it
//! only has to give the same afterwards.

use std::ops::Range;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

use fugator::edit::{Beside, Refusal};
use fugator::graph::{Kind, of_text};
use fugator::{Outcome, Program, Recording, Tick, run};
use specs::programs;

#[path = "shared/specs.rs"]
mod specs;

/// Of how many programs of the specification one is tried.
const EACH: usize = 1;

/// The text without the signs around what is chosen in it, and the nodes between them.
fn marked(text: &str) -> (String, Vec<usize>) {
    let mut out = String::new();
    let (mut open, mut ranges): (Vec<usize>, Vec<Range<usize>>) = (Vec::new(), Vec::new());
    for c in text.chars() {
        match c {
            '«' => open.push(out.len()),
            '»' => ranges.push(open.pop().expect("a sign before it")..out.len()),
            _ => out.push(c),
        }
    }
    let graph = of_text(&out).unwrap();
    let node = |range: &Range<usize>| {
        // What stands in a branch stands behind that in the list.
        let mut nodes = graph.nodes.iter();
        let node = nodes.rposition(|node| node.range == *range && node.kind != Kind::Main);
        node.unwrap_or_else(|| panic!("no node is {range:?} in {out}"))
    };
    let nodes = ranges.iter().map(node).collect();
    (out, nodes)
}

fn group(text: &str) -> Result<String, Refusal> {
    let (text, nodes) = marked(text);
    let of = of_text(&text)
        .unwrap()
        .group(&Program::new(&text), &nodes)?;
    assert_eq!(&of.change.text[of.name.clone()], "group1");
    let (_, call) = &of.change.put[0];
    assert_eq!(call.start + 1, of.name.start);
    Ok(of.change.text)
}

fn dissolve(text: &str) -> Result<String, Refusal> {
    let (text, nodes) = marked(text);
    let graph = of_text(&text).unwrap();
    assert!(graph.calls_a_definition(nodes[0]));
    let (change, _) = graph.dissolve(&Program::new(&text), nodes[0])?;
    Ok(change.text)
}

/// What is chosen stands between « and » here, and behind the arrow what the text is afterwards. What stands in a chosen
/// node without a name, and is not chosen, gets one and goes in as a parameter.
#[test]
fn nodes_become_a_definition() {
    for (text, new) in [
        (
            "(let [a (sin 0.5)\n      b (cos a)]\n  (+ b «(tan a)»))",
            "(defop group1 [(a Float)] -> Float (tan a))\n\n\
             (let [a (sin 0.5)\n      b (cos a)]\n  (+ b (group1 a)))",
        ),
        (
            "(let [a (sin 0.5)\n      b «(cos a)»\n      c «(tan b)»]\n  (+ c a))",
            "(defop group1 [(a Float)] -> Float\n  (let [b (cos a)\n        c (tan b)]\n    c))\n\n\
             (let [a (sin 0.5)\n      c (group1 a)]\n  (+ c a))",
        ),
        (
            "(let [a (sin 0.5)]\n  «(+ (cos a) «(tan (sin a))»)»)",
            "(defop group1 [(cos1 Float) (sin1 Float)] -> Float (+ cos1 (tan sin1)))\n\n\
             (let [a (sin 0.5)\n      cos1 (cos a)\n      sin1 (sin a)]\n  (group1 cos1 sin1))",
        ),
        // What the checker knows of a name is its type, also of a stage of a chain.
        (
            "(let [a 1]\n  «(* a 2)»)",
            "(defop group1 [(a Int)] -> Int (* a 2))\n\n(let [a 1]\n  (group1 a))",
        ),
        (
            "(|> (sin 0.5) «(+ 1.0)» (* 2.0))",
            "(defop group1 [(sin1 Float)] -> Float (|> sin1 (+ 1.0)))\n\n\
             (let [sin1 (sin 0.5)] (|> (group1 sin1) (* 2.0)))",
        ),
        // Whoever looks back at a name of its own body does so as the parameter.
        (
            "(let [a (sin 0.5)]\n  «(prev a 0.0)»)",
            "(defop group1 [(a Float)] -> Float (prev a 0.0))\n\n(let [a (sin 0.5)]\n  (group1 a))",
        ),
    ] {
        assert_eq!(group(text).as_deref(), Ok(new), "{text}");
    }
}

#[test]
fn a_call_becomes_what_its_definition_does() {
    let half = "(defop f [(x Float)] -> Float (/ x 2))\n";
    let by = "(defop f [(x Float) (y Float)] -> Float (/ x y))\n";
    let int = "(defop f [(x Int)] -> Float (+ x 1))\n";
    let before = "(defop f [(x Int)] -> Int (prev x 0))\n";
    for (definition, text, new) in [
        (half, "«(f 0.5)»", "(/ 0.5 2)"),
        (half, "«(f _)»", "(/ _ 2)"),
        // An `Int` that the signature makes a `Float` of goes on to be one, on its way in and out.
        (half, "«(f 3)»", "(/ 3.0 2)"),
        (
            half,
            "(let [n (count 3)] «(f n)»)",
            "(let [n (count 3)] (/ (float n) 2))",
        ),
        (int, "(/ «(f 1)» 4)", "(/ (float (+ 1 1)) 4)"),
        // A stage gets what the chain gives before it.
        (by, "(|> 2 «(f 3)» (f 4))", "(|> (/ 2.0 3.0) (f 4))"),
        (
            by,
            "(|> 2 (f 3) «(f 4)»)",
            "(let [x (|> 2 (f 3))] (/ x 4.0))",
        ),
        // A parameter was a tick before what the call got when it was computed last, and in a branch that is not what a name
        // outside of it was.
        (before, "(let [n 1] «(f n)»)", "(let [n 1] (prev n 0))"),
        (
            before,
            "(let [n 1] (if (< n 2) «(f n)» 0))",
            "(let [n 1] (if (< n 2) (let [x n] (prev x 0)) 0))",
        ),
    ] {
        let new = format!("{definition}{new}");
        assert_eq!(
            dissolve(&format!("{definition}{text}")).as_deref(),
            Ok(&*new)
        );
    }
}

#[test]
fn what_no_definition_can_do_is_refused() {
    let name = |of: &str| of.to_string();
    for (text, why) in [
        (
            "(let [a «(sin 0.5)»\n      b «(cos 0.5)»]\n  (+ a b))",
            Refusal::Results(vec![name("a"), name("b")]),
        ),
        (
            "(let [a (sin 0.5)] (if true «(cos a)» a))\n«(sin 0.1)»",
            Refusal::Bodies,
        ),
        ("«(defop f [] -> Int 1)»\n(f)", Refusal::Bodies),
        ("(let [a _] «(prev a _)»)", Refusal::Type(name("a"))),
        // What a name was a tick before is not what a call in a branch got last.
        (
            "(let [n 1] (if (< n 2) «(prev n 0)» 0))",
            Refusal::Before(name("n")),
        ),
    ] {
        assert_eq!(group(text), Err(why), "{text}");
    }
    // Where a `Float` is needed 7 and 2 are some, and where nothing is they are none (NUM-08).
    let text = "(defop f [] -> Float (/ 7 2))\n(let [a «(f)»] a)";
    let why = Refusal::Becomes(name("Int"), name("Float"));
    assert_eq!(dissolve(text), Err(why));
}

/// What a program gives in some ticks, if it can be computed; none where a recursion does not end: that computes what it
/// passes on before it asks whether it goes on.
fn computed(text: &str) -> Option<Vec<Tick>> {
    let all = std::panic::catch_unwind(|| run(&Program::new(text), &Recording::ticks(5)));
    let Ok(all) = all else {
        println!("PANIC\n{text}\n=====");
        return None;
    };
    match all {
        Outcome::Values { ticks, .. } => {
            let is_deep = |of: &Tick| of.lack.as_ref().is_some_and(|of| &*of.text == "depth");
            (!ticks.iter().any(is_deep)).then_some(ticks)
        }
        _ => None,
    }
}

/// How often the programs were changed, and what is wrong with them then.
#[derive(Default)]
struct Tried {
    grouped: usize,
    dissolved: usize,
    wrong: Vec<String>,
}

impl Tried {
    /// Groups each node of a program, some with the one behind them, and dissolves the call again.
    fn tries(&mut self, text: &str) {
        let Ok(graph) = of_text(text) else { return };
        let Some(before) = computed(text) else { return };
        let program = Program::new(text);
        for (k, node) in graph.nodes.iter().enumerate() {
            let next = node.parent.and_then(|region| {
                let inner = &graph.nodes[region].inner;
                let at = inner.iter().position(|&of| of == k)?;
                inner.get(at + 1).copied().filter(|_| at % 2 == 0)
            });
            let mut nodes = vec![k];
            nodes.extend(next);
            let Ok(of) = graph.group(&program, &nodes) else {
                continue;
            };
            self.grouped += 1;
            let new = &of.change.text;
            // The numbers of `random` hang on the names around it, which the change says.
            let is_same = |new: &str, beside: &[Beside]| {
                !beside.is_empty() || computed(new).is_none_or(|after| after == before)
            };
            if !is_same(new, &of.beside) {
                self.wrong.push(format!("{text}\nbecomes\n{new}"));
            }
            let again = of_text(new).expect("a text that can be read");
            let copies = again.copies(&of.change);
            let &[(0, call)] = &copies[..] else {
                self.wrong.push(format!("no call in\n{new}"));
                continue;
            };
            assert!(again.calls_a_definition(call), "{new}");
            let Ok((back, beside)) = again.dissolve(&Program::new(new), call) else {
                continue;
            };
            self.dissolved += 1;
            if of.beside.is_empty() && !is_same(&back.text, &beside) {
                self.wrong.push(format!("{new}\nbecomes\n{}", back.text));
            }
        }
    }
}

/// In the programs of the specification that the engine computes, one can group most nodes and dissolve the call again, and
/// the program goes on to give the same.
#[test]
fn a_program_gives_the_same_afterwards() {
    let programs = programs();
    let programs: Vec<&String> = programs.iter().step_by(EACH).collect();
    let next = AtomicUsize::new(0);
    let tries = || {
        let mut tried = Tried::default();
        while let Some(text) = programs.get(next.fetch_add(1, Ordering::Relaxed)) {
            tried.tries(text);
        }
        tried
    };
    let tried: Vec<Tried> = thread::scope(|scope| {
        let threads: Vec<_> = (0..4).map(|_| scope.spawn(tries)).collect();
        let threads = threads.into_iter().map(|of| of.join().expect("no panic"));
        threads.collect()
    });
    let count = |of: fn(&Tried) -> usize| tried.iter().map(of).sum::<usize>();
    let (grouped, dissolved) = (count(|of| of.grouped), count(|of| of.dissolved));
    let wrong: Vec<&String> = tried.iter().flat_map(|of| &of.wrong).collect();
    let some: Vec<&str> = wrong.iter().take(80).map(|of| &***of).collect();
    assert!(
        wrong.is_empty(),
        "{} wrong, {grouped}, {dissolved}:\n{}",
        wrong.len(),
        some.join("\n\n=====\n")
    );
    assert!(grouped > 0 && dissolved > 0, "{grouped} {dissolved}");
}
