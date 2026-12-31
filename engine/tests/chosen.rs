//! What one does with the nodes that are chosen in the graph (`fugator::graph`). The texts here are what the text is to be
//! afterwards; what a program gives is stated nowhere (AGENTS.md rule 30).

use std::collections::BTreeMap;
use std::ops::Range;

use fugator::edit::{Change, Refusal};
use fugator::graph::{Entry, Graph, Kind, of_text};
use fugator::{Finding, Outcome, Program, Recording, Tick, run};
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
        (
            "(hold-when (< 2 t) «(+ t 1)» :init 0)",
            "(hold-when (< 2 t) _ :init 0)",
        ),
        (
            "«(sequence (stay (sin 1.0) :for 1.0) (stay (cos 1.0)))»",
            "_",
        ),
        (
            "(sequence «(if c (wait 1) (stay (sin 1)))» (stay 2))",
            "(sequence (stay 2))",
        ),
        (
            "(sequence (|> t (+ 1) «(wait)») (stay 2))",
            "(let [add1 (|> t (+ 1))] (sequence (stay 2)))",
        ),
        (
            "(sequence (do (|> t (+ 1) «(send -> p)») (stay 3)) (stay 2))",
            "(let [add1 (|> t (+ 1))] (sequence (do (stay 3)) (stay 2)))",
        ),
    ] {
        assert_eq!(deleted(marked, false).as_deref(), Ok(after), "{marked}");
    }
}

