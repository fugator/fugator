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
const EACH: usize = 12;

/// Of how many of those that say what an operator does one is tried for the calls that it has itself, as they are few.
const EACH_WITH_CALLS: usize = 3;

/// Programs that are always tried beside these, as nobody knows what the chosen ones hold: a new example moves the choice.
/// In the first, a number that others hold is not finite in the second tick; in the second, a value is missing that only a
/// branch would need that is not taken; in the third, it could be.
const ALWAYS: [&str; 3] = [
    "(let [n (+ 1.0 (prev n 0.0)) a (/ 1.0 (- 2.0 n)) b (+ a (prev a 0.0))] (+ a b))",
    "(let [n 1 a (raise \"no\")] (if (= n 1) 0 a))",
    "(let [n 1 a (first! [1])] (if (= n 1) 0 a))",
];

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
        // What a step computes begins with it, and so does what it reads (STEP-37).
        (
            "(sequence (repeat (stay «(if (entered?) 1 2)» :for 0.5)))",
            "(defop group1 [(entered1 Bool)] -> Int (if entered1 1 2))\n\n\
             (sequence (repeat (stay (let [entered1 (entered?)] (group1 entered1)) :for 0.5)))",
        ),
        (
            "(defop f [(b Bool)] -> Unit (sequence (wait-for b)))\n(sequence (wait 1) «(f (entered?))»)",
            "(defop f [(b Bool)] -> Unit (sequence (wait-for b)))\n\
             (defop group1 [(entered1 Bool)] -> Unit (f entered1))\n\n\
             (sequence (wait 1) (let [entered1 (entered?)] (group1 entered1)))",
        ),
        // A name in a `let` of a `sequence` is computed when that comes to the `let`, and one outside in each tick (STEP-22).
        (
            "(let [t (count 3)]\n  (sequence\n    (let [a 1] (wait 1) (stay «(+ a (* t 2))»))))",
            "(defop group1 [(a Int) (mul1 Int)] -> Int (+ a mul1))\n\n\
             (let [t (count 3)]\n  (sequence\n    (let [a 1] (wait 1) (stay (let [mul1 (* t 2)] (group1 a mul1))))))",
        ),
        (
            "(let [t (count 3)]\n  (sequence\n    (let [a 1] (repeat :times 2 (wait 1) (stay «(+ a (* t 2))»)))))",
            "(defop group1 [(a Int) (mul1 Int)] -> Int (+ a mul1))\n\n\
             (let [t (count 3)]\n  (sequence\n    (let [a 1] (repeat :times 2 (wait 1) (stay (let [mul1 (* t 2)] (group1 a mul1)))))))",
        ),
        (
            "(defop k [(x Int)] -> Unit (send x -> p))\n\
             (sequence (wait 1) (k (|> (if (entered?) 1 2) (+ 1) «(* 2)»)))",
            "(defop k [(x Int)] -> Unit (send x -> p))\n(defop group1 [(add1 Int)] -> Int (|> add1 (* 2)))\n\n\
             (sequence (wait 1) (let [add1 (|> (if (entered?) 1 2) (+ 1))] (k (group1 add1))))",
        ),
        // A later condition of a `cond` is computed only where those before it do not hold (COND-04).
        (
            "(let [t (count 3)] (cond ((< t 1) 0) («(< (smooth (float t) 1.0) 2.0)» 1) :else 2))",
            "(defop group1 [(smooth1 Float)] -> Bool (< smooth1 2.0))\n\n\
             (let [t (count 3)] (cond ((< t 1) 0) ((let [smooth1 (smooth (float t) 1.0)] (group1 smooth1)) 1) :else 2))",
        ),
        // An `xfade` reads the weights of a Control only where that stands in it (CUE-29), so it goes along.
        (
            "(Control a :default true)\n(+ «(xfade (control a) (true 0.0) (false (sin 1.0)))» 1.0)",
            "(Control a :default true)\n\
             (defop group1 [] -> Float (xfade (control a) (true 0.0) (false (sin 1.0))))\n\n(+ (group1) 1.0)",
        ),
        // The checker knows what these give under the form for which they stand (COND-04, FAIL-22, REWRITE-03).
        (
            "(let [t (count 3)] (+ «(cond ((< t 1) 0) :else 2)» 1))",
            "(defop group1 [(less1 Bool)] -> Int (cond (less1 0) :else 2))\n\n\
             (let [t (count 3) less1 (< t 1)] (+ (group1 less1) 1))",
        ),
        (
            "(let [t (count 3)] (+ «(try (first! [t]) :else 0)» 1))",
            "(defop group1 [(t Int)] -> Int (try (first! [t]) :else 0))\n\n(let [t (count 3)] (+ (group1 t) 1))",
        ),
        // Under a name a `prev` would hold it also in the tick of the `:reset` (PREV-15).
        (
            "(let [t (count 3)] «(prev (* t 10) 0 :reset (= t 3))»)",
            "(defop group1 [(t Int)] -> Int (prev (* t 10) 0 :reset (= t 3)))\n\n(let [t (count 3)] (group1 t))",
        ),
        // A type of another module has its prefix.
        (
            "(use fx :as g)\n(let [a (g/paar 1.0)] (+ «(g/hell a)» 1.0))\n;; ---\n(module fx)\n(defrecord Paar (x Float))\n\
             (defop paar [(x Float)] -> Paar (Paar :x x))\n(defop hell [(p Paar)] -> Float p.x)",
            "(use fx :as g)\n(defop group1 [(a g/Paar)] -> Float (g/hell a))\n\n\
             (let [a (g/paar 1.0)] (+ (group1 a) 1.0))\n;; ---\n(module fx)\n(defrecord Paar (x Float))\n\
             (defop paar [(x Float)] -> Paar (Paar :x x))\n(defop hell [(p Paar)] -> Float p.x)",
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
        // What a name of the library gives there since its context ran last is computed at the call, not in a branch.
        (
            "(defop f [(x Duration)] -> Duration (if (< 1 2) x 0.0s))\n",
            "(let [a «(f tick-dt)»] a)",
            "(let [x tick-dt a (if (< 1 2) x 0.0s)] a)",
        ),
        (
            "(defop frisch [] -> Bool (entered?))\n(defop f [(x (Fn [] Bool))] -> Bool (if (< 1 2) (x) false))\n",
            "(let [a «(f frisch)»] a)",
            "(let [x frisch a (if (< 1 2) (x) false)] a)",
        ),
        (
            "(defop f [(b Bool) (x Float)] -> Float (every-when b x))\n",
            "(let [a «(f true tick-rate)»] a)",
            "(let [x tick-rate a (every-when true x)] a)",
        ),
        // What keeps a value or has an effect stays in the step for which it is computed.
        (
            "(defop f [] -> Int (let [n (+ (prev n 0) 1)] n))\n(defop k [(x Int)] -> Unit (send x -> p))\n",
            "(sequence (wait 1) (k «(f)»))",
            "(sequence (wait 1) (let [n (+ (prev n 0) 1)] (k n)))",
        ),
        // Under a name the value of a Control has no weights (CUE-29), as in the parameter.
        (
            "(Control a :default true)\n(defop f [(x Bool)] -> Float (xfade x (true 0.0) (false 1.0)))\n",
            "(+ «(f (control a))» 1.0)",
            "(let [x (control a)] (+ (xfade x (true 0.0) (false 1.0)) 1.0))",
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
        (
            "(let [n 1] (cond ((< n 0) 1) ((< «(prev n 0)» 1) 2) :else 3))",
            Refusal::Before(name("n")),
        ),
        (
            "(let [n 1] (sequence (wait 1) (if (< «(prev n 0)» 1) (stay 1) (stay 2))))",
            Refusal::Before(name("n")),
        ),
        (
            "(let [t (count 3)] (prev «(prev t 0)» 0 :reset (= t 3)))",
            Refusal::Before(name("t")),
        ),
        (
            "(Control a :default true)\n(xfade «(control a)» (true 0.0) (false 1.0))",
            Refusal::Fades,
        ),
        // The place of a texel has no type that a signature could name.
        (
            "(generate (rel 1.0) (fn [p] «(* p.uv.x 2.0)»))",
            Refusal::Type(name("p")),
        ),
    ] {
        assert_eq!(group(text), Err(why), "{text}");
    }
    let becomes = Refusal::Becomes(name("Int"), name("Float"));
    for (text, why) in [
        // Where a `Float` is needed 7 and 2 are some, and where nothing is they are none (NUM-08), also behind a name.
        (
            "(defop f [] -> Float (/ 7 2))\n(let [a «(f)»] a)",
            becomes.clone(),
        ),
        (
            "(defop f [(x Float)] -> Bool (< 3 (/ x 2)))\n(let [n 7] «(f n)»)",
            becomes.clone(),
        ),
        (
            "(defop f [] -> Float (let [k 7] k))\n(let [a (/ «(f)» 2)] a)",
            becomes.clone(),
        ),
        (
            "(defop f [(x Float)] -> Bool (< x 9))\n(let [n 7] (list (< 3 (/ n 2)) «(f n)»))",
            becomes,
        ),
        // What a signature says of an input reads its names where that stands.
        (
            "(defop f [:x (x Float :default (* 2.0 pi))] -> Float (+ x 1.0))\n(let [pi 1.0] (+ pi «(f)»))",
            Refusal::Taken(name("pi")),
        ),
        (
            "(defop f [:x (x Float :default pi)] -> Float (+ x 1.0))\n(let [pi 1.0] (+ pi «(f)»))",
            Refusal::Taken(name("pi")),
        ),
        // A `prev` holds what the call gave when it was computed last, and of a name what that was a tick before.
        (
            "(defop f [(x Int)] -> Int x)\n(let [n 1] (if (< n 2) (prev «(f n)» 0) 0))",
            Refusal::Before(name("n")),
        ),
        (
            "(Control a :default true)\n(defop f [] -> Bool (control a))\n(xfade «(f)» (true 0.0) (false 1.0))",
            Refusal::Fades,
        ),
    ] {
        assert_eq!(dissolve(text), Err(why), "{text}");
    }
}

