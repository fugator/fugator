//! Relations between a `states` and what its rules compare it with: a `match` over the state of the tick before, a
//! `sequence` that waits, single machines in place of many, and itself in another version (AGENTS.md rule 30). What a
//! program gives is not stated here; the comparison with the model judges that.

use fugator::{Finding, Outcome, Program, Recording, Tick, Value, run};

const TICKS: usize = 14;

const TYPES: &str = "(defenum Weg (Hier) (Dort) (Fern Int)) (defenum Ruf (Los) (Halt) (Auf Int))\n";

fn answer(text: &str) -> Outcome {
    run(&Program::new(text), &Recording::ticks(TICKS))
}

/// What a body gives in each tick, where `t` counts them from 1.
fn ticks(body: &str) -> Vec<Tick> {
    versions(&[body], &[])
}

/// What each of those ticks gives.
fn values(body: &str) -> Vec<Option<Value>> {
    ticks(body).into_iter().map(|tick| tick.value).collect()
}

/// What several versions of a body give, with a swap to the next before each of these ticks.
fn versions(bodies: &[&str], swaps: &[usize]) -> Vec<Tick> {
    program(&body_in(bodies, swaps, ""))
}

/// The text of these versions, with an island `pult` that says these messages.
fn body_in(bodies: &[&str], swaps: &[usize], says: &str) -> String {
    let island = if says.is_empty() {
        String::new()
    } else {
        format!(
            "(defisland pult :tick 60 :out [(ruf (Events Ruf))] (let [t (+ (prev t 0) 1)] (do {says})))\n"
        )
    };
    let mut text = String::new();
    for (k, body) in bodies.iter().enumerate() {
        if k > 0 {
            text += &format!("\n;; === swap {}\n", swaps[k - 1]);
        }
        text += &format!("{TYPES}{island}(let [t (+ (prev t 0) 1)] {body})");
    }
    text
}

fn program(text: &str) -> Vec<Tick> {
    match answer(text) {
        Outcome::Values { ticks, .. } => ticks,
        other => panic!("{text}: {other:?}"),
    }
}

/// Conditions over the tick `t`.
const CONDITIONS: [&str; 6] = [
    "true",
    "false",
    "(= t 4)",
    "(= (mod t 3) 0)",
    "(> t 6)",
    "(not (= (mod t 4) 1))",
];

/// Machines whose lines hold what a machine can: times, conditions with state, events, ways back.
const MACHINES: [&str; 6] = [
    "(states (Hier) ((Hier) (to (Dort) :after 0.05)) ((Dort) (to (Fern t) :after 0.02)) ((Fern _) (to (Hier) :after 0.0)))",
    "(states (Hier) ((Hier) (to (Dort) :when (let [n (+ (prev n 0) 1)] (= n 3)))) ((Dort) (back-to (Hier) :after 0.03)))",
    "(states (Fern 0) ((Fern n) (to (Fern (+ n 1)) :after 0.04 :when (< n 2)) (to (Hier) :when (> n 1))) (_ (to (Dort) :after 0.03)))",
    "(states (Hier) ((Dort) (back-to (Hier) :when (= (mod t 4) 0))) (_ (to (Dort) :when (= (mod t 4) 2)) (to (Fern t) :after 0.07)))",
    "(states (Hier) :events (port pult ruf) ((Hier) (to (Fern 0) :on (Los))) ((Fern n) (to (Fern (+ n m)) :on (Auf m)) (to (Hier) :on (Halt) :when (> n 3))))",
    "(states (Dort) :events (port pult ruf) (_ (to (Hier) :on (Halt)) (back-to (Dort) :on (Auf _))) ((Hier) (to (Fern 1) :after 0.03)))",
];

/// What `pult` says for those that listen.
const SAYS: &str = "(when (= t 2) (send (Los) -> ruf)) (when (= (mod t 3) 0) (send (Auf t) -> ruf)) \
                    (when (= t 5) (do (send (Auf 2) -> ruf) (send (Halt) -> ruf) (send (Los) -> ruf)))";

/// What a machine shows: its state and its time.
fn shown(machine: &str) -> String {
    format!(
        "(let [z {machine}] [(match z ((Hier) -1) ((Dort) -2) ((Fern n) n)) (int (* 100000.0 (seconds (state-time z))))])"
    )
}

