//! `:fallback` at a lamp: what goes out as light once nothing new comes (FALLBACK-01 to FALLBACK-05, FALLBACK-07,
//! FALLBACK-10, FALLBACK-11). Where a step says `(value x)` the lamp is held against one that is given `x`.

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
    let shown = ["(output s.a 1)", "(output s.a 4)", "(output s.a 1)"];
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

/// What the engine lacks it says. A lamp in whose value a `_` stands (FALLBACK-16), and one that does not hold first
/// (FALLBACK-14), keep a program from beginning and a version from taking its place.
#[test]
fn a_lamp_that_the_engine_lacks_ends_the_run() {
    let _light = port_for_light(5568);
    let of = |chain: &str| {
        let lamps = "(DmxOut s :universe 9 :address \"127.0.0.1\" :in ";
        format!("{lamps}[(a Float :at 1 :fallback\n{chain})])\n1")
    };
    for (chain, says) in [
        ("[:hold 2.0 (value _)]", "holes"),
        ("[(value 1.0)]", "a lamp that does not hold first"),
        ("[(value 1.0) 2.0 :hold]", "a lamp that does not hold first"),
    ] {
        let told = performed(&of(chain), 3, Vec::new(), |_| {});
        let Some(Told::Stops(reason)) = told.last() else {
            panic!("{chain} {told:?}");
        };
        assert_eq!(reason.says, says, "{chain}");
        assert_eq!(reason.at.as_ref().map(|at| at.line), Some(2), "{chain}");
        assert!(!told.iter().any(|of| matches!(of, Told::Tick { .. })));

        let version = Changed::Version {
            project: Ok(project(&of(chain))),
            confirm: false,
        };
        let told = performed(&of("[:hold 2.0]"), 6, vec![version], |_| {});
        let is_kept = |of: &Told| matches!(of, Told::Kept { reason, .. } if reason.says == says);
        assert!(told.iter().any(is_kept), "{chain} {told:?}");
    }
}

/// FALLBACK-03: without a time a step has no end, so what stands behind it never shines, and nobody has to know what it
/// is.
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
