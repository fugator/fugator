//! `:fallback` at a lamp: what goes out as light once nothing new comes (FALLBACK-01 to FALLBACK-05, FALLBACK-07,
//! FALLBACK-10, FALLBACK-11, FALLBACK-14, FALLBACK-16), and once nobody sends any more (FALLBACK-19, FALLBACK-20). Where a step says `(value x)` the lamp is held against one that is given `x`.

use std::io::{BufRead, BufReader};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};

use fugator::lighting::Lighting;

use super::*;

/// How long after its time something may happen on a machine that has much to do.
const LATE: Duration = Duration::from_millis(400);

/// A packet of light: when it came, whether it says that no more come, and its channels.
struct Packet {
    at: Instant,
    is_last: bool,
    levels: Vec<u8>,
}

/// Says so once it goes, also by a panic.
struct Ends<'e>(&'e AtomicBool);

impl Drop for Ends<'_> {
    fn drop(&mut self) {
        self.0.store(true, Ordering::Relaxed);
    }
}

/// The packets of sACN that come in while this runs.
fn lit(runs: impl FnOnce()) -> Vec<Packet> {
    let receiver = port_for_light(5568);
    let patience = Duration::from_millis(20);
    receiver.set_read_timeout(Some(patience)).unwrap();
    let is_over = AtomicBool::new(false);
    std::thread::scope(|scope| {
        let packets = scope.spawn(|| {
            let mut packets = Vec::new();
            let mut packet = [0; 1000];
            loop {
                let ends = is_over.load(Ordering::Relaxed);
                match receiver.recv(&mut packet) {
                    Ok(638) => packets.push(Packet {
                        at: Instant::now(),
                        is_last: packet[112] == 0x40,
                        levels: packet[126..638].to_vec(),
                    }),
                    Ok(length) => panic!("a packet of {length} bytes"),
                    Err(_) if ends => return packets,
                    Err(_) => {}
                }
            }
        });
        // A test that fails in there ends, too.
        let ends = Ends(&is_over);
        runs();
        drop(ends);
        packets.join().unwrap()
    })
}

/// How these channels stood one after the other, each time with when that began.
fn runs(packets: &[Packet], channels: std::ops::Range<usize>) -> Vec<(Instant, &[u8])> {
    let stood = packets
        .iter()
        .map(|of| (of.at, &of.levels[channels.clone()]));
    let mut runs: Vec<(Instant, &[u8])> = stood.collect();
    runs.dedup_by_key(|run| run.1);
    runs
}

fn levels(runs: &[(Instant, &[u8])]) -> Vec<Vec<u8>> {
    runs.iter().map(|run| run.1.to_vec()).collect()
}

/// Whether so much time lies between the two, or a little more.
fn is_after(from: Instant, to: Instant, time: Duration) -> bool {
    let between = to.duration_since(from);
    (time..time + LATE).contains(&between)
}

const LAMPS: &str = "(DmxOut s :universe 9 :address \"127.0.0.1\" :in [\
    (a Int :at 1 :fallback [:hold 0.3 (value 4)]) \
    (b Int :at 2 :fallback [:hold 0.6 (value 5) 0.2 (value 6)]) \
    (c Int :at 3 :count 3 :fallback [:hold 0.3 (value 7)]) \
    (d Int :at 6 :count 2)])\n";

/// How these channels of the [`LAMPS`] stand one after the other if a program gives them each of this in its turn.
fn stand(channels: std::ops::Range<usize>, given: &[&str]) -> Vec<Vec<u8>> {
    let stood = given.iter().map(|given| {
        let host = played(&format!("{LAMPS}(do {given} 1)"), 1, Vec::new());
        host.lights[0][0].1[channels.clone()].to_vec()
    });
    stood.collect()
}