/// Whoever looks back at a name holds its last value where the new one is not finite (FINITE-16). Where that goes into a
/// definition, and others read the name, it is said.
#[test]
fn who_holds_a_value_is_said() {
    for (text, beside) in [
        ("(let [a (sin 0.5) b LAST] (+ a b))", &[Beside::Finite][..]),
        // Others hold it, too, or nobody else reads it, or it cannot be a number that is not finite.
        ("(let [a (sin 0.5) b LAST] (+ a b (prev a 1.0)))", &[]),
        ("(let [a (sin 0.5) b LAST] b)", &[]),
        ("(let [a (int 0.5) b LAST] (+ a b))", &[]),
    ] {
        let text = text.replace("LAST", "«(+ a «(prev a _)»)»");
        let (text, nodes) = marked(&text);
        let of = of_text(&text).unwrap().group(&Program::new(&text), &nodes);
        assert_eq!(of.unwrap().beside, beside, "{text}");
    }
}

/// And where the call of one that looks back is dissolved, as the name itself is looked back at then.
#[test]
fn who_holds_a_value_is_said_on_the_way_back() {
    let definition = "(defop f [(x Float)] -> Float (+ x (prev x 0.0)))\n";
    for (text, beside) in [
        (
            "(let [a (sin 0.5) b «(f a)»] (+ a b))",
            &[Beside::Finite][..],
        ),
        ("(let [a (sin 0.5) b «(f a)»] (+ a b (prev a 1.0)))", &[]),
        ("(let [a (sin 0.5) b «(f a)»] b)", &[]),
        ("(let [a (sin 0.5) b «(f (* 2.0 a))»] (+ a b))", &[]),
    ] {
        let (text, nodes) = marked(&format!("{definition}{text}"));
        let graph = of_text(&text).unwrap();
        let (_, says) = graph.dissolve(&Program::new(&text), nodes[0]).unwrap();
        assert_eq!(says, beside, "{text}");
    }
}

