//! What the `Stored` of a program hold from one performance to the next (`65-stored`), as it lies on the disk. What a
//! program gives is not stated here (AGENTS.md rule 30): performances one after the other are held against one rehearsal
//! in which the host starts anew between them (ADR-0076).

#[path = "shared/again.rs"]
mod again;

use std::fs;
use std::io::{BufRead, BufReader};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::slice;
use std::sync::mpsc::{Sender, channel};
use std::time::{Duration, Instant};

use again::again_if_late;

use fugator::Size;
use fugator::command::{Changed, Performance, Rehearsal, State, Told, in_short, perform, rehearse};
use fugator::kept::ANOTHER_TYPE;
use fugator::play::{recorded, recorded_with};
use fugator::project::{File, Project};

/// A new folder for one test, which goes with it.
struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Folder {
        let name = format!("fugator-{}-stored-{name}", std::process::id());
        let folder = std::env::temp_dir().join(name);
        fs::create_dir(&folder).unwrap();
        Folder(folder)
    }

    /// Where the data folder of the program lies.
    fn data(&self) -> PathBuf {
        self.0.join(".fugator/stored/a.fuga")
    }

    /// Its files, each with what stands in it.
    fn files(&self) -> Vec<(String, String)> {
        self.files_but(|_| false)
    }

    /// Its files that are all there, also while others are being written beside them.
    fn whole_files(&self) -> Vec<(String, String)> {
        self.files_but(|name| name.ends_with(".part"))
    }

    fn files_but(&self, is_left_out: impl Fn(&str) -> bool) -> Vec<(String, String)> {
        let entries = fs::read_dir(self.data()).into_iter().flatten().flatten();
        let mut files: Vec<(String, String)> = entries
            .map(|entry| (entry.file_name().into_string().unwrap(), entry.path()))
            .filter(|(name, path)| !is_left_out(name) && path.is_file())
            .map(|(name, path)| (name, fs::read_to_string(path).unwrap()))
            .collect();
        files.sort();
        files
    }

    fn performed(&self, text: &str, ticks: usize) -> Vec<Told> {
        performed(&project(text).in_folder(&self.0), ticks, true, |_, _| {})
    }

    /// The values of performances one after the other, each of so many ticks of one of these texts. A rehearsal of what was
    /// recorded of one gives the same, as it begins with the same (STORE-34, ZS-10).
    fn one_after_the_other(&self, texts: &[String], ticks: usize) -> Vec<String> {
        self.are_recorded(texts, ticks, true)
    }

    /// The same where a line of a script can say what each has found, or none can.
    fn are_recorded(&self, texts: &[String], ticks: usize, says: bool) -> Vec<String> {
        let mut values = Vec::new();
        for text in texts {
            let told = self.performed(text, ticks);
            let ends = told.iter().any(|of| matches!(of, Told::Stops(_)));
            assert!(
                !ends && told.iter().any(|of| value(of).is_some()),
                "{told:?}"
            );
            let given: Vec<String> = told.iter().filter_map(value).collect();
            match recording(text, &told) {
                Some(text) => assert_eq!(rehearsed(slice::from_ref(&text), ticks), given, "{text}"),
                None => assert!(!says, "{told:?}"),
            }
            values.extend(given);
        }
        values
    }
}