/// STATES-03, STATES-05, STATES-06, STATES-11, STATES-12, STATES-16: with nothing but conditions, a `states` is a `match`
/// over its state in the tick before, in which each group is a stair of its lines.
#[test]
fn conditions_lead_as_a_match_over_the_state_before() {
    const PLACES: [&str; 4] = [
        "HERE",
        "(reset-when (= (mod t 5) 0) HERE)",
        "(if (< (mod t 7) 4) HERE (Fern -1))",
        "(for-each [t [t (+ t 1) (mod t 3)]] HERE)",
    ];
    let count = CONDITIONS.len();
    for k in 0..count.pow(3) {
        let [a, b, c] = [0, 1, 2].map(|at| CONDITIONS[k / count.pow(at) % count]);
        let machine = format!(
            "(states (Hier) ((Hier) (to (Dort) :when {a}) (to (Fern t) :when {b}))
               ((Fern n) (to (Fern 5) :when {c}) (to (Hier) :when (> n 4)))
               (_ (to (Hier) :when {b}) (to (Dort) :when true)))"
        );
        let by_hand = format!(
            "(let [k (+ (prev k 0) 1) z (if (= k 1) (Hier) (let [was (prev z (Hier))] (match was
               ((Hier) (cond ({a} (Dort)) ({b} (Fern t)) :else (Dort)))
               ((Dort) (if {b} (Hier) was))
               ((Fern n) (cond ((and {c} (not (= n 5))) (Fern 5)) ((> n 4) (Hier)) ({b} (Hier)) :else (Dort))))))] z)"
        );
        let place = PLACES[k % PLACES.len()];
        let [machine, by_hand] = [machine, by_hand].map(|form| place.replace("HERE", &form));
        assert_eq!(ticks(&machine), ticks(&by_hand), "{machine}");
    }
}

/// STATES-10, STATES-15: two states that follow each other after a time change when a `sequence` that waits as long goes
/// on, however the ticks fall.
#[test]
fn a_state_lasts_as_long_as_a_wait() {
    let lengths = [0.017, 0.02, 0.025, 0.03, 0.04, 0.05, 0.0834];
    for a in lengths {
        for b in lengths {
            let machine = format!(
                "(let [z (states (Hier) ((Hier) (to (Dort) :after {a})) ((Dort) (to (Hier) :after {b})) ((Fern _) (to (Fern 0) :when true)))]
                   (when (changed? z) (send (is z Dort) -> p)))"
            );
            let waits = format!(
                "(sequence (repeat (wait {a}) (send true -> p) (wait {b}) (send false -> p)))"
            );
            assert_eq!(ticks(&machine), ticks(&waits), "{a} {b}");
        }
    }
}

/// STATES-20, STATES-21: without `:after`, the time of a state is what has passed since the tick of the change.
#[test]
fn the_time_of_a_state_counts_from_its_change() {
    for a in CONDITIONS {
        for b in CONDITIONS {
            let machine =
                format!("(states (Hier) ((Hier) (to (Dort) :when {a})) (_ (to (Hier) :when {b})))");
            let of = |time: &str| {
                ticks(&format!(
                    "(let [z {machine} by-hand (if (or (= t 1) (changed? z)) 0.0 (+ (prev by-hand 0.0) (seconds tick-dt)))]
                       (< (abs (- by-hand {time})) 0.0001))"
                ))
            };
            assert_eq!(of("(seconds (state-time z))"), of("by-hand"), "{machine}");
        }
    }
}

/// STATES-05: a `states` is state of its context, so that many beside each other are each a machine of its own.
#[test]
fn many_machines_are_single_ones() {
    for machine in &MACHINES[..4] {
        let shown = shown(machine);
        let laufe = format!("(defop laufe [(t Int)] -> (List Int) {shown})\n");
        let text = |body: &str| format!("{laufe}{TYPES}(let [t (+ (prev t 0) 1)] {body})");
        let many = text("(for-each [k (range 4)] (laufe (+ t (* k k))))");
        let single = text("[(laufe t) (laufe (+ t 1)) (laufe (+ t 4)) (laufe (+ t 9))]");
        assert_eq!(program(&many), program(&single), "{shown}");
    }
}