/// Lets a program perform for so many ticks, with each of these versions once so many ticks are told. Those that come while
/// one is read are none of them.
fn swapped(first: &str, ticks: usize, versions: &[(usize, String)], mut hears: impl FnMut(&Told)) {
    let (send, lines) = channel();
    let (change, changing) = channel();
    let performance = Performance {
        size: Size::Unknown,
        keeps_up: false,
        ticks: Some(ticks + LONG),
        lines: &lines,
        writes: false,
        confirm: false,
        changes: Some(&changing),
    };
    let (mut swaps, mut sent, mut told) = (0, 0, 0);
    let mut hear = |of: Told| {
        hears(&of);
        match of {
            Told::Swapped { .. } => swaps += 1,
            Told::Kept { .. } => panic!("{of:?}"),
            Told::Tick { .. } if swaps == sent => {
                told += 1;
                if let Some((_, text)) = versions.iter().find(|(after, _)| *after == told) {
                    let version = Changed::Version {
                        project: Ok(project(text)),
                        confirm: false,
                    };
                    change.send(version).unwrap();
                    sent += 1;
                }
                if told == ticks {
                    send.send(Ok(END.to_string())).unwrap();
                }
            }
            _ => {}
        }
        Ok(())
    };
    let project = project(first);
    perform(&project, &performance, None, in_short, None, &mut hear).unwrap();
    assert_eq!(swaps, versions.len());
}

/// Each entry goes its own way from when it was given something last, or from the begin of the show where it never was,
/// and jumps; with `:count` each lamp shows the same. One without a chain stays (DEVICE-63).
#[test]
fn a_lamp_falls_back_once_nothing_new_comes() {
    let of = format!(
        "{LAMPS}(let [n (+ (prev n 0) 1)] (if (< n 13) \
         (do (output s.a 1) (output s.c [1 2]) (output s.d [8 9])) (nothing)))"
    );
    let (mut begun, mut last) = (None, None);
    let packets = lit(|| {
        performed(&of, 75, Vec::new(), |of| {
            if let Told::Tick { number, .. } = of {
                begun.get_or_insert_with(Instant::now);
                last = (*number <= 12).then(Instant::now).or(last);
            }
        });
    });
    let (begun, last) = (begun.unwrap(), last.unwrap());
    let little = Duration::from_millis(40);
    let of_a = runs(&packets, 0..1);
    assert_eq!(
        levels(&of_a),
        stand(0..1, &["(output s.a 1)", "(output s.a 4)"])
    );
    assert!(is_after(
        last - little,
        of_a[1].0,
        Duration::from_millis(300)
    ));
    let of_b = runs(&packets, 1..2);
    let shown = ["", "(output s.b 5)", "(output s.b 6)"];
    assert_eq!(levels(&of_b), stand(1..2, &shown));
    assert!(is_after(
        begun - little,
        of_b[1].0,
        Duration::from_millis(600)
    ));
    // Each step has its time from the begin, so one that is late takes nothing from the next.
    assert!(is_after(
        begun - little,
        of_b[2].0,
        Duration::from_millis(800)
    ));
    let shown = ["(output s.c [1 2])", "(output s.c [7 7 7])"];
    assert_eq!(levels(&runs(&packets, 2..5)), stand(2..5, &shown));
    let shown = ["(output s.d [8 9])"];
    assert_eq!(levels(&runs(&packets, 5..7)), stand(5..7, &shown));
}

/// FALLBACK-04: a program that does not compute gives nothing new, whatever keeps it; when it does again, that counts
/// at once.
#[test]
fn a_lamp_falls_back_while_the_program_hangs() {
    let of = format!("{LAMPS}(do (output s.a 1) (output s.d [8 9]))");
    let packets = lit(|| {
        performed(&of, 30, Vec::new(), |of| {
            if let Told::Tick { number: 10, .. } = of {
                std::thread::sleep(Duration::from_millis(1100));
            }
        });
    });
    // And once more when it ends (FALLBACK-19).
    let [given, fallen] = ["(output s.a 1)", "(output s.a 4)"];
    let shown = [given, fallen, given, fallen];
    assert_eq!(levels(&runs(&packets, 0..1)), stand(0..1, &shown));
    let shown = ["", "(output s.b 5)", "(output s.b 6)"];
    assert_eq!(levels(&runs(&packets, 1..2)), stand(1..2, &shown));
    let shown = ["(output s.d [8 9])"];
    assert_eq!(levels(&runs(&packets, 5..7)), stand(5..7, &shown));
    // A receiver of sACN takes a sender for lost after two and a half seconds; one that hangs still sends.
    let pauses = packets.windows(2).map(|of| of[1].at - of[0].at);
    assert!(pauses.max().unwrap() < Duration::from_millis(1000) + LATE);
}

