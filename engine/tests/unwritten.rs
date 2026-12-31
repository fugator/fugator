//! `fugator play` where what it says or keeps can no longer be written: the show plays on, and one line says what is
//! missing from then on. What a program gives is not stated here (AGENTS.md rule 30).

use std::io::{BufRead, BufReader, Read, Write};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};

const COUNTS: &str = "(Trigger flash)\n(let [n (+ (prev n 0) (count (port show flash)))] n)";

const IMAGE: &str = "(generate (rel 1.0) (fn [p] p.uv.x))";

/// A folder of its own with this program in it.
fn with_a_show(name: &str, program: &str) -> (PathBuf, String) {
    let folder = std::env::temp_dir().join(format!("fugator-{}-{name}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let show = folder.join("show.fuga");
    std::fs::write(&show, program).unwrap();
    let show = show.to_str().unwrap().to_string();
    (folder, show)
}

fn begun(command: &mut Command) -> Child {
    let command = command.stdin(Stdio::piped());
    let command = command.stdout(Stdio::piped()).stderr(Stdio::piped());
    command.spawn().unwrap()
}

fn play(args: &[&str]) -> Child {
    begun(
        Command::new(env!("CARGO_BIN_EXE_fugator"))
            .arg("play")
            .args(args),
    )
}

/// How many lines begin so.
fn count(text: &str, with: &str) -> usize {
    text.lines().filter(|line| line.starts_with(with)).count()
}

/// The next line, but for those on late ticks: how many of them there are hangs on the computer.
fn next(of: &mut impl BufRead) -> String {
    let mut line = String::new();
    while line.is_empty() || line.starts_with("late ") {
        line.clear();
        assert!(of.read_line(&mut line).unwrap() > 0);
    }
    line
}

/// Whoever reads the ticks goes away: the show takes its next line all the same, and ends when it is told to. With
/// data, what is no tick stands on standard error from then on.
#[test]
fn a_show_plays_on_where_nobody_reads_its_ticks() {
    let (folder, show) = with_a_show("nobody", COUNTS);
    for data in [&[][..], &["--json"]] {
        let mut child = play(&[&[show.as_str()], data].concat());
        let mut out = BufReader::new(child.stdout.take().unwrap());
        let mut first = String::new();
        while !(first.starts_with("tick 1") || first.starts_with("{\"tick\": 1,")) {
            first.clear();
            assert!(out.read_line(&mut first).unwrap() > 0);
        }
        drop(out);
        let mut err = BufReader::new(child.stderr.take().unwrap());
        let lost = next(&mut err);
        assert!(
            lost.starts_with("lost     standard output behind tick "),
            "{lost}"
        );
        let mut lines = child.stdin.take().unwrap();
        lines.write_all(b"flush\n").unwrap();
        let refused = next(&mut err);
        assert!(refused.starts_with("refused  flush: "), "{refused}");
        lines.write_all(b";; end\n").unwrap();
        let mut rest = String::new();
        err.read_to_string(&mut rest).unwrap();
        assert_eq!(count(&rest, "lost"), 0, "{rest}");
        assert!(
            rest.ends_with("not everything is in standard output\n"),
            "{rest}"
        );
        assert_eq!(child.wait().unwrap().code(), Some(2), "{data:?}");
    }
    std::fs::remove_dir_all(folder).unwrap();
}

/// The same where nobody reads what is told beside the ticks.
#[test]
fn a_show_plays_on_where_nobody_reads_standard_error() {
    let (folder, show) = with_a_show("aside", COUNTS);
    let mut child = play(&[&show, "--ticks", "20"]);
    drop(child.stderr.take());
    let mut lines = child.stdin.take().unwrap();
    lines.write_all(b"flush\nflush\n").unwrap();
    let played = child.wait_with_output().unwrap();
    assert!(played.status.success(), "{played:?}");
    let out = String::from_utf8(played.stdout).unwrap();
    assert_eq!(count(&out, "tick "), 20, "{out}");
    std::fs::remove_dir_all(folder).unwrap();
}

/// The command, whose files may not be larger than so many times 512 bytes, with some shells 1024, which stands for a full
/// disk.
#[cfg(unix)]
fn on_a_small_disk(size: u8, args: &[&str]) -> Child {
    let mut command = Command::new("sh");
    let small = format!("trap '' XFSZ; ulimit -f {size}; exec \"$@\"");
    let command = command.args(["-c", &small, "sh", env!("CARGO_BIN_EXE_fugator"), "play"]);
    begun(command.args(args))
}

/// A recording that takes no more ends with its last whole line, and gives the ticks until then again (ZS-10).
#[cfg(unix)]
#[test]
fn a_show_plays_on_where_its_recording_cannot_be_written() {
    let (folder, show) = with_a_show("full", COUNTS);
    let record = folder.join("recording.fuga");
    let to = record.to_str().unwrap();
    let mut child = on_a_small_disk(1, &[&show, "--ticks", "60", "--record", to]);
    let mut lines = child.stdin.take().unwrap();
    let mut told = BufReader::new(child.stdout.take().unwrap());
    let mut out = String::new();
    // Some more with each tick it tells, so that they are too many for the disk at any pace of the computer.
    while told.read_line(&mut out).unwrap() > 0 {
        let _ = lines.write_all(&b"flash\n".repeat(5));
    }
    let played = child.wait_with_output().unwrap();
    assert_eq!(played.status.code(), Some(2), "{out}{played:?}");
    let err = String::from_utf8(played.stderr).unwrap();
    assert_eq!(count(&out, "tick "), 60, "{out}");
    let lost: Vec<&str> = err.lines().filter(|of| of.starts_with("lost")).collect();
    assert_eq!(lost.len(), 1, "{err}");
    assert!(lost[0].contains("recording.fuga behind tick "), "{err}");
    assert!(err.ends_with("recording.fuga\n"), "{err}");
    let after = lost[0].split("behind tick ").nth(1).unwrap();
    let after = after.split(':').next().unwrap();

    let text = std::fs::read_to_string(&record).unwrap();
    assert!(text.ends_with(" flash\n"), "{text}");
    let mut run = Command::new(env!("CARGO_BIN_EXE_fugator"));
    let run = run.arg("run").arg(&record).args(["--ticks", after]);
    let run = String::from_utf8(run.output().unwrap().stdout).unwrap();
    assert_eq!(run.lines().count().to_string(), after, "{run}");
    assert!(out.starts_with(&run), "{run}\n{out}");
    std::fs::remove_dir_all(folder).unwrap();
}

/// One in which not even the program has a place leaves no file, and data say so as well.
#[cfg(unix)]
#[test]
fn a_recording_that_takes_nothing_leaves_no_file() {
    let (folder, show) = with_a_show("nothing", COUNTS);
    let record = folder.join("recording.fuga");
    let to = record.to_str().unwrap();
    let args = [&show, "--ticks", "10", "--json", "--record", to];
    let played = on_a_small_disk(0, &args).wait_with_output().unwrap();
    assert_eq!(played.status.code(), Some(2), "{played:?}");
    let out = String::from_utf8(played.stdout).unwrap();
    assert_eq!(count(&out, "{\"lost\": "), 1, "{out}");
    assert_eq!(count(&out, "{\"tick\": "), 10, "{out}");
    assert!(!record.exists());
    std::fs::remove_dir_all(folder).unwrap();
}

/// Of a version that has no place any more nothing is in the recording: its text is no program without its end.
#[cfg(unix)]
#[test]
fn a_recording_holds_no_half_of_a_version() {
    let (folder, show) = with_a_show("version", COUNTS);
    let record = folder.join("recording.fuga");
    let to = record.to_str().unwrap();
    // It has ended by itself long after all of this.
    let args = [&show, "--ticks", "3600", "--quiet", "--record", to];
    let mut child = on_a_small_disk(1, &args);
    let mut lines = child.stdin.take().unwrap();
    let mut err = BufReader::new(child.stderr.take().unwrap());
    // It plays once it refuses this.
    lines.write_all(b"flush\n").unwrap();
    assert!(next(&mut err).starts_with("refused  flush"));
    let longer = format!("{COUNTS}\n{}", ";; more of it\n".repeat(300));
    std::fs::write(&show, longer).unwrap();
    let mut said = String::new();
    while !said.contains("\nlost     ") {
        said += &next(&mut err);
    }
    assert!(said.starts_with("swapped  "), "{said}");
    lines.write_all(b"flash\n;; end\n").unwrap();
    assert_eq!(child.wait().unwrap().code(), Some(2));
    let text = std::fs::read_to_string(&record).unwrap();
    // How long the computer stood still or a tick has taken is no part of a version.
    let is_of_the_time = |line: &&str| line.contains(" :stands ") || line.contains(" :takes ");
    let rest: Vec<&str> = text.lines().filter(|line| !is_of_the_time(line)).collect();
    assert_eq!(rest.join("\n").trim_end(), COUNTS);
    std::fs::remove_dir_all(folder).unwrap();
}

/// Where a recording cannot even begin, someone has called for it in the wrong place and is still there to hear it.
#[test]
fn a_recording_in_no_folder_ends_the_command() {
    let (folder, show) = with_a_show("nowhere", COUNTS);
    let record = folder.join("no/recording.fuga");
    let record = record.to_str().unwrap();
    let played = play(&[&show, "--ticks", "60", "--record", record]);
    let played = played.wait_with_output().unwrap();
    assert_eq!(played.status.code(), Some(2), "{played:?}");
    std::fs::remove_dir_all(folder).unwrap();
}

/// A picture that cannot be kept is missing, and the next one is there again.
#[test]
fn a_show_plays_on_where_a_picture_cannot_be_kept() {
    let (folder, show) = with_a_show("picture", IMAGE);
    let pictures = folder.join("pictures");
    let is_there = |number: usize| pictures.join(format!("{number:06}.png"));
    // Nothing can be written there, as it is a folder.
    std::fs::create_dir_all(is_there(2)).unwrap();
    let to = pictures.to_str().unwrap();
    let args = [&show, "--size", "5x3", "--ticks", "4", "--pictures", to];
    let played = play(&args).wait_with_output().unwrap();
    assert_eq!(played.status.code(), Some(2), "{played:?}");
    let err = String::from_utf8(played.stderr).unwrap();
    let mut said = err.lines().filter(|line| !line.starts_with("late "));
    let mut said = || said.next().unwrap_or_default();
    assert!(
        said().starts_with("picture  none from tick 2 on: "),
        "{err}"
    );
    assert_eq!(said(), "picture  again from tick 3 on", "{err}");
    assert_eq!(said(), format!("not everything is in {to}"), "{err}");
    assert!([1, 3, 4].iter().all(|&number| is_there(number).is_file()));

    // A rehearsal has no show to go on with.
    let mut run = Command::new(env!("CARGO_BIN_EXE_fugator"));
    let run = run.arg("run").args(args).output().unwrap();
    assert_eq!(run.status.code(), Some(2), "{run:?}");
    std::fs::remove_dir_all(folder).unwrap();
}

/// What stands in the place of a picture and cannot be opened stays there.
#[cfg(unix)]
#[test]
fn a_picture_that_cannot_be_opened_removes_nothing() {
    let (folder, show) = with_a_show("link", IMAGE);
    let there = folder.join("000001.png");
    std::os::unix::fs::symlink("no/folder.png", &there).unwrap();
    let to = folder.to_str().unwrap();
    let args = [&show, "--size", "5x3", "--ticks", "1", "--pictures", to];
    let played = play(&args).wait_with_output().unwrap();
    assert_eq!(played.status.code(), Some(2), "{played:?}");
    assert!(there.is_symlink());
    std::fs::remove_dir_all(folder).unwrap();
}

/// Why there is no picture is told also where that is the very line with which standard output ends.
#[test]
fn a_quiet_show_that_nobody_reads_says_why_there_is_no_picture() {
    let (folder, show) = with_a_show("unread", IMAGE);
    let pictures = folder.join("pictures");
    std::fs::create_dir_all(pictures.join("000030.png")).unwrap();
    let to = pictures.to_str().unwrap();
    let args = [&show, "--size", "5x3", "--ticks", "40", "--pictures", to];
    let mut child = play(&[&args[..], &["--json", "--quiet"]].concat());
    // What it says before its first tick; then nothing until that picture, but for late ticks.
    let mut out = BufReader::new(child.stdout.take().unwrap());
    assert!(next(&mut out).starts_with("{\"findings\""));
    drop(out);
    let played = child.wait_with_output().unwrap();
    let err = String::from_utf8(played.stderr).unwrap();
    assert_eq!(count(&err, "lost     standard output"), 1, "{err}");
    assert_eq!(count(&err, "picture  none from tick 30 on: "), 1, "{err}");
    assert_eq!(count(&err, "picture  again from tick 31 on"), 1, "{err}");
    std::fs::remove_dir_all(folder).unwrap();
}

/// `--quiet` leaves out the ticks and nothing else.
#[test]
fn a_quiet_show_says_what_is_no_tick() {
    let (folder, show) = with_a_show("quiet", COUNTS);
    for (data, refused) in [
        (&[][..], "refused  flush"),
        (&["--json"], "{\"refused\": \"flush\""),
    ] {
        let mut child = play(&[&[show.as_str(), "--ticks", "10", "--quiet"], data].concat());
        child.stdin.take().unwrap().write_all(b"flush\n").unwrap();
        let played = child.wait_with_output().unwrap();
        assert!(played.status.success(), "{played:?}");
        let [out, err] = [played.stdout, played.stderr].map(|of| String::from_utf8(of).unwrap());
        let both = format!("{out}{err}");
        assert_eq!(count(&both, refused), 1, "{both}");
        let ticks = |of: &&str| {
            of.starts_with("tick") || of.starts_with("{\"tick\"") && !of.contains("late")
        };
        assert_eq!(both.lines().find(ticks), None, "{both}");
    }
    std::fs::remove_dir_all(folder).unwrap();
}