/// STATES-28: a swap to the same text changes nothing, nor does one in which groups that exclude each other change
/// their places.
#[test]
fn a_swap_to_the_same_machine_changes_nothing() {
    for machine in MACHINES {
        let shown = shown(machine);
        let stays = program(&body_in(&[&shown], &[], SAYS));
        for first in 1..TICKS - 1 {
            let text = body_in(&[&shown, &shown, &shown], &[first, first + 1], SAYS);
            assert_eq!(program(&text), stays, "{text}");
        }
    }
    let groups = [
        "((Hier) (to (Dort) :when (let [n (+ (prev n 0) 1)] (= n 3))))",
        "((Dort) (to (Fern t) :after 0.04) (back-to (Hier) :when (= t 9)))",
        "((Fern n) (to (Hier) :after 0.03))",
    ];
    let of = |order: [usize; 3]| {
        let [a, b, c] = order.map(|k| groups[k]);
        shown(&format!("(states (Hier) {a} {b} {c})"))
    };
    let stays = ticks(&of([0, 1, 2]));
    for order in [[1, 0, 2], [2, 1, 0], [1, 2, 0]] {
        assert_eq!(ticks(&of(order)), stays, "{order:?}");
        for swap in 1..TICKS {
            assert_eq!(
                versions(&[&of([0, 1, 2]), &of(order)], &[swap]),
                stays,
                "{order:?} {swap}"
            );
        }
    }
}

/// STATES-12, STATES-13, STATES-14: of the events in one tick, one that leads leaves the others to the next tick, and one
/// that leads nowhere is as if it had not come.
#[test]
fn an_event_that_leads_leaves_the_rest_to_the_next_tick() {
    let machine = "(states (Hier) :events (port pult ruf) ((Hier) (to (Fern 0) :on (Los)))
        ((Fern n) (to (Fern (+ n m)) :on (Auf m)) (to (Hier) :on (Halt) :when (> n 3))))";
    let shown = shown(machine);
    let of = |says: &str| program(&body_in(&[&shown], &[], says));
    let one_by_one = "(when (= t 3) (send (Los) -> ruf)) (when (= t 4) (send (Auf 4) -> ruf)) (when (= t 5) (send (Halt) -> ruf))";
    let stays = of(one_by_one);
    for together in [
        "(when (= t 3) (do (send (Los) -> ruf) (send (Auf 4) -> ruf) (send (Halt) -> ruf)))",
        "(when (= t 3) (do (send (Los) -> ruf) (send (Auf 4) -> ruf))) (when (= t 4) (send (Halt) -> ruf))",
        "(when (= t 3) (do (send (Halt) -> ruf) (send (Auf 7) -> ruf) (send (Los) -> ruf))) (when (= t 4) (do (send (Los) -> ruf)
           (send (Halt) -> ruf) (send (Auf 4) -> ruf) (send (Halt) -> ruf)))",
    ] {
        assert_eq!(of(together), stays, "{together}");
    }
}

/// STATES-18, STATES-19: a state to which a `back-to` leads goes on with the time it had, as if there had been no pause.
#[test]
fn a_pause_takes_no_time() {
    let of = |pause: &str| {
        ticks(&format!(
            "(let [z (states (Hier) ((Dort) (back-to (Fern _) :when (not {pause})) (back-to (Hier) :when (not {pause}))) (_ (to (Dort) :when {pause}))
                 ((Hier) (to (Fern 1) :after 0.05)) ((Fern n) (to (Fern (+ n 1)) :after 0.03)))]
               [(match z ((Hier) -1) ((Dort) -2) ((Fern n) n)) (int (* 100000.0 (seconds (state-time z))))])"
        ))
    };
    let whole = of("false");
    let mut compared = 0;
    for from in 2..8 {
        // Where the pause takes the place of another change, that one comes a tick later.
        let state = |tick: &Tick| {
            format!("{:?}", tick.value)
                .split(',')
                .next()
                .map(String::from)
        };
        if state(&whole[from - 1]) != state(&whole[from - 2]) {
            continue;
        }
        for length in 1..5 {
            let paused = of(&format!("(and (>= t {from}) (< t {}))", from + length));
            assert_eq!(paused[..from - 1], whole[..from - 1], "{from} {length}");
            let behind = &paused[from - 1 + length..];
            assert_eq!(
                behind,
                &whole[from - 1..][..behind.len()],
                "{from} {length}"
            );
            compared += 1;
        }
    }
    assert!(compared > 8, "{compared}");
}