/// It counts from the last value also where a swap brings another chain or the first one (FALLBACK-04), or takes it away
/// for a while.
#[test]
fn a_lamp_falls_back_over_a_swap() {
    let of = |chain: &str| {
        let lamps = LAMPS.replace(":fallback [:hold 0.3 (value 4)]", chain);
        assert_ne!(lamps, LAMPS);
        format!("{lamps}(let [n (+ (prev n 0) 1)] (if (= n 1) (output s.a 1) (nothing)))")
    };
    let another = |hold: &str| format!(":fallback [:hold {hold} (value 3)]");
    let longer = ":fallback [:hold 1.2 (value 4)]".to_string();
    let shown = ["(output s.a 1)", "(output s.a 3)"];
    for (first, versions, falls) in [
        (longer, vec![(8, of(&another("1.0")))], 1000),
        (String::new(), vec![(8, of(&another("1.0")))], 1000),
        // Where the last value came longer ago than the chain holds it, it is over at once.
        (String::new(), vec![(30, of(&another("0.3")))], 500),
        (
            another("1.0"),
            vec![(5, of("")), (12, of(&another("1.0")))],
            1000,
        ),
    ] {
        let mut begun = None;
        let packets = lit(|| {
            swapped(&of(&first), 80, &versions, |of| {
                if let Told::Tick { .. } = of {
                    begun.get_or_insert_with(Instant::now);
                }
            });
        });
        let of_a = runs(&packets, 0..1);
        assert_eq!(levels(&of_a), stand(0..1, &shown), "{versions:?}");
        let little = Duration::from_millis(40);
        let falls = Duration::from_millis(falls);
        assert!(is_after(begun.unwrap() - little, of_a[1].0, falls));
    }
}

/// A lamp that has fallen back stays there when its chain goes and comes again.
#[test]
fn a_lamp_that_has_fallen_back_does_so_again() {
    let of = |lamps: &str| {
        format!("{lamps}(let [n (+ (prev n 0) 1)] (if (= n 1) (output s.a 1) (nothing)))")
    };
    let without = LAMPS.replace(":fallback [:hold 0.3 (value 4)]", "");
    let mut back = None;
    let packets = lit(|| {
        let versions = [(25, of(&without)), (35, of(LAMPS))];
        swapped(&of(LAMPS), 45, &versions, |of| {
            if let Told::Swapped { .. } = of {
                back = Some(Instant::now());
            }
        });
    });
    let [given, fallen] = ["(output s.a 1)", "(output s.a 4)"];
    let shown = [given, fallen, given, fallen];
    let of_a = runs(&packets, 0..1);
    assert_eq!(levels(&of_a), stand(0..1, &shown));
    let again = of_a[3].0.saturating_duration_since(back.unwrap());
    assert!(again < Duration::from_millis(280), "{again:?}");
}

/// FALLBACK-16: a lamp whose value hangs on a hole, such as a case that a `match` lacks, is dark in that step.
#[test]
fn a_lamp_is_dark_where_its_value_hangs_on_a_hole() {
    let lamps = LAMPS.replace("(value 4)", "(value (match (Some 1) ((None) 4)))");
    assert_ne!(lamps, LAMPS);
    let of = format!("{lamps}(let [n (+ (prev n 0) 1)] (if (= n 1) (output s.a 1) (nothing)))");
    let packets = lit(|| {
        performed(&of, 30, Vec::new(), |_| {});
    });
    let shown = ["(output s.a 1)", "(output s.a 0)"];
    assert_eq!(levels(&runs(&packets, 0..1)), stand(0..1, &shown));
}

