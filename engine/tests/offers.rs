//! What the list of nodes offers of modules that the program does not use yet, and what comes into the program with such a
//! node (`../src/graph/offers/beside.rs`).

use std::path::PathBuf;

use fugator::files::{Root, beside, gathered_with};
use fugator::graph::offers::{Offer, Spot};
use fugator::graph::{Graph, Kind, of_text};
use fugator::project::Project;
use fugator::{Outcome, Program, Recording, Size, run};

/// A folder with a show and shelves for one test.
struct Folder(PathBuf);

impl Folder {
    fn of(name: &str, files: &[(&str, &str)]) -> Folder {
        let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("offers-{name}"));
        let _ = std::fs::remove_dir_all(&folder);
        for (name, text) in files {
            let path = folder.join(name);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, text).unwrap();
        }
        Folder(folder)
    }

    fn show(&self) -> Project {
        let show = self.0.join("show");
        let shelves = ["my-nodes", "nodes"].map(|of| self.0.join(of));
        let root = Root::Path(show.join("show.fuga"));
        gathered_with(root, &[show], &shelves, None, None).unwrap()
    }
}

/// The graph of a project, and what fits on the free ground of `main` out of modules that it does not use.
fn offered(project: &Project) -> (Graph, Spot, Vec<Offer>) {
    let graph = of_text(project.text()).unwrap();
    let main = graph.nodes.iter().position(|of| of.title == "main");
    let spot = Spot::Free(main.unwrap());
    let files = beside(project);
    let offers = graph.offers_beside(project.text(), SIZE, spot, &files, || true);
    let mut offers = offers.unwrap();
    offers.retain(|of| !of.is_of_the_library());
    (graph, spot, offers)
}

const SIZE: Size = Size::Of(8, 6);

fn names(offers: &[Offer]) -> Vec<String> {
    let of = offers.iter().map(|of| format!("{} {}", of.topic, of.name));
    of.collect()
}

/// Takes this node as the window does it, writes it into the show, and gives that as it stands in its file then. What the
/// graph shows at once is the program that comes from the files afterwards.
fn takes(folder: &Folder, name: &str) -> String {
    let project = folder.show();
    let (graph, spot, offers) = offered(&project);
    let offer = offers.iter().find(|of| of.name == name);
    let offer = offer.unwrap_or_else(|| panic!("no {name} in {:?}", names(&offers)));
    let mut change = graph.take(project.written(), spot, offer).unwrap();
    let after = project.after_with(&change.splices, offer.files()).unwrap();
    let file = after.project.files().nth(after.file).unwrap();
    std::fs::write(&file.name, &file.text).unwrap();
    let text = file.text.clone();
    assert_eq!(after.project, folder.show());
    let (old, new) = (project.written(), after.project.written());
    let before = change.text.clone();
    let kept: usize = change.kept.iter().map(|of| of.from.len()).sum();
    if offer.files().is_some() {
        for (from, to) in &after.moved {
            assert_eq!(before[from.clone()], new[*to..to + from.len()]);
        }
        change.goes_into(new.to_string(), &after.moved);
    }
    // All of it is still there, but for the lines between two files.
    let between = 8 * project.files().count();
    let still: usize = change.kept.iter().map(|of| of.from.len()).sum();
    assert!(still <= kept && kept <= still + between, "{still} {kept}");
    for of in &change.kept {
        assert_eq!(old[of.from.clone()], new[of.to..of.to + of.from.len()]);
    }
    for of in &change.named {
        assert!(new.is_char_boundary(of.start) && !new[of.clone()].contains(['(', ' ', '\n']));
    }
    text
}

const SHOW: (&str, &str) = ("show/show.fuga", "; My show\n(let [a 1.0]\n  (+ a 2.0))\n");

