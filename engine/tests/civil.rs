//! Relations between the points of the wall clock, days and times of day (`74-time`, AGENTS.md rule 30). Which day or
//! which time it is is not stated here; the comparison with the model judges that.

use fugator::{Outcome, Program, Recording, Size, Tick, Value, run};

const TICKS: usize = 5;

/// Where a script may set the clock before the first tick, or not at all.
const ZONES: &[&str] = &["Z", "+01:00", "-09:30", "+14:00"];

fn answer(text: &str) -> Outcome {
    let program = Program {
        text,
        size: Size::Of(2, 2),
    };
    run(&program, &Recording::of_block(text, TICKS))
}

fn ticks(text: &str) -> Vec<Tick> {
    match answer(text) {
        Outcome::Values { ticks, .. } => ticks,
        other => panic!("{text}: {other:?}"),
    }
}

fn holds(text: &str) {
    for tick in ticks(text) {
        assert_eq!(tick.value, Some(Value::Bool(true)), "{text}");
    }
}

/// The program where the wall clock of the computer shows `at` in this time zone when tick 0 begins.
fn at(text: &str, at: &str, zone: &str) -> String {
    format!("{text}\n;; @ 0 wall-clock {at}{zone}")
}

/// Days, in their order.
const DAYS: &[&str] = &[
    "0001-01-01",
    "1899-12-31",
    "1900-03-01",
    "1969-12-31",
    "1970-01-01",
    "2024-02-29",
    "2026-12-24",
    "2026-12-31",
    "2027-01-01",
    "2100-02-28",
    "9999-12-31",
];

/// Times of day, in their order.
const TIMES: &[&str] = &[
    "00:00", "00:00:01", "01:00", "18:29:59", "18:30", "23:59:59",
];

/// Points of the wall clock, some with a part of a second.
const POINTS: &[&str] = &[
    "2026-12-24T17:59:59.98",
    "2026-12-31T23:59:59.99",
    "2024-02-29T00:00:00",
    "1969-12-31T23:59:59.999999",
];

/// TIME-35, TIME-39: of two days exactly one of earlier, equal and later holds, as the days between them say, and those
/// from one day by way of a second to a third are those from the first to the third.
#[test]
fn days_have_an_order_and_lie_apart() {
    for (k, a) in DAYS.iter().enumerate() {
        for (n, b) in DAYS.iter().enumerate() {
            holds(&format!("(= (< {a} {b}) {})", k < n));
            holds(&format!("(= (= {a} {b}) {})", k == n));
            holds(&format!("(= (< {a} {b}) (< 0 (days-between {a} {b})))"));
            holds(&format!(
                "(= (days-between {a} {b}) (- (days-between {b} {a})))"
            ));
            holds(&format!(
                "(= (days-between {a} {b}) (- (days-between 1970-01-01 {b}) (days-between 1970-01-01 {a})))"
            ));
        }
    }
}

/// TIME-24, TIME-26: every seventh day has the same name.
#[test]
fn a_week_has_seven_days() {
    for a in DAYS {
        for b in DAYS {
            holds(&format!(
                "(let [a {a} b {b}] (= (= a.weekday b.weekday) (= 0 (mod (days-between a b) 7))))"
            ));
        }
    }
}

/// TIME-24, TIME-25: the parts of a day and of a time order them as they are ordered.
#[test]
fn the_parts_say_what_comes_first() {
    let day = |of: &str| format!("(+ (* 100 (+ (* 100 {of}.year) {of}.month)) {of}.day)");
    let time = |of: &str| format!("(+ (* 100 (+ (* 100 {of}.hour) {of}.minute)) {of}.second)");
    for (all, number) in [(DAYS, &day as &dyn Fn(&str) -> String), (TIMES, &time)] {
        for a in all {
            for b in all {
                let (x, y) = (number("a"), number("b"));
                holds(&format!("(let [a {a} b {b}] (= (< a b) (< {x} {y})))"));
            }
        }
    }
}

/// TIME-27: the seconds of a time may be left out where they are 0.
#[test]
fn a_time_may_leave_out_its_seconds() {
    for time in ["00:00", "01:00", "18:30", "23:59"] {
        holds(&format!("(= {time} {time}:00)"));
    }
}

/// TIME-32, TIME-35: between two times lies as much as between the later and the earlier, only less than nothing, and
/// so much is less than nothing exactly where the first is earlier.
#[test]
fn times_of_day_lie_apart() {
    for a in TIMES {
        for b in TIMES {
            holds(&format!("(= (- {a} {b}) (- (- {b} {a})))"));
            holds(&format!("(= (< {a} {b}) (< (- {a} {b}) (seconds 0)))"));
            holds(&format!("(= (= {a} {b}) (= (- {a} {b}) (seconds 0)))"));
        }
    }
}