/// FALLBACK-16: a lamp whose value is not written yet is dark in that step, and a program with one performs.
#[test]
fn a_lamp_is_dark_where_its_value_is_not_written_yet() {
    let lamps = LAMPS.replace("(value 4)", "(value _)");
    assert_ne!(lamps, LAMPS);
    let of = format!("{lamps}(let [n (+ (prev n 0) 1)] (if (= n 1) (output s.a 1) (nothing)))");
    let packets = lit(|| {
        let told = performed(&of, 30, Vec::new(), |_| {});
        assert!(!told.iter().any(|of| matches!(of, Told::Stops(_))));
    });
    let shown = ["(output s.a 1)", "(output s.a 0)"];
    assert_eq!(levels(&runs(&packets, 0..1)), stand(0..1, &shown));
}

/// FALLBACK-14: a chain that begins with a value shows it only once nothing has come for a quarter of a second, and what
/// comes meanwhile does not make the lamp flicker.
#[test]
fn a_lamp_holds_before_any_other_step() {
    let lamps = LAMPS.replace("[:hold 0.3 (value 4)]", "[(value 3) 0.2 (value 4)]");
    assert_ne!(lamps, LAMPS);
    let of = format!(
        "{lamps}(let [n (+ (prev n 0) 1)] \
         (if (or (= n 1) (= n 6) (= n 11)) (output s.a 1) (nothing)))"
    );
    let mut last = None;
    let packets = lit(|| {
        performed(&of, 60, Vec::new(), |of| {
            if let Told::Tick { number: 11, .. } = of {
                last = Some(Instant::now());
            }
        });
    });
    let of_a = runs(&packets, 0..1);
    let shown = ["(output s.a 1)", "(output s.a 3)", "(output s.a 4)"];
    assert_eq!(levels(&of_a), stand(0..1, &shown));
    let last = last.unwrap() - Duration::from_millis(40);
    for (step, falls) in [(1, 250), (2, 450)] {
        assert!(is_after(last, of_a[step].0, Duration::from_millis(falls)));
    }
}

/// The channels in the last packet before the one that says that no more come, and in that one.
fn at_the_end(packets: &[Packet]) -> [&[u8]; 2] {
    let ends = packets.iter().position(|of| of.is_last).unwrap();
    [ends - 1, ends].map(|at| &packets[at].levels[..])
}

/// The lamps of a program whose last steps shine in the first tick already, once nobody sends to them any more.
const LAST: &str = "(DmxOut s :universe 9 :address \"127.0.0.1\" :in [\
    (a Int :at 1 :fallback [:hold 60.0 (value 4)]) \
    (b Int :at 2 :fallback [:hold (value 5)]) \
    (c Int :at 3 :fallback [(value 6) 60.0 :hold]) \
    (d Int :at 4)])\n";

/// How the [`LAST`] lamps stand for a program that gives them this.
fn last(given: &str) -> Vec<u8> {
    let host = played(&format!("{LAST}(do {given} 1)"), 1, Vec::new());
    host.lights[0][0].1.to_vec()
}

const GIVEN: &str = "(output s.a 1) (output s.b 1) (output s.c 2) (output s.d 3)";
const LEFT: &str = "(output s.a 4) (output s.b 5) (output s.c 2) (output s.d 3)";

/// FALLBACK-19: once `play` ends each lamp with a chain has its last step, also one behind a step that has no end, and each
/// other one what came last.
#[test]
fn the_last_light_is_the_last_step() {
    let packets = lit(|| {
        performed(&format!("{LAST}(do {GIVEN})"), 8, Vec::new(), |_| {});
    });
    assert_eq!(at_the_end(&packets), [last(LEFT), last(LEFT)]);
    let shown = packets.iter().map(|of| &of.levels);
    let shown: Vec<_> = shown.filter(|of| **of != last("")).collect();
    assert_eq!(*shown[0], last(GIVEN));
}

/// FALLBACK-20: the same holds of the lamps of a universe to which no device sends any more after a swap, and not of those
/// to which another one sends.
#[test]
fn a_universe_that_nobody_lights_gets_its_last_light() {
    let first = format!("{LAST}(do {GIVEN})");
    let packets = lit(|| swapped(&first, 12, &[(6, "1".to_string())], |_| {}));
    assert_eq!(at_the_end(&packets), [last(LEFT), last(LEFT)]);

    let another = first.replace("(DmxOut s", "(DmxOut t").replace("s.", "t.");
    let another = another.replace("(value 4)", "(value 7)");
    let packets = lit(|| swapped(&first, 12, &[(6, another)], |_| {}));
    assert_eq!(at_the_end(&packets), [last(GIVEN), last(GIVEN)]);
}