/// A node of a shelf comes with the `use` that it needs, and a module that this one uses comes with it. The program has no
/// error then, whether it had a `use` before or not.
#[test]
fn a_node_brings_its_module() {
    let files = [
        SHOW,
        (
            "my-nodes/hell.fuga",
            "(module my.hell)\n(use my.halb)\n; Heller\n(defop hell [(x Float)] -> Float (halb x))",
        ),
        (
            "my-nodes/halb.fuga",
            "(module my.halb)\n(defop halb [(x Float)] -> Float (* x 0.5))",
        ),
    ];
    let folder = Folder::of("brings", &files);
    let (_, _, offers) = offered(&folder.show());
    assert_eq!(names(&offers), ["my.halb halb", "my.hell hell"]);
    assert_eq!(offers[1].says, "Heller");
    let text = takes(&folder, "hell");
    assert!(
        text.contains("(use my.hell)") && !text.contains("(use my.halb)"),
        "{text}"
    );
    let (_, _, offers) = offered(&folder.show());
    assert_eq!(names(&offers), ["my.hell hell", "my.halb halb"]);
    let text = takes(&folder, "halb");
    assert!(text.contains("(use my.hell)\n(use my.halb)\n"), "{text}");
    let text = text.replace(" _)", " 1.0)");
    std::fs::write(folder.0.join(SHOW.0), text).unwrap();
    let outcome = run(&Program::new(folder.show().text()), &Recording::ticks(1));
    let Outcome::Values { findings, .. } = outcome else {
        panic!("{outcome:?}");
    };
    assert!(
        !findings.iter().any(fugator::Finding::is_error),
        "{findings:?}"
    );
}

/// Where the name means something already, in the program or in the library, the `use` gives it a prefix, and nothing that
/// was there means anything else.
#[test]
fn a_name_that_is_taken_gets_a_prefix() {
    let files = [
        (
            "show/show.fuga",
            "(defop weich [(x Float)] -> Float x)\n(weich 1.0)",
        ),
        (
            "nodes/a.fuga",
            "(module fx.a)\n(defop weich [(x Float)] -> Float 2.0)",
        ),
        (
            "nodes/b.fuga",
            "(module fx.b)\n(defop smoothstep [(x Float)] -> Float 2.0)",
        ),
    ];
    let folder = Folder::of("taken", &files);
    let (_, _, offers) = offered(&folder.show());
    assert_eq!(
        names(&offers),
        ["This program weich", "fx.a a/weich", "fx.b b/smoothstep"]
    );
    let text = takes(&folder, "a/weich");
    assert!(text.contains("(use fx.a :as a)"), "{text}");
    assert!(text.contains("(a/weich _)"), "{text}");
}

/// The list has what a `use` would find: of two modules with one name the nearer one, and none where that is broken, where
/// there are two in one folder, or where something that it uses is missing. What a module keeps for itself it does not have.
#[test]
fn only_what_a_use_finds_is_offered() {
    let files = [
        SHOW,
        (
            "show/nah.fuga",
            "(module nah)\n(defop hier [] -> Float 1.0)",
        ),
        (
            "my-nodes/nah.fuga",
            "(module nah)\n(defop dort [] -> Float 1.0)",
        ),
        (
            "my-nodes/kaputt.fuga",
            "(module kaputt)\n(defop f [] -> Float 1.0",
        ),
        (
            "nodes/kaputt.fuga",
            "(module kaputt)\n(defop g [] -> Float 1.0)",
        ),
        (
            "nodes/zwei.fuga",
            "(module zwei)\n(defop h [] -> Float 1.0)",
        ),
        (
            "nodes/drei.fuga",
            "(module zwei)\n(defop i [] -> Float 1.0)",
        ),
        (
            "nodes/ohne.fuga",
            "(module ohne)\n(use weg)\n(defop j [] -> Float 1.0)",
        ),
        (
            "nodes/falsch.fuga",
            "(module falsch)\n(defop k [] -> Float \"a\")",
        ),
        (
            "nodes/teils.fuga",
            "(module teils :private [m])\n(defop m [] -> Float 1.0)\n(defop n [] -> Float (m))",
        ),
    ];
    let folder = Folder::of("finds", &files);
    let (_, _, offers) = offered(&folder.show());
    assert_eq!(names(&offers), ["nah hier", "teils n"]);
}