/// TIME-36 to TIME-38: each time of the day lies either from the one to the other or from the other to the one, and
/// where these are the same it lies nowhere.
#[test]
fn a_time_lies_on_one_side() {
    for a in TIMES {
        for b in TIMES {
            for c in TIMES {
                let is_on_a_side =
                    format!("(= (time-between? {c} {a} {b}) (time-between? {c} {b} {a}))");
                holds(&format!("(= {is_on_a_side} (= {a} {b}))"));
            }
            holds(&format!(
                "(= (time-between? {a} {a} {b}) (not (= {a} {b})))"
            ));
            holds(&format!("(not (time-between? {a} {b} {a}))"));
        }
    }
}

/// TIME-29, TIME-31: a span that is added goes away again, and is what then lies between the two points.
#[test]
fn a_span_is_added_and_taken_away() {
    for point in POINTS {
        for span in [
            "(seconds 0)",
            "(seconds 1)",
            "(seconds -86400.5)",
            "(seconds 0.25)",
        ] {
            for text in [
                format!("(= (- (+ wall-clock {span}) {span}) wall-clock)"),
                format!("(= (- (+ wall-clock {span}) wall-clock) {span})"),
                format!("(= (+ wall-clock {span}) (- wall-clock (- {span})))"),
                format!("(= (+ wall-clock {span}) (+ {span} wall-clock))"),
                format!("(= (< wall-clock (+ wall-clock {span})) (< (seconds 0) {span}))"),
            ] {
                holds(&at(&text, point, "Z"));
            }
        }
    }
}

/// TIME-22: between two ticks the wall clock goes on as far as the show, to a microsecond, whichever time zone the
/// computer stands in.
#[test]
fn the_wall_clock_goes_on_with_the_show() {
    let text = "(let [n now w wall-clock most (seconds 0.0000015)
      off (- (- w (prev w w)) (- n (prev n n)))]
      (if (< off most) (< (- off) most) false))";
    for point in POINTS {
        for zone in ZONES {
            holds(&at(text, point, zone));
        }
    }
}

/// TIME-22, TIME-23, TIME-41: the same point named in another zone is the same point, and the zone says which day and
/// which time it is there.
#[test]
fn the_zone_changes_the_day_and_not_the_point() {
    let shows = |of: &str, zone: &str| {
        let ticks = ticks(&at(of, "2026-12-24T12:00:00", zone));
        ticks.into_iter().map(|tick| tick.value).collect::<Vec<_>>()
    };
    let same = |of: &str| ZONES.iter().all(|zone| shows(of, zone) == shows(of, "Z"));
    for part in [
        "wall-clock.date",
        "wall-clock.time",
        "wall-clock.date.weekday",
    ] {
        assert!(same(part), "{part}");
    }
    assert!(!same("wall-clock"));
    let points = [
        "2026-12-24T12:00:00Z",
        "2026-12-24T13:00:00+01:00",
        "2026-12-24T02:30:00-09:30",
    ];
    let shows = |of: &str, point: &str| ticks(&at(of, point, ""));
    for point in points {
        let is_first = point == points[0];
        for (of, is_same) in [("wall-clock", true), ("wall-clock.time", is_first)] {
            let same = shows(of, point) == shows(of, points[0]);
            assert_eq!(same, is_same, "{of} at {point}");
        }
    }
}

/// TIME-23, TIME-33: a point of the wall clock is the one on its day at its time, and a day and a time come back from
/// the point they name.
#[test]
fn a_point_is_a_day_and_a_time() {
    for zone in ZONES {
        for point in POINTS {
            let text = "(let [t wall-clock] (= t (wall-time t.date t.time)))";
            holds(&at(text, point, zone));
        }
        for day in DAYS {
            for time in TIMES {
                let text = format!(
                    "(let [t (wall-time {day} {time})] (= t.date {day}))\n\
                     (let [t (wall-time {day} {time})] (= t.time {time}))"
                );
                for line in text.lines() {
                    holds(&at(line, "2026-12-24T12:00:00", zone));
                }
            }
        }
    }
}

/// TIME-42, TIME-43: a day, a time and a point of whole seconds come back from their text.
#[test]
fn a_time_comes_back_from_its_text() {
    for day in DAYS {
        holds(&format!("(= (parse-date (str {day})) (Some {day}))"));
        for time in TIMES {
            let text = format!(
                "(let [t (wall-time {day} {time})] (= (parse-wall-time (str t)) (Some t)))"
            );
            holds(&at(&text, "2026-12-24T12:00:00", "+05:45"));
        }
    }
    for time in TIMES {
        holds(&format!("(= (parse-time (str {time})) (Some {time}))"));
    }
}

