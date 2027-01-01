//! The files of a program that plays (`87-files`), as they lie on the disk: what it reads, also when that changes,
//! and what it writes. What a program gives is not stated here (AGENTS.md rule 30): it is held against a rehearsal of
//! the recording (ZS-10), against the same content as a line of a script, or against what the program sends.

use std::fs;
use std::ops::ControlFlow;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Sender, channel};
use std::time::{Duration, Instant, SystemTime};

use fugator::command::{
    Changed, END, Performance, Placed, Rehearsal, State, Told, in_short, perform, rehearse,
};
use fugator::mode::Mode;
use fugator::play::{
    Change, Contents, Host, Incoming, New, Peripheral, Unreadable, play, script_line,
};
use fugator::project::{File, Project};
use fugator::{Finding, Outcome, Program, Size, Tick};

/// A new folder for one test, which goes with it.
struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Folder {
        let name = format!("fugator-{}-disk-{name}", std::process::id());
        let folder = std::env::temp_dir().join(name);
        fs::create_dir(&folder).unwrap();
        Folder(folder)
    }

    fn write(&self, name: &str, text: &str) {
        fs::write(self.0.join(name), text).unwrap();
    }

    fn read(&self, name: &str) -> String {
        fs::read_to_string(self.0.join(name)).unwrap()
    }

    /// The names of what lies in a folder of it, but for what is hidden.
    fn names(&self, of: &str) -> Vec<String> {
        let entries = fs::read_dir(self.0.join(of)).unwrap();
        let names = entries.map(|entry| entry.unwrap().file_name().into_string().unwrap());
        let mut names: Vec<String> = names.filter(|name| !name.starts_with('.')).collect();
        names.sort();
        names
    }

    fn project(&self, text: &str) -> Project {
        project(text).in_folder(&self.0)
    }

    /// Performs a program that lies here for so many ticks.
    fn performed(&self, text: &str, ticks: usize) -> Vec<Told> {
        performed(&self.project(text), ticks, true, |_, _, _| {})
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn project(text: &str) -> Project {
    let file = File {
        name: "a.fuga".to_string(),
        text: text.to_string(),
    };
    Project::new(file, Vec::new()).unwrap()
}

/// Performs a program for at most so many ticks, and gives what was told. With all of it `hears` can end the run
/// and change the program.
fn performed(
    project: &Project,
    ticks: usize,
    writes: bool,
    hears: impl FnMut(&[Told], &Sender<Result<String, String>>, &Sender<Changed>),
) -> Vec<Told> {
    performed_in_time(project, ticks, [writes, false], hears)
}

/// The same, which leaves out ticks where the computer does not keep up, or none.
fn performed_in_time(
    project: &Project,
    ticks: usize,
    [writes, keeps_up]: [bool; 2],
    mut hears: impl FnMut(&[Told], &Sender<Result<String, String>>, &Sender<Changed>),
) -> Vec<Told> {
    let (send, lines) = channel();
    let (change, changes) = channel();
    let performance = Performance {
        size: Size::Of(4, 2),
        keeps_up,
        ticks: Some(ticks),
        lines: &lines,
        writes,
        confirm: false,
        changes: Some(&changes),
    };
    let mut told = Vec::new();
    let mut hear = |of: Told| {
        told.push(of);
        hears(&told, &send, &change);
        Ok(())
    };
    perform(project, &performance, None, in_short, None, &mut hear).unwrap();
    told
}

/// How it was with a device, one state after the other.
fn states<'t>(told: &'t [Told], device: &str) -> Vec<&'t State> {
    let states = told.iter().filter_map(|of| match of {
        Told::Device { name, state } if name == device => Some(state),
        _ => None,
    });
    states.collect()
}

fn is_gone(state: &&State) -> bool {
    matches!(state, State::Gone(_))
}

/// The values of the ticks, one after the other, each once where it stays.
fn values(told: &[Told]) -> Vec<&str> {
    let mut values: Vec<&str> = told.iter().filter_map(value).collect();
    values.dedup();
    values
}

fn value(of: &Told) -> Option<&str> {
    match of {
        Told::Tick { shown, .. } => shown.value.as_deref(),
        _ => None,
    }
}

fn missed(told: &[Told]) -> Vec<&str> {
    let missed = told.iter().filter_map(|of| match of {
        Told::Missed { message, .. } => Some(message.as_str()),
        _ => None,
    });
    missed.collect()
}

/// What a program gives in a rehearsal without a file.
fn rehearsed(text: &str, ticks: usize) -> Vec<String> {
    let rehearsal = Rehearsal {
        ticks,
        size: Size::Of(4, 2),
        limit: None,
    };
    let answer = rehearse(&project(text), rehearsal, None, in_short, None).unwrap();
    let values = answer.ticks.into_iter().map(|tick| tick.value.unwrap());
    values.collect()
}

/// The findings of a rehearsal beside the files of the program.
fn rehearsed_in(project: &Project) -> Vec<Placed> {
    let rehearsal = Rehearsal {
        ticks: 1,
        size: Size::Unknown,
        limit: None,
    };
    let answer = rehearse(project, rehearsal, None, in_short, None);
    answer.unwrap().findings
}

/// The lines with a hint at a missing file.
fn hints(findings: &[Placed]) -> Vec<u32> {
    let hints = findings.iter().filter(|of| of.code == "W-HINWEIS-24");
    hints.map(|of| of.line).collect()
}

/// ZS-10: what came in, as the lines of a script behind the program, gives the same ticks.
fn is_as_recorded(text: &str, told: &[Told]) {
    let mut recording = text.to_string();
    let lines = told.iter().filter_map(|of| match of {
        Told::Heard { at, line, .. } | Told::Lasted { at, line, .. } => Some((*at, line)),
        _ => None,
    });
    let mut lines: Vec<_> = lines.collect();
    // How long a tick has computed is told when it has ended (LAG-34).
    lines.sort_by_key(|of| of.0);
    for (at, line) in lines {
        recording += "\n";
        recording += &script_line(at, line).unwrap();
    }
    let played: Vec<&str> = told.iter().filter_map(value).collect();
    assert_eq!(rehearsed(&recording, played.len()), played);
}

/// A program that reads a file and says whether it can.
fn reads(file: &str, of_type: &str, other: &str) -> String {
    format!(
        "(defrecord Zeile (name String) (zahl Float))\n(defrecord Liest (was {of_type}) (gut Bool))\n\
         (File x :file \"{file}\" :type {of_type} :else {other} :watch true)\n\
         (let [] (Liest :was (file x) :gut (ok? x)))"
    )
}

/// FILE-41, FILE-49, FILE-50: what stands in a file is there in the first tick, as if a line of a script said it.
#[test]
fn a_file_is_read_before_the_first_tick() {
    let folder = Folder::new("first");
    folder.write("a.csv", "\u{feff}name;zahl\r\nSüd;1,5\r\n\"a;b\";2\r\n");
    folder.write("a.json", "[1.5,\n 2]");
    folder.write("a.txt", "a \"b\"\nc");
    let table = reads("a.csv", "(List Zeile)", "(list Zeile)");
    let numbers = reads("a.json", "(List Float)", "(list Float)");
    let text = reads("a.txt", "String", "\"\"");
    for (text, line) in [
        (
            table,
            "[(Zeile :name \"Süd\" :zahl 1.5) (Zeile :name \"a;b\" :zahl 2.0)]",
        ),
        (numbers, "[1.5 2.0]"),
        (text, "\"a \\\"b\\\"\\nc\""),
    ] {
        let told = folder.performed(&text, 2);
        let script = format!("{text}\n;; @ 0 x {line}");
        let played: Vec<&str> = told.iter().filter_map(value).collect();
        assert_eq!(played, rehearsed(&script, 2));
        assert_ne!(played, rehearsed(&text, 2));
        assert!(matches!(states(&told, "x")[..], [State::Open(_)]));
        is_as_recorded(&text, &told);
    }
}