/// A module of the program that only another one uses is offered, too, and in a file of its own it gets the `use` there.
#[test]
fn a_module_of_the_program_is_offered_where_it_is_not_used() {
    let files = [
        ("show/show.fuga", "(use a)\n(eins)"),
        (
            "show/a.fuga",
            "(module a)\n(use b)\n(defop eins [] -> Float (zwei))",
        ),
        ("show/b.fuga", "(module b)\n(defop zwei [] -> Float 1.0)"),
    ];
    let folder = Folder::of("inside", &files);
    let (_, _, offers) = offered(&folder.show());
    assert_eq!(names(&offers), ["a eins", "b zwei"]);
    assert_eq!(offers[1].files(), Some(&[][..]));
    let text = takes(&folder, "zwei");
    assert!(text.contains("(use a)\n(use b)\n"), "{text}");
}

/// Another `use` can bring the files into another order, those of the program among them. The graph shows them so at once.
#[test]
fn the_files_come_into_the_order_of_the_uses() {
    let own = [
        (
            "show/a.fuga",
            "(module a)\n(use b)\n(use c)\n(defop eins [] -> Float (+ (zwei) (drei)))",
        ),
        ("show/b.fuga", "(module b)\n(defop zwei [] -> Float 1.0)"),
        ("show/c.fuga", "(module c)\n(defop drei [] -> Float 1.0)"),
        (
            "show/k.fuga",
            "(module k)\n(use a)\n(defop kk [] -> Float (eins))",
        ),
        (
            "nodes/x.fuga",
            "(module x)\n(use c)\n(defop vier [] -> Float (drei))",
        ),
    ];
    for (show, name) in [
        ("(use a)\n(eins)", "drei"),
        ("(use k)\n(kk)", "drei"),
        ("(use k)\n(kk)", "vier"),
    ] {
        let files = [&own[..], &[("show/show.fuga", show)]].concat();
        let folder = Folder::of("order", &files);
        takes(&folder, name);
    }
}

/// A name that something in the module binds is taken, too.
#[test]
fn a_name_of_a_let_or_a_parameter_is_taken() {
    let module = (
        "nodes/a.fuga",
        "(module fx.a)\n(defop weich [(x Float)] -> Float 2.0)",
    );
    for show in [
        "(let [weich 1.0]\n  (+ weich 2.0))",
        "(defop f [(weich Float)] -> Float (+ weich 2.0))\n(f 1.0)",
    ] {
        let folder = Folder::of("bound", &[("show/show.fuga", show), module]);
        assert!(takes(&folder, "a/weich").contains("(use fx.a :as a)"));
    }
}

/// In the file of a module nothing is offered of a module that uses this one: an operator could lead back to itself.
#[test]
fn nothing_leads_back() {
    let files = [
        (
            "show/show.fuga",
            "(module show)\n(use k)\n(defop wurzel [] -> Float (kk))\n(wurzel)",
        ),
        (
            "show/k.fuga",
            "(module k)\n(use a)\n(defop kk [] -> Float (eins))",
        ),
        (
            "show/a.fuga",
            "(module a)\n(defop eins [] -> Float (+ 1.0 2.0))",
        ),
        (
            "nodes/x.fuga",
            "(module x)\n(use a)\n(defop vier [] -> Float (eins))",
        ),
        ("nodes/y.fuga", "(module y)\n(defop frei [] -> Float 1.0)"),
    ];
    let folder = Folder::of("back", &files);
    let project = folder.show();
    let graph = of_text(project.text()).unwrap();
    let eins = graph.nodes.iter().position(|of| {
        of.kind == Kind::Definition && of.title.split(' ').any(|word| word == "eins")
    });
    let spot = Spot::Free(eins.expect("the definition"));
    let offers = graph.offers_beside(project.text(), SIZE, spot, &beside(&project), || true);
    let mut offers = offers.unwrap();
    offers.retain(|of| !of.is_of_the_library());
    assert_eq!(names(&offers), ["y frei"]);
}