/// TIME-43 to TIME-45: a pattern writes each part where it stands, and what is quoted stands for itself.
#[test]
fn a_pattern_writes_the_parts() {
    for day in DAYS {
        holds(&format!(
            "(= (format-time {day} \"yyyy-MM-dd\") (str {day}))"
        ));
        for pattern in ["d.M.yyyy", "MM/dd", "'Tag' d", "'yyyy'"] {
            let [first, second] =
                [pattern, "' am 'yyyy"].map(|of| format!("(format-time {day} \"{of}\")"));
            holds(&format!(
                "(= (format-time {day} \"{pattern}' am 'yyyy\") (str {first} {second}))"
            ));
        }
        for lang in ["de", "en"] {
            holds(&format!(
                "(let [a {day} f (fn [d] (format-time d \"EEEE\" :lang \"{lang}\"))]
                  (all (for-each [k (range 7) b (list {})] (= (= (f a) (f b)) (= a.weekday b.weekday)))))",
                DAYS[..7].join(" ")
            ));
        }
    }
    for time in TIMES {
        holds(&format!(
            "(= (format-time {time} \"HH:mm:ss\") (str {time}))"
        ));
    }
}

/// TIME-48: a day gives `hash` the number of its days.
#[test]
fn a_day_is_mixed_as_a_number() {
    for day in DAYS {
        holds(&format!(
            "(= (hash {day}) (hash (days-between 1970-01-01 {day})))"
        ));
    }
}

/// PREV-01, TIME-23 to TIME-25: a `prev` on a field path reads the field of what the name held, also in a record, in an
/// element and in a body on the GPU.
#[test]
fn a_part_of_the_last_tick() {
    let names = [
        ("t", "wall-clock"),
        ("r.t", "(R :t wall-clock :d wall-clock.date)"),
    ];
    let paths = [
        ("date", "2026-01-01"),
        ("time", "18:00"),
        ("date.day", "1"),
        ("date.weekday", "(Monday)"),
        ("time.second", "7"),
    ];
    let show = |name: &str, value: &str, body: &str| {
        let name = name.split('.').next().unwrap();
        let text = format!("(defrecord R (t WallTime) (d Date))\n(let [{name} {value} {body}");
        at(&text, "2026-12-24T23:59:59.98", "+01:00")
    };
    for (name, value) in names {
        for (path, start) in paths {
            let same = format!("(= (prev {name}.{path} {start}) (prev part {start}))");
            let of_each = format!("(all (for-each [k [1 2 3] :key k] {same}))");
            holds(&show(name, value, &format!("part {name}.{path}] {same})")));
            // Whether a day of the week is small, no rule says (box `library`).
            if path != "date.weekday" {
                holds(&show(
                    name,
                    value,
                    &format!("part {name}.{path}] {of_each})"),
                ));
            }
        }
        for path in ["date.day", "time.second"] {
            let texels = |part: &str| {
                let body = format!("(generate (rel 1.0) (fn [p] (float (prev {part} 7))))");
                let body = format!("part {name}.{path}] {body})");
                ticks(&show(name, value, &body))
            };
            assert_eq!(
                texels("part"),
                texels(&format!("{name}.{path}")),
                "{name}.{path}"
            );
        }
    }
}

/// TICK-01, box `wall-clock`: without a script nobody knows what the wall clock shows, but where nothing reads it, it
/// is no matter.
#[test]
fn a_clock_that_nobody_has_set_matters_only_where_it_is_read() {
    for text in [
        "wall-clock",
        "(wall-time 2026-12-24 18:00)",
        "(for-each [x [1 2]] (if (< x 2) wall-clock.time 18:00))",
        "(let [t wall-clock] (generate (rel 1.0) (fn [p] (float t.time.hour))))",
    ] {
        let stop = answer(text);
        assert!(
            matches!(&stop, Outcome::Stop { reason, .. } if *reason == "wall-clock"),
            "{text}: {stop:?}"
        );
    }
    holds("(let [t wall-clock] true)");
    holds("(if (< 2026-12-24 2026-12-25) true (< wall-clock.time 18:00))");
    holds(
        "(let [xs (for-each [x [1 2]] (if (< x 3) 18:00 wall-clock.time))] (= xs [18:00 18:00]))",
    );
}

/// ADR-0091: a line sets the clock from its tick on, also back, and what came before stays as it was.
#[test]
fn a_later_line_sets_the_clock_again() {
    let first = at("wall-clock", "2026-12-24T18:00:00", "Z");
    let later = format!("{first}\n;; @ 4 wall-clock 2020-01-01T00:00:00Z");
    let (first, later) = (ticks(&first), ticks(&later));
    // Tick 4 of `show` is tick 2 of `main`.
    assert_eq!(first[..2], later[..2]);
    for (before, after) in first[2..].iter().zip(&later[2..]) {
        assert_ne!(before.value, after.value);
    }
}
