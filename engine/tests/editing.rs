//! Relations between a text and what a gesture makes of it, where names could come into one another's way: what only
//! changes the text changes no value, and what a change says of a node leads to it. What a program gives is not stated
//! here (AGENTS.md rule 30).

use fugator::edit::{Change, Gesture, Place, change, change_at};
use fugator::read::{Tree, read};
use fugator::{Outcome, Program, Recording, Value, run};

fn tree(text: &str) -> Tree<'_> {
    read(text).expect("a text")
}

/// The last node that is written so.
fn at(text: &str, written: &str) -> Place {
    let tree = tree(text);
    let is_it = |node: &fugator::read::Node| &text[node.range()] == written;
    tree.place(tree.nodes().iter().rposition(is_it).expect("a node"))
}

fn changed(text: &str, gesture: &Gesture) -> Change {
    change(text, gesture).unwrap_or_else(|why| panic!("{gesture:?}: {why:?} in\n{text}"))
}

/// What a program gives in its first ticks, or what is wrong with it.
fn given(text: &str) -> Result<Vec<Option<Value>>, Vec<String>> {
    match run(&Program::new(text), &Recording::ticks(5)) {
        Outcome::Values { ticks, .. } => Ok(ticks.into_iter().map(|of| of.value).collect()),
        Outcome::Error { findings } => Err(findings.iter().map(|of| of.code.to_string()).collect()),
        other => panic!("{other:?} in\n{text}"),
    }
}

/// DEFOP-01, LET-06: what a definition gives comes in the place of its call, and none of its names hides one that stands
/// beside it, also of what the library has.
#[test]
fn a_definition_that_is_dissolved_hides_no_name() {
    for name in ["abs", "sqrt", "floor"] {
        let text = format!(
            "(defop f [({name} Float)] -> Float (+ {name} (* {name} {name})))\n\
             (+ ({name} 2.25) (f (* 2.0 3.0)))"
        );
        let before = given(&text);
        assert!(before.is_ok(), "{before:?}");
        let dissolved = changed(
            &text,
            &Gesture::Dissolve {
                call: at(&text, "(f (* 2.0 3.0))"),
            },
        );
        assert!(!dissolved.text.contains("(f "), "{}", dissolved.text);
        assert_eq!(given(&dissolved.text), before, "{}", dissolved.text);
    }
}

/// MOD-26: a definition that a module keeps for itself stays its own under another name.
#[test]
fn another_name_goes_into_the_module() {
    let main = "(module haupt)\n(use m)\n(hell 3.0)\n;; ---\n";
    let module = "(module m :private [weich halb])\n\
                  (defop halb [(x Float)] -> Float (* x 0.5))\n\
                  (defop weich [(x Float)] -> Float (halb (halb x)))\n\
                  (defop hell [(x Float)] -> Float (weich (weich x)))\n";
    let text = format!("{main}{module}");
    let before = given(&text);
    assert!(before.is_ok(), "{before:?}");
    let binder = tree(module);
    let of = module.find("(defop weich").expect("it is there") + "(defop ".len();
    let is_it = |node: &fugator::read::Node| node.range().start == of;
    let node = binder.nodes().iter().position(is_it).expect("a node");
    let gesture = Gesture::Name {
        node: binder.place(node),
        name: "sanft".to_string(),
    };
    let renamed = change_at(&text, main.len(), &gesture).expect("a name");
    assert_eq!(renamed.text, text.replace("weich", "sanft"));
    assert_eq!(given(&renamed.text), before);
    let reads = renamed.text.replace("(hell 3.0)", "(sanft 3.0)");
    assert!(given(&reads).is_err(), "it is private");
}

/// ADR-0157: where another name comes into a node, what a change says of the calls in it leads each of them to itself,
/// whatever stands around them.
#[test]
fn a_call_behind_another_name_is_found() {
    const WEICH: &str =
        "(defop weich [(ziel Float)] -> Float (let [alt (prev neu 0.0) neu (+ alt ziel)] neu))\n";
    let around = [
        "_",
        "(+ 1.0 _)",
        "(+ 1.0 (* 2.0 _))",
        "(if true (+ 1.0 _) 0.0)",
    ];
    for around in around {
        let inner = "(let [a (weich 1.0) b (weich a)] (- b a))";
        let text = format!("{WEICH}(let [c {}] c)", around.replace('_', inner));
        for name in ["a", "b"] {
            let binder = text.find(&format!("{name} (weich")).expect("it is there");
            let tree = tree(&text);
            let is_it = |node: &fugator::read::Node| node.range().start == binder;
            let node = tree.nodes().iter().position(is_it).expect("a node");
            let gesture = Gesture::Name {
                node: tree.place(node),
                name: "neuer".to_string(),
            };
            let change = changed(&text, &gesture);
            let call = &text[binder + 2..].split(')').next().unwrap();
            let call = format!("{call})");
            let is_one = |of: &&fugator::edit::Moved| text[of.from[0].clone()] == call;
            let leads = change.moved.iter().filter(is_one);
            let leads: Vec<&str> = leads.map(|of| &change.text[of.to[0].clone()]).collect();
            assert_eq!(
                leads,
                [&*call],
                "{name} in\n{}\n{:?}",
                change.text,
                change.moved
            );
        }
    }
}