/// STATES-26: an `(entered?)` in the start, in an aim or behind `:when` reads the context around the `states`.
#[test]
fn a_question_for_the_context_reads_around_the_machine() {
    let machine = "(states (if E (Hier) (Dort)) ((Hier) (to (if E (Fern 1) (Fern 2)) :after 0.03) (to (Dort) :when E))
        (_ (to (Hier) :when (or E (= (mod t 5) 0)))))";
    for around in [
        "HERE",
        "(if (< (mod t 5) 3) HERE [0 0])",
        "(reset-when (= (mod t 6) 0) HERE)",
    ] {
        let there = around.replace("HERE", &shown(&machine.replace('E', "(entered?)")));
        let before = format!("(let [e (entered?)] {})", shown(&machine.replace('E', "e")));
        assert_eq!(
            ticks(&there),
            ticks(&around.replace("HERE", &before)),
            "{there}"
        );
    }
}

/// STATES-02, LET-11: the words of a `states` are names like others outside of it.
#[test]
fn a_binding_hides_a_word() {
    let ways = [
        "(let [NAME (fn [a b] (+ a b))] (NAME 1 2))",
        "(defop NAME [(a Int) (b Int)] -> Int (+ a b)) (NAME 1 2)",
        "(let [t 2 NAME t] (+ NAME 1))",
    ];
    for way in ways {
        let other = answer(&way.replace("NAME", "other"));
        for word in ["to", "back-to", "state-time"] {
            assert_eq!(answer(&way.replace("NAME", word)), other, "{way} {word}");
        }
    }
}

fn findings(text: &str) -> Vec<Finding> {
    match answer(text) {
        Outcome::Error { findings } => findings,
        other => panic!("{text}: {other:?}"),
    }
}

/// STATES-01, STATES-02, STATES-07, STATES-27: however else a `states` is written, it is wrong in the same way, and what
/// is wrong in it is found all the same (FIND-09).
#[test]
fn a_machine_is_written_in_one_way() {
    let first = findings(&format!("{TYPES}(states)"));
    let has = |all: &[Finding]| first.iter().all(|of| all.contains(of));
    for parts in [
        "(Hier)",
        "(Hier) ()",
        "(Hier) ((Hier))",
        "(Hier) (_ (Dort))",
        "(Hier) (_ (to (Dort)))",
        "(Hier) (_ (to :when true))",
        "(Hier) (_ (to (Dort) :when))",
        "(Hier) (_ (to (Dort) :when true :when true))",
        "(Hier) (_ (to (Dort) :on (Los) :after 1.0))",
        "(Hier) (_ (to (Dort) :on (Los)))",
        "(Hier) (_ (to (Dort) :while true))",
        "(Hier) (_ (to (Dort) (Hier) :when true))",
        "(Hier) (_ (go (Dort) :when true))",
        "(Hier) :events",
        "(Hier) (_ (to (Dort) :when true)) :events []",
    ] {
        assert!(
            has(&findings(&format!("{TYPES}(states {parts})"))),
            "{parts}"
        );
        let inside = findings(&format!("{TYPES}[(+ 1 true) (states {parts})]"));
        assert!(has(&inside), "{parts}");
        assert!(inside.iter().any(|of| !first.contains(of)), "{parts}");
    }
}

/// STATES-04: the start and an aim have one type, as the branches of an `if` do.
#[test]
fn an_aim_is_compared_with_the_start_as_a_branch() {
    const VALUES: [&str; 6] = [
        "(Hier)",
        "(Fern 1)",
        "(Fern 1.5)",
        "(Los)",
        "(Some 1)",
        "(Some 1.5)",
    ];
    let mut wrong = 0;
    for a in VALUES {
        for b in VALUES {
            let of = |form: String| {
                let mut all = match answer(&format!("{TYPES}{form}")) {
                    Outcome::Error { findings } | Outcome::Values { findings, .. } => findings,
                    other => panic!("{form}: {other:?}"),
                };
                all.retain(|of| of.code.starts_with("E-"));
                all
            };
            let branches = of(format!("(if true {a} {b})"));
            wrong += usize::from(!branches.is_empty());
            assert_eq!(
                of(format!("(states {a} (_ (to {b} :when true)))")),
                branches,
                "{a} {b}"
            );
        }
    }
    assert!(wrong > 8, "{wrong}");
}

