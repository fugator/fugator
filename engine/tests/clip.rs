//! What one copies out of a graph and puts in again (`fugator::edit::Clip`). The texts here are what the text is to be
//! afterwards; what a program gives is stated nowhere (AGENTS.md rule 30).

use std::collections::BTreeSet;
use std::ops::Range;
use std::thread;

use fugator::edit::{Change, Refusal};
use fugator::graph::{End, Graph, Kind, Node, of_text};
use fugator::{Finding, Outcome, Program, Recording, Value, run};
use specs::programs;

#[path = "shared/specs.rs"]
mod specs;

/// Of how many programs of the specification one is tried node by node.
const EACH: usize = 12;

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
    let change = graph.paste(into, Some(region.expect("the region")), &clip)?;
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
    // A `sequence` with a `stay` gives a value, and stands last.
    assert_put(
        "(let [a 1]\n  «(send a -> p)»\n  (sequence (stay 1 :for 0.03) (stay 2)))",
        "main",
        "(let [a 1]\n  (send a -> p)\n  (send a -> p)\n  (sequence (stay 1 :for 0.03) (stay 2)))",
    );
    assert_put(
        "(let [a «(sequence (stay 1 :for 0.03) (stay 2))»]\n  a)",
        "main",
        "(let [a (sequence (stay 1 :for 0.03) (stay 2))\n      a2 (sequence (stay 1 :for 0.03) (stay 2))]\n  a)",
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

/// A definition gets another name, also where it calls itself, and so does a declaration. What was copied with it reads the
/// copy, and all else goes on to read the one before.
#[test]
fn a_definition_is_copied() {
    for (from, wanted) in [
        (
            "(Control fader :range [0 1])\n\n«(defop halb [(x Float)] (* x 0.5))»\n\n(let [a (halb fader)] a)",
            "(Control fader :range [0 1])\n\n(defop halb [(x Float)] (* x 0.5))\n\n(defop halb2 [(x Float)] (* x 0.5))\n\n(let [a (halb fader)] a)",
        ),
        (
            "«(defop halb [(x Float)] (* x 0.5))»\n\n(let [a «(halb 1.0)»] a)",
            "(defop halb [(x Float)] (* x 0.5))\n\n(defop halb2 [(x Float)] (* x 0.5))\n\n(let [a (halb 1.0) a2 (halb2 1.0)] a)",
        ),
        (
            "«(Control fader :range [0 1])»\n(control fader)",
            "(Control fader :range [0 1])\n(Control fader2 :range [0 1])\n(control fader)",
        ),
        (
            "«(Control fader :range [0 1])»\n(let [a «(control fader)»] a)",
            "(Control fader :range [0 1])\n(Control fader2 :range [0 1])\n(let [a (control fader) a2 (control fader2)] a)",
        ),
        // Two of which one calls the other one, and one that calls itself.
        (
            "«(defop halb [(x Float)] -> Float (* x 0.5))»\n«(defop viertel [(x Float)] -> Float (halb (halb x)))»\n(viertel 1.0)",
            "(defop halb [(x Float)] -> Float (* x 0.5))\n(defop viertel [(x Float)] -> Float (halb (halb x)))\n(defop halb2 [(x Float)] -> Float (* x 0.5))\n\n(defop viertel2 [(x Float)] -> Float (halb2 (halb2 x)))\n\n(viertel 1.0)",
        ),
        (
            "«(defop bis [(n Int)] -> Int (if (< n 1) 0 (bis (- n 1))))»\n(bis 2)",
            "(defop bis [(n Int)] -> Int (if (< n 1) 0 (bis (- n 1))))\n(defop bis2 [(n Int)] -> Int (if (< n 1) 0 (bis2 (- n 1))))\n\n(bis 2)",
        ),
        // Also where one calls one behind it, and each the other one.
        (
            "«(defop viertel [(x Float)] -> Float (halb (halb x)))»\n«(defop halb [(x Float)] -> Float (* x 0.5))»\n(viertel 1.0)",
            "(defop viertel [(x Float)] -> Float (halb (halb x)))\n(defop halb [(x Float)] -> Float (* x 0.5))\n(defop viertel2 [(x Float)] -> Float (halb2 (halb2 x)))\n\n(defop halb2 [(x Float)] -> Float (* x 0.5))\n\n(viertel 1.0)",
        ),
        (
            "«(defop gerade [(n Int)] -> Bool (if (< n 1) true (ungerade (- n 1))))»\n«(defop ungerade [(n Int)] -> Bool (if (< n 1) false (gerade (- n 1))))»\n(gerade 2)",
            "(defop gerade [(n Int)] -> Bool (if (< n 1) true (ungerade (- n 1))))\n(defop ungerade [(n Int)] -> Bool (if (< n 1) false (gerade (- n 1))))\n(defop gerade2 [(n Int)] -> Bool (if (< n 1) true (ungerade2 (- n 1))))\n\n(defop ungerade2 [(n Int)] -> Bool (if (< n 1) false (gerade2 (- n 1))))\n\n(gerade 2)",
        ),
        // An island takes a control in under the name of that.
        (
            "«(Control w)»\n«(defisland i :tick 60 :in [(w Float :from show :init 0.0)] :out [(m Float :init 0.0)] (send w -> m))»\n(port i m)",
            "(Control w)\n(Control w2)\n(defisland i :tick 60 :in [(w Float :from show :init 0.0)] :out [(m Float :init 0.0)] (send w -> m))\n(defisland i2 :tick 60 :in [(w2 Float :from show :init 0.0)] :out [(m Float :init 0.0)] (send w2 -> m))\n\n(port i m)",
        ),
        // The cases of an enum have names of their own, too.
        (
            "«(defenum Farbe (Rot) (Blau (w Float)))»\n(let [a «(Blau 1.0)» b «(is a Rot)»] b)",
            "(defenum Farbe (Rot) (Blau (w Float)))\n(defenum Farbe2 (Rot2) (Blau2 (w Float)))\n\n(let [a (Blau 1.0) b (is a Rot) a2 (Blau2 1.0) b2 (is a2 Rot2)] b)",
        ),
    ] {
        assert_put(from, "main", wanted);
    }
}

/// What stands on the top level needs no body to go into, and any node says into which file it goes.
#[test]
fn a_definition_goes_into_a_file() {
    let text = "(defop halb [(x Float)] -> Float (* x 0.5))";
    let graph = of_text(text).unwrap();
    let (clip, _) = graph.copy(text, &[0]).unwrap();
    let two = "(Control fader)\n\n;; ---\n(Control pegel)\n";
    for (into, beside, wanted) in [
        ("", None, "\n§"),
        (";; nothing yet\n", None, ";; nothing yet\n\n§"),
        (
            "(Control fader)\n",
            Some("(Control fader)"),
            "(Control fader)\n\n§\n",
        ),
        (
            two,
            Some("(Control fader)"),
            "(Control fader)\n\n§\n\n;; ---\n(Control pegel)\n",
        ),
        (
            two,
            Some("(Control pegel)"),
            "(Control fader)\n\n;; ---\n(Control pegel)\n\n§\n",
        ),
    ] {
        let graph = of_text(into).unwrap();
        let is_it = |of: &str| {
            graph
                .nodes
                .iter()
                .position(|node| into[node.range.clone()] == *of)
        };
        let beside = beside.map(|of| is_it(of).unwrap());
        let change = graph.paste(into, beside, &clip).unwrap();
        assert_eq!(change.text, wanted.replace('§', text));
    }
}

/// What cannot stand twice in a program is not put in again, and what belongs to a `sequence` not outside of it.
#[test]
fn what_stands_only_once_is_not_copied() {
    let finds = |code: &str| Refusal::Finds(code.to_string());
    let stays = |head: &str| Refusal::Stays(head.to_string());
    let stops = |why: &str| Refusal::Stops(why.to_string());
    for (from, why) in [
        (
            "(defrecord M (n Int))\n«(defop - [(a M) (b M)] -> M (M :n (- a.n b.n)))»\n(let [m (- (M :n 1) (M :n 2))] m.n)",
            Refusal::Taken("-".to_string()),
        ),
        (
            "(defrecord P (a Int))\n«(derive Eq P)»\n(sin 1.0)",
            finds("E-TYP-14"),
        ),
        ("«(use farben)»\n(sin 1.0)", stays("use")),
        (
            "(|> hell «(Control :default 1)»)\n(control hell)",
            stays("Control"),
        ),
        // Of a `raise` that nobody reads nothing says the type (FAIL-16).
        ("(+ 1 «(raise \"x\")»)", finds("E-TYP-01")),
        ("(sequence (wait 1.0) «(send 1.0 -> aus)»)", Refusal::Step),
        ("(sequence «(wait 1.0)» (send 1.0 -> aus))", Refusal::Step),
        (
            "(sequence (let [a «(wait-for (> 2 1))»] (send 1.0 -> aus)))",
            Refusal::Step,
        ),
        // Also deeper in it, what does something would do that in each tick.
        (
            "(sequence (|> (wait 0.05) (do «(send 2 -> p)»)))",
            Refusal::Step,
        ),
        (
            "(sequence (wait 0.05) (reset-when true «(send 1 -> p)»))",
            Refusal::Step,
        ),
        (
            "(sequence (wait 0.05) (for-each [x [1 2] :key x] «(send x -> p)»))",
            Refusal::Step,
        ),
        // The engine would not go on with this.
        (
            "«(Venue Foyer (Output wand :display 1))»\n1.0",
            stops("library: Venue"),
        ),
    ] {
        let (into, _) = marked(from, ['«', '»']);
        assert_eq!(put(from, &into, "main"), Err(why), "{from}");
    }
    // A declaration gets another name, also behind a prefix (MOD-22).
    let from =
        "(use files :as f)\n«(f/File a :file \"a.txt\" :type String :else \"x\")»\n(f/file a)";
    let (into, _) = marked(from, ['«', '»']);
    let line = "(f/File a :file \"a.txt\" :type String :else \"x\")\n";
    let wanted = into.replace(line, &[line, &line.replace(" a ", " a2 ")].concat());
    assert_eq!(put(from, &into, "main").as_deref(), Ok(&*wanted));
    // Two that call each other go into another program together.
    let from = "«(defop viertel [(x Float)] -> Float (halb (halb x)))»\n«(defop halb [(x Float)] -> Float (* x 0.5))»\n«(viertel 1.0)»";
    let wanted = "(defop viertel [(x Float)] -> Float (halb (halb x)))\n\n(defop halb [(x Float)] -> Float (* x 0.5))\n\n(let [viertel1 (viertel 1.0)] (sin 1.0))";
    assert_eq!(put(from, "(sin 1.0)", "main").as_deref(), Ok(wanted));
    // In another program nothing is called so, or an own sign can be the only one.
    let from = "(defop halb [(x Float)] -> Float (* x 0.5))\n«(halb 1.0)»";
    assert_eq!(
        put(from, "(sin 1.0)", "main"),
        Err(stops("unknown name: halb"))
    );
    let from = "(defrecord M (n Int))\n«(defop - [(a M) (b M)] -> M a)»\n(sin 1.0)";
    let into = "(defrecord M (n Int))\n(sin 1.0)";
    let wanted = "(defrecord M (n Int))\n(defop - [(a M) (b M)] -> M a)\n\n(sin 1.0)";
    assert_eq!(put(from, into, "main").as_deref(), Ok(wanted));
}

/// The nodes that lie in a region and could be copied together.
fn within(graph: &Graph, region: usize) -> Vec<usize> {
    let inner = graph.nodes[region].inner.iter().copied();
    inner.filter(|&node| graph.is_one_to_choose(node)).collect()
}

/// In every third program of the specification one can copy all nodes of a region and put them in beside themselves and into the
/// other regions. The text can be read then and holds all that it held, each copy is what it was copied from, and the wires
/// between the copies are those between the nodes.
#[test]
fn copies_are_joined_as_the_nodes_are() {
    let (counts, wrong) = tried(3, joined);
    let some = wrong.iter().step_by(wrong.len().div_ceil(8).max(1));
    let some: Vec<&str> = some.map(String::as_str).collect();
    assert!(
        wrong.is_empty(),
        "{}: {}",
        wrong.len(),
        some.join("\n----\n")
    );
    let [put, others, wires] = counts;
    assert!(
        put > 300 && others > 50 && wires > 100,
        "{put} {others} {wires}"
    );
}

/// Counts what is tried with some of the programs, of each so many one, and collects what is wrong with them.
fn tried(
    each: usize,
    tries: impl Fn(&mut dyn Iterator<Item = &String>) -> ([usize; 3], Vec<String>) + Sync,
) -> ([usize; 3], Vec<String>) {
    let programs = programs();
    let chosen = programs.iter().filter(|(k, _)| k % each == 0);
    let chosen: Vec<&String> = chosen.map(|(_, text)| text).collect();
    let (chosen, tries) = (&chosen, &tries);
    let parts = thread::scope(|scope| {
        let threads = (0..4).map(|part| {
            let mut own = chosen.iter().copied().skip(part).step_by(4);
            scope.spawn(move || tries(&mut own))
        });
        let threads: Vec<_> = threads.collect();
        let parts = threads.into_iter().map(|of| of.join().expect("no panic"));
        parts.collect::<Vec<_>>()
    });
    let (mut counts, mut wrong) = ([0; 3], Vec::new());
    for (own, of) in parts {
        (0..3).for_each(|k| counts[k] += own[k]);
        wrong.extend(of);
    }
    (counts, wrong)
}

fn joined(programs: &mut dyn Iterator<Item = &String>) -> ([usize; 3], Vec<String>) {
    let (mut put, mut others, mut wires) = (0, 0, 0);
    let mut wrong: Vec<String> = Vec::new();
    for text in programs {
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
                let Ok(change) = graph.paste(text, Some(goal), &clip) else {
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
                    // stands for what is in it, and a function says for which input it is. A copy of a name has another
                    // number, also before a field.
                    let bare = |of: &Node| {
                        let bare = |word: &str| {
                            if word.trim_start_matches('-').starts_with(char::is_numeric) {
                                return word.to_string();
                            }
                            let (name, field) = word.split_once('.').unwrap_or((word, ""));
                            let name = name.trim_end_matches(char::is_numeric);
                            format!("{name}.{field}")
                        };
                        let words = of.title.split_whitespace().map(bare);
                        words.collect::<Vec<_>>().join(" ")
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
    ([put, others, wires], wrong)
}

/// The value of each tick, and how many effects there are in all of them.
type Ticks = (Vec<Option<Value>>, usize);

/// What the engine says to a program: what it gives in some ticks and how many effects it has, or the errors.
fn computed(text: &str) -> Option<Result<Ticks, Vec<Finding>>> {
    match run(&Program::new(text), &Recording::ticks(3)) {
        Outcome::Values { ticks, .. } => {
            let effects = ticks.iter().map(|of| of.effects.len()).sum();
            Some(Ok((
                ticks.into_iter().map(|of| of.value).collect(),
                effects,
            )))
        }
        Outcome::Error { findings } => Some(Err(findings)),
        _ => None,
    }
}

/// A copy beside changes nothing of what is there: each node of a program by itself, and all that stands on the sheet at
/// once. The program goes on to give the same values.
#[test]
fn a_program_gives_the_same_beside_a_copy() {
    let ([nodes, forms, refused], wrong) = tried(EACH, beside);
    let some: Vec<&str> = wrong.iter().take(8).map(String::as_str).collect();
    assert!(
        wrong.is_empty(),
        "{}: {}",
        wrong.len(),
        some.join("\n----\n")
    );
    assert!(
        nodes > 1000 && forms > 100 && refused < 10,
        "{nodes} {forms} {refused}"
    );
}

fn beside(programs: &mut dyn Iterator<Item = &String>) -> ([usize; 3], Vec<String>) {
    let (mut nodes, mut forms, mut refused) = (0, 0, 0);
    let mut wrong: Vec<String> = Vec::new();
    for text in programs {
        let (Ok(graph), Some(Ok(before))) = (of_text(text), computed(text)) else {
            continue;
        };
        // A gesture knows one version of a program.
        if text.contains(";; ===") {
            continue;
        }
        let chosen = (0..graph.nodes.len()).filter(|&node| graph.is_one_to_choose(node));
        let (sheet, inner): (Vec<usize>, Vec<usize>) =
            chosen.partition(|&node| graph.nodes[node].parent.is_none());
        // What an island sends is no effect of the program, and still another one reads it.
        let sends = |node: &usize| {
            let words = &text[graph.nodes[*node].range.clone()];
            ["(send", "(emit"].iter().any(|word| words.contains(word))
        };
        let inner = inner.into_iter().filter(|node| !sends(node));
        let mut all: Vec<Vec<usize>> = inner.chain(sheet.clone()).map(|node| vec![node]).collect();
        all.push(sheet);
        for of in all.into_iter().filter(|of| !of.is_empty()) {
            // The innermost region that has a body, as the window does.
            let parent = |&node: &usize| graph.nodes[node].parent;
            let mut around = std::iter::successors(parent(&of[0]), parent);
            let region = around.find(|&node| graph.has_a_body(node));
            let copied = graph.copy(text, &of);
            let change =
                copied.and_then(|(clip, _)| graph.paste(text, region.or(Some(of[0])), &clip));
            let change = match change {
                Ok(change) => change,
                // An own sign cannot be there twice for the same types. A name can always be another one.
                Err(Refusal::Taken(name)) if !name.starts_with(char::is_alphabetic) => continue,
                // What can stand only once, belongs to something else, or would stop the program.
                Err(Refusal::Finds(_) | Refusal::Stays(_) | Refusal::Step | Refusal::Stops(_)) => {
                    continue;
                }
                Err(_) => {
                    refused += 1;
                    continue;
                }
            };
            match region {
                Some(_) => nodes += 1,
                None => forms += 1,
            }
            // Where the copy does something, too, there are more effects.
            let is_alike = match computed(&change.text) {
                Some(Ok((values, effects))) => {
                    effects >= before.1 && format!("{values:?}") == format!("{:?}", before.0)
                }
                _ => false,
            };
            if !is_alike {
                wrong.push(format!("{text}\nbecomes\n{}", change.text));
            }
        }
    }
    ([nodes, forms, refused], wrong)
}