/// On the top level each expression of `main` is a body of its own, so what is nested in one that goes comes to the last one
/// that stays.
#[test]
fn what_is_nested_on_the_top_level_stays() {
    for (marked, after) in [
        ("«(* 2 (+ 1 1))»\n3", "(let [add1 (+ 1 1)] 3)"),
        ("1\n«(* 2 (+ 1 1))»\n3", "1\n(let [add1 (+ 1 1)] 3)"),
        ("«(* 2 «(+ 1 1)»)»\n3", "3"),
        // What a chain hands on is nested in its last stage.
        ("(|> 1 (+ 1) «(* 2)»)\n3", "(let [add1 (|> 1 (+ 1))] 3)"),
        (
            "1\n(|> (sin 1) (+ (cos 1)) «(* 2 (tan 1))»)\n3",
            "1\n(let [add1 (|> (sin 1) (+ (cos 1))) tan1 (tan 1)] 3)",
        ),
        // The last one goes itself where it has an effect.
        (
            "(output wand a)\n«(output boden (blur a))»",
            "(let [blur1 (blur a)] (output wand a))",
        ),
        (
            "«(output wand (blur a))»\n«(output boden (tint a))»\n(output decke a)",
            "(let [tint1 (tint a) blur1 (blur a)] (output decke a))",
        ),
        // One that stays is the last one, and it has names already.
        (
            "«(* 2 (+ 1 1))»\n(let [a 1\n      b 2]\n  (+ a b))",
            "(let [a 1\n      b 2\n      add1 (+ 1 1)]\n  (+ a b))",
        ),
        // One of them would hide what is meant.
        (
            "(defop f [(x Int)] -> Int x)\n«(* 2 (f 1))»\n(let [f 2] f)",
            "(defop f [(x Int)] -> Int x)\n(let [f1 (f 1)] (let [f 2] f))",
        ),
        // Of several that go none takes up what was nested in another one.
        (
            "(output decke a)\n«(output wand (blur a))»\n«(output boden (tint a))»",
            "(let [tint1 (tint a) blur1 (blur a)] (output decke a))",
        ),
        (
            "«(output decke a)»\n«(output wand (blur a))»",
            "(let [blur1 (blur a)] _)",
        ),
        // So a `let` goes in which one of several was all there was.
        (
            "(output decke a)\n(let [b (blur a)\n      c (tint b)]\n  «(output wand (fade b c))»)",
            "(let [b (blur a)\n      c (tint b)\n      fade1 (fade b c)]\n  (output decke a))",
        ),
        (
            "(let [b (blur a)] (let [c (tint b)] «(output wand c)»))\n(let [b 1] (output decke b))",
            "(let [b (blur a)] (let [c (tint b)] (let [b 1] (output decke b))))",
        ),
        ("(let [b 1] «(* b 2)»)\n3", "(let [b 1] 3)"),
        // With all that is said in it, and also where it stands behind the others.
        (
            "(output decke a)\n\n; Nebel\n(let [; dicht\n      b (blur a) ; weich\n      ; blau\n      c (tint b)]\n    «(output wand c)»)",
            "(let [; dicht\n      b (blur a) ; weich\n      ; blau\n      c (tint b)]\n    (output decke a))\n\n; Nebel\n",
        ),
        // An inner name can hide another one that is read outside of it.
        (
            "(defop f [] -> Int 5)\n(let [a (f)] (let [f 2] «(output wand (+ a f))»))\n3",
            "(defop f [] -> Int 5)\n(let [a (f)] (let [f 2 add1 (+ a f)] 3))",
        ),
        (
            "(let [b 1] «(output wand b)»)\n(let [c 2\n      d 3]\n  (output decke c d))",
            "(let [b 1]\n  (let [c 2\n        d 3]\n    (output decke c d)))",
        ),
        // Not where its names mean something else there, and not where nothing stays beside it.
        (
            "(let [b (blur a)] «(output wand b)»)\n(output decke b)",
            "(let [b (blur a)] _)\n(output decke b)",
        ),
        (
            "(let [n (+ (prev n 0) 1)] «(output wand n)»)\n(let [n (+ (prev n 0) 2)] (output decke n))",
            "(let [n (+ (prev n 0) 1)] _)\n(let [n (+ (prev n 0) 2)] (output decke n))",
        ),
        (
            "(let [b 1] «(output wand b)»)\n(let [b (let [c b] 1)] (output decke b))",
            "(let [b 1] _)\n(let [b (let [c b] 1)] (output decke b))",
        ),
        (
            "(let [b (blur a)] «(output wand b)»)",
            "(let [b (blur a)] _)",
        ),
        // A declaration that is written as a chain is none of the expressions.
        (
            "(output decke hell)\n«(output wand (blur a))»\n(|> hell (Control :default 1))",
            "(let [blur1 (blur a)] (output decke hell))\n(|> hell (Control :default 1))",
        ),
        (
            "«(output wand (blur a))»\n(|> hell (Control :default 1))",
            "(let [blur1 (blur a)] _)\n(|> hell (Control :default 1))",
        ),
        // Without another one a hole stays in its place.
        ("«(* 2 (+ 1 1))»", "(let [add1 (+ 1 1)] _)"),
        ("1\n«(* 2 (+ 1 1))»", "1\n(let [add1 (+ 1 1)] _)"),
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
        // An effect gives nothing, so nothing goes on.
        (
            "(let [a (noise t)] «(output wand a)» (output boden a))",
            "(let [a (noise t)] (output boden a))",
        ),
        // Nor does a step of a `sequence`, wherever it stands, and for a value there is no place.
        (
            "(sequence (stay 1 :for 1.0) «(stay a)»)",
            "(sequence (stay 1 :for 1.0) _)",
        ),
        (
            "(sequence (repeat :times 2 «(stay a :for 1.0)»))",
            "(sequence (repeat :times 2 _))",
        ),
        (
            "(sequence (if c (do (send 1 -> p) «(wait t)») (stay 2)))",
            "(sequence (if c (do (send 1 -> p)) (stay 2)))",
        ),
        (
            "(sequence (let [a «(wait-for (g x))»] (send a -> p)))",
            "(sequence (let [a (g x)] (send a -> p)))",
        ),
        // A `sequence` with a value leaves none of its steps outside.
        ("«(sequence (if c (stay a) (stay b)))»", "_"),
        (
            "(mix «(sequence (stay a :for 1.0) (stay b))» 2)",
            "(mix _ 2)",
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
        // Two that read each other go together, or not at all.
        (
            "«(defop f [] -> Float (g))»\n«(defop g [] -> Float (f))»\n(sin 1)",
            Ok("(sin 1)"),
        ),
        (
            "«(defop f [] -> Float (g))»\n(defop g [] -> Float (f))\n(sin 1)",
            read("f"),
        ),
        // What stands above an empty line is said of something else.
        (
            "(sin 1)\n; laut\n\n; leise\n\n; weich\n«(defop f [] -> Float 1.0)»\n(cos 1)",
            Ok("(sin 1)\n; laut\n\n; leise\n\n(cos 1)"),
        ),
        (
            "; Licht\n\n; weich\n«(defop f [] -> Float 1.0)»\n(cos 1)",
            Ok("; Licht\n\n(cos 1)"),
        ),
        // A chain can declare something, too, and nothing says who reads it.
        (
            "(|> hell «(Control :default 1)»)\n(control hell)",
            Err(Refusal::Stays("Control".to_string())),
        ),
        (
            "(defrecord P (a Int))\n(|> pi «(P)»)",
            Ok("(defrecord P (a Int))\n_"),
        ),
        // The checker says which `+` a call takes, and it is another one.
        (
            "(defrecord M (n Int))\n(defrecord S (n Int))\n«(defop + [(a M) (b M)] -> M a)»\n(defop + [(a S) (b S)] -> S b)\n(+ (S :n 1) (S :n (+ 1 1)))",
            Ok(
                "(defrecord M (n Int))\n(defrecord S (n Int))\n(defop + [(a S) (b S)] -> S b)\n(+ (S :n 1) (S :n (+ 1 1)))",
            ),
        ),
        // A string and a line of a script say nothing of what stands below them.
        (
            "(Control a :default \"x\n; y\")\n«(defop f [] -> Float 1.0)»\n(sin 1)",
            Ok("(Control a :default \"x\n; y\")\n(sin 1)"),
        ),
        (
            "(sin 1)\n;; @ 5 tuer 1\n«(defop f [] -> Float 1.0)»\n",
            Ok("(sin 1)\n;; @ 5 tuer 1\n"),
        ),
        (
            "«(use farben)»\n(sin 1)",
            Err(Refusal::Stays("use".to_string())),
        ),
    ] {
        let after = after.map(str::to_string);
        assert_eq!(deleted(marked, false), after, "{marked}");
    }
}

/// What only types know the checker says, and what nobody knows stays.
#[test]
fn what_types_need_stays() {
    for marked in [
        "(defrecord P (a Int))\n«(derive Eq P)»\n(= (P :a 1) (P :a 1))",
        "(defrecord Meter (n Float))\n«(defop + [(a Meter) (b Meter)] -> Meter (Meter :n (+ a.n b.n)))»\n(+ (Meter :n 1.0) (Meter :n 2.0))",
        "«(Venue Foyer (Output wand :size (px 16 16)))»\n(Touch tisch :output wand)\n(sin 1)",
        // The second would take the call without a word.
        "«(defop f [(a Int)] -> Int 1)»\n(defop f [(a Float)] -> Int 2)\n(f 1)",
        "(defop f [(a Float)] -> Int 2)\n«(defop f [(a Int)] -> Int 1)»\n(f 1)",
        // An own sign holds in every module (SIGN-04), and the 1 can be a `Float`, too (SIGN-06).
        "(module b)\n(use d)\n«(defop + [(a Int) (b M)] -> M b)»\n(let [m (+ 1 (M :n 2))] m.n)\n;; ---\n(module d)\n(defrecord M (n Int))\n(defop + [(a Float) (b M)] -> M (M :n 0))",
        // With a hole in the program its errors do not say all.
        "(defrecord P (a Int))\n«(derive Eq P)»\n(= (P :a _) (P :a 1))",
        "(defrecord Meter (n Float))\n«(defop + [(a Meter) (b Meter)] -> Meter (Meter :n (+ a.n b.n)))»\n(+ (Meter :n _) (Meter :n 2.0))",
    ] {
        let after = deleted(marked, false);
        assert!(after.is_err(), "{marked}\n{after:?}");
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

/// Whether a word stands elsewhere, too, than at the head of a call or behind `defop`: as where it gets another name, by which
/// it is called then.
fn is_a_value(text: &str, word: &str) -> bool {
    let is_apart = |c: char| c.is_whitespace() || "()[]{}".contains(c);
    text.match_indices(word).any(|(at, _)| {
        let (before, behind) = (&text[..at], &text[at + word.len()..]);
        let is_whole = before.ends_with(is_apart) && !behind.starts_with(|c| !is_apart(c));
        is_whole && !before.ends_with('(') && !before.trim_end().ends_with("defop")
    })
}

/// The codes of the errors that the checker finds in a program; none where the engine cannot say them.
fn errors(text: &str) -> Option<Vec<String>> {
    let findings = match run(&Program::new(text), &Recording::ticks(0)) {
        Outcome::Error { findings } | Outcome::Values { findings, .. } => findings,
        _ => return None,
    };
    let errors = findings.into_iter().filter(Finding::is_error);
    Some(errors.map(|of| of.code).collect())
}

/// Over the programs of the specification, one node or several of each: they are gone in the graph of the new text, and every
/// other one is there that lies in none of them.
#[test]
fn no_other_node_goes() {
    let (mut gone, mut refused, mut asked, mut wrong) = (0, 0, 0, 0);
    for (k, text) in programs().iter().filter(|(k, _)| k % 3 == 0) {
        let mut chance = Chance(*k as u64);
        let Ok(graph) = of_text(text) else { continue };
        // A gesture knows one version of a program.
        let is_one = |&node: &usize| graph.is_one_to_choose(node);
        let is_of_several = text.contains(";; ===");
        let ones: Vec<usize> = (0..graph.nodes.len()).filter(is_one).collect();
        let ones = if is_of_several { Vec::new() } else { ones };
        if ones.is_empty() {
            continue;
        }
        let before = heads(text);
        let has_a_hole = graph.nodes.iter().any(|of| {
            let is_open = of.inputs.iter().any(|input| input.of == Entry::Hole);
            is_open || of.title == "_"
        });
        for goes_on in [false, true] {
            let count = 1 + chance.below(3);
            let nodes: Vec<usize> = (0..count).map(|_| ones[chance.below(ones.len())]).collect();
            let change = match graph.delete(text, &nodes, goes_on) {
                Ok(change) => change,
                // Something reads a form, or nobody can say who would miss it.
                Err(Refusal::Read(_) | Refusal::Stays(_) | Refusal::Finds(_)) => continue,
                Err(_) => {
                    refused += 1;
                    continue;
                }
            };
            holds(text, &change);
            // Where a hole stays it can lack what somebody needs, but no form comes to stand where it does not belong.
            if errors(text) == Some(Vec::new()) {
                let found = errors(&change.text).unwrap_or_default();
                // What goes on can have another type, but no value stands for a step, and no step anywhere else.
                let mut steps = found.iter();
                let is_misplaced = steps.any(|of| ["E-ABLAUF-01", "E-ABLAUF-03"].contains(&&**of));
                assert!(!is_misplaced, "{nodes:?} of\n{text}\n{}", change.text);
                // A port can lack what was sent to it, and a hole that goes no longer keeps back that nothing says how large
                // a picture is (FIND-17).
                let is_known = |of: &String| match of.as_str() {
                    "E-PORT-03" => before.contains_key("send"),
                    "E-GROESSE-02" => has_a_hole,
                    _ => false,
                };
                asked += usize::from(!goes_on);
                wrong += usize::from(!goes_on && !found.iter().all(is_known));
            }
            let after = heads(&change.text);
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
            // What called a function that is gone calls a hole now, also what is in it.
            let named = nodes.iter().flat_map(|&node| &graph.nodes[node].names);
            let named = named.flat_map(|of| of.split(['[', ']', ' ']));
            let named: Vec<&str> = named.collect();
            let is_called = |head: &str| {
                let outer = head.split('.').next().unwrap_or(head);
                named.contains(&head) || named.contains(&outer)
            };
            for (head, count) in stay.into_iter().filter(|(head, _)| !is_called(head)) {
                assert!(
                    after.get(head).is_some_and(|&of| of >= count),
                    "{head} {}",
                    says()
                );
            }
            // A `let` that is written wrong is such a call, too, and the gesture writes one itself for what gets a name.
            let is_gone = |k: &usize| nodes.contains(k) && graph.nodes[*k].title != "let";
            for node in calls.filter(is_gone) {
                let head = graph.nodes[node].title.as_str();
                // Where such a name goes, the word itself stands at the calls.
                if is_a_value(text, head) {
                    continue;
                }
                assert!(after.get(head) < before.get(head), "{head} {}", says());
            }
            gone += 1;
        }
    }
    assert!(gone > 5000 && refused < 10, "{gone} {refused}");
    assert!(asked > 1500 && wrong < 5, "{asked} {wrong}");
}

/// What a program gives in some ticks; none where the engine does not compute it.
fn values(text: &str) -> Option<Vec<Tick>> {
    match run(&Program::new(text), &Recording::ticks(3)) {
        Outcome::Values { ticks, .. } => Some(ticks),
        _ => None,
    }
}

/// Whoever takes a form out of a program that has no error has none afterwards, and where it was a definition, the program
/// gives what it gave: the definition was one that nothing needed.
#[test]
fn a_program_needs_nothing_that_goes() {
    let (mut gone, mut same) = (0, 0);
    for (_, text) in programs().iter().filter(|(k, _)| k % 3 == 0) {
        let Ok(graph) = of_text(text) else { continue };
        if errors(text) != Some(Vec::new()) {
            continue;
        }
        let nodes = 0..graph.nodes.len();
        let is_one = |&node: &usize| graph.nodes[node].parent.is_none();
        let forms = nodes.filter(|node| is_one(node) && graph.is_one_to_choose(*node));
        for form in forms {
            let Ok(change) = graph.delete(text, &[form], false) else {
                continue;
            };
            holds(text, &change);
            let new = &change.text;
            assert!(errors(new).is_none_or(|of| of.is_empty()), "{text}\n{new}");
            gone += 1;
            // An island and a device do something by themselves.
            if graph.nodes[form].kind == Kind::Definition
                && let (Some(before), Some(after)) = (values(text), values(new))
            {
                assert!(before == after, "{text}\n{new}");
                same += 1;
            }
        }
    }
    assert!(gone > 60 && same > 20, "{gone} {same}");
}