/// STATES-23: each case to which nothing leads has a hint of its own, which a line `(to …)` takes away.
#[test]
fn a_way_to_a_case_takes_its_hint_away() {
    let hints = |lines: &str| match answer(&format!(
        "{TYPES}(states (Hier) (_ (to (Hier) :after 1.0) {lines}))"
    )) {
        Outcome::Values { findings, .. } => findings.len(),
        other => panic!("{lines}: {other:?}"),
    };
    let ways = ["(to (Dort) :after 2.0)", "(to (Fern 3) :when false)"];
    let without = hints("");
    assert_eq!(hints(ways[0]), hints(ways[1]));
    assert_eq!(hints(ways[0]) + 1, without);
    assert_eq!(hints(&ways.concat()) + 2, without);
    assert_eq!(hints("(back-to (Dort) :after 2.0)"), without);
}

/// STATES-11, STATES-17: machines inside one another, one behind the other or with many lines end no run. One that waits
/// for another changes in the same tick.
#[test]
fn machines_in_one_another_go_on() {
    let inside = |depth: usize| {
        (0..depth).fold(String::from("true"), |of, _| {
            format!("(is (states (Hier) ((Hier) (to (Dort) :when {of}))) Dort)")
        })
    };
    assert_eq!(ticks(&inside(400)), ticks(&inside(1)));
    let behind: String = (1..400)
        .map(|k| {
            format!(
                "s{k} (states (Hier) ((Hier) (to (Dort) :when (is s{} Dort)))) ",
                k - 1
            )
        })
        .collect();
    let first = "s0 (states (Hier) ((Hier) (to (Dort) :when true))) ";
    assert_eq!(
        ticks(&format!("(let [{first}{behind}] s399)")),
        ticks(&format!("(let [{first}] s0)")),
    );
    let lines: String = (0..400)
        .map(|k| format!("(to (Fern {}) :when (= n {k})) ", k + 1))
        .collect();
    assert_eq!(
        ticks(&format!("(states (Fern 0) ((Fern n) {lines}))")),
        ticks("(states (Fern 0) ((Fern n) (to (Fern (+ n 1)) :when true)))"),
    );
    let groups: String = (0..400)
        .map(|k| format!("((Fern n) (to (Fern {}) :when (= n {k}))) ", k + 1))
        .collect();
    assert_eq!(
        ticks(&format!("(states (Fern 0) {groups})")),
        ticks(&format!("(states (Fern 0) ((Fern n) {lines}))")),
    );
}

/// STATES-09, RESET-05, EVERY-15: the name of a group has its value from the state, as that of a `prev`. So a beat that
/// reads it reads state that a cue lets begin anew, and a cue that reads it reads nothing from outside of the beat: of the
/// two hints each is there for one of the two, a name of a group or one from outside.
#[test]
fn the_name_of_a_group_reads_the_state() {
    let machine = |when: &str| {
        format!(
            "(states (Hier) ((Hier) (to (Fern 1) :when true)) ((Fern n) (to (Hier) :when {when})))"
        )
    };
    let is_said = |code: &str, body: String| {
        let Outcome::Values { findings, .. } =
            answer(&format!("{TYPES}(let [t (+ (prev t 0) 1)] {body})"))
        else {
            panic!("{body} has values");
        };
        findings.iter().any(|of| of.code == code)
    };
    for (hint, around, inner) in [
        ("W-HINWEIS-13", "reset-when (= t 4)", "every-when"),
        ("W-HINWEIS-14", "every-when (= t 4)", "reset-when"),
    ] {
        let of = |condition: &str| {
            let machine = machine(&format!("({inner} {condition} (= t 9))"));
            is_said(hint, format!("({around} {machine})"))
        };
        assert_ne!(of("(= n 1)"), of("(= t 1)"), "{hint}");
        assert!(!of("true"), "{hint}");
    }
}

/// An island that never says anything.
const SILENT: &str = "(defisland still :tick 60 :out [(ruf (Events Ruf))] 0)\n";

/// Whether a value lacks, over the tick `t`.
const LACKING: [&str; 4] = ["(< t 4)", "(= (mod t 3) 1)", "(> t 5)", "true"];

