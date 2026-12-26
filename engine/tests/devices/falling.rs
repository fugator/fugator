//! `:fallback` at a lamp: what goes out as light once nothing new comes (FALLBACK-01 to FALLBACK-05, FALLBACK-07,
//! FALLBACK-10, FALLBACK-11).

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
        runs();
        is_over.store(true, Ordering::Relaxed);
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

fn levels<'p>(runs: &[(Instant, &'p [u8])]) -> Vec<&'p [u8]> {
    runs.iter().map(|run| run.1).collect()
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
    assert_eq!(levels(&of_a), [[1], [4]]);
    assert!(is_after(
        last - little,
        of_a[1].0,
        Duration::from_millis(300)
    ));
    let of_b = runs(&packets, 1..2);
    assert_eq!(levels(&of_b), [[0], [5], [6]]);
    assert!(is_after(
        begun - little,
        of_b[1].0,
        Duration::from_millis(600)
    ));
    assert!(is_after(
        of_b[1].0 - little,
        of_b[2].0,
        Duration::from_millis(200)
    ));
    assert_eq!(levels(&runs(&packets, 2..5)), [[1, 2, 0], [7, 7, 7]]);
    assert_eq!(levels(&runs(&packets, 5..7)), [[8, 9]]);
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
    assert_eq!(levels(&runs(&packets, 0..1)), [[1], [4], [1]]);
    assert_eq!(levels(&runs(&packets, 1..2)), [[0], [5], [6]]);
    assert_eq!(levels(&runs(&packets, 5..7)), [[8, 9]]);
    // A receiver of sACN takes a sender for lost after two and a half seconds; one that hangs still sends.
    let pauses = packets.windows(2).map(|of| of[1].at - of[0].at);
    assert!(pauses.max().unwrap() < Duration::from_millis(1000) + LATE);
}

/// A chain counts on over a swap that keeps the entry, and the new version says what it is.
#[test]
fn a_lamp_falls_back_over_a_swap() {
    let of = |more: &str| {
        let lamps = LAMPS.replace("(value 4)", more);
        format!("{lamps}(let [n (+ (prev n 0) 1)] (if (= n 1) (output s.a 1) (nothing)))")
    };
    let version = Changed::Version {
        project: Ok(project(&of("(value 3)"))),
        confirm: false,
    };
    let mut version = Some(version);
    let mut first = None;
    let packets = lit(|| {
        let (_send, lines) = channel();
        let (change, changing) = channel();
        let performance = Performance {
            size: Size::Unknown,
            ticks: Some(40),
            lines: &lines,
            writes: false,
            changes: Some(&changing),
        };
        let mut hear = |of: Told| {
            if let Told::Tick { number, .. } = of {
                first.get_or_insert_with(Instant::now);
                if number == 8 {
                    change.send(version.take().unwrap()).unwrap();
                }
            }
            Ok(())
        };
        let project = project(&of("(value 4)"));
        perform(&project, &performance, None, in_short, None, &mut hear).unwrap();
    });
    let of_a = runs(&packets, 0..1);
    assert_eq!(levels(&of_a), [[1], [3]]);
    let little = Duration::from_millis(40);
    assert!(is_after(
        first.unwrap() - little,
        of_a[1].0,
        Duration::from_millis(300)
    ));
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
    let of_a = runs(&packets, 0..1);
    assert_eq!(levels(&of_a), [[1], [4], [2], [4]]);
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
    assert_eq!(levels(&runs(&packets, 5..7)), [[8, 9]]);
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
