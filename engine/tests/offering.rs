//! What the list of nodes says of each of them that one can put into a graph (`graph::offers`), held against the text that
//! defines it. Which nodes fit is the business of the tests beside the code.

use fugator::Size;
use fugator::graph::of_text;
use fugator::graph::offers::{Offer, Spot};

/// What can go into the sheet of `main`, where nobody reads it yet.
fn offers(text: &str) -> Vec<Offer> {
    offers_in(text, "main")
}

/// The same of the sheet with this title.
fn offers_in(text: &str, title: &str) -> Vec<Offer> {
    let graph = of_text(text).expect("a text");
    let sheet = graph.nodes.iter().position(|of| of.title == title);
    let spot = Spot::Free(sheet.expect("it has one"));
    graph.offers(text, Size::Unknown, spot).expect("a list")
}

fn named<'o>(offers: &'o [Offer], name: &str) -> &'o Offer {
    let found = offers.iter().find(|of| of.name == name);
    found.unwrap_or_else(|| panic!("no {name}"))
}

/// A node says what stands above its definition, and nothing of what stands above another one.
#[test]
fn a_node_says_what_its_author_wrote_above_it() {
    let text = "; Macht hell,\n;; was dunkel ist.\n(defop heller [(x Float)] -> Float (* x 2.0))\n\n\
                (defop stumm [(x Float)] -> Float (* x 0.0))\n\
                ; Weit weg.\n\n(defop fern [(x Float)] -> Float (+ x 9.0))\n\
                ;; ------\n(defop unter [(x Float)] -> Float (- x 9.0))\n1.0";
    let offers = offers(text);
    let says = |name: &str| named(&offers, name).says.as_str();
    assert_eq!(says("heller"), "Macht hell, was dunkel ist.");
    for name in ["stumm", "fern", "unter"] {
        assert_eq!(says(name), "", "{name}");
    }
}

/// A node of the library says the types of a definition that only hands on to it, as far as they are known without a wire.
#[test]
fn a_node_of_the_library_says_its_types() {
    let of = [
        ("floor", "[(x Float)] -> Float", "x"),
        ("upper", "[(x String)] -> String", "x"),
        ("length", "[(x Vec2)] -> Float", "x"),
        ("smooth", "[(x Float) (y Float)] -> Float", "x y"),
    ];
    let mut known = 0;
    for (name, head, words) in of {
        let offers = offers(&format!("(defop eigen {head} ({name} {words}))\n1.0"));
        let (own, of) = (named(&offers, "eigen"), named(&offers, name));
        assert!(of.is_of_the_library() && !own.is_of_the_library());
        let types = |of: &Offer| {
            let inputs = of.inputs.iter().map(|input| input.of.clone());
            inputs.chain([of.gives.clone()]).collect::<Vec<_>>()
        };
        let (own, of) = (types(own), types(of));
        assert_eq!(own.len(), of.len(), "{name}");
        for (own, of) in own.iter().zip(&of).filter(|(_, of)| of.is_some()) {
            assert_eq!(own, of, "{name}");
            known += 1;
        }
    }
    assert!(known >= 4, "{known} types");
}

/// MOD-47: two modules may use each other. In the sheet of an operator no node is offered that calls this operator, also
/// from another module, whatever that one writes before its name.
#[test]
fn no_node_of_another_module_leads_back() {
    let uses = [
        ("(use haupt)", "eigen"),
        ("(use haupt :as h)", "h/eigen"),
        ("(use haupt :only [eigen])", "eigen"),
        ("(use haupt :as h :only [eigen])", "h/eigen"),
    ];
    for (used, eigen) in uses {
        let text = format!(
            "(module haupt)\n(use fern)\n(defop eigen [(x Float)] -> Float (* x 2.0))\n1.0\n;; ---\n\
             (module fern)\n{used}\n(defop zurueck [(x Float)] -> Float ({eigen} x))\n\
             (defop weit [(x Float)] -> Float (zurueck x))\n(defop frei [(x Float)] -> Float (+ x 1.0))"
        );
        let there = |offers: &[Offer]| {
            let names = ["zurueck", "weit", "frei"];
            names.map(|name| offers.iter().any(|of| of.name == name))
        };
        assert_eq!(there(&offers(&text)), [true; 3], "{used}");
        let inside = offers_in(&text, "defop eigen");
        assert_eq!(there(&inside), [false, false, true], "{used}");
    }
}