/// A performance of this text as it was recorded, unless something was there when it began that no line can say.
fn recording(text: &str, told: &[Told]) -> Option<String> {
    let mut found = told.iter().filter_map(|of| match of {
        Told::Found { line, .. } => Some(line.as_ref()),
        _ => None,
    });
    found.try_fold(recorded(text).unwrap(), |text, line| {
        let (module, line) = line?;
        Some(recorded_with(&text, *module, line))
    })
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn project(text: &str) -> Project {
    called("a.fuga", text)
}

fn called(name: &str, text: &str) -> Project {
    let file = File {
        name: name.to_string(),
        text: text.to_string(),
    };
    Project::new(file, Vec::new()).unwrap()
}

fn value(of: &Told) -> Option<String> {
    match of {
        Told::Tick { shown, .. } => Some(shown.value.clone().unwrap_or_default()),
        _ => None,
    }
}

/// Performs a program for at most so many ticks, and gives what was told. With all of it `hears` can change the program.
fn performed(
    project: &Project,
    ticks: usize,
    writes: bool,
    mut hears: impl FnMut(&[Told], &Sender<Changed>),
) -> Vec<Told> {
    let (_send, lines) = channel();
    let (change, changes) = channel();
    let performance = Performance {
        size: Size::Of(4, 2),
        keeps_up: false,
        ticks: Some(ticks),
        lines: &lines,
        writes,
        confirm: false,
        changes: Some(&changes),
    };
    let mut told = Vec::new();
    let mut hear = |of: Told| {
        again::hears(&of);
        told.push(of);
        hears(&told, &change);
        Ok(())
    };
    perform(project, &performance, None, in_short, None, &mut hear).unwrap();
    told
}

/// The values of one rehearsal, in which the host starts anew after each so many ticks.
fn rehearsed(texts: &[String], ticks: usize) -> Vec<String> {
    let mut block = texts[0].clone();
    for (k, text) in texts.iter().enumerate().skip(1) {
        block += &format!("\n;; === restart {}\n{text}", k * ticks);
    }
    let rehearsal = Rehearsal {
        ticks: texts.len() * ticks,
        size: Size::Of(4, 2),
        limit: None,
    };
    let answer = rehearse(&project(&block), rehearsal, None, in_short, None).unwrap();
    assert!(answer.is_whole(), "{answer:?}");
    let values = answer.ticks.into_iter();
    values.map(|of| of.value.unwrap_or_default()).collect()
}

/// A program that saves another value in each of its ticks but the last ones, and shows which one it reads.
fn saves(name: &str, of: &str, start: &str, next: &str) -> String {
    format!(
        "{TYPES}(Stored {name} :type {of} :else {start})\n\
         (let [n (+ (prev n 0) 1) x (stored {name}) _ (when (< n 3) (Save {name} {next}))] x)"
    )
}

const CURVE: &str = "(curve [(vec2 0.1 0.0) (vec2 1.0 0.0) (vec2 2.0 0.0) (vec2 3.0 0.7)])";

const TYPES: &str = "(defrecord Leer)(defrecord Punkt (t Duration) (x Float))\n\
    (defrecord Werk (name String) (hell Float) (teile (List Werk)))\n\
    (defenum Fall (Kein) (Wort Keyword Int) (Ein Werk) (Mehr (List Fall)))\n";

/// STORE-20, STORE-21: what was saved last is there again to the bit, of whatever type it is; a message with what DEVICE-91
/// makes of its arguments.
#[test]
fn what_is_saved_is_there_at_the_next_start() {
    let all = [
        ("Int", "-2147483647", "(+ x 1)"),
        ("Float", "0.1", "(* x -1.1000001)"),
        ("Float", "-0.0", "(* x 1.0)"),
        (
            "Float",
            "0.00000000000000000000000000000000000000000001",
            "(* x 3.0)",
        ),
        (
            "Float",
            "340000000000000000000000000000000000000.0",
            "(* x 0.99)",
        ),
        ("Bool", "true", "(not x)"),
        (
            "String",
            r#""ä \"b\" \\ \n\t(;; ] ;""#,
            "(str x \"}\\r'\u{a0}\")",
        ),
        ("Keyword", ":rot", "(if (= x :rot) :grün/2.5-ä :blau)"),
        ("(List Int)", "[]", "(flatten [x [1 -2]])"),
        (
            "(List (List String))",
            "[[\"\"] []]",
            "(flatten [x [[\";\"]]])",
        ),
        ("Vec2", "(vec2 0.1 0.2)", "(* x 1.1)"),
        ("IVec3", "(ivec3 1 2 3)", "(+ x x)"),
        ("Color", "(rgba 0.1 0.2 0.3 0.7)", "(* x 0.9)"),
        (
            "(Option Int)",
            "(None)",
            "(match x ((None) (Some 1)) ((Some k) (Some (+ k 1))))",
        ),
        (
            "(Result Int String)",
            "(Err \"a\")",
            "(match x ((Err e) (Ok 1)) ((Ok k) (Err (str k))))",
        ),
        (
            "(Pair Int String)",
            "(pair 1 \"a\")",
            "(pair 2 (str \"b\" 0.1))",
        ),
        (
            "(Map String (List Int))",
            "{\"b\" [1] \"a\" []}",
            "{\"a\" [n] \"c\" [1 2]}",
        ),
        ("Duration", "(seconds 0.1)", "(+ x (seconds 90.3))"),
        ("Date", "2026-12-27", "2027-01-03"),
        ("TimeOfDay", "08:30", "23:59"),
        ("(Curve Vec2)", CURVE, "x"),
        (
            "(Mesh Vec3)",
            "(mesh [(vec3 0.0 0.1 0.0) (vec3 1.0 0.0 0.0) (vec3 0.0 1.0 0.3)])",
            "x",
        ),
        (
            "(Anim Punkt)",
            "(anim [(Punkt :t (seconds 0) :x 0.1)])",
            "(anim [(Punkt :t (seconds n) :x 0.1)])",
        ),
        ("Leer", "(Leer)", "x"),
        (
            "Werk",
            "(Werk :name \"a\" :hell 0.1 :teile [])",
            "(Werk :name \"b\" :hell 0.2 :teile [x])",
        ),
        (
            "Fall",
            "(Kein)",
            "(Mehr [(Wort :a 1) x (Ein (Werk :name \"b\" :hell 0.2 :teile []))])",
        ),
        ("(Option Id)", "(None)", "(Some (id-of n :a 0.1 \"b\"))"),
        ("(List Id)", "[]", "(flatten [x [(new-id)]])"),
        (
            "OscMessage",
            "(osc \"/a\")",
            "(osc \"/b \\\"c\\\"\" n 0.1 (> n 1) \"ä\" (vec2 0.3 -0.0))",
        ),
        ("(List OscMessage)", "[]", "(flatten [x [(osc \"/a\" n)]])"),
        (
            "WriteText",
            "(WriteText \"a.txt\" \"\")",
            "(WriteText (str n \" \\\"b\\\"\") \"x\\n\")",
        ),
        (
            "Camera",
            "(camera :eye (vec3 0.0 0.0 8.0) :target (vec3 0.0 0.0 0.0) :up (vec3 0.0 1.0 0.0) :fov 40.0)",
            "(camera :eye (vec3 0.1 -0.0 7.3) :target (vec3 0.0 0.0 0.0) :up (vec3 0.0 1.0 0.0) :fov 50.0)",
        ),
    ];
    // Each spends most of its time waiting for its next tick.
    std::thread::scope(|scope| {
        for (k, (of, start, next)) in all.into_iter().enumerate() {
            scope.spawn(move || {
                let texts = vec![saves("x-y", of, start, next); 3];
                let folder = Folder::new(&format!("types-{k}"));
                // No expression gives an `Id` that some run has made (ID-01).
                let values = folder.are_recorded(&texts, 5, !of.contains("Id)"));
                assert_eq!(values, rehearsed(&texts, 5), "{of}");
            });
        }
    });
}

/// ID-03: an `Id` that lies there is none that a later run makes anew, and one that is made of the same is the same.
#[test]
fn an_id_stays_one_of_its_own() {
    let text = "(Stored ids :type (List Id) :else [])\n\
                (let [n (+ (prev n 0) 1) x (stored ids)\n\
                \u{20}     _ (when (< n 3) (Save ids (flatten [x [(new-id) (id-of n \"a\")]])))]\n\
                \u{20} (for-each [a x] (count (filter x (fn [b] (= a b))))))";
    let (folder, texts) = (Folder::new("ids"), vec![text.to_string(); 3]);
    let values = folder.are_recorded(&texts, 4, false);
    assert_eq!(values, rehearsed(&texts, 4));
}

/// STORE-34: what no line of a recording can say is told with `--json`, too.
#[test]
fn a_program_hears_what_a_recording_lacks() {
    for (of, value, lacks) in [("Int", "7", false), ("(List Id)", "[(new-id)]", true)] {
        let text = format!(
            "(Stored x :type {of} :else {else_})\n(let [n (+ (prev n 0) 1)] (when (= n 1) (Save x {value})) n)",
            else_ = if lacks { "[]" } else { "0" }
        );
        let folder = Folder::new(&format!("lacks-{lacks}"));
        folder.performed(&text, 2);
        let told = folder.performed(&text, 2);
        let found = told.iter().find(|of| matches!(of, Told::Found { .. }));
        let says = found.unwrap().json().to_string();
        assert_eq!(says.contains("not_recorded"), lacks, "{says}");
    }
}

/// A program that counts from run to run, in a `Stored` that is declared with this behind its `:else`.
fn counts(name: &str, options: &str) -> String {
    format!(
        "(Stored {name} :type Int :else 0{options})\n\
         (let [v (stored {name})] (Save {name} (+ v 1)) v)"
    )
}

/// Which `Stored` have found something, and what lies there that none reads, each with its file.
fn found(told: &[Told]) -> [Vec<(&str, &str)>; 2] {
    let of = |is_found: bool| {
        let all = told.iter().filter_map(move |of| match of {
            Told::Found { stored, file, .. } if is_found => Some((stored.as_str(), file.as_str())),
            Told::Left { stored, file } if !is_found => Some((stored.as_str(), file.as_str())),
            _ => None,
        });
        all.collect()
    };
    [of(true), of(false)]
}

/// STORE-18: a `Stored` with another name finds what lies under the one before, and what lies there goes by the name, in
/// whatever file. Under a name that none has any more it goes on lying there (STORE-17), and that is told.
#[test]
fn another_name_and_another_file_lose_nothing() {
    let texts = [
        counts("a", ""),
        counts("b", " :was [a]"),
        counts("b", " :file \"x/Y ü.txt\""),
        counts("b", " :file \"z\""),
        counts("b", ""),
        counts("a", ""),
        counts("c", ""),
    ];
    let folder = Folder::new("names");
    let values = folder.one_after_the_other(&texts, 2);
    assert_eq!(values, rehearsed(&texts, 2));
    let told = folder.performed("0", 1);
    let [found, left] = found(&told);
    let data = ".fugator/stored/a.fuga";
    let files = ["a", "b", "c"].map(|name| (name, format!("{data}/{name}.fuga")));
    let files = files.each_ref().map(|(name, file)| (*name, file.as_str()));
    assert_eq!((&found[..], &left[..]), (&[][..], &files[..]));
    // Nothing goes that lay there.
    let names: Vec<String> = folder.files().into_iter().map(|(name, _)| name).collect();
    assert_eq!(names, ["a.fuga", "b.fuga", "c.fuga", "z"]);
    assert!(folder.data().join("x/Y ü.txt").exists());
}

/// STORE-20: what was saved last counts, also where the same was saved in that file before, and a copy that someone has
/// made changes nothing.
#[test]
fn what_was_saved_last_counts_in_whichever_file() {
    let folder = Folder::new("last");
    // Each version saves its own number, and once it is there the next one comes.
    let holds = |number: usize, file: &str| {
        format!(
            "(Stored a :type Int :else 0{file})\n(let [v (stored a)] (when (not (= v {number})) (Save a {number})) v)"
        )
    };
    let versions = [
        (7, " :file \"x\""),
        (8, " :file \"y\""),
        (7, " :file \"x\""),
    ];
    let versions =
        versions.map(|(number, file)| project(&holds(number, file)).in_folder(&folder.0));
    let mut next = 1;
    performed(&versions[0], 240, true, |told, change| {
        let ticks: Vec<String> = told.iter().filter_map(value).collect();
        if matches!(told.last(), Some(Told::Tick { .. })) && ticks.len() == 70 * next && next < 3 {
            let version = Changed::Version {
                project: Ok(versions[next].clone()),
                confirm: true,
            };
            change.send(version).unwrap();
            next += 1;
        }
    });
    let files = folder.files();
    assert_eq!(files.len(), 2, "{files:?}");
    let reads = |file: &str| format!("(Stored a :type Int :else 0{file})(stored a)");
    let expected = rehearsed(&[holds(7, ""), reads("")], 2);
    for file in ["", " :file \"x\"", " :file \"y\""] {
        let told = folder.performed(&reads(file), 1);
        assert_eq!(told.iter().find_map(value).as_ref(), expected.last());
    }

    let folder = Folder::new("copies");
    folder.performed(&counts("a", ""), 5);
    let [(name, text)] = &folder.files()[..] else {
        panic!("{:?}", folder.files());
    };
    for copy in ["a-copy.fuga", "zz"] {
        fs::write(folder.data().join(copy), text).unwrap();
    }
    let changed = text.replace(":value 5", ":value 1000");
    assert_ne!(changed, *text);
    fs::write(folder.data().join(name), changed).unwrap();
    let told = folder.performed(&counts("a", ""), 2);
    assert_eq!(found(&told)[0], [("a", ".fugator/stored/a.fuga/a.fuga")]);
    let files = folder.files();
    assert!(files[0].1 == *text && files[2].1 == *text && files[1].1.contains(":value 1002"));
}

/// A program does not begin where it cannot see what lies there, and does not write what the next one would not see.
#[test]
fn what_lies_out_of_sight_is_told() {
    again_if_late(lies_out_of_sight);
}

fn lies_out_of_sight() {
    let folder = Folder::new("sight");
    for file in ["", ".", "../x", "x/.a.part", "1/2/3/4/5/6/7/8/9/x"] {
        let both = format!(
            "(Stored a :type Int :else 0 :file \"{file}\")\n(Stored b :type Int :else 0)\n\
             (let [v (stored b)] (do (Save a v) (Save b (+ v 1))) v)"
        );
        let told = folder.performed(&both, 90);
        let gone = |of: &&Told| {
            matches!(
                of,
                Told::Device {
                    state: State::Gone(_),
                    ..
                }
            )
        };
        assert_eq!(told.iter().filter(gone).count(), 1, "{file} {told:?}");
        let open = |of: &Told| {
            matches!(
                of,
                Told::Device {
                    state: State::Open(_),
                    ..
                }
            )
        };
        assert!(!told.iter().any(open), "{file} {told:?}");
        let missed = told.iter().filter(|of| matches!(of, Told::Missed { .. }));
        assert_eq!(missed.count(), 1, "{file} {told:?}");
    }
    // Beside them the other one goes on from run to run.
    let texts = vec![counts("b", ""); 6];
    let last = folder.performed(&texts[0], 1).iter().find_map(value);
    assert_eq!(last.as_ref(), rehearsed(&texts, 90).get(5 * 90));
}

/// The same for what lies behind a link to a folder.
#[cfg(unix)]
#[test]
fn behind_a_link_to_a_folder_lies_nothing() {
    let folder = Folder::new("link");
    folder.performed(&counts("b", ""), 2);
    fs::create_dir(folder.0.join("elsewhere")).unwrap();
    std::os::unix::fs::symlink(folder.0.join("elsewhere"), folder.data().join("data")).unwrap();
    let told = folder.performed(&counts("a", " :file \"data/x\""), 2);
    assert!(matches!(told.last(), Some(Told::Stops(_))), "{told:?}");
    // One that reads nothing of it plays, and is told of it.
    let told = folder.performed(&counts("b", ""), 2);
    assert_eq!(found(&told)[0].len(), 1);
    let gone = |of: &Told| matches!(of, Told::Device { name, state: State::Gone(_) } if name.ends_with("/data"));
    assert!(told.iter().any(gone), "{told:?}");
}

/// The types of a module are those of its name, wherever it stands in the program, and what lies there is not taken for a
/// value of another definition.
#[test]
fn a_module_keeps_its_types() {
    let works = "(module werke)\n(defrecord Werk (name String))\n(defenum Lage (Aus) (An Werk))\n\
                 (Stored lagen :type (List Lage) :else [])\n\
                 (defop mehr [(x (List Lage))] -> (List Lage) (flatten [x [(An (Werk :name \"a\")) (Aus)]]))";
    let other = "(module andere)\n(defrecord Werk (x Int))";
    let main = |uses: &str| {
        format!(
            "(module haupt)\n{uses}\n(let [n (+ (prev n 0) 1) x (stored lagen)\n\
             \u{20}     _ (when (= n 2) (Save lagen (mehr x)))] x)"
        )
    };
    let block = |uses: &str| format!("{}\n;; ---\n{works}\n;; ---\n{other}", main(uses));
    let texts = ["(use werke)", "(use andere)\n(use werke)", "(use werke)"].map(block);
    let folder = Folder::new("modules");
    let values = folder.one_after_the_other(&texts, 3);
    let expected = rehearsed(&texts, 3);
    let plain = |values: &[String]| values.join(" ").replace(['1', '2', '3'], "");
    assert_eq!(plain(&values), plain(&expected));
    let changed = texts[0].replace("(name String)", "(name String) (jahr Int)");
    let changed = changed.replace(":name \"a\"", ":name \"a\" :jahr 1");
    let told = folder.performed(&changed, 1);
    assert!(matches!(told.last(), Some(Told::Stops(_))), "{told:?}");
}

/// Several lie in one file, and names that a system could take for one another or for a device in files of their own.
#[test]
fn each_name_has_its_own_content() {
    let names = [
        "in-a", "in-b", "wert", "wErt", "wert!", "con", "com1", "größe", "a*b?", "a%2fb",
    ];
    let mut text = String::new();
    for (k, name) in names.iter().enumerate() {
        let file = if name.starts_with("in-") {
            " :file \"both\""
        } else {
            ""
        };
        text += &format!("(Stored {name} :type Int :else {k}{file})\n");
    }
    text += "(let [n (+ (prev n 0) 1)]\n  (when (< n 3) (do";
    for name in names {
        text += &format!("\n    (Save {name} (+ (* 2 (stored {name})) n))");
    }
    text += &format!(
        "))\n  [{}])",
        names.map(|name| format!("(stored {name})")).join(" ")
    );
    let texts = vec![text; 3];
    let folder = Folder::new("files");
    let values = folder.one_after_the_other(&texts, 4);
    assert_eq!(values, rehearsed(&texts, 4));
    let mut files: Vec<String> = folder.files().into_iter().map(|(name, _)| name).collect();
    assert_eq!(files.len(), names.len() - 1, "{files:?}");
    files
        .iter_mut()
        .for_each(|name| *name = name.to_lowercase());
    files.sort();
    files.dedup();
    assert_eq!(files.len(), names.len() - 1, "{files:?}");
}

/// STORE-16: the start behind `:else` is for what is not there. A program that cannot take what lies there does not begin
/// with it in silence, and changes nothing.
#[test]
fn what_cannot_be_read_is_no_start() {
    let folder = Folder::new("unfit");
    folder.performed(&counts("a", ""), 3);
    let [(name, text)] = &folder.files()[..] else {
        panic!("{:?}", folder.files());
    };
    let path = folder.data().join(name);
    let does_not_begin = |program: &str| {
        let before = folder.files();
        let told = folder.performed(program, 2);
        assert!(told.iter().all(|of| value(of).is_none()), "{told:?}");
        assert!(matches!(told.last(), Some(Told::Stops(_))), "{told:?}");
        let names = told.iter().any(|of| match of {
            Told::Device { name, state } => path.ends_with(name) && matches!(state, State::Gone(_)),
            _ => false,
        });
        assert!(names, "{told:?}");
        assert_eq!(folder.files(), before);
    };
    does_not_begin(
        &counts("a", "")
            .replace("Int", "Float")
            .replace(['0', '1'], "1.0"),
    );
    does_not_begin(
        &counts("b", " :was [a]")
            .replace("Int", "Float")
            .replace(['0', '1'], "1.0"),
    );
    // Also where only a later tick would read it, and another one has found it before.
    let late = "(Stored b :type Int :else 0 :was [a])\n(Stored a :type Float :else 0.5)\n\
                (let [n (+ (prev n 0) 1)] (if (< n 9) (stored b) (if (= (stored a) 0.5) 1 2)))";
    does_not_begin(late);
    let half = &text[..text.len() / 2];
    let number = text.split(' ').skip_while(|word| *word != ":saved").nth(1);
    for broken in [
        "",
        half,
        "7",
        &text.replace(":saved", ":SAVED"),
        &format!("{text}{text}"),
        &text.replace(
            &format!(":saved {}", number.unwrap()),
            ":saved 18446744073709551615",
        ),
    ] {
        fs::write(&path, broken).unwrap();
        does_not_begin(&counts("a", ""));
        // One that reads nothing of it plays, and is told of it.
        let told = folder.performed("0", 1);
        assert!(told.iter().any(|of| value(of).is_some()), "{told:?}");
        let is_told = |of: &Told| {
            matches!(
                of,
                Told::Device {
                    state: State::Gone(_),
                    ..
                }
            )
        };
        assert!(told.iter().any(is_told), "{told:?}");
    }
    fs::write(&path, [0xff]).unwrap();
    let told = folder.performed(&counts("a", ""), 2);
    assert!(matches!(told.last(), Some(Told::Stops(_))), "{told:?}");
    // What is saved from now on is later than what was in such a file, also once someone has repaired it.
    fs::write(&path, &text[..text.len() - 3]).unwrap();
    let elsewhere = counts("a", " :file \"new\"");
    does_not_begin(&elsewhere);
    fs::rename(&path, folder.data().join("old")).unwrap();
    folder.performed(&elsewhere, 1);
    fs::write(folder.data().join("old"), text).unwrap();
    let told = folder.performed(&elsewhere, 1);
    assert!(found(&told)[0][0].1.ends_with("/new"), "{told:?}");
    fs::remove_file(folder.data().join("old")).unwrap();
    fs::remove_file(folder.data().join("new")).unwrap();
    // A name before finds nothing any more where the one after it does.
    fs::write(&path, half).unwrap();
    let renamed = counts("b", " :was [a]");
    does_not_begin(&renamed);
    let name = folder.data().join("b.fuga");
    fs::write(&name, text.replace("(Stored a", "(Stored b")).unwrap();
    let told = folder.performed(&renamed, 1);
    assert_eq!(found(&told)[0].len(), 1, "{told:?}");
    fs::remove_file(&name).unwrap();
    // A value that no program has.
    for (of, start, value) in [
        ("Float", "0.5", "inf"),
        ("(List Float)", "[]", "[0.5 NaN]"),
        ("Date", "2026-12-27", "(date 9223372036854775807)"),
        ("TimeOfDay", "08:30", "(time-of-day -1)"),
        ("Vec2", "(vec2 0.0 0.0)", "(vec2 1.0)"),
    ] {
        let kept = text.replace("\"Int\"", &format!("\"{of}\""));
        let (before, _) = kept.split_once(":value").unwrap();
        fs::write(&path, format!("{before}:value {value})\n")).unwrap();
        does_not_begin(&format!(
            "(Stored a :type {of} :else {start})(let [v (stored a)] 1)"
        ));
    }
    // Who takes the file away begins anew.
    fs::remove_file(&path).unwrap();
    let anew = [counts("a", "")];
    assert_eq!(folder.one_after_the_other(&anew, 3), rehearsed(&anew, 3));
}

/// A `Stored` that only a later version brings finds what lies there, and one that cannot take it does not come.
#[test]
fn a_swap_finds_what_lies_there() {
    let folder = Folder::new("swap");
    folder.performed(&counts("a", ""), 5);
    let unfit = counts("a", "")
        .replace("Int", "Float")
        .replace(['0', '1'], "1.0");
    let mut versions = [unfit, counts("a", "")].into_iter();
    let first = project("7").in_folder(&folder.0);
    let first = Project::new(first.program().clone(), Vec::new())
        .map(|_| first)
        .unwrap();
    let told = performed(&first, 60, true, |told, change| {
        let ticks = told.iter().filter(|of| value(of).is_some()).count();
        if matches!(told.last(), Some(Told::Tick { .. })) && [2, 20].contains(&ticks) {
            let version = project(&versions.next().unwrap()).in_folder(&folder.0);
            let version = Changed::Version {
                project: Ok(version),
                confirm: true,
            };
            change.send(version).unwrap();
        }
    });
    let kept = told.iter().any(|of| matches!(of, Told::Kept { .. }));
    let swapped = told
        .iter()
        .position(|of| matches!(of, Told::Swapped { .. }));
    assert!(kept && swapped.is_some(), "{told:?}");
    let behind = &told[swapped.unwrap()..];
    let values: Vec<String> = behind.iter().filter_map(value).collect();
    let both = [counts("a", ""), counts("a", "")];
    let expected = rehearsed(&both, 5);
    assert_eq!(values[..5], expected[5..]);
    assert_eq!(found(behind)[0].len(), 1);
}

/// SWAP-70, STORE-21: a type that goes to another module while the program plays takes along what lies in the data folder: the
/// next start finds it with the new text, also where nothing is saved any more.
#[test]
fn what_is_saved_wanders_with_its_type() {
    let of = |module: &str| {
        format!(
            "(module haupt)\n(use {module})\n(Stored lage :type Lage :else (Aus))\n\
             (let [n (+ (prev n 0) 1) _ (when (= n 1) (Save lage (An (Werk :n 7))))]\n\
             \u{20} (match (stored lage) ((Aus) 0) ((An w) w.n)))\n;; ---\n\
             (module {module})\n(defrecord Werk (n Int))\n(defenum Lage (Aus) (An Werk))"
        )
    };
    let folder = Folder::new("wanders");
    let program = project(&of("eins")).in_folder(&folder.0);
    let mut is_sent = false;
    let told = performed(&program, 60, true, |told, change| {
        if told.iter().filter_map(value).count() == 5 && !is_sent {
            is_sent = true;
            let version = Changed::Version {
                project: Ok(project(&of("zwei")).in_folder(&folder.0)),
                confirm: false,
            };
            change.send(version).unwrap();
        }
    });
    let is_there = |of: &Told| matches!(of, Told::Swapped { .. });
    assert!(told.iter().any(is_there), "{told:?}");
    let last = told.iter().filter_map(value).next_back();
    let next = of("zwei").replace("(= n 1)", "false");
    let told = folder.performed(&next, 3);
    let values: Vec<String> = told.iter().filter_map(value).collect();
    assert_eq!(values.first(), last.as_ref(), "{told:?}");
}

/// A version with another type for a `Stored` of which this run has saved something does not come: the old one plays on, and
/// no later tick ends the show.
#[test]
fn a_swap_changes_no_type() {
    let folder = Folder::new("retyped");
    let unfit = "(Stored a :type Float :else 0.5)\n\
                 (let [n (+ (prev n 0) 1)] (if (< n 9) 0 (if (= (stored a) 0.5) 1 2)))";
    let program = project(&counts("a", "")).in_folder(&folder.0);
    let told = performed(&program, 40, true, |told, change| {
        if told.iter().filter_map(value).count() == 5
            && matches!(told.last(), Some(Told::Tick { .. }))
        {
            let version = Changed::Version {
                project: Ok(project(unfit).in_folder(&folder.0)),
                confirm: true,
            };
            change.send(version).unwrap();
        }
    });
    assert!(
        told.iter()
            .any(|of| matches!(of, Told::Kept { reason, .. } if reason.says == ANOTHER_TYPE)),
        "{told:?}"
    );
    let values: Vec<String> = told.iter().filter_map(value).collect();
    assert_eq!(values, rehearsed(&[counts("a", "")], 40));
}

/// Each `Stored` that finds something is told, also where two find the same (STORE-18).
#[test]
fn each_that_finds_something_is_told() {
    let folder = Folder::new("both");
    folder.performed(&counts("a", ""), 2);
    let both = "(Stored b :type Int :else 0 :was [a])\n(Stored c :type Int :else 0 :was [b a])\n\
                (Stored a :type Int :else 0)\n[(stored a) (stored b) (stored c)]";
    let told = folder.performed(both, 1);
    let names: Vec<&str> = found(&told)[0].iter().map(|found| found.0).collect();
    assert_eq!(names, ["b", "c", "a"]);
}

/// A program finds what it has saved wherever the command is given from.
#[test]
fn the_way_to_a_program_changes_nothing() {
    let (folder, text) = (Folder::new("way"), counts("a", ""));
    let ways = ["a.fuga", "show/a.fuga", "../show/a.fuga"];
    let values = ways.iter().flat_map(|name| {
        let project = called(name, &text).in_folder(&folder.0);
        let told = performed(&project, 2, true, |_, _| {});
        told.iter().filter_map(value).collect::<Vec<_>>()
    });
    let values: Vec<String> = values.collect();
    assert_eq!(values, rehearsed(&[text.clone(), text.clone(), text], 2));
}

/// A program that is not to write reads what lies there and leaves it as it is, and one without a folder says once that
/// nothing stays.
#[test]
fn who_is_not_to_write_writes_nothing() {
    let (folder, texts) = (Folder::new("reads"), [counts("a", ""), counts("a", "")]);
    let project = project(&texts[0]);
    let told = performed(&project.clone().in_folder(&folder.0), 2, false, |_, _| {});
    assert!(told.iter().any(|of| value(of).is_some()));
    assert!(!folder.0.join(".fugator").exists());
    folder.performed(&texts[0], 3);
    let before = folder.files();
    let told = performed(&project.clone().in_folder(&folder.0), 3, false, |_, _| {});
    let values: Vec<String> = told.iter().filter_map(value).collect();
    assert_eq!(values, rehearsed(&texts, 3)[3..]);
    assert_eq!(folder.files(), before);

    let told = performed(&project, 3, true, |_, _| {});
    let gone = told.iter().filter(|of| {
        matches!(
            of,
            Told::Device {
                state: State::Gone(_),
                ..
            }
        )
    });
    assert_eq!(gone.count(), 1, "{told:?}");
    let values: Vec<String> = told.iter().filter_map(value).collect();
    assert_eq!(values, rehearsed(&texts, 3)[..3]);
}

/// What cannot be written is told once and tried again, and stands there in the end.
#[test]
fn what_cannot_be_written_is_tried_again() {
    again_if_late(cannot_be_written);
}

fn cannot_be_written() {
    let folder = Folder::new("full");
    let in_the_way = folder.0.join(".fugator");
    fs::write(&in_the_way, "").unwrap();
    let project = project(&counts("a", "")).in_folder(&folder.0);
    let mut since = None;
    let told = performed(&project, 200, true, |told, _| {
        let gone = |of: &&Told| {
            matches!(
                of,
                Told::Device {
                    state: State::Gone(_),
                    ..
                }
            )
        };
        let many = told.iter().filter(gone).count();
        assert!(many < 2, "{told:?}");
        let since = since.get_or_insert_with(Instant::now);
        if many == 1 && in_the_way.is_file() && since.elapsed() > Duration::from_millis(1500) {
            fs::remove_file(&in_the_way).unwrap();
        }
    });
    let states = told.iter().filter(|of| matches!(of, Told::Device { .. }));
    let states: Vec<_> = states.collect();
    let is_again = matches!(
        states[..],
        [
            _,
            Told::Device {
                state: State::Open(_),
                ..
            }
        ]
    );
    assert!(is_again, "{states:?}");
    assert!(!told.iter().any(|of| matches!(of, Told::Missed { .. })));
    // Where it never can be, the end says so.
    let texts = [counts("a", ""), counts("a", "")];
    let last = told.iter().filter_map(value).next_back().unwrap();
    let next = folder.one_after_the_other(&texts[..1], 1);
    assert_eq!(rehearsed(&texts, 200)[199..201], [last, next[0].clone()]);
    fs::remove_dir_all(&in_the_way).unwrap();
    fs::write(&in_the_way, "").unwrap();
    let told = folder.performed(&texts[0], 3);
    assert!(
        told.iter().any(|of| matches!(of, Told::Missed { .. })),
        "{told:?}"
    );
}

/// A program that saves in every tick does not write in every tick.
#[test]
fn what_is_saved_all_the_time_is_written_now_and_then() {
    let folder = Folder::new("often");
    let project = project(&counts("a", "")).in_folder(&folder.0);
    let begun = Instant::now();
    let mut seen: Vec<Vec<(String, String)>> = Vec::new();
    performed(&project, 150, true, |_, _| {
        let files = folder.whole_files();
        if seen.last() != Some(&files) {
            seen.push(files);
        }
    });
    let most = begun.elapsed().as_secs_f32().ceil() + 2.0;
    assert!(seen.len() > 1 && (seen.len() as f32) <= most, "{seen:?}");
}

/// A program that is ended at any time finds what was saved a moment before, as a whole.
#[test]
fn what_is_saved_outlives_the_end_of_the_power() {
    let folder = Folder::new("killed");
    let show = folder.0.join("a.fuga");
    fs::write(&show, counts("a", "")).unwrap();
    let mut last = 0;
    for _ in 0..3 {
        let mut command = Command::new(env!("CARGO_BIN_EXE_fugator"));
        command
            .arg("play")
            .arg(&show)
            .args(["--json", "--size", "4x2"]);
        let command = command.stdin(Stdio::piped()).stdout(Stdio::piped());
        let mut child = command.stderr(Stdio::null()).spawn().unwrap();
        let lines = BufReader::new(child.stdout.take().unwrap()).lines();
        let values = lines.map_while(Result::ok).filter_map(|line| {
            let (_, value) = line.split_once("\"value\": \"")?;
            value.split_once('"')?.0.parse::<i32>().ok()
        });
        let (mut begins, mut shown) = (None, 0);
        for value in values {
            begins.get_or_insert(value);
            shown = value;
            // The first is written at once, the next a second later.
            if value - begins.unwrap() == 80 {
                break;
            }
        }
        child.kill().unwrap();
        child.wait().unwrap();
        let begins = begins.unwrap();
        assert!(
            begins <= last + 1 && (last == 0 || begins > last - 80),
            "{begins} {last}"
        );
        last = shown;
    }
}
