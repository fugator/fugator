//! `Serial`: a line of words from a serial port, and one that goes out there (DEVICE-06, DEVICE-07, DEVICE-94).

use super::*;

const ENTRIES: &str = r#"(Serial s :device "COM3" :out [
  (zahl Float :init 0.0) (ganz Int :init 0) (wahr Bool :init false) (wort (Events String))
  (tag Date :init 2026-01-01) (um (Events TimeOfDay))])
(send (port s zahl) -> zahl) (send (port s ganz) -> ganz) (send (port s wahr) -> wahr)
(send (count (port s wort)) -> wort) (send (port s tag) -> tag) (send (count (port s um)) -> um)
(send (ready? s) -> bereit)"#;

fn words(line: &str) -> Incoming {
    Incoming::Words("s".to_string(), line.to_string())
}

/// ZS-10, DEVICE-06: whatever separates the words, a line is what its recording says, and what the same values are when
/// someone types them.
#[test]
fn what_a_line_becomes_is_what_its_recording_says() {
    let lines = [
        "0.4 7 1 anna 2026-12-24 18:30",
        "-3;+7,0\tH\u{e4}nsel , 2026-12-24;18:30:15",
        ",5. -0 1.0 \"x\\ 2026-12-24,, 0:00 ",
        "1e-3 2147483647 0.0 Ha\u{308}nsel 1999-01-31 23:59",
        "9223372036854775808 -2147483648 1 - 2026-12-24 18:30",
    ];
    for line in lines {
        let host = played(ENTRIES, 4, vec![(1, words(line))]);
        assert!(same(&host.ticks, &rehearsed(ENTRIES, &host)), "{line}");
        assert_eq!(host.refused, [], "{line}");
        assert_eq!(host.taken.lines().count(), 6, "{line}");
        let taken = host.taken.lines().map(|line| {
            let typed = line.split_once(" s ").expect("a line of the device").1;
            (1, Incoming::Line(format!("s {typed}")))
        });
        let typed = played(ENTRIES, 4, taken.collect());
        assert!(same(&host.ticks, &typed.ticks), "{line}");
        let spaced = line.replace([',', ';', '\t'], "  ;");
        let spaced = played(ENTRIES, 4, vec![(1, words(&spaced))]);
        assert!(same(&host.ticks, &spaced.ticks), "{line}");
    }
}

/// DEVICE-17: what an entry holds at first needs nothing around it, as at a device that hears messages.
#[test]
fn what_an_entry_holds_at_first_stands_alone() {
    let found = |device: &str, init: &str| {
        let entry = format!("(wert Int :init {init})");
        let text = format!("(Control c :default 1)\n({device} :out [{entry}])\n(port s wert)");
        match run(&program(&text), &Recording::ticks(3)) {
            Outcome::Error { findings } | Outcome::Values { findings, .. } => findings,
            other => panic!("{text}: {other:?}"),
        }
    };
    let [serial, osc] = ["Serial s :device \"COM3\"", "OscIn s :port 9000"];
    assert_eq!(found(serial, "(+ 1 2)"), []);
    for init in [
        "(let [n (prev n 1)] n)",
        "(control c)",
        "(do (send 1 -> r) 2)",
    ] {
        let of_a_line = found(serial, init);
        assert!(of_a_line.iter().any(Finding::is_error), "{init}");
        assert_eq!(of_a_line, found(osc, init), "{init}");
    }
}

/// DEVICE-07, DEVICE-16, DEVICE-41: a line with more or fewer words than entries, or with one that does not fit, changes
/// nothing, and is no sign of life.
#[test]
fn a_line_that_does_not_fit_changes_nothing() {
    let silent = played(ENTRIES, 4, Vec::new());
    let fits = ["0.4", "7", "1", "anna", "2026-12-24", "18:30"];
    let with = |at: usize, word: &str| {
        let mut words = fits;
        words[at] = word;
        words.join(" ")
    };
    let mut lines = vec![
        String::new(),
        " ,;\t".to_string(),
        "anna".to_string(),
        fits[..5].join(" "),
        fits.join(" ") + " 1",
        // Only these four signs separate words.
        fits.join("\u{a0}"),
        fits.join("\r"),
    ];
    let unfit = [
        (0, "x"),
        (0, "1_0"),
        (0, "\u{663}"),
        (0, "nan"),
        (0, "inf"),
        (0, "1e39"),
        (0, "0.4.1"),
        (0, "-"),
        (1, "7.0"),
        (1, "2147483648"),
        (2, "2"),
        (2, "true"),
        (4, "2026-02-30"),
        (5, "24:00"),
    ];
    lines.extend(unfit.map(|(at, word)| with(at, word)));
    for line in lines {
        let host = played(ENTRIES, 4, vec![(1, words(&line))]);
        assert!(same(&host.ticks, &silent.ticks), "{line}");
        assert_eq!(host.left_out, [line]);
        assert!(host.taken.is_empty() && host.refused.is_empty());
    }
    // A device of another kind takes no line.
    let of = "(OscIn s :port 1 :out [(wort (Events String))])\n(count (port s wort))";
    assert_eq!(played(of, 2, vec![(1, words("a"))]).left_out, ["a"]);
}