/// The numbers of `random` hang on where it stands (RAND-04), also where the place of the call is that of the copy.
#[test]
fn other_random_numbers_are_said() {
    let (text, nodes) = marked("(defop f [] -> Float (random))\n(let [a «(f)»] a)");
    let graph = of_text(&text).unwrap();
    let (_, says) = graph.dissolve(&Program::new(&text), nodes[0]).unwrap();
    assert_eq!(says, [Beside::Random]);
}

/// What a tick sends comes in the order of the text (EFFECT-14, EFFECT-15). A node that gets a name goes before what is sent
/// before it, and what goes into a call is sent before what its definition sends.
#[test]
fn another_order_of_effects_is_said() {
    let head = "(defop f [(k Int)] -> Int (send k -> p) k)\n(defop g [(k Int)] -> Int (+ k 1))\n";
    let effects = &[Beside::Effects][..];
    for (text, beside) in [
        ("(do (send 1 -> p) «(+ (f 2) 1)»)", effects),
        ("(do (send 1 -> p) «(+ (g 2) 1)»)", &[]),
        ("(send 1 -> p) «(+ (f 2) 1)»", &[]),
        ("(send 1 -> p) (+ «(f 2)» 1)", &[]),
        ("(let [a «(f 1)» b (f 2)] «(+ a b)»)", effects),
        ("(let [a «(f 1)» b (g 2)] «(+ a b)»)", &[]),
        ("(let [a (f 1) b «(f 2)»] «(+ a b)»)", &[]),
    ] {
        let (text, nodes) = marked(&format!("{head}{text}"));
        let of = of_text(&text).unwrap().group(&Program::new(&text), &nodes);
        assert_eq!(of.unwrap().beside, beside, "{text}");
    }
    for (text, beside) in [
        ("(send 1 -> p) «(f 2)»", &[][..]),
        ("«(f (f 2))»", &[]),
        ("«(e (f 2))»", effects),
        ("«(e (g 2))»", &[]),
        ("«(g (f 2))»", &[]),
        ("(send 1 -> p) (+ «(h 2)» 1)", &[]),
        ("(do (send 1 -> p) (+ «(h 2)» 1))", effects),
    ] {
        let more = "(defop h [(k Int)] -> Int (let [n (f k)] (+ n n)))\n\
                    (defop e [(k Int)] -> Int (send 7 -> p) k)\n";
        let (text, nodes) = marked(&format!("{head}{more}{text}"));
        let graph = of_text(&text).unwrap();
        let (_, says) = graph.dissolve(&Program::new(&text), nodes[0]).unwrap();
        assert_eq!(says, beside, "{text}");
    }
}

