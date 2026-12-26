//! Relations between what a host sees of a `states` while its program runs and what the program itself says of it: its
//! state, its time and its lines. What a program gives is not stated here (AGENTS.md rule 30).

use std::ops::ControlFlow;
use std::time::Duration;

use fugator::play::{Head, Held, Host, Incoming, Seen, play};
use fugator::{Finding, Outcome, Program, Tick, Value};

const TICKS: usize = 24;

/// How long a tick of `main` lasts.
const TICK: Duration = Duration::from_nanos(16_666_667);

const TYPES: &str = "(defenum Weg (Hier) (Dort) (Fern Int)) (defenum Ruf (Los) (Halt) (Auf Int))\n";

/// Who looks, or not, and what it has seen.
#[derive(Default)]
struct Looks {
    looks: bool,
    held: Vec<Vec<Held>>,
    heads: Vec<Vec<Head>>,
    ticks: Vec<Tick>,
}

impl Host for Looks {
    fn begins(&mut self, _: &[Finding]) {}

    fn comes_in(&mut self, k: u64) -> Option<Vec<Incoming>> {
        (k < 2 * TICKS as u64).then(Vec::new)
    }

    fn judged(&mut self, _: u64, _: &Incoming, _: &str, _: Result<(), &'static str>) {}

    fn looks(&self) -> bool {
        self.looks
    }

    fn sees(&mut self, seen: Seen) {
        assert_eq!(self.held.len(), self.ticks.len(), "once before each tick");
        self.held.push(seen.states);
        self.heads.push(seen.heads);
    }

    fn gives(&mut self, tick: Tick) -> ControlFlow<()> {
        self.ticks.push(tick);
        ControlFlow::Continue(())
    }
}

fn plays(text: &str, looks: bool) -> Looks {
    let mut host = Looks {
        looks,
        ..Looks::default()
    };
    let outcome = play(&Program::new(text), None, &mut host);
    assert!(
        matches!(outcome, Outcome::Values { .. }),
        "{text}: {outcome:?}"
    );
    host
}

/// A program with this body, where `t` counts the ticks from 1, and an island that sends messages.
fn program(body: &str) -> String {
    format!(
        "{TYPES}(defisland pult :tick 60 :out [(ruf (Events Ruf))] (let [t (+ (prev t 0) 1)] (do \
           (when (= (mod t 3) 0) (send (Auf t) -> ruf)) (when (= (mod t 5) 0) (send (Halt) -> ruf)))))\n\
         (let [t (+ (prev t 0) 1)] {body})"
    )
}

/// Machines whose lines hold what a machine can: times, conditions with state, events, ways back.
const MACHINES: [&str; 7] = [
    "(states (Hier) (_ (to (Dort) :when false)))",
    "(states (Hier) ((Hier) (to (Dort) :after 0.05)) ((Dort) (to (Fern t) :after 0.02)) ((Fern _) (to (Hier) :after 0.0)))",
    "(states (Hier) ((Hier) (to (Dort) :when (let [n (+ (prev n 0) 1)] (= n 3)))) ((Dort) (back-to (Hier) :after 0.03)))",
    "(states (Fern 0) ((Fern n) (to (Fern (+ n 1)) :after 0.04 :when (< n 2)) (to (Hier) :when (> n 1))) (_ (to (Dort) :after 0.03)))",
    "(states (Hier) ((Dort) (back-to (Hier) :when (= (mod t 4) 0))) (_ (to (Dort) :when (= (mod t 4) 2)) (to (Fern t) :after 0.07)))",
    "(states (Hier) :events (port pult ruf) ((Hier) (to (Fern 0) :on (Auf _))) ((Fern n) (to (Fern (+ n m)) :on (Auf m)) (to (Hier) :on (Halt) :when (> n 3))))",
    "(states (Dort) :events (port pult ruf) (_ (to (Hier) :on (Halt)) (back-to (Dort) :on (Auf _))) ((Hier) (to (Fern 1) :after 0.03)))",
];

/// Who looks changes nothing of what a program gives, and nobody is told what it holds who does not look.
#[test]
fn looking_changes_nothing() {
    for machine in MACHINES {
        let text = program(machine);
        let [seen, unseen] = [true, false].map(|looks| plays(&text, looks));
        assert_eq!(seen.ticks, unseen.ticks, "{text}");
        assert_eq!((seen.held.len(), unseen.held.len()), (TICKS, 0), "{text}");
    }
}

/// What is seen of a `states` is its value and its time (STATES-20), at the place where it stands in the text.
#[test]
fn what_is_seen_is_what_the_program_reads() {
    for machine in MACHINES {
        let text = program(machine);
        let seen = plays(&text, true);
        for (held, tick) in seen.held.iter().zip(&seen.ticks) {
            let [held] = &held[..] else {
                panic!("{held:?} in {text}");
            };
            assert!(text[held.at..].starts_with(machine));
            assert_eq!(Some(&held.state), tick.value.as_ref(), "{text}");
        }
        let time = program(&format!("(let [z {machine}] (seconds (state-time z)))"));
        let said = plays(&time, true);
        for (held, tick) in said.held.iter().zip(&said.ticks) {
            let Some(Value::Float(seconds)) = tick.value else {
                panic!("{tick:?} in {time}");
            };
            let is_as_long = (held[0].time.as_secs_f64() - f64::from(seconds)).abs() < 1e-5;
            assert!(is_as_long, "{held:?} {seconds} in {time}");
        }
    }
}

/// The line that a `states` took last is one of its own and leads to the state that it holds. It was taken in the tick in
/// which the state changed, and before the first change there is none.
#[test]
fn the_line_that_was_taken_leads_to_the_state() {
    let mut taken = 0;
    for machine in MACHINES {
        let text = program(machine);
        let seen = plays(&text, true);
        let mut before: Option<&Held> = None;
        for held in seen.held.iter().flatten() {
            let changed = before.is_some_and(|before| before.state != held.state);
            before = Some(held);
            let Some((at, ago)) = held.taken else {
                assert!(!changed, "{text}");
                continue;
            };
            assert!((held.at..held.at + machine.len()).contains(&at));
            let Value::Case { name, .. } = &held.state else {
                panic!("{held:?}");
            };
            let goal = ["to", "back-to"].map(|to| format!("({to} ({name}"));
            assert!(goal.iter().any(|goal| text[at..].starts_with(goal)));
            assert!(!changed || ago.is_zero(), "{held:?} in {text}");
            // A line waits on the clock and not on a tick, so its state may begin up to one later than it is taken; one that
            // leads back finds its state with the time that it had.
            assert!(ago <= held.time + TICK, "{held:?} in {text}");
            taken += usize::from(ago.is_zero());
        }
    }
    assert!(taken > 20, "{taken}");
}

/// A `playhead` is seen where it says it stands (LINE-21 to LINE-24), at the `Timeline` that it reads, and one in a
/// `for-each` once for each element.
#[test]
fn a_head_is_seen_where_it_stands() {
    let other = "(Timeline anderes (Marker m 0:01))";
    let own = "(Timeline stueck (Loop 0:00.1 0:00.2) (Marker m 0:01))";
    for (head, count) in [
        ("(playhead stueck)", 1),
        ("(playhead stueck :run (> t 5))", 1),
        (
            "(playhead stueck :to (if (= t 4) (Some (seconds 0.15)) (None)) :leave (= t 9))",
            1,
        ),
        (
            "(playhead stueck :to (if (= t 4) (Some (seconds -2.0)) (None)))",
            1,
        ),
        ("(playhead stueck :run (= (mod t k) 0))", 3),
    ] {
        let each = if count > 1 { "[1 2 3]" } else { "[1]" };
        let text = format!(
            "{other}\n{own}\n(let [t (+ (prev t 0) 1)] (for-each [k {each}] (seconds {head})))"
        );
        let seen = plays(&text, true);
        assert_eq!(seen.ticks, plays(&text, false).ticks);
        for (heads, tick) in seen.heads.iter().zip(&seen.ticks) {
            let Some(Value::List(places)) = &tick.value else {
                panic!("{tick:?}");
            };
            assert_eq!((heads.len(), places.len()), (count, count), "{text}");
            for (head, place) in heads.iter().zip(places) {
                assert!(text[head.at..].starts_with(own));
                let Value::Float(place) = place else {
                    panic!("{place:?}");
                };
                assert!(
                    (head.time - f64::from(*place)).abs() < 1e-5,
                    "{head:?} {place} {text}"
                );
            }
        }
        assert!(seen.held.iter().all(Vec::is_empty));
    }
}

/// One in a `for-each` is seen once for each element (STATES-05), in the order of these.
#[test]
fn each_context_is_seen() {
    for machine in &MACHINES[..5] {
        let machine = machine.replace(" t", " (+ t k)");
        let text = program(&format!("(for-each [k (range 4)] {machine})"));
        let seen = plays(&text, true);
        for (held, tick) in seen.held.iter().zip(&seen.ticks) {
            let held = held.iter().map(|of| of.state.clone()).collect();
            assert_eq!(Some(Value::List(held)), tick.value, "{text}");
        }
    }
}
