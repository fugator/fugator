//! Relations between what the expressions of a program are said to cost while it runs and what stands in it. How long
//! something takes hangs on the computer, so only which part takes far longer than another is looked at.

use fugator::cost::{Cost, Costs};
use fugator::play::play;
use fugator::{Outcome, Program};

#[path = "shared/asks.rs"]
mod asks;
#[path = "shared/drawings.rs"]
mod drawings;
#[path = "shared/elements.rs"]
mod elements;
#[path = "shared/long.rs"]
mod long;
#[path = "shared/rasters.rs"]
mod rasters;

use asks::{Asks, TICKS};

fn plays(text: &str, asks: Asks) -> Asks {
    let mut host = asks;
    let outcome = play(&Program::new(text), None, &mut host);
    let has_values = matches!(outcome, Outcome::Values { .. });
    assert!(has_values, "{text}: {outcome:?}");
    assert_eq!(host.ticks.len(), TICKS, "{text}");
    host
}

/// What it costs at the end, if someone has asked all the time.
fn costs(text: &str) -> Costs {
    let told = plays(text, Asks::from_to(0, TICKS)).told;
    Costs::of(told.last().expect("a tick").as_ref().expect("it is known"))
}

/// What the expression costs that stands so in the text.
fn of<'c>(text: &str, costs: &'c Costs, expression: &str) -> &'c Cost {
    let at = text.find(expression).expect("it stands there");
    let found = costs.at(&(at..at + expression.len()));
    found.unwrap_or_else(|| panic!("{expression} in {text}: {costs:#?}"))
}

/// How long all takes that stands there.
fn whole(text: &str, costs: &Costs, expression: &str) -> f64 {
    of(text, costs, expression).whole.cpu.as_secs_f64()
}

/// What the program gives, tick by tick, or why it stops, by what is shown, so that 0.0 and -0.0 are two.
fn given(program: &Program, ticks: usize, asks: Asks) -> String {
    let mut host = asks;
    host.many = ticks;
    let outcome = play(program, None, &mut host);
    let outcome = match outcome {
        Outcome::Values { .. } => String::new(),
        other => format!("{other:?}"),
    };
    format!("{:?} {outcome}", host.ticks)
}

/// Who asks what a program costs changes nothing of what it gives, whenever that begins and ends, also where someone looks
/// at its values meanwhile.
#[test]
fn asking_changes_nothing() {
    let few = |of: Vec<String>, every: usize| of.into_iter().step_by(every);
    let texts = PROGRAMS
        .into_iter()
        .chain([rasters::ROUNDED])
        .map(String::from);
    let texts = texts
        .chain(few(rasters::all_programs().collect(), 7))
        .chain(few(drawings::programs().collect(), 5))
        .chain(few(elements::programs().collect(), 5))
        .chain(few(long::programs().chain(long::others()).collect(), 5));
    for text in texts {
        let program = rasters::program(&text);
        let unasked = given(&program, rasters::TICKS_OF_ROUNDED, Asks::from_to(0, 0));
        for (from, to, values) in [(0, 45, false), (3, 30, true)] {
            let mut asks = Asks::from_to(from, to);
            asks.values = values;
            assert_eq!(
                given(&program, rasters::TICKS_OF_ROUNDED, asks),
                unasked,
                "{text} from {from}"
            );
        }
    }
}

const PROGRAMS: [&str; 7] = [
    "(let [n (+ (prev n 0) 1)] (sum (for-each [x (range 5)] (* x n))))",
    "(defop deep [(k Int)] -> Int (if (< k 1) 0 (+ (count (range k)) (deep (- k 1)))))
     (let [n (+ (prev n 0) 1)] (deep (mod n 9)))",
    "(defop slow [(x Float)] -> Float (fold x (range 300) (fn [a i] (sin (+ a 0.1)))))
     (let [n (+ (prev n 0.0) 1.0)] (+ (slow n) (slow 2.0)))",
    "(let [n (+ (prev n 0) 1)] (if (< (mod n 40) 20) (count (range n)) 7))",
    "(let [n (+ (prev n 0) 1) all (for-each [x (range 5000)] (* x n))] (count all))",
    "(let [t (seconds now)] (sum (generate (pixels 20 20) (fn [p] (sin (+ t p.uv.x))))))",
    "(let [n (+ (prev n 0) 1)] (|> (range (mod n 40)) (count) (* n)))",
];

/// Something is told only to whoever asks, after a while, and only as long as they do.
#[test]
fn only_who_asks_is_told() {
    for text in PROGRAMS {
        assert!(
            plays(text, Asks::from_to(0, 0))
                .told
                .iter()
                .all(Option::is_none)
        );
        let told = plays(text, Asks::from_to(10, 100)).told;
        let first = told.iter().position(Option::is_some).expect("something");
        let last = told.iter().rposition(Option::is_some).expect("something");
        assert!((11..=75).contains(&first), "{first}");
        assert!((95..=101).contains(&last), "{last}");
        assert!(told[first..last].iter().all(Option::is_some));
    }
}