/// A call is not computed where a value is missing that goes into it (FAIL-03), also where its definition does not need it.
/// Where one can be, it is said, on the way there and on the way back.
#[test]
fn it_is_said_where_a_value_can_be_missing() {
    for (value, is_said) in [
        ("(first! [1])", true),
        ("(if (= n 1) (raise \"no\") 1)", true),
        ("_", true),
        ("(try (first! [1]) :else 0)", false),
        ("(+ n 1)", false),
    ] {
        let beside = if is_said { &[Beside::Missing][..] } else { &[] };
        let text = format!("(let [n 1 a {value}] «(if (= n 1) 0 a)»)");
        let (text, nodes) = marked(&text);
        let of = of_text(&text).unwrap().group(&Program::new(&text), &nodes);
        let of = of.unwrap();
        assert_eq!(of.beside, beside, "{text}");
        let new = of.change.text;
        let graph = of_text(&new).unwrap();
        let call = graph.nodes.iter().rposition(|node| node.title == "group1");
        let back = graph.dissolve(&Program::new(&new), call.unwrap());
        assert_eq!(back.unwrap().1, beside, "{new}");
    }
}

/// What a program gives in some ticks with what its own lines say of them, if it can be computed.
fn computed(text: &str) -> Option<Vec<Tick>> {
    match run(&Program::new(text), &Recording::of_block(text, 5)) {
        Outcome::Values { ticks, .. } => Some(ticks),
        _ => None,
    }
}

/// Whether an operator calls itself more often in some tick than one can (PURE-59), or the program asks for that.
fn is_too_deep(ticks: &[Tick]) -> bool {
    format!("{ticks:?}").contains("\"depth\"")
}

/// Whether the engine stops at a program for one of the reasons that it finds only as it computes a tick, and that a gesture
/// does not see.
fn stops_in_a_tick(text: &str) -> bool {
    let reasons = ["type at a port", "more instances than the engine counts"];
    let of = run(&Program::new(text), &Recording::ticks(5));
    matches!(of, Outcome::Stop { reason, .. } if reasons.contains(&&*reason))
}

/// The ticks as a text, without the way to the `audio` that gives a sound (FILE-12): that is told by the numbers of nodes, and
/// in another text they have others.
fn said(ticks: &[Tick]) -> String {
    let all = format!("{ticks:?}");
    let mut parts = all.split("call: [");
    let mut said = parts.next().unwrap_or_default().to_string();
    for part in parts {
        let mut open = 1;
        let is_end = |&(_, c): &(usize, char)| {
            open += i32::from(c == '[') - i32::from(c == ']');
            open == 0
        };
        let end = part
            .char_indices()
            .find(is_end)
            .expect("the end of the way");
        said.push_str(&part[end.0..]);
    }
    said
}