/// TIME-33, DEVICE-07: a point of the wall clock needs the time zone; without it, nothing of the line counts.
#[test]
fn a_line_with_a_point_of_the_wall_clock_needs_the_zone() {
    let of = "(Serial s :device \"COM3\" :out [(n Int :init 0) (seit (Events WallTime))])\n\
              [(port s n) (count (port s seit))]";
    let line = words("7 2026-12-24T18:30:00Z");
    let without = played(of, 4, vec![(1, line.clone())]);
    assert!(same(&without.ticks, &played(of, 4, Vec::new()).ticks));
    assert_eq!(without.refused.len(), 1);
    let clock = Incoming::Line("wall-clock 2026-12-24T18:29:50+01:00".to_string());
    let with = played(of, 4, vec![(0, clock), (1, line)]);
    assert!(with.refused.is_empty(), "{:?}", with.refused);
    assert!(same(&with.ticks, &rehearsed(of, &with)));
    assert!(!same(&with.ticks, &without.ticks));
}

/// DEVICE-52, DEVICE-60: a port that is not there is told once, and the program goes on.
#[test]
fn a_port_that_is_not_there_is_gone() {
    let name = if cfg!(windows) {
        "COM250"
    } else {
        "/dev/gibt-es-nicht"
    };
    let of = format!("(Serial s :device \"{name}\" :out [])\n1");
    let told = performed_once_told(&of, 90);
    let [State::Gone(why)] = states(&told)[..] else {
        panic!("{told:?}");
    };
    // What the system says of it stands behind the name.
    let (says, why) = why.rsplit_once(" baud: ").unwrap();
    assert!(says.contains(name) && !why.is_empty(), "{says}: {why}");
    assert_eq!(heard(&told), ["s :gone"]);
}

/// A serial port without a cable: what `script` types there comes in, and it hears what goes out.
#[cfg(target_os = "linux")]
mod at_a_port {
    use std::io::{BufRead, BufReader, Write};
    use std::process::{Child, ChildStdin, Command, Stdio};
    use std::sync::mpsc::Receiver;

    use super::*;

    struct Cable {
        script: Child,
        types: ChildStdin,
        /// What goes out, line by line.
        hears: Receiver<String>,
        port: String,
    }

    impl Cable {
        fn new() -> Cable {
            // Not every `tty` ends its line: the one of Ubuntu 26.04 does not.
            let mut script = Command::new("script")
                .args(["-qfc", "echo \"$(tty)\"; exec sleep 60", "/dev/null"])
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .spawn()
                .expect("Linux has the command `script`");
            let (types, says) = (script.stdin.take().unwrap(), script.stdout.take().unwrap());
            let (send, hears) = channel();
            std::thread::spawn(move || {
                let lines = BufReader::new(says).lines().map_while(Result::ok);
                lines.for_each(|line| drop(send.send(line)));
            });
            let port = hears.recv_timeout(Duration::from_secs(10)).unwrap();
            Cable {
                script,
                types,
                hears,
                port: port.trim_end().to_string(),
            }
        }

        fn device(&self, more: &str) -> String {
            format!("(Serial s :device \"{}\" {more})\n", self.port)
        }

        /// It is pulled out.
        fn ends(&mut self) {
            self.script.kill().unwrap();
            self.script.wait().unwrap();
        }
    }

    impl Drop for Cable {
        fn drop(&mut self) {
            self.ends();
        }
    }