/// FALLBACK-19: `play` ends also where it is broken off and gets to do nothing any more.
#[test]
fn the_last_light_goes_out_where_play_is_broken_off() {
    goes_out_where("broken-off", |play| play.kill().unwrap());
}

/// FALLBACK-19: and where whoever stops an installation, such as `systemd`, asks each of its processes to end.
#[cfg(unix)]
#[test]
fn the_last_light_goes_out_where_all_of_it_is_asked_to_end() {
    goes_out_where("asked", |play| {
        let pid = play.id().to_string();
        // The one beside it first, so that it would be gone when its time comes.
        for (command, args) in [("pkill", &["-TERM", "-P"][..]), ("kill", &["-TERM"])] {
            let asked = Command::new(command).args(args).arg(&pid).status();
            assert!(asked.unwrap().success(), "{command}");
        }
    });
}

/// Breaks a show off so and looks at what goes out then.
fn goes_out_where(name: &str, breaks_off: impl Fn(&mut Child)) {
    let folder = std::env::temp_dir().join(format!("fugator-{}-{name}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let show = folder.join("show.fuga");
    std::fs::write(&show, format!("{LAST}(do {GIVEN})")).unwrap();
    let packets = lit(|| {
        let mut command = Command::new(env!("CARGO_BIN_EXE_fugator"));
        let command = command.arg("play").arg(&show).stdin(Stdio::piped());
        let mut play = command.stdout(Stdio::piped()).spawn().unwrap();
        let mut told = BufReader::new(play.stdout.take().unwrap()).lines();
        told.nth(9).unwrap().unwrap();
        breaks_off(&mut play);
        play.wait().unwrap();
        std::thread::sleep(LATE);
    });
    std::fs::remove_dir_all(folder).unwrap();
    assert_eq!(at_the_end(&packets), [last(LEFT), last(LEFT)]);
    let of_the_end = packets.iter().filter(|of| of.is_last);
    assert_eq!(of_the_end.count(), 3);
}

/// FALLBACK-03: without a time a step has no end, so what stands behind it does not shine while the program plays, and no run
/// ends because of it.
#[test]
fn what_never_shines_ends_no_run() {
    let _light = port_for_light(5568);
    for chain in ["[:hold LACKS]", "[:hold 2.0 (value 0.5) LACKS]"] {
        let chain = chain.replace("LACKS", "(value (match (Some 1) ((None) 4.0)))");
        let lamps = "(DmxOut s :universe 9 :address \"127.0.0.1\" :in ";
        let of = format!("{lamps}[(a Float :at 1 :fallback {chain})])\n1");
        let told = performed(&of, 3, Vec::new(), |_| {});
        assert!(!told.iter().any(|of| matches!(of, Told::Stops(_))));
        assert!(told.iter().any(|of| matches!(of, Told::Tick { .. })));
    }
}

/// In a window the light goes on where the program has ended, until another one performs; and only then, or when the
/// window closes, it hears that no more comes.
#[test]
fn a_lamp_falls_back_when_the_program_has_ended() {
    let of = |level: u32| format!("{LAMPS}(do (output s.a {level}) (output s.d [8 9]))");
    let lighting = Lighting::default();
    let in_a_window = |text: &str| project(text).with_lighting(Some(lighting.clone()));
    let mut both = Vec::new();
    let packets = lit(|| {
        for level in [1, 2] {
            let told = performed_as(&in_a_window(&of(level)), 10, Vec::new(), |_| {});
            assert!(matches!(states(&told)[..], [State::Open(_)]), "{told:?}");
            both.push(Instant::now());
            std::thread::sleep(Duration::from_millis(600));
        }
        // It does not have the lamps any more.
        performed_as(&in_a_window("1"), 5, Vec::new(), |_| {});
    });
    let fallen = "(output s.a 4)";
    // The next show begins in the dark (FALLBACK-05), which is over before it is sent.
    let shown = ["(output s.a 1)", fallen, "(output s.a 2)", fallen];
    let of_a = runs(&packets, 0..1);
    assert_eq!(levels(&of_a), stand(0..1, &shown));
    let little = Duration::from_millis(40);
    for (ended, fell) in both.iter().zip([1, 3]) {
        assert!(is_after(
            *ended - little,
            of_a[fell].0,
            Duration::from_millis(300)
        ));
    }
    let ends = packets.iter().position(|of| of.is_last).unwrap();
    assert_eq!(packets.len() - ends, 3);
    let shown = ["(output s.d [8 9])"];
    assert_eq!(levels(&runs(&packets, 5..7)), stand(5..7, &shown));
}

/// What a lamp of another program showed is none of the light of this one, whose show begins with every lamp dark
/// (DEVICE-88, FALLBACK-05).
#[test]
fn another_program_begins_in_the_dark() {
    let hangs = |of: &Told| {
        if let Told::Tick { number: 1, .. } = of {
            std::thread::sleep(Duration::from_millis(300));
        }
    };
    for universe in ["9", "10"] {
        let mut second = None;
        let packets = lit(|| {
            let lighting = Lighting::default();
            let in_a_window = |text: &str| project(text).with_lighting(Some(lighting.clone()));
            let first = format!("{LAMPS}(output s.d [8 9])");
            performed_as(&in_a_window(&first), 5, Vec::new(), |_| {});
            let lamps = LAMPS.replace('9', universe);
            performed_as(&in_a_window(&format!("{lamps}1")), 5, Vec::new(), |of| {
                if let Told::Begins = of {
                    second = Some(Instant::now());
                }
                hangs(of);
            });
        });
        // A packet may have been on its way.
        let second = second.unwrap() + Duration::from_millis(30);
        let of_the_second = packets.iter().filter(|of| of.at > second);
        let of_the_second: Vec<_> = of_the_second.map(|of| &of.levels[5..7]).collect();
        assert!(of_the_second.len() > 2);
        let dark = stand(5..7, &[""]);
        assert!(of_the_second.iter().all(|of| *of == dark[0]), "{universe}");
    }
}

/// The light of a window ends with the window.
#[test]
fn the_light_ends_with_the_window() {
    let packets = lit(|| {
        let lighting = Lighting::default();
        let project = project(&format!("{LAMPS}(output s.a 1)"));
        let project = project.with_lighting(Some(lighting));
        performed_as(&project, 5, Vec::new(), |_| {});
    });
    assert_eq!(packets.iter().filter(|of| of.is_last).count(), 3);
}

/// FALLBACK-05: where nothing has come yet, it counts from the begin of the show, also while its first tick is still on its
/// way. Each step stands here for longer than a machine that has much to do may be late.
#[test]
fn a_lamp_falls_back_before_the_first_tick_is_there() {
    let mut told = None;
    let packets = lit(|| {
        let (send, lines) = channel();
        send.send(Ok("no line".to_string())).unwrap();
        let performance = Performance {
            size: Size::Unknown,
            keeps_up: false,
            ticks: Some(3),
            lines: &lines,
            writes: false,
            confirm: false,
            changes: None,
        };
        let mut hear = |of: Told| {
            // What came in is told before anything that the first tick gives.
            if told.is_none() && matches!(of, Told::Took { .. } | Told::Refused { .. }) {
                std::thread::sleep(Duration::from_millis(1700));
                told = Some(Instant::now());
            }
            Ok(())
        };
        let slower = LAMPS.replace("hold 0.3", "hold 0.7");
        let slower = slower.replace("(value 5) 0.2", "(value 5) 0.5");
        let project = project(&format!("{slower}1"));
        perform(&project, &performance, None, in_short, None, &mut hear).unwrap();
    });
    let told = told.expect("the line is told");
    let early: Vec<Packet> = packets.into_iter().filter(|of| of.at < told).collect();
    let shown = ["", "(output s.a 4)"];
    assert_eq!(levels(&runs(&early, 0..1)), stand(0..1, &shown));
    let shown = ["", "(output s.b 5)", "(output s.b 6)"];
    assert_eq!(levels(&runs(&early, 1..2)), stand(1..2, &shown));
}