/// However deep the values of a file stand in one another, the run goes on, also in the small stack of a thread.
#[test]
fn a_deep_file_ends_no_run() {
    let folder = Folder::new("deep");
    let text = "(defrecord Ast (k (List Ast)))\n\
                (File x :file \"a.json\" :type Ast :else (Ast :k (list Ast)))\n[(file x)]";
    let is_open = [60, 200, 300, 100_000].map(|levels| {
        folder.write(
            "a.json",
            &["{\"k\": [".repeat(levels), "]}".repeat(levels)].concat(),
        );
        let told = folder.performed(text, 2);
        assert_eq!(values(&told).len(), 1);
        matches!(states(&told, "x")[..], [State::Open(_)])
    });
    assert_eq!(is_open, [true, true, false, false]);
}

/// The same with cases and maps between the records. A test is built without optimization and then takes several times the
/// stack, so that this one gets more of it.
#[test]
fn a_file_with_a_long_chain_ends_no_run() {
    let runs = || {
        let folder = Folder::new("chain");
        // A map takes three times the depth of a `Some`.
        for (of, begins, ends, goes_deeper) in [
            ("(List (Option Glied))", "{\"k\": [", "]}", true),
            (
                "(List (Map String Glied))",
                "{\"k\": [{\"a\": ",
                "}]}",
                false,
            ),
            ("(Result (List Glied))", "{\"k\": [", "]}", true),
        ] {
            let text = format!(
                "(defrecord Glied (k {of}) (n (Option Int)))
(File x :file \"a.json\" :type (List Glied) :else (list Glied))
(count (file x))"
            );
            let is_open = [100, 166, 400].map(|levels| {
                let deep = [
                    &begins.repeat(levels)[..],
                    "{\"k\": []}",
                    &ends.repeat(levels),
                ];
                folder.write("a.json", &format!("[{}]", deep.concat()));
                let told = folder.performed(&text, 2);
                assert_eq!(values(&told).len(), 1, "{of} {levels}");
                is_as_recorded(&text, &told);
                matches!(states(&told, "x")[..], [State::Open(_)])
            });
            assert_eq!(is_open, [true, goes_deeper, false], "{of}");
        }
    };
    let thread = std::thread::Builder::new().stack_size(16 << 20);
    thread.spawn(runs).unwrap().join().unwrap();
}

/// FILE-55: where a field is missing, the record is the one that a program writes with what stands behind its `:else`, which
/// has the type of the field.
#[test]
fn a_missing_field_is_what_stands_behind_its_else() {
    let folder = Folder::new("missing");
    folder.write("a.json", "[{\"a\": 1}]");
    for (of, otherwise) in [
        ("Float", "5"),
        ("Bool", "true"),
        ("Vec2", "(vec2 1 2)"),
        ("Date", "2026-12-24"),
        ("WallTime", "(wall-time 2026-07-01 08:00)"),
        ("(Option Int)", "(None)"),
        ("(Option Float)", "(Some 5)"),
        ("(Option (Option Art))", "(Some (None))"),
        ("(Option Art)", "(Some (Kind))"),
        ("(List Float)", "[1 (+ 1 1) 0.5]"),
        ("(List (Option Int))", "[(None)]"),
        ("(Result Float)", "(Ok 2)"),
        (
            "(Result Int)",
            "(Err (Error :text \"a\" :unfinished false))",
        ),
        ("(Map String Int)", "{}"),
        ("(Map String Float)", "{\"a\" 1}"),
        ("(List (Map String Int))", "(list {})"),
    ] {
        let program = format!(
            "(defenum Art (Kind) (Erwachsen))\n(defrecord Zeile (a Int) (f {of} :else {otherwise}))\n\
             (File x :file \"a.json\" :type (List Zeile) :else (list Zeile) :watch true)\n(file x)"
        );
        let told = folder.performed(&program, 1);
        let line = format!("x [(Zeile :a 1 :f {otherwise})]");
        let clock = told.iter().find_map(|of| match of {
            Told::Heard { line, .. } if line.starts_with("wall-clock") => Some(line.clone()),
            _ => None,
        });
        let mut script = program.clone();
        for line in clock.into_iter().chain([line]) {
            script += &format!("\n;; @ 0 {line}");
        }
        assert_eq!(values(&told), rehearsed(&script, 1), "{of}");
        is_as_recorded(&program, &told);
    }
}

/// Where nothing can stand for a missing field, the file cannot be read, and the recording says so.
#[test]
fn a_missing_field_without_a_value_to_record_is_a_fault() {
    let folder = Folder::new("missing-value");
    for (of, otherwise) in [
        ("(Option Int)", "3"),
        ("Float", "(count [1 2])"),
        ("Float", "(/ 1.0 0.0)"),
        ("(List Float)", "[(sqrt -1.0)]"),
        ("WallTime", "wall-clock"),
    ] {
        let program = format!(
            "(defrecord Zeile (a Int) (f {of} :else {otherwise}))\n\
             (File x :file \"a.json\" :type (List Zeile) :else (list Zeile) :watch true)\n(file x)"
        );
        let is_open = ["[]", "[{\"a\": 1}]"].map(|content| {
            folder.write("a.json", content);
            let told = folder.performed(&program, 1);
            is_as_recorded(&program, &told);
            matches!(states(&told, "x")[..], [State::Open(_)])
        });
        assert_eq!(is_open, [true, false], "{of} {otherwise}");
    }
}

/// MOD-01: what stands behind an `:else` is read in the module that defines the record.
#[test]
fn a_missing_field_can_be_a_case_of_another_module() {
    let folder = Folder::new("missing-elsewhere");
    let program = "(module haupt)\n(use tage)
(File x :file \"a.json\" :type (List Zeile) :else (list Zeile) :watch true)\n(file x)
;; ---\n(module tage)\n(use arten :as von)\n(defenum Tag (Werktag) (Fest))
(defrecord Zeile (tag Tag :else (Fest)) (art (Option von/Art) :else (Some (von/Kind))))
;; ---\n(module arten)\n(defenum Art (Erwachsen) (Kind))";
    let performs = folder.project(program).performing();
    let [missing, there] = ["[{}]", "[{\"tag\": \"Fest\", \"art\": \"Kind\"}]"].map(|content| {
        folder.write("a.json", content);
        let told = performed(&performs, 1, true, |_, _, _| {});
        assert!(
            matches!(states(&told, "x")[..], [State::Open(_)]),
            "{told:?}"
        );
        is_as_recorded(performs.text(), &told);
        values(&told)[0].to_string()
    });
    assert_eq!(missing, there);
}

/// FILE-46, FILE-51, FILE-55, FILE-57, FILE-61: days, times, cases, maps, and what is missing or cannot be read come in, and
/// the line that the recording has of them gives the same, also where nothing in it fixes its type (ZS-10).
#[test]
fn what_can_be_missing_is_recorded_as_it_was_read() {
    let folder = Folder::new("types");
    let types = "(defenum Art (Konzert) (Kino))
(defrecord Tag (am Date) (um (Option TimeOfDay)) (art (Option Art)) (wann (Option WallTime)))\n";
    let table =
        "am;um;art;wann\n24.12.2026;18:00;Kino;24.12.2026 18:00\nmorgen;;;\n2026-12-25;;;\n";
    let days =
        "[{\"am\": \"2026-12-24\", \"wann\": 1.5}, {\"am\": \"2026-12-24\", \"art\": \"kino\"}]";
    for (file, of, content) in [
        ("a.csv", "(List (Result Tag))", table),
        ("a.csv", "(List (Result Tag))", "am\n24:00\n"),
        ("a.json", "(List Tag)", days),
        ("a.json", "(List (Option Tag))", "[null, null]"),
        (
            "a.json",
            "(Map String (Option Date))",
            "{\"a\": null, \"b\": \"1.1.2027\"}",
        ),
        ("a.json", "(Map String (Map String Int))", "{}"),
        ("a.json", "(List (Map String Int))", "[{}, {\"a\": 1}]"),
        ("a.json", "(Option (Option Int))", "null"),
        ("a.json", "(Result (List Int))", "{}"),
        (
            "a.json",
            "(List WallTime)",
            "[0, \"2026-07-01 12:00:00.25\"]",
        ),
    ] {
        folder.write(file, content);
        let text = format!(
            "{types}(File x :file \"{file}\" :type (Option {of}) :else (None) :watch true)\n(file x)"
        );
        // A table has no `Option` around it.
        let text = match file {
            "a.csv" => text.replace(
                &format!("(Option {of}) :else (None)"),
                &format!("{of} :else (list (Result Tag))"),
            ),
            _ => text,
        };
        let told = folder.performed(&text, 2);
        assert!(
            matches!(states(&told, "x")[..], [State::Open(_)]),
            "{told:?}"
        );
        is_as_recorded(&text, &told);
    }
}

/// FILE-44: a file with more in it than the engine takes cannot be read, and it says which one and why.
#[test]
fn a_file_that_is_too_large_cannot_be_read() {
    let folder = Folder::new("large");
    folder.write("a.json", &format!("[{}1]", "1,".repeat(1 << 21)));
    let text =
        reads("a.json", "(List Int)", "(list Int)").replace("(file x)", "[(count (file x))]");
    let told = folder.performed(&text, 2);
    assert!(matches!(states(&told, "x")[..], [State::Gone(why)] if why.starts_with("a.json: ")));
    is_as_recorded(&text, &told);
}

/// FILE-43, FILE-44, FILE-63, FILE-67, FILE-69: a file that changes is read again; what cannot be read changes
/// nothing but `ok?`, and neither does one that goes.
#[test]
fn a_file_is_read_again_when_it_changes() {
    let folder = Folder::new("again");
    folder.write("a.json", "1");
    let text = reads("a.json", "Int", "0");
    let steps = [Some("2"), Some("[3"), Some("4"), None, Some("5")];
    let mut steps = steps.into_iter();
    let mut seen = 0;
    let hears = |told: &[Told], send: &Sender<Result<String, String>>, _: &Sender<Changed>| {
        // The next one, once the program has said something new of the last.
        let is_new = matches!(told.last(), Some(Told::Tick { .. })) && values(told).len() > seen;
        if !is_new {
            return;
        }
        seen += 1;
        match steps.next() {
            Some(Some(content)) => folder.write("a.json", content),
            Some(None) => fs::remove_file(folder.0.join("a.json")).unwrap(),
            None => send.send(Ok(END.to_string())).unwrap(),
        }
    };
    let told = performed(&folder.project(&text), 60 * 60, true, hears);
    let line = |k: usize, says: &str| format!("\n;; @ {k} x {says}");
    let says = ["1", "2", ":unreadable", "4", ":gone", "5"];
    let script: String = (0..).zip(says).map(|(k, says)| line(4 * k, says)).collect();
    let mut as_scripted = rehearsed(&format!("{text}{script}"), 12);
    as_scripted.dedup();
    assert_eq!(values(&told), as_scripted);
    let states = states(&told, "x");
    let gone: Vec<bool> = states.iter().map(is_gone).collect();
    assert_eq!(gone, [false, true, false, true, false]);
    // Which file, which line (FILE-45).
    assert!(matches!(states[1], State::Gone(why) if why.starts_with("a.json, line 1: ")));
    is_as_recorded(&text, &told);
}

/// FILE-66, FILE-67: with `:watch false` it is read once, with `:watch true` again, and without either in a show and an
/// installation only once.
#[test]
fn whether_a_file_is_read_once_says_the_mode() {
    let all = [
        (Mode::Develop, " :watch false", 1),
        (Mode::Develop, "", 2),
        (Mode::Rehearsal, "", 2),
        (Mode::Show, "", 1),
        (Mode::Installation, "", 1),
        (Mode::Installation, " :watch true", 2),
    ];
    std::thread::scope(|scope| {
        for (k, (mode, watch, contents)) in all.into_iter().enumerate() {
            scope.spawn(move || {
                let folder = Folder::new(&format!("once-{k}"));
                folder.write("a.json", "1");
                let text = reads("a.json", "Int", "0").replace(" :watch true", watch);
                let project = folder.project(&text).with_mode(mode);
                let told = performed(&project, 70, true, |told, _, _| {
                    if told.len() == 5 {
                        folder.write("a.json", "2");
                    }
                });
                assert_eq!(values(&told).len(), contents, "{mode:?}{watch}");
            });
        }
    });
}

/// FILE-47: where a file cannot be read in the beginning, its last content that could be read holds; where it is
/// gone, that does not count.
#[test]
fn the_last_content_holds_where_a_file_is_broken_in_the_beginning() {
    let folder = Folder::new("last");
    let text = reads("a.json", "Int", "0").replace(" :gut (ok? x)", " :gut true");
    folder.write("a.json", "7");
    let good = folder.performed(&text, 2);
    folder.write("a.json", "7 8");
    let broken = folder.performed(&text, 2);
    assert_eq!(values(&broken), values(&good));
    assert!(matches!(states(&broken, "x")[..], [State::Gone(_)]));
    is_as_recorded(&text, &broken);
    fs::remove_file(folder.0.join("a.json")).unwrap();
    let missing = folder.performed(&text, 2);
    assert_eq!(values(&missing), rehearsed(&text, 1));
    assert_ne!(values(&missing), values(&good));
}

/// A program that sends these records to a `CsvLog` in its first tick.
fn logs(fields: &str, records: &str, options: &str) -> String {
    format!(
        "(defrecord Zeile {fields})\n(CsvLog p :file \"log/p.csv\" :type Zeile {options})\n\
         (when (entered?) (for-each [z [{records}]] (send z -> p)))\n(ok? p)"
    )
}

const FIELDS: &str = "(name String) (zahl Float)";
const RECORDS: &str = "(Zeile :name \"a, \\\"b\\\"\\nc\" :zahl 0.1) (Zeile :name \"\" :zahl -2.5)";

/// FILE-77, FILE-81, FILE-84, FILE-85: what a program writes it reads as the same, and it goes on behind what is
/// there.
#[test]
fn a_log_is_read_as_it_was_sent() {
    let folder = Folder::new("log");
    for options in [":time false", ":time false :separator \";\""] {
        let sends = logs(FIELDS, RECORDS, options);
        assert_eq!(missed(&folder.performed(&sends, 2)), [""; 0]);
        folder.performed(&sends, 2);
        let read = reads("log/p.csv", "(List Zeile)", "(list Zeile)");
        let script = format!("{read}\n;; @ 0 x [{RECORDS} {RECORDS}]");
        assert_eq!(values(&folder.performed(&read, 2)), rehearsed(&script, 1));
        fs::remove_file(folder.0.join("log/p.csv")).unwrap();
    }
}

/// FILE-57, FILE-80, TEXT-08, TIME-43: in a cell stands what `str` gives of the value, also of the one in a `Some`, and
/// nothing for a `(None)`; the name of a case is the one that its module writes. And it is read as the same value
/// (FILE-84).
#[test]
fn a_cell_holds_the_text_of_its_value() {
    let kinds = [
        ("Int", "-7", "2147483647"),
        ("Float", "0.1", "-250000000000.0"),
        ("Bool", "true", "false"),
        ("String", "\"a b\"", "\"None\""),
        ("Date", "2026-12-24", "0999-01-02"),
        ("TimeOfDay", "18:05:07", "00:00"),
        (
            "WallTime",
            "(wall-time 2026-07-24 18:00:01)",
            "(wall-time 1969-12-31 23:59)",
        ),
        ("Art", "(Kind)", "(Erwachsen)"),
        ("Tag", "(Fest)", "(Werktag)"),
    ];
    let folder = Folder::new("cells");
    let [mut fields, mut there, mut missing] = [const { String::new() }; 3];
    let [mut texts, mut others] = [const { String::new() }; 2];
    for (k, (of, a, b)) in kinds.into_iter().enumerate() {
        fields += &format!("(a{k} {of}) (b{k} (Option {of}))");
        there += &format!(" :a{k} {a} :b{k} (Some {b})");
        missing += &format!(" :a{k} {b} :b{k} (None)");
        texts += &format!("(str {a}) (str {b})");
        others += &format!("(str {b}) \"\"");
    }
    let with = |forms: &str| {
        // Only the types of a module with a name can stand in a line of a recording.
        let own = "(module zeiten)\n(use tage)\n(defenum Art (Kind) (Erwachsen))";
        format!("{own}\n{forms}\n;; ---\n(module tage)\n(defenum Tag (Werktag) (Fest))")
    };
    let records = format!("(Zeile{there}) (Zeile{missing})");
    let sends = logs(&fields, &records, ":time false");
    let told = folder.performed(&with(&sends), 2);
    assert_eq!(missed(&told), [""; 0]);
    let written = folder.read("log/p.csv");
    let texts = [texts, others].map(|of| {
        let told = folder.performed(&with(&format!("(join [{of}] \",\")")), 1);
        values(&told)[0].trim_matches('"').to_string()
    });
    assert_eq!(written.lines().skip(1).collect::<Vec<_>>(), texts);
    let source = "(File x :file \"log/p.csv\" :type (List Zeile) :else (list Zeile))\n(file x)";
    let [read, sent] = [source, &format!("[{records}]")].map(|gives| {
        let text = with(&format!("(defrecord Zeile {fields})\n{gives}"));
        let performs = folder.project(&text).performing();
        let told = performed(&performs, 1, true, |_, _, _| {});
        is_as_recorded(performs.text(), &told);
        values(&told)[0].to_string()
    });
    assert_eq!(read, sent);
}

/// DEVICE-99: a record with a number that is not finite is no line, and that is told once.
#[test]
fn a_log_takes_no_number_that_is_not_finite() {
    let folder = Folder::new("not-finite");
    let line = "(Zeile :name \"b\" :zahl 1.5)";
    let with = |numbers: [&str; 2]| {
        let [a, c] = numbers.map(|x| format!("(Zeile :name \"a\" :zahl {x})"));
        logs(FIELDS, &format!("{a} {line} {c}"), ":time false")
    };
    let told = folder.performed(&with(["(/ -1.0 0.0)", "(/ 0.0 0.0)"]), 2);
    assert_eq!(missed(&told).len(), 1);
    let written = folder.read("log/p.csv");
    fs::remove_file(folder.0.join("log/p.csv")).unwrap();
    folder.performed(&logs(FIELDS, line, ":time false"), 2);
    assert_eq!(written, folder.read("log/p.csv"));
}

/// FILE-78, FILE-82, FILE-97: the first column says when; a file with other columns, or that is no table, goes out of
/// the way.
#[test]
fn another_table_goes_out_of_the_way() {
    let folder = Folder::new("other");
    let sends = logs(FIELDS, RECORDS, "");
    folder.performed(&sends, 2);
    let first = folder.read("log/p.csv");
    let lines: Vec<&str> = first.lines().collect();
    assert_eq!(lines[0], "time,name,zahl");
    let time = lines[1].split(',').next().unwrap();
    let digits = |of: &str| {
        of.split(['-', ' ', ':'])
            .map(|n| n.parse::<u32>().is_ok())
            .collect::<Vec<bool>>()
    };
    assert_eq!(digits(time), [true; 6]);
    folder.performed(&logs("(anders Int)", "(Zeile :anders 1)", ""), 2);
    assert_eq!(folder.names("log"), ["p-1.csv", "p.csv"]);
    assert_eq!(folder.read("log/p-1.csv"), first);
    folder.write("log/p.csv", "time,name,zahl\n\"");
    folder.performed(&sends, 2);
    assert_eq!(folder.names("log"), ["p-1.csv", "p-2.csv", "p.csv"]);
    assert_eq!(
        folder.read("log/p.csv").lines().count(),
        first.lines().count()
    );
}

/// FILE-78, TIME-22: the first column is the wall clock of the program, as a field of the same tick has it, also once a
/// line has set that clock back.
#[test]
fn a_log_goes_by_the_clock_of_the_program() {
    let folder = Folder::new("clock");
    let reads = "(defrecord Zahl (n Int))\n(defrecord Zeit (n Int) (zeit WallTime))
(CsvLog p :file \"p.csv\" :type Zahl)\n(CsvLog q :file \"q.csv\" :type Zeit)
(let [n (+ (prev n 0) 1)] (do (send (Zahl :n n) -> p) (send (Zeit :n n :zeit wall-clock) -> q)))";
    let set = "wall-clock 2026-10-31T23:59:59.8+05:30";
    let told = performed(&folder.project(reads), 40, true, |told, send, _| {
        if let Some(Told::Tick { number: 5, .. }) = told.last() {
            send.send(Ok(set.to_string())).unwrap();
        }
    });
    let is_set = |of: &Told| matches!(of, Told::Took { line, .. } if line == set);
    assert!(told.iter().any(is_set), "{told:?}");
    let [p, q] = ["p.csv", "q.csv"].map(|name| folder.read(name));
    let line = |line: &str| {
        line.split_once(',')
            .map(|(a, b)| [a.to_string(), b.to_string()])
    };
    let p: Vec<_> = p.lines().skip(1).filter_map(line).collect();
    let q: Vec<_> = q.lines().skip(1).filter_map(line).collect();
    assert_eq!(p.len(), 40);
    assert!(
        p.iter()
            .zip(&q)
            .all(|([at, n], [m, zeit])| at == zeit && n == m),
        "{p:?} {q:?}"
    );
    let is_set_back = p.windows(2).filter(|of| of[1][0] < of[0][0]).count();
    assert_eq!(is_set_back, 1, "{p:?}");
}

/// ZS-10, STORE-20: what a run of so many ticks has written and saved is that of these ticks, also where another one begins
/// before the next tick of `show`, and where the last one has taken long. So several runs of a program that counts on from
/// what it has saved write what a single one does that is as long.
#[test]
fn a_run_ends_with_its_last_tick() {
    let counts = |rate: u32, rounds: u32| {
        format!(
            "(Venue F (Output w :display 1 :rate {rate}))\n(Stored s :type Int :else 0)\n(defrecord Zahl (n Int))
(CsvLog p :file \"p.csv\" :type Zahl :time false)
(let [n (+ (prev n (stored s)) 1)
      x (fold (seconds now) (range {rounds}) (fn [a b] (+ (sin a) (float b))))]
  (do (Save s n) (send (Zahl :n (if (> x -2.0) n 0)) -> p) (output w (generate (pixels 1 1) (fn [q] (rgb x x x))))))"
        )
    };
    for (rate, rounds) in [(60, 0), (240, 0), (90, 0), (60, 1 << 17), (240, 1 << 17)] {
        let written = |runs: &[usize]| {
            let folder = Folder::new(&format!("ends-{rate}-{rounds}-{}", runs.len()));
            for &ticks in runs {
                let told = folder.performed(&counts(rate, rounds), ticks);
                let shown = told.iter().filter(|of| matches!(of, Told::Tick { .. }));
                assert_eq!(shown.count(), ticks, "{told:?}");
            }
            let lines = folder.read("p.csv");
            assert_eq!(
                lines.lines().count(),
                1 + runs.iter().sum::<usize>(),
                "{lines}"
            );
            lines
        };
        assert_eq!(written(&[3, 4, 5]), written(&[12]), "{rate} {rounds}");
    }
}

/// How long a tick has computed that has taken long.
fn lasted(of: &Told) -> Option<Duration> {
    match of {
        Told::Lasted { line, .. } => {
            let seconds = line.rsplit(' ').next().unwrap().parse().unwrap();
            Some(Duration::from_secs_f64(seconds))
        }
        _ => None,
    }
}

/// Performs a program for three seconds, in which each tick makes so many rounds that it takes longer than a tenth of one.
/// So most seconds of a clock begin in the middle of a tick. Gives its folder, and what was told and when.
fn with_long_ticks(name: &str, text: impl Fn(u32) -> String) -> (Folder, Vec<(Told, SystemTime)>) {
    for rounds in (10..).map(|k| 1 << k) {
        let (begun, mut told, mut long) = (Instant::now(), Vec::new(), 0);
        let folder = Folder::new(&format!("{name}-{rounds}"));
        let project = folder.project(&text(rounds));
        performed_in_time(&project, 60 * 60, [true; 2], |all, send, _| {
            let last = all.last().unwrap();
            told.push((last.clone(), SystemTime::now()));
            long += usize::from(lasted(last).is_some_and(|of| of > Duration::from_millis(100)));
            let ticks = all.iter().filter(|of| matches!(of, Told::Tick { .. }));
            let has_all = match long {
                0..3 => ticks.count() > 4,
                _ => begun.elapsed() > Duration::from_secs(3),
            };
            if has_all {
                let _ = send.send(Ok(END.to_string()));
            }
        });
        if long >= 3 {
            return (folder, told);
        }
    }
    panic!("no tick has taken long");
}

/// FILE-78, TIME-22: also where a tick takes long, a log has the time at which it begins.
#[test]
fn a_log_has_the_time_at_which_a_tick_begins() {
    // Another one in each tick.
    let sum = |rounds| {
        format!(
            "(fold (seconds now) (range {rounds}) (fn [a k] (+ (* a 0.5) (sin (+ a (float k))))))"
        )
    };
    // As a field of the same tick has it.
    let (folder, _) = with_long_ticks("reads", |rounds| {
        format!(
            "(defrecord Zahl (s Bool))\n(defrecord Zeit (zeit WallTime))
(CsvLog p :file \"p.csv\" :type Zahl)\n(CsvLog q :file \"q.csv\" :type Zeit)
(let [s {}] (do (send (Zahl :s (< s 1000.0)) -> p) (send (Zeit :zeit wall-clock) -> q)))",
            sum(rounds)
        )
    });
    let [p, q] = ["p.csv", "q.csv"].map(|name| folder.read(name));
    let times = p.lines().map(|line| line.split(',').next().unwrap());
    assert!(times.skip(1).eq(q.lines().skip(1)), "{p}\n{q}");

    // And where the program does not ask for the time, that of the computer before the tick has computed for so long.
    let (folder, told) = with_long_ticks("alone", |rounds| {
        format!(
            "(defrecord Zahl (s Bool))\n(CsvLog p :file \"p.csv\" :type Zahl)
(let [s {}] (send (Zahl :s (< s 1000.0)) -> p))",
            sum(rounds)
        )
    });
    let p = folder.read("p.csv");
    let (mut lines, mut are_long) = (p.lines().skip(1).peekable(), 0);
    for (of, end) in &told {
        // It is told right before what the tick gives.
        if matches!(of, Told::Tick { .. }) {
            lines.next();
        }
        let (Some(took), Some(line)) = (lasted(of), lines.peek()) else {
            continue;
        };
        // In which second of its minute the tick began at the latest, whatever hour it is where the computer stands.
        let begun = *end + Duration::from_millis(1) - took;
        let begun = begun.duration_since(SystemTime::UNIX_EPOCH).unwrap();
        let time = line.split(',').next().unwrap();
        let second: u64 = time.rsplit(':').next().unwrap().parse().unwrap();
        let ago = (begun.as_secs() + 60 - second) % 60;
        assert!(ago < 30, "{time}, {}:\n{p}", begun.as_secs() % 60);
        are_long += 1;
    }
    assert!(are_long > 2, "{told:?}");
}

/// FILE-86: while a file cannot be written the program knows it, and no line is lost.
#[test]
fn a_log_waits_until_it_can_write() {
    let folder = Folder::new("waits");
    let in_the_way = folder.0.join("log/p.csv");
    fs::create_dir_all(&in_the_way).unwrap();
    let sends = logs(FIELDS, RECORDS, ":time false");
    let never = folder.performed(&sends, 4);
    assert!(states(&never, "p").iter().all(is_gone));
    assert_eq!(missed(&never), ["2 lines"]);
    let told = performed(&folder.project(&sends), 60 * 60, true, |told, send, _| {
        if let Some(Told::Device { state, .. }) = told.last() {
            match state {
                State::Gone(_) => fs::remove_dir(&in_the_way).unwrap(),
                _ => send.send(Ok(END.to_string())).unwrap(),
            }
        }
    });
    let gone: Vec<bool> = states(&told, "p").iter().map(is_gone).collect();
    assert_eq!(gone, [true, false]);
    is_as_recorded(&sends, &told);
    let there = Folder::new("there");
    there.performed(&sends, 2);
    assert_eq!(folder.read("log/p.csv"), there.read("log/p.csv"));
}

/// FILE-88 to FILE-91, FILE-94: a folder takes texts and pictures under names that do not lead out of it.
#[test]
fn a_folder_takes_texts_and_pictures() {
    let folder = Folder::new("folder");
    let picture = "(generate (rel 1.0) (fn [p] p.uv.x))";
    let written = [
        "(WriteText \"b/a.txt\" \"Süd\\n\")",
        "(WriteText \"alt.txt\" \"neu\")",
        "(WriteText \"../a.txt\" \"x\")",
        "(WriteText \"/a.txt\" \"x\")",
    ];
    let texts = format!("(for-each [t [{}]] (send t -> f))", written.join(" "));
    let pictures =
        ["a.png", "a.jpg"].map(|name| format!("(send (WriteImage \"{name}\" {picture}) -> f)"));
    let sends = [vec![texts], pictures.to_vec()].concat();
    let sends = sends.iter().map(|of| format!("\n(when (entered?) {of})"));
    let text = format!("(Folder f :folder \"f/\"){}", sends.collect::<String>());
    fs::create_dir(folder.0.join("f")).unwrap();
    folder.write("f/alt.txt", "alt");
    let told = folder.performed(&text, 3);
    let mut missed = missed(&told);
    missed.sort_unstable();
    assert_eq!(missed, ["../a.txt", "/a.txt", "a.jpg"]);
    assert_eq!(folder.names(""), ["f"]);
    assert_eq!(folder.names("f"), ["a.png", "alt.txt", "b"]);
    assert_eq!(folder.read("f/b/a.txt"), "Süd\n");
    assert_eq!(folder.read("f/alt.txt"), "neu");
    let png = fs::read(folder.0.join("f/a.png")).unwrap();
    assert!(png.starts_with(b"\x89PNG"));
    assert_eq!(png[16..24], [0, 0, 0, 4, 0, 0, 0, 2]);
}

/// FILE-89, FILE-94, FAIL-17: of each file a folder says in a later tick whether it is written, as it lies there then, and
/// a script says the same.
#[test]
fn a_folder_says_what_became_of_each_file() {
    let folder = Folder::new("results");
    let files = ["a.txt", "../b.txt", "c/d.txt"];
    let text = "(Folder f :folder \"f\")\n\
        (when (entered?) (for-each [name [\"a.txt\" \"../b.txt\" \"c/d.txt\"]] (send (WriteText name \"x\") -> f)))\n\
        (let [said (for-each [r (port f results)] (match r ((Ok _) 1) ((Err e) (if e.unfinished 0 100))))\n      \
              all (+ (prev all 0) (sum said))]\n  all)";
    // How many are written, and how many are not.
    let told_of = |of: &Told| -> Option<[usize; 2]> {
        let all: usize = value(of)?.parse().ok()?;
        Some([all % 100, all / 100])
    };
    let told = performed(&folder.project(text), 60 * 60, true, |told, send, _| {
        let all = told.last().and_then(told_of);
        if all.is_some_and(|all| all.iter().sum::<usize>() == files.len()) {
            send.send(Ok(END.to_string())).unwrap();
        }
    });
    let is_written = |name: &&str| folder.0.join("f").join(name).exists();
    let written = files.iter().filter(|name| is_written(name)).count();
    let said: Vec<[usize; 2]> = told.iter().filter_map(told_of).collect();
    assert_eq!(said.last(), Some(&[written, files.len() - written]));
    assert_ne!(said.first(), said.last());
    assert_eq!(missed(&told), ["../b.txt"]);
    is_as_recorded(text, &told);
}

/// FILE-90: however many files a tick writes, all of them are.
#[test]
fn a_folder_takes_many_files_at_once() {
    let folder = Folder::new("many");
    let texts = (0..500).map(|k| format!("(WriteText \"{k}.txt\" \"{k}\")"));
    let texts = texts.collect::<Vec<String>>().join(" ");
    let text = format!(
        "(Folder f :folder \"f\")\n(when (entered?) (for-each [t [{texts}]] (send t -> f)))"
    );
    let told = performed(&folder.project(&text), 60 * 60, true, |_, send, _| {
        if folder.0.join("f/499.txt").is_file() {
            send.send(Ok(END.to_string())).unwrap();
        }
    });
    assert_eq!(missed(&told), [""; 0]);
    assert_eq!(folder.names("f").len(), 500);
}

/// Where a program is not to write, it writes nothing, not even what it has read, and hears that it cannot; and one
/// that is confined reads nothing to which a link leads out of its folder, nor does a hint tell that it is there.
#[test]
fn a_program_that_is_not_to_write_writes_nothing() {
    let (folder, other) = (Folder::new("reads"), Folder::new("elsewhere"));
    other.write("a.json", "1");
    folder.write("b.json", "1");
    let sends = logs(FIELDS, RECORDS, "").replace("\n(ok? p)", "");
    let sources = "(File b :file \"b.json\" :type Int :else 0 :watch true)\n\
                   (File a :file \"link/a.json\" :type Int :else 0 :watch true)";
    let text = format!("{sources}\n{sends}\n[(ok? a) (ok? b) (ok? p)]");
    #[cfg(unix)]
    std::os::unix::fs::symlink(&other.0, folder.0.join("link")).unwrap();
    let before = folder.names("");
    let project = folder.project(&text).confined();
    let told = performed(&project, 4, false, |_, _, _| {});
    assert!(states(&told, "p").iter().all(is_gone));
    assert!(states(&told, "a").iter().all(is_gone));
    assert!(matches!(states(&told, "b")[..], [State::Open(_)]));
    assert_eq!(folder.names(""), before);
    assert!(!folder.0.join(".fugator").exists());
    is_as_recorded(&text, &told);
    #[cfg(unix)]
    {
        let told = folder.performed(&text, 2);
        assert!(matches!(states(&told, "a")[..], [State::Open(_)]));
        assert_eq!(hints(&rehearsed_in(&folder.project(&text))), [0; 0]);
        assert_eq!(hints(&rehearsed_in(&project)), [2]);
    }
}

/// FILE-72: a hint at each source whose file is missing; what a program writes does not have to be there.
#[test]
fn a_file_that_is_missing_is_a_hint() {
    let folder = Folder::new("missing-hint");
    folder.write("a.json", "1");
    let source = |name: &str, path: &str| {
        format!("(File {name} :file \"{path}\" :type Int :else 0 :watch true)\n")
    };
    let text = [
        source("a", "a.json"),
        source("b", "b.json"),
        "(Images c :folder \"c\" :watch true)\n(Video d :file \"d.mp4\")\n(Sound e)\n".to_string(),
        "(Folder f :folder \"f\")\n(file a)".to_string(),
    ];
    let project = folder.project(&text.concat());
    assert_eq!(hints(&rehearsed_in(&project)), [2, 3, 4]);
    let told = performed(&project, 1, true, |_, _, _| {});
    let [Told::Findings(findings), ..] = &told[..] else {
        panic!("{told:?}");
    };
    assert_eq!(hints(findings), [2, 3, 4]);
    fs::create_dir(folder.0.join("c")).unwrap();
    folder.write("b.json", "?");
    assert_eq!(hints(&rehearsed_in(&project)), [2, 4]);
    folder.write("b.json", "2");
    assert_eq!(hints(&rehearsed_in(&project)), [4]);
}

/// FILE-72: what is no text names no file, so none is missing, and there are the findings of the program alone.
#[test]
fn what_is_no_path_names_no_file() {
    let folder = Folder::new("no-path");
    for word in ["3", "bild"] {
        for source in [
            "(File a :file _ :type Int :else 0)",
            "(Image a :file _)",
            "(Images a :folder _)",
            "(Folder a :folder _)",
        ] {
            let text = format!("{}\n0", source.replace('_', word));
            let findings = rehearsed_in(&folder.project(&text));
            assert!(!findings.is_empty(), "{text}");
            assert_eq!(findings, rehearsed_in(&project(&text)), "{text}");
        }
    }
}

/// FILE-72 with FILE-44, FILE-56 and FILE-58: so is one at a file that does not hold what the program takes it for.
/// Of a program with an error only a missing file is said.
#[test]
fn a_file_with_a_fault_is_a_hint() {
    let folder = Folder::new("fault");
    let text = "(defrecord Cue (name String) (level Float :else 1.0))\n\
                (File a :file \"a.csv\" :type (List Cue) :else (list Cue) :watch true)\n\
                (File b :type Int :else 0 :watch true)\n(count (file a))";
    let project = folder.project(text);
    let expected = [
        ("name;level\nRot;0,5", 0),
        ("level\n0.5", 1),
        ("name,level\nRot,laut", 1),
        ("name\nRot", 0),
        ("name,level\nRot,0.5,7", 1),
        ("name,level", 0),
    ];
    for (table, faults) in expected {
        folder.write("a.csv", table);
        let found = hints(&rehearsed_in(&project));
        assert_eq!(found, vec![2; faults], "{table}");
        // The run says the same: the hint comes where the file cannot be read.
        let told = folder.performed(text, 2);
        let is_open = matches!(states(&told, "a")[..], [State::Open(_)]);
        assert_eq!(is_open, faults == 0, "{table}: {told:?}");
    }
    folder.write("a.csv", "level\n0.5");
    let wrong = folder.project(&format!("{text}\n(nothing)"));
    assert_eq!(hints(&rehearsed_in(&wrong)), [0; 0]);
    let table = format!("name\n{}", "Rot\n".repeat(1 << 19));
    folder.write("a.csv", &table);
    assert_eq!(hints(&rehearsed_in(&project)), [2]);
}

/// FILE-72: each version that comes while a program plays says it of itself, also where the file stayed the same.
#[test]
fn each_version_has_its_hints() {
    let folder = Folder::new("hints");
    folder.write("a.json", "[1]");
    let version = |of: &str, rest: &str| {
        format!("(File a :file \"a.json\" :type {of} :watch true)\n(count (file a)){rest}")
    };
    let numbers = version("(List Int) :else (list 1)", "");
    let truths = |rest: &str| version("(List Bool) :else (list true)", rest);
    // Nothing is said of what stands in a file for a program with an error, and nothing is remembered of it.
    let to_come = [
        (truths(" (nothing)"), 0),
        (truths(""), 1),
        (truths(" 1"), 1),
        (numbers.clone(), 0),
    ];
    let expected = to_come.each_ref().map(|&(_, hints)| vec![1; hints]);
    let mut versions = to_come.into_iter();
    let mut heard = 0;
    let found = |told: &[Told]| {
        let findings = told.iter().filter_map(|of| match of {
            Told::Swapped { findings, .. } | Told::Kept { findings, .. } => Some(hints(findings)),
            _ => None,
        });
        findings.collect::<Vec<_>>()
    };
    let told = performed(
        &folder.project(&numbers),
        60 * 60,
        true,
        |told, send, change| {
            if !matches!(told.last(), Some(Told::Tick { .. })) || found(told).len() < heard {
                return;
            }
            heard += 1;
            match versions.next() {
                Some((text, _)) => change
                    .send(Changed::Version {
                        project: Ok(folder.project(&text)),
                        confirm: true,
                    })
                    .unwrap(),
                None => send.send(Ok(END.to_string())).unwrap(),
            }
        },
    );
    assert_eq!(found(&told), expected);
}

/// DEVICE-53, FILE-65: a source that a swap brings is read before its first tick, one that stays is not read again,
/// and a log goes on in its file.
#[test]
fn a_swap_opens_what_is_new() {
    let folder = Folder::new("swap");
    folder.write("a.json", "1");
    folder.write("b.json", "2");
    let source =
        |name: &str| format!("(File {name} :file \"{name}.json\" :type Int :else 0 :watch true)\n");
    let log = |field: &str| {
        format!(
            "(defrecord Zeile ({field} Int))\n(CsvLog p :file \"p.csv\" :type Zeile :time false)\n\
             (send (Zeile :{field} (file a)) -> p)\n"
        )
    };
    let before = format!("{}{}[(file a)]", source("a"), log("eins"));
    let after = format!(
        "{}{}{}[(file a) (file b)]",
        source("a"),
        source("b"),
        log("zwei")
    );
    let mut coming = Some(Changed::Version {
        project: Ok(folder.project(&after)),
        confirm: true,
    });
    let mut left = 10;
    let told = performed(&folder.project(&before), 600, true, |told, send, change| {
        if !matches!(told.last(), Some(Told::Tick { .. })) {
            return;
        }
        if told.len() > 20
            && let Some(version) = coming.take()
        {
            change.send(version).unwrap();
        }
        if told.iter().any(|of| matches!(of, Told::Swapped { .. })) {
            left -= 1;
            if left == 0 {
                send.send(Ok(END.to_string())).unwrap();
            }
        }
    });
    // The first tick of a version sees what stands in a file that it brings (MEDIA-02).
    let script = |text: &str, lines: &str| rehearsed(&format!("{text}{lines}"), 2);
    let first = script(&before, "\n;; @ 0 a 1");
    let second = script(&after, "\n;; @ 0 a 1\n;; @ 0 b 2");
    let mut as_scripted = [first, second].concat();
    as_scripted.dedup();
    assert_eq!(values(&told), as_scripted);
    assert_eq!(states(&told, "a").len(), 1);
    assert_eq!(folder.names(""), ["a.json", "b.json", "p-1.csv", "p.csv"]);
    for (name, field) in [("p-1.csv", "eins"), ("p.csv", "zwei")] {
        let text = folder.read(name);
        let mut lines = text.lines();
        assert_eq!(lines.next(), Some(field));
        assert!(lines.next().is_some());
    }
}

/// Performs a program whose log cannot be written, and another version after some ticks; then the log can be
/// written, and once this holds the run ends.
fn blocked(
    folder: &Folder,
    [before, after]: [&str; 2],
    is_over: impl Fn(&[Told]) -> bool,
) -> Vec<Told> {
    let in_the_way = folder.0.join("log/p.csv");
    fs::create_dir_all(&in_the_way).unwrap();
    let mut coming = Some(Changed::Version {
        project: Ok(folder.project(after)),
        confirm: true,
    });
    performed(
        &folder.project(before),
        60 * 60,
        true,
        |told, send, change| {
            let is_gone = states(told, "p").iter().any(is_gone);
            if is_gone && let Some(version) = coming.take() {
                change.send(version).unwrap();
            }
            if matches!(told.last(), Some(Told::Swapped { .. })) {
                fs::remove_dir(&in_the_way).unwrap();
            }
            if is_over(told) {
                send.send(Ok(END.to_string())).unwrap();
            }
        },
    )
}

/// FILE-86: a line that waits is written also where the program does not have the log any more.
#[test]
fn what_was_sent_is_written_also_behind_a_swap() {
    let (folder, there) = (Folder::new("behind"), Folder::new("ahead"));
    let sends = logs(FIELDS, RECORDS, ":time false");
    there.performed(&sends, 2);
    let is_file = || folder.0.join("log/p.csv").is_file();
    let told = blocked(&folder, [&sends, "1"], |_| is_file());
    assert_eq!(missed(&told), [""; 0]);
    assert!(matches!(
        states(&told, "p")[..],
        [State::Gone(_), State::Closed]
    ));
    assert_eq!(folder.read("log/p.csv"), there.read("log/p.csv"));
}

/// DEVICE-54, FILE-86: a log of which a swap changes only the record is the same device, which comes back once it
/// can be written.
#[test]
fn a_log_comes_back_with_another_record() {
    let folder = Folder::new("back");
    let versions = [
        logs(FIELDS, RECORDS, ":time false"),
        logs("(anders Int)", "(Zeile :anders 1)", ":time false"),
    ];
    // What comes in at the time of a tick, the next one sees (ISLAND-03), and behind a standstill of the computer many come
    // late.
    let is_back = |told: &[Told]| {
        let is_open = |of: &Told| {
            matches!(
                of,
                Told::Device {
                    state: State::Open(_),
                    ..
                }
            )
        };
        let open = told.iter().position(is_open);
        let is_on_time = |of: &&Told| matches!(of, Told::Tick { late: None, .. });
        open.is_some_and(|open| told[open..].iter().filter(is_on_time).count() >= 2)
    };
    let told = blocked(&folder, versions.each_ref().map(String::as_str), is_back);
    assert!(matches!(
        states(&told, "p")[..],
        [State::Gone(_), State::Open(_)]
    ));
    let last = values(&told).pop().unwrap();
    assert_eq!([last], rehearsed(&versions[1], 1)[..]);
}

/// A host of a program that another version takes the place of after two ticks. Just then this comes in of the old
/// one's files.
struct Moved {
    after: Option<String>,
    late: Vec<Incoming>,
    loaded: Vec<Incoming>,
    ticks: Vec<Tick>,
}

impl Host for Moved {
    fn begins(&mut self, _: &[Finding]) {}

    fn loads(&mut self, sources: &[Peripheral]) {
        let sources = sources
            .iter()
            .map(|of| content(&of.name, &of.options[":file"]));
        self.loaded = sources.collect();
    }

    fn loaded(&mut self, _: bool) -> Option<Vec<Incoming>> {
        Some(std::mem::take(&mut self.loaded))
    }

    fn comes_in(&mut self, k: u64) -> Option<Vec<Incoming>> {
        match k {
            4 => Some(std::mem::take(&mut self.late)),
            _ => (k < 8).then(Vec::new),
        }
    }

    fn judged(&mut self, _: u64, _: &Incoming, line: &str, judged: Result<(), &'static str>) {
        assert_eq!(judged, Ok(()), "{line}");
    }

    fn reads(&mut self, _: &str, _: &Contents, read: Result<(), Unreadable>) {
        assert_eq!(read.err(), None);
    }

    fn gives(&mut self, tick: Tick) -> ControlFlow<()> {
        self.ticks.push(tick);
        ControlFlow::Continue(())
    }

    fn changes(&mut self) -> Option<New> {
        let (text, confirm) = (self.after.take_if(|_| self.ticks.len() == 2)?, true);
        Some(New { text, confirm })
    }

    fn changed(&mut self, change: Change<'_>, _: &[Finding]) {
        assert!(matches!(change, Change::Swapped { .. }));
    }
}

/// What stands in a file: the number before the point in its name.
fn content(source: &str, name: &str) -> Incoming {
    let number = name.trim_matches('"').split('.').next().unwrap();
    let contents = Contents {
        bytes: Ok(number.as_bytes().to_vec()),
        before: None,
        is_whole: true,
    };
    Incoming::File(source.to_string(), contents)
}

/// The values of a run in which another version comes, while this still comes in of the old one's files.
fn moved([before, after]: [&str; 2], late: Vec<Incoming>) -> Vec<String> {
    let mut host = Moved {
        after: Some(after.to_string()),
        late,
        loaded: Vec::new(),
        ticks: Vec::new(),
    };
    let outcome = play(&Program::new(before), None, &mut host);
    assert!(matches!(outcome, Outcome::Values { .. }), "{outcome:?}");
    let value = |tick: &Tick| in_short(tick.value.as_ref().unwrap());
    host.ticks.iter().map(value).collect()
}

/// FILE-65: what still came of the file that a source read before is none of the new one's.
#[test]
fn a_source_that_is_read_anew_hears_nothing_of_the_file_before() {
    let [before, after] = ["1.json", "2.json"].map(|name| reads(name, "Int", "0"));
    let late = vec![content("x", "7.json"), Incoming::Gone("x".to_string())];
    let script = |text: &str, line: &str| rehearsed(&format!("{text}\n;; @ {line}"), 2);
    // The first tick of a version sees what stands in the file that it reads (MEDIA-02).
    let as_scripted = [script(&before, "0 x 1"), script(&after, "0 x 2")];
    assert_eq!(moved([&before, &after], late), as_scripted.concat());
}

/// DEVICE-54: that a log is gone says nothing of the one with another file that comes in its place, but it does of the
/// one that goes on.
#[test]
fn a_log_with_another_file_hears_nothing_of_the_one_before() {
    let before = logs(FIELDS, RECORDS, "");
    let gone = || vec![Incoming::Gone("p".to_string())];
    let after = before.replace("log/p.csv", "log/q.csv");
    let both = [rehearsed(&before, 2), rehearsed(&after, 2)];
    assert_eq!(moved([&before, &after], gone()), both.concat());
    let same = moved([&before, &format!("{before} ")], gone());
    let script = format!("{before}\n;; @ 4 p :gone");
    assert_eq!(same, rehearsed(&script, 4));
}

/// FILE-64: a file that is written all the time is read all the same, and what cannot be read of it is no fault.
#[test]
fn a_file_that_changes_all_the_time_is_read() {
    let folder = Folder::new("often");
    folder.write("a.json", "0");
    let text = reads("a.json", "Int", "0");
    let mut n = 0;
    let mut last = Instant::now();
    let mut is_steady = true;
    let told = performed(&folder.project(&text), 60 * 60, true, |told, send, _| {
        if last.elapsed() < Duration::from_millis(100) {
            return;
        }
        // On a computer with much else to do it can rest all the same.
        is_steady &= last.elapsed() < Duration::from_millis(400);
        last = Instant::now();
        n += 1;
        // Half of the time someone has not written it to its end.
        folder.write("a.json", if n % 2 == 0 { "[" } else { "" });
        folder.write(
            "a.json",
            &if n % 2 == 0 {
                "[".to_string()
            } else {
                n.to_string()
            },
        );
        if values(told).len() > 4 || n > 100 {
            send.send(Ok(END.to_string())).unwrap();
        }
    });
    assert!(n < 100, "{:?}", values(&told));
    assert!(!is_steady || matches!(states(&told, "x")[..], [State::Open(_)]));
    is_as_recorded(&text, &told);
    // FILE-47: also of such a file the last content counts that could be read.
    folder.write("a.json", "[");
    let broken = folder.performed(&text, 2);
    let last = values(&told).pop().unwrap();
    let [now] = values(&broken)[..] else {
        panic!("{broken:?}");
    };
    assert_eq!(now.replace("false", "true"), last);
}

/// A program without a folder has no files.
#[test]
fn a_program_without_a_folder_has_no_files() {
    assert!(!Path::new("log").exists());
    let sends = logs(FIELDS, RECORDS, "");
    let told = performed(&project(&sends), 2, true, |_, _, _| {});
    assert!(states(&told, "p").iter().all(is_gone));
    assert!(!Path::new("log").exists());
}