    /// DEVICE-06, DEVICE-07, DEVICE-94: lines come in and go out, however they are ended and however they are cut.
    #[test]
    fn lines_go_both_ways() {
        let mut cable = Cable::new();
        let text = cable.device(":baud 115200 :out [(wert Float :init 0.0) (taste (Events Int))]")
            + "(when (< 0 (count (port s taste))) (send (str \"wert \" (port s wert)) -> s))";
        let types = &mut cable.types;
        let told = performed(&text, 40, Vec::new(), |of| {
            if let Told::Tick { number, .. } = of {
                let part: &[u8] = match number {
                    3 => b"halb\r\n0.",
                    6 => b"25, 1\r\n0.5;2\n",
                    9 => b"0.5\n\xff 1\n",
                    _ => return,
                };
                types.write_all(part).unwrap();
            }
        });
        assert!(matches!(states(&told)[..], [State::Open(_)]), "{told:?}");
        assert_eq!(heard(&told).len(), 4, "{told:?}");
        // Half a line is told once, and so is one that is no text.
        let missed = told.iter().filter(|of| matches!(of, Told::Missed { .. }));
        assert_eq!(missed.count(), 2, "{told:?}");
        // Both came in with one tick or with two, so `main` has sent one line or two.
        let sent = cable.hears.recv_timeout(Duration::from_secs(5)).unwrap();
        let mut effects = told.iter().flat_map(|of| match of {
            Told::Tick { shown, .. } => &shown.effects[..],
            _ => &[],
        });
        assert!(
            effects.any(|(value, _)| value.contains(sent.trim_end())),
            "{sent}"
        );
    }

    /// DEVICE-52, DEVICE-54: a port that is pulled out is gone, and so is one that another program has; a swap that
    /// changes how fast it is opens it again.
    #[test]
    fn a_port_goes_and_is_opened_again() {
        let mut cable = Cable::new();
        let text = cable.device(":out []") + "1";
        let told = performed(&text, 20, Vec::new(), |of| {
            if matches!(of, Told::Tick { number: 5, .. }) {
                cable.ends();
            }
        });
        assert!(
            matches!(states(&told)[..], [State::Open(_), State::Gone(_)]),
            "{told:?}"
        );
        assert_eq!(heard(&told), ["s :gone"]);

        let cable = Cable::new();
        let one = cable.device(":out []") + "1";
        let other = std::fs::File::open(&cable.port).unwrap();
        other.lock().unwrap();
        let told = performed(&one, 3, Vec::new(), |_| {});
        assert!(matches!(states(&told)[..], [State::Gone(_)]), "{told:?}");
        drop(other);

        // What came while it was opened stands behind that it is there; only the first line may have begun before.
        let mut cable = cable;
        let one = cable.device(":out [(n Int :init 0)]") + "(port s n)";
        let other = std::fs::File::open(&cable.port).unwrap();
        other.lock().unwrap();
        let mut other = Some(other);
        let types = &mut cable.types;
        let told = performed(&one, 100, Vec::new(), |of| {
            if matches!(of, Told::Tick { number: 5, .. }) {
                types.write_all(b"1\n2\n3\n").unwrap();
                drop(other.take());
            }
        });
        assert_eq!(
            heard(&told),
            ["s :gone", "s :back", "s n 2", "s n 3"],
            "{told:?}"
        );
        let missed = told.iter().filter(|of| matches!(of, Told::Missed { .. }));
        assert_eq!(missed.count(), 1, "{told:?}");

        let one = cable.device(":out []") + "1";
        let version = Changed::Version {
            project: Ok(project(&(cable.device(":baud 57600 :out []") + "1"))),
            confirm: false,
        };
        let told = performed(&one, 60, vec![version], |_| {});
        assert!(
            matches!(states(&told)[..], [State::Open(_), State::Open(_)]),
            "{told:?}"
        );
        assert_eq!(heard(&told), ["s :gone", "s :back"]);
    }

    /// A file that is no serial port is none, and a speed that is no number of bits neither.
    #[test]
    fn what_is_no_port_is_gone() {
        let cable = Cable::new();
        for device in [
            "(Serial s :device \"/dev/null\" :out [])\n".to_string(),
            cable.device(":baud 0 :out []"),
        ] {
            let told = performed(&(device.clone() + "1"), 3, Vec::new(), |_| {});
            assert!(
                matches!(states(&told)[..], [State::Gone(_)]),
                "{device}{told:?}"
            );
        }
    }
}