/// What an expression takes by itself is in what takes all that stands there, and all of them together take no longer than
/// the tick.
#[test]
fn the_parts_are_in_the_whole() {
    for text in PROGRAMS {
        let costs = costs(text);
        assert!(!costs.of.is_empty() && costs.gpu.is_none(), "{costs:?}");
        assert!((costs.tick.as_secs_f64() * 60.0 - 1.0).abs() < 1e-6);
        let tick = costs.cpu.as_secs_f64();
        for two in costs.of.windows(2) {
            let [a, b] = [&two[0].at, &two[1].at];
            let is_before = a.start < b.start || a.start == b.start && a.end > b.end;
            assert!(is_before, "{two:?} in {text}");
        }
        for of in &costs.of {
            // Each is rounded to a nanosecond.
            assert!(
                of.whole.cpu.as_secs_f64() <= tick * 1.01 + 1e-8,
                "{of:?} of {tick} in {text}"
            );
            let inside = costs.of.iter().filter(|other| {
                let is_inside = of.at.start <= other.at.start && other.at.end <= of.at.end;
                is_inside && other.at != of.at
            });
            for inside in inside {
                assert!(
                    inside.whole.cpu <= of.whole.cpu + NEAR,
                    "{inside:?} in {of:?} in {text}"
                );
            }
        }
    }
}

const NEAR: std::time::Duration = std::time::Duration::from_nanos(3);

/// What computes a thousand times as much takes longer, and so does what it stands in, and the call of a definition takes
/// what this computes for it.
#[test]
fn what_computes_more_takes_longer() {
    let slow =
        "(defop slow [(x Float) (k Int)] -> Float (fold x (range k) (fn [a i] (sin (+ a 0.1)))))";
    let texts = [
        "(+ (slow n 4000) (slow n 3))",
        "(+ (* 2.0 (slow n 4000)) (* 3.0 (slow n 3)))",
        "(let [a (slow n 4000) b (slow n 3)] (- a b))",
        "(sum (for-each [x (range 2)] (+ (slow n 4000) (slow n 3))))",
    ];
    for body in texts {
        let text = format!("{slow} (let [n (+ (prev n 0.0) 1.0)] {body})");
        let costs = costs(&text);
        let [more, less] = ["(slow n 4000)", "(slow n 3)"].map(|of| whole(&text, &costs, of));
        assert!(more > 5.0 * less, "{more} and {less} in {text}");
        let of_a_call = of(&text, &costs, "(slow n 4000)").own.cpu.as_secs_f64();
        assert!(of_a_call > 0.9 * more, "{of_a_call} of {more} in {text}");
        // What stands in the definition is that of all its calls.
        let inside = whole(
            &text,
            &costs,
            "(fold x (range k) (fn [a i] (sin (+ a 0.1))))",
        );
        assert!(inside > 0.8 * more, "{inside} and {more} in {text}");
        assert!(
            inside < 1.2 * (more + less),
            "{inside} and {more} in {text}"
        );
    }
}

/// What calls itself has each part of the time once: neither the call nor the definition takes longer than the tick.
#[test]
fn what_calls_itself_counts_once() {
    let text = "(defop deep [(k Int) (n Int)] -> Int (if (< k 1) 0 (+ (sum (range (+ k n))) (deep (- k 1) n))))
                (let [n (+ (prev n 0) 1)] (deep 40 n))";
    let costs = costs(text);
    let tick = costs.cpu.as_secs_f64();
    let outside = whole(text, &costs, "(deep 40 n)");
    let inside = whole(text, &costs, "(deep (- k 1) n)");
    assert!(
        inside <= outside && outside <= 1.01 * tick,
        "{inside} {outside} {tick}"
    );
    assert!(outside > 0.5 * tick, "{outside} {tick}");
}

/// A raster and a list say how many bytes they give to the next one, and small numbers have none.
#[test]
fn what_is_large_says_how_much_it_gives() {
    let text = "(let [n (+ (prev n 0) 1)
                      all (for-each [x (range 5000)] (* x n))
                      light (generate (pixels 64 64) (fn [p] (+ p.uv.x (* 0.1 (seconds now)))))]
                  (+ (float (sum all)) (sum light)))";
    let costs = costs(text);
    let gives = |expression: &str| of(text, &costs, expression).gives;
    assert_eq!(gives("(for-each [x (range 5000)] (* x n))"), 4 * 5000);
    let raster = "(generate (pixels 64 64) (fn [p] (+ p.uv.x (* 0.1 (seconds now)))))";
    assert_eq!(gives(raster), 4 * 64 * 64);
    assert_eq!(gives("(sum all)"), 0);
}

/// An island that ticks more often than `main` counts with all of its ticks, and says itself how long one takes.
#[test]
fn an_island_counts_with_all_its_ticks() {
    let of_a_clock = |clock: u32| {
        let text = format!(
            "(defop slow [(x Float)] -> Float (fold x (range 3000) (fn [a i] (sin (+ a 0.1)))))
             (defisland a :tick {clock} :out [(n Float :init 0.0)] (send (slow (+ (prev s 0.0) 1.0)) -> n))
             (port a n)"
        );
        let text = text.replace("(prev s 0.0)", "(seconds now)");
        let costs = costs(&text);
        let names: Vec<&str> = costs.islands.iter().map(|of| &of.name[..]).collect();
        assert!(names.contains(&"a") && names.contains(&"main"), "{names:?}");
        let island = costs
            .islands
            .iter()
            .find(|of| of.name == "a")
            .expect("it ticks");
        assert!((island.every.as_secs_f64() * f64::from(clock) - 1.0).abs() < 1e-6);
        assert!(island.takes <= island.longest);
        whole(&text, &costs, "(slow (+ (seconds now) 1.0))")
    };
    let [seldom, often] = [30, 240].map(of_a_clock);
    assert!(often > 2.0 * seldom, "{often} and {seldom}");
}