/// STATES-31: a line whose time, condition or aim lacks its value does not count in that tick, alone and in each element of
/// a `for-each`.
#[test]
fn a_line_without_its_value_does_not_count() {
    for lacks in LACKING {
        for condition in CONDITIONS {
            let lines = [
                (
                    format!("(to (Dort) :when (if {lacks} (raise \"x\") {condition}))"),
                    format!("(to (Dort) :when (if {lacks} false {condition}))"),
                ),
                (
                    format!("(to (Dort) :after (if {lacks} (raise \"x\") 0.04) :when {condition})"),
                    format!("(to (Dort) :after 0.04 :when (if {lacks} false {condition}))"),
                ),
                (
                    format!("(to (if {lacks} (raise \"x\") (Dort)) :when {condition})"),
                    format!("(to (Dort) :when (if {lacks} false {condition}))"),
                ),
                (
                    format!("(to (Fern (if {lacks} _ t)) :when {condition})"),
                    format!("(to (Fern t) :when (if {lacks} false {condition}))"),
                ),
            ];
            for (without, never) in lines {
                let machine = |line: &str| {
                    let groups =
                        "((Dort) (to (Fern 1) :after 0.03)) ((Fern n) (to (Hier) :when (> t n)))";
                    shown(&format!(
                        "(states (Hier) ((Hier) {line} (to (Fern 9) :when (= t 9))) {groups})"
                    ))
                };
                let (without, never) = (machine(&without), machine(&never));
                assert_eq!(values(&without), values(&never), "{without}");
                let each =
                    |machine: &str| format!("(for-each [k (range 3)] (let [t (+ t k)] {machine}))");
                assert_eq!(values(&each(&without)), values(&each(&never)), "{without}");
            }
        }
    }
}

/// STATES-32: without the value behind `:events` none comes in that tick, and the lines without `:on` go on.
#[test]
fn without_its_events_none_comes() {
    let says = "(send (Los) -> ruf) (when (= (mod t 4) 0) (send (Auf t) -> ruf))";
    for lacks in LACKING {
        let machine = |events: &str| {
            let groups = "((Hier) (to (Dort) :on (Los)) (to (Fern 1) :when (= t 8)))
                ((Dort) (to (Fern n) :on (Auf n)) (to (Hier) :when (= t 6))) ((Fern n) (to (Hier) :on (Los)))";
            let body = shown(&format!("(states (Hier) :events {events} {groups})"));
            let text = format!("{SILENT}{}", body_in(&[&body], &[], says));
            program(&text)
                .into_iter()
                .map(|tick| tick.value)
                .collect::<Vec<_>>()
        };
        let none = machine(&format!("(if {lacks} (port still ruf) (port pult ruf))"));
        for instead in ["(raise \"x\")", "_"] {
            let lacking = machine(&format!("(if {lacks} {instead} (port pult ruf))"));
            assert_eq!(lacking, none, "{lacks} {instead}");
        }
    }
}

/// STATES-33: a `states` begins in the first tick in which its start has a value, and has none before. Later nobody needs
/// the start any more.
#[test]
fn it_begins_once_its_start_has_a_value() {
    let machine = |start: &str| {
        let groups = "((Hier) (to (Dort) :after 0.05)) ((Dort) (to (Hier) :after 0.02))";
        shown(&format!("(states {start} {groups})"))
    };
    let plain = values(&machine("(Hier)"));
    for begins in [1, 2, 5, TICKS] {
        let late = values(&machine(&format!(
            "(if (= t {begins}) (Hier) (raise \"x\"))"
        )));
        assert!(late[..begins - 1].iter().all(Option::is_none));
        assert_eq!(late[begins - 1..], plain[..=TICKS - begins]);
    }
}

/// STATES-23: a state without a way has its hint at its case, also where another enum in the same line has a case of that name.
#[test]
fn a_hint_stands_at_the_case_of_the_enum_of_the_states() {
    let main = "\n(let [t 1] (states (Hier) ((Hier) (to (Dort) :after 0.05)) ((Dort) (to (Hier) :after 0.02))))";
    let hints = |types: String| {
        let findings = match answer(&(types + main)) {
            Outcome::Error { findings } | Outcome::Values { findings, .. } => findings,
            other => panic!("{other:?}"),
        };
        findings
            .into_iter()
            .filter(|of| of.code == "W-HINWEIS-29")
            .collect::<Vec<Finding>>()
    };
    let types = TYPES.trim_end();
    let alone = hints(types.to_string());
    assert!(!alone.is_empty());
    for other in [
        "(defenum Rest (Fern))",
        "(defenum Rest (Qa) (Fern Bool))",
        "(defenum Fern (Qa))",
    ] {
        assert_eq!(hints(format!("{other} {types}")), alone, "{other}");
        assert_eq!(hints(format!("{types} {other}")), alone, "{other}");
    }
}