/// Whether they are the same, where also what is not a number is like itself. A program that gives nothing for a hole can give
/// something afterwards: the hole can leave open which of several definitions is meant (SIGN-09), and a signature says it.
fn is_alike(before: &[Tick], after: &[Tick]) -> bool {
    let is_open = |of: &Tick| of.lack.as_ref().is_some_and(|of| of.unfinished);
    before == after
        || said(before) == said(after)
        || before.iter().all(is_open) && before.iter().all(|of| of.effects.is_empty())
}

/// How often the programs were changed, and what is wrong with them then.
#[derive(Default)]
struct Tried {
    grouped: usize,
    dissolved: usize,
    /// How many calls that a program has were dissolved, and at how many this was refused.
    own: usize,
    kept: usize,
    /// How often it was said that a number that is not finite counts elsewhere, or that a value can be missing, and how
    /// often the program gives something else by that.
    told: [usize; 2],
    others: [usize; 2],
    wrong: Vec<String>,
}

/// Whether a program goes on to give this, or it is said what is another thing by the change. The numbers of `random` hang
/// on the names around it, which the change says.
fn is_same(before: &[Tick], new: &str, beside: &[Beside]) -> bool {
    // One call more in an operator that calls itself can be one too many, which nobody sees in the text.
    let is_right = |after: Vec<Tick>| is_too_deep(&after) || is_alike(before, &after);
    !beside.is_empty() || computed(new).map_or_else(|| stops_in_a_tick(new), is_right)
}

/// What is tried with a program.
type Tries = fn(&mut Tried, &str);

impl Tried {
    /// Dissolves each call that a program has itself.
    fn dissolves(&mut self, text: &str) {
        let Ok(graph) = of_text(text) else { return };
        let calls = 0..graph.nodes.len();
        let calls: Vec<usize> = calls.filter(|&of| graph.calls_a_definition(of)).collect();
        let before = computed(text).filter(|of| !calls.is_empty() && !is_too_deep(of));
        let Some(before) = before else { return };
        for call in calls {
            let Ok((change, beside)) = graph.dissolve(&Program::new(text), call) else {
                self.kept += 1;
                continue;
            };
            self.own += 1;
            if !is_same(&before, &change.text, &beside) {
                self.wrong.push(format!("{text}\nbecomes\n{}", change.text));
            }
        }
    }

    /// Groups each node of a program, some with the one behind them, and dissolves the call again.
    fn groups(&mut self, text: &str) {
        let Ok(graph) = of_text(text) else { return };
        let Some(before) = computed(text).filter(|of| !is_too_deep(of)) else {
            return;
        };
        let program = Program::new(text);
        let is_same = |new: &str, beside: &[Beside]| is_same(&before, new, beside);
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
            // Only in a program with such a number, or in which such a value is missing.
            for (k, beside) in [Beside::Finite, Beside::Missing].into_iter().enumerate() {
                if of.beside == [beside] {
                    self.told[k] += 1;
                    self.others[k] += usize::from(!is_same(new, &[]));
                }
            }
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
    let texts = |each: usize, word: &'static str| {
        let of = programs.iter().filter(move |(k, _)| k % each == 0);
        of.map(|(_, text)| &**text)
            .filter(move |of| of.contains(word))
    };
    let groups = ALWAYS.into_iter().chain(texts(EACH, ""));
    let dissolves = texts(EACH_WITH_CALLS, "(defop");
    let mut all: Vec<(Tries, &str)> = Vec::new();
    all.extend(groups.map(|of| (Tried::groups as Tries, of)));
    all.extend(dissolves.map(|of| (Tried::dissolves as Tries, of)));
    let next = AtomicUsize::new(0);
    let tries = || {
        let mut tried = Tried::default();
        while let Some((tries, text)) = all.get(next.fetch_add(1, Ordering::Relaxed)) {
            tries(&mut tried, text);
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
    let some: Vec<&str> = wrong.iter().take(8).map(|of| &***of).collect();
    assert!(
        wrong.is_empty(),
        "{} wrong, {grouped}, {dissolved}:\n{}",
        wrong.len(),
        some.join("\n\n=====\n")
    );
    let told = [count(|of| of.told[0]), count(|of| of.told[1])];
    let others = [count(|of| of.others[0]), count(|of| of.others[1])];
    let (own, kept) = (count(|of| of.own), count(|of| of.kept));
    let says = format!("{grouped} {dissolved} {own} {kept} {told:?} {others:?}");
    assert!(grouped > 1000 && dissolved > 1000, "{says}");
    assert!(own > 200, "{says}");
    assert!(told.iter().chain(&others).all(|&of| of > 0), "{says}");
    println!("SAYS {says}");
}
