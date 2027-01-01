//! Where a limit of the engine stops a program (ADR-0053 sentence 5): a value of any kind counts,
//! and a program below the limit goes on. What a program gives is not stated here (AGENTS.md rule
//! 30); the comparison with the model judges that.

use fugator::{Outcome, Program, Recording, Size, run};

const ELEMENTS: &str = "more elements than the engine counts";
const VALUES: &str = "larger values than the engine counts";

/// The reason to stop within so many ticks, or nothing if the program goes on for that long.
fn stop(text: &str, ticks: usize) -> Option<String> {
    let program = Program {
        size: Size::Of(2, 1),
        ..Program::new(text)
    };
    match run(&program, &Recording::ticks(ticks)) {
        Outcome::Stop { reason, .. } => Some(reason),
        Outcome::Values { .. } => None,
        Outcome::Error { findings } => panic!("{text}: {findings:?}"),
    }
}

/// Records, enums and collections that hold the one before twice, so many of them in one another.
/// `made` writes the value of a level from that of the level below.
fn doubled(levels: usize, types: fn(usize) -> String, made: fn(usize) -> String) -> String {
    let types: String = (1..=levels).map(types).collect();
    let bindings: String = (1..=levels).map(made).collect();
    format!("(defrecord D0 (n Int)) {types}\n(let [d0 (D0 :n 1) {bindings}] d{levels})")
}

/// What holds a value twice is twice as large, whatever holds it.
#[test]
fn a_value_that_doubles_reaches_a_limit() {
    type Level = fn(usize) -> String;
    let ways: [(Level, Level); 3] = [
        (
            |n| format!("(defrecord D{n} (a D{0}) (b D{0})) ", n - 1),
            |n| format!("d{n} (D{n} :a d{0} :b d{0}) ", n - 1),
        ),
        (
            |n| format!("(defenum D{n} (N{n}) (C{n} D{0} D{0})) ", n - 1),
            |n| format!("d{n} (C{n} d{0} d{0}) ", n - 1),
        ),
        (
            |n| format!("(defrecord D{n} (a (List D{0})) (b (List D{0}))) ", n - 1),
            |n| format!("d{n} (D{n} :a [d{0}] :b [d{0}]) ", n - 1),
        ),
    ];
    for (types, made) in ways {
        let small = doubled(8, types, made);
        assert_eq!(stop(&small, 1), None, "{small}");
        let large = doubled(24, types, made);
        assert_eq!(stop(&large, 1).as_deref(), Some(VALUES), "{large}");
    }
}

/// `with` makes a whole record, so that a tick can make too many parts though no value is too large.
#[test]
fn a_tick_that_makes_many_parts_reaches_a_limit() {
    let fields: String = (0..200).map(|n| format!("(f{n} Int) ")).collect();
    let values: String = (0..200).map(|n| format!(":f{n} 1 ")).collect();
    // With a list in it no kernel computes the loop, whose steps would share the parts.
    for (times, reason) in [(10, None), (30_000, Some(VALUES))] {
        let text = format!(
            "(defrecord R (all (List Int)) {fields})
             (iterate (R :all [1] {values}) {times} (fn [r i] (with r :f0 i)))"
        );
        assert_eq!(stop(&text, 1).as_deref(), reason, "{text}");
    }
}

/// A loop that no computer comes to the end of reaches a limit where one runs for each texel of a raster, too: at once where
/// it says how many rounds it makes, and else after some.
#[test]
fn a_loop_without_an_end_reaches_a_limit() {
    let step = "(fn [a i] (+ (* a 0.5) 1.0))";
    let never = "(fn [a] (< a 0.0))";
    for of in [
        format!("(iterate 0.0 1000000000 {step})"),
        format!("(fold 0.0 (range 1000000000) {step})"),
        format!("(iterate-until 0.0 {step} {never} :max 1000000000)"),
    ] {
        let text = format!("(generate (vox 256 256 1) (fn [p] {of}))");
        let reason = "more elements than the engine counts";
        assert_eq!(stop(&text, 1).as_deref(), Some(reason), "{text}");
    }
}

/// So many comparisons of two values that have many parts.
fn compared(times: usize) -> String {
    let text = doubled(
        12,
        |n| format!("(defenum D{n} (N{n}) (C{n} D{0} D{0})) ", n - 1),
        |n| format!("d{n} (C{n} d{0} d{0}) ", n - 1),
    );
    let text = text.replace("(defrecord D0 (n Int))", "(defenum D0 (C0 Int))");
    let text = text.replace("(D0 :n 1)", "(C0 1)");
    let compared = format!("(iterate true {times} (fn [b i] (= d12 d12)))");
    text.replace("] d12)", &format!("] {compared})"))
}

/// `=` goes over all that lies in two values.
#[test]
fn a_tick_that_compares_many_parts_reaches_a_limit() {
    for (times, reason) in [(10, None), (200, None), (3000, Some(VALUES))] {
        let text = compared(times);
        assert_eq!(stop(&text, 1).as_deref(), reason, "{text}");
    }
}

/// STATE-06, STATE-27, STATE-28: lists that share their elements show far more than the engine holds. What compares
/// them with those of the tick before does it once for each element; else each of these would reach the limit.
#[test]
fn what_lists_share_is_compared_once() {
    let definitions = "(defrecord R (xs (List (List Int)))) (instance Lerp R (lerp [a b w] b))
      (defrecord V (xs (List (Volume Float)))) (instance Lerp V (lerp [a b w] b))";
    let list = "(for-each [j (range 60000)] j)";
    let pool = "(pool Int :capacity 40000 :domain :cpu :init (fn [i] i))";
    let raster = "(generate (vox 100 20 20) (fn [p] p.uvw.x))";
    for (of, each, body) in [
        (list, "c", "(changed? xs)"),
        (list, "(take c (- 60000 j))", "(changed? xs)"),
        (list, "c", "(count (debounce xs 0.01))"),
        (list, "c", "(changed? {1 (pair xs (Some xs))})"),
        (list, "c", "(let [r (smooth (R :xs xs) 0.1)] (count r.xs))"),
        (pool, "c", "(changed? xs)"),
        (
            raster,
            "c",
            "(let [v (smooth (V :xs xs) 0.1)] (count v.xs))",
        ),
    ] {
        let shared = format!("[c {of} xs (for-each [j (range 40000)] {each})]");
        let text = format!("{definitions} (let {shared} {body})");
        assert_eq!(stop(&text, 3), None, "{text}");
    }
}

/// Lists that lie elsewhere among their elements in each tick are compared one by one, and that has a limit.
#[test]
fn a_tick_that_compares_lists_that_moved_reaches_a_limit() {
    for (count, reason) in [
        (100, None),
        (60_000, Some("more steps than the engine counts")),
    ] {
        let text = format!(
            "(let [n (+ (prev n 0) 1) ls (for-each [j (range {count})] \"abcdefgh\")]
               (changed? (for-each [j (range {count})] (if (= n 1) (take ls j) (take-last ls j)))))"
        );
        assert_eq!(stop(&text, 1), None, "{text}");
        assert_eq!(stop(&text, 2).as_deref(), reason, "{text}");
    }
}

/// A number and a vector have few parts: what computes with them does not count toward that limit, so that a long
/// loop goes on. Here comparisons bring the tick close to it.
#[test]
fn what_mixes_vectors_does_not_count() {
    let mixed = (0..14).fold(String::from("c"), |of, _| format!("(mix {of} c 0.5)"));
    let mixes = format!("(fold 0.0 (range 2000) (fn [r i] (let [d {mixed}] (max r d.r))))");
    let text = compared(200);
    let compared = "(iterate true 200 (fn [b i] (= d12 d12)))";
    // In so many lanes the loop is no kernel.
    let mixes = format!("(count (for-each [lane (range 40)] {mixes}))");
    let both = format!("(let [c (rgb 0.1 0.2 0.3)] [{compared} (< 0 {mixes})])");
    let both = text.replace(compared, &both);
    assert_eq!(stop(&both, 1), None, "{both}");
}

/// A type can have far more parts than any value the engine computes. It stops at the value, and what mixes two of
/// them (IFACE-28) looks at each type in it once.
#[test]
fn what_mixes_a_value_that_doubles_reaches_a_limit() {
    let doubled = |levels, mixed: &str| {
        let text = doubled(
            levels,
            |n| {
                format!(
                    "(defrecord D{n} (a D{0}) (b D{0})) (derive Lerp D{n}) ",
                    n - 1
                )
            },
            |n| format!("d{n} (D{n} :a d{0} :b d{0}) ", n - 1),
        );
        let name = format!("d{levels}");
        let text = text.replace(
            &format!("] {name})"),
            &format!("] {})", mixed.replace("VALUE", &name)),
        );
        format!(
            "(defenum Look (Hell) (Matt)) (instance Lerp Int (lerp [a b w] a)) (derive Lerp D0)\n{text}"
        )
    };
    for mixed in [
        "(lerp VALUE VALUE 0.5)",
        "(mix VALUE VALUE 0.5)",
        "(smooth VALUE 1.0)",
        "(xfade (Hell) :time 1.0 ((Hell) VALUE) ((Matt) VALUE))",
    ] {
        let small = doubled(6, mixed);
        assert_eq!(stop(&small, 2), None, "{small}");
        let large = doubled(40, mixed);
        assert_eq!(stop(&large, 2).as_deref(), Some(VALUES), "{large}");
    }
}

/// A type can hold itself in a collection (TYPE-11), so a value can lie deeper with every tick.
#[test]
fn a_value_that_deepens_reaches_a_limit() {
    for text in [
        "(defrecord T (of (List T)))\n(let [t (T :of [(prev t (T :of []))])] t)",
        "(defenum T (N) (C (List T)))\n(let [t (C [(prev t (N))])] t)",
    ] {
        assert_eq!(stop(text, 100), None, "{text}");
        assert_eq!(stop(text, 700).as_deref(), Some(VALUES), "{text}");
    }
}

/// So can one that comes back through a port, as what an island hears lies in what it sends (PORT-17), also where `main`
/// compares it.
#[test]
fn what_deepens_in_events_reaches_a_limit() {
    let types = "(defenum T (A (Events (List T))) (B (List T)) (C Int))";
    let ports = ":out [(n (Events (List T))) (m T :init (C 1))]";
    let heard = "[(A (port i n))]";
    let many = "(fold [(A (port i n))] (range 40) (fn [a q] [(B a)]))";
    for (sent, ticks) in [(heard, [100, 700]), (many, [5, 40])] {
        for read in [
            "(count (port i n))",
            "(port i n)",
            "(port i m)",
            "(changed? (port i m))",
        ] {
            let text = format!(
                "{types}\n(defisland i :tick 60 {ports}\n  \
                 (let [n (send {sent} -> n)] (send (A (port i n)) -> m)))\n{read}"
            );
            assert_eq!(stop(&text, ticks[0]), None, "{text}");
            assert_eq!(stop(&text, ticks[1]).as_deref(), Some(VALUES), "{text}");
        }
    }
}

/// Lanes share what a value holds, but in the value of `main` it is written out for each.
#[test]
fn what_lanes_share_counts_for_each_in_the_value() {
    let text = format!("\"{}\"", "a".repeat(1000));
    let raster = "(generate (rel 1.0) (fn [p] p.px.x))";
    for (types, value) in [
        ("", "(range 1000)"),
        ("", "(pool Int :capacity 1000 :domain :cpu)"),
        (
            "",
            "(append (pool Int :capacity 1000 :domain :cpu) (range 1000))",
        ),
        ("", &text),
        ("", "[(range 500) (range 500)]"),
        ("(defrecord R (xs (List Int)))", "(R :xs (range 1000))"),
        ("(defenum E (A (List Int)) (B))", "(A (range 1000))"),
        ("", raster),
    ] {
        let many =
            |lanes: usize| format!("{types}\n(let [v {value}] (for-each [x (range {lanes})] v))");
        for (lanes, reason) in [(2, None), (40_000, Some(ELEMENTS))] {
            let text = many(lanes);
            let program = Program {
                text: &text,
                size: fugator::Size::Of(40, 25),
            };
            let reached = match run(&program, &Recording::ticks(1)) {
                Outcome::Stop { reason, .. } => Some(reason),
                Outcome::Values { .. } => None,
                Outcome::Error { findings } => panic!("{text}: {findings:?}"),
            };
            assert_eq!(reached.as_deref(), reason, "{text}");
        }
    }
}

/// What an island sends and what a `Save` writes counts only as long as some island can still read it:
/// a run goes on for any time, but one with an island that has no tick for long does not.
#[test]
fn what_no_tick_reads_again_does_not_count() {
    const KEPT: &str = "more messages than the engine keeps";
    let sends =
        "(defisland a :tick 60 :out [(e (Events Int))] (for-each [i (range 20000)] (send i -> e)))";
    let saves = "(Stored x :type Int :else 0)
        (defisland a :tick 60 (for-each [i (range 20000)] (Save x i)))";
    for (writes, reads) in [(sends, "(count (port a e))"), (saves, "(stored x)")] {
        assert_eq!(stop(&format!("{writes}\n{reads}"), 60), None, "{writes}");
        let slow = format!("{writes}\n(defisland b :tick 1 1)\n{reads}");
        assert_eq!(stop(&slow, 3), None, "{slow}");
        assert_eq!(stop(&slow, 60).as_deref(), Some(KEPT), "{slow}");
    }
}

/// What an island sends and what a `Save` writes counts with all that lies in it, whatever holds it.
#[test]
fn what_lies_in_a_message_counts() {
    let long = "(let [s (iterate \"abcdefgh\" 17 (fn [s i] (str s s)))] SEND)";
    for (of, value) in [
        ("String", "s"),
        ("(List String)", "[s]"),
        ("(Pair Int String)", "(pair 1 s)"),
        ("(Map String Int)", "{s 1}"),
        ("(Map Int (Pair Int String))", "{1 (pair 1 s)}"),
    ] {
        let send = long.replace("SEND", &format!("(send {value} -> e)"));
        let sends = format!("(defisland a :tick 60 :out [(e (Events {of}))] {send})");
        let save = long.replace(
            "SEND",
            &format!("(for-each [i (range 1)] (Save x {value}))"),
        );
        let empty = match of {
            "String" => "\"\"".to_string(),
            _ if of.starts_with("(List") => "(list String)".to_string(),
            _ if of.starts_with("(Pair") => "(pair 1 \"\")".to_string(),
            _ => "{}".to_string(),
        };
        let saves = format!("(Stored x :type {of} :else {empty}) (defisland a :tick 60 {save})");
        for (writes, reads) in [
            (&sends, "(count (port a e))"),
            (&saves, "(count [(stored x)])"),
        ] {
            let slow = format!("{writes}\n(defisland b :tick 1 1)\n{reads}");
            let kept = "more messages than the engine keeps";
            assert_eq!(stop(&slow, 1), None, "{slow}");
            assert_eq!(stop(&slow, 8).as_deref(), Some(kept), "{slow}");
        }
    }
}

/// TYPE-20, TYPE-22: what is wrong beside the uses of a name, or at one of them, is wrong however many uses there are. The
/// time that the check takes for each of them does not grow with their number; each one that is wrong takes the time for
/// all of them once more.
#[test]
fn a_name_may_have_many_uses() {
    let findings = |bindings: &str, first: &str, one: &str, uses: usize| {
        let text = format!("(let [{bindings}]\n(+ {first}{}))", one.repeat(uses));
        match run(&Program::new(&text), &Recording::ticks(1)) {
            Outcome::Error { findings } => findings,
            other => panic!("{text}: {other:?}"),
        }
    };
    let wrong = "(or-else (Some 1) true)";
    for (bindings, first, one) in [
        ("xs []", "", " (sum xs)"),
        (&format!("f (fn [x] (+ x 1)) y {wrong}"), "", " (f 1)"),
        ("f (fn [x] (+ x 1))", wrong, " (f 1)"),
        ("f (fn [x] (+ x 1))", "(f 1) (f true)", " (f 1)"),
        (&format!("y {wrong} xs []"), "", " (sum xs)"),
    ] {
        let few = findings(bindings, first, one, 3);
        assert_eq!(findings(bindings, first, one, 4_000), few, "{bindings}");
    }
}

/// RASTER-24: whether two rasters have one size the engine asks of the text, through names, arguments and calls. Where they lie
/// too deep one behind the other it stops; a long way neither ends the engine nor fills the memory.
#[test]
fn a_size_behind_a_long_way_reaches_a_limit() {
    const DEEP: &str = "more calls than the hints follow";
    let picture = "(generate (rel 1.0) (fn [p] p.uv.x))";
    let names = |count: usize| {
        let names = (1..count).map(|n| format!(" a{n} (if true a{0} a{0})", n - 1));
        let names: String = names.collect();
        format!("(let [a0 {picture}{names}] (+ a{} a0))", count - 1)
    };
    let calls = |count: usize| {
        let of = |n: usize, body: &str| {
            format!(
                "(defop o{n} [(a (Texture Float)) (b (Texture Float))] -> (Texture Float) {body})\n"
            )
        };
        let through: String = (1..count)
            .map(|n| of(n, &format!("(o{} a b)", n - 1)))
            .collect();
        let first = of(0, "(+ a b)");
        format!("{first}{through}(o{} {picture} {picture})", count - 1)
    };
    let check = || {
        for [near, far] in [[names(50), names(5_000)], [calls(50), calls(5_000)]] {
            assert_eq!(stop(&near, 1), None);
            assert_eq!(stop(&far, 1).as_deref(), Some(DEEP));
        }
    };
    // Without optimization what is asked takes five times the room of a release, and a thread of a test has little.
    std::thread::scope(|scope| {
        let large = std::thread::Builder::new().stack_size(1 << 24);
        large.spawn_scoped(scope, check).expect("a thread");
    });
}

/// TYPE-11, GPU-79: no type contains itself, also not through the texels of a raster that a body on the GPU makes. Functions
/// that take themselves and each other never end the engine, whatever it says of them.
#[test]
fn functions_that_take_themselves_do_not_end_the_engine() {
    let of_a = [
        "a",
        "(a a)",
        "(generate (rel 1.0) a)",
        "(generate (rel 1.0) (fn [p] (a p)))",
    ];
    let of_b = ["(b x)", "(b (b x))", "(x (b x))", "(fn [c] (b (b x)))"];
    let last = ["(x w)", "(ap x w)", "(w x)", "(ap w (ap x w))"];
    let ap = "(defop ap [(f (Fn [t] u)) (x t)] -> u (f x))";
    for a in of_a {
        for x in [
            a.to_string(),
            format!("(or-else {a} 1)"),
            format!("(fn [b] (ap {a} b))"),
        ] {
            for w in of_b {
                for use_of_both in last {
                    let text = format!("{ap}\n(let [x (fn [a] {x}) w (fn [b] {w})] {use_of_both})");
                    let program = Program {
                        size: Size::Of(2, 1),
                        ..Program::new(&text)
                    };
                    let said = || format!("{:?}", run(&program, &Recording::ticks(1)));
                    assert_eq!(said(), said(), "{text}");
                }
            }
        }
    }
}

/// Functions with a name whose pictures read fields of what they get, such as `p.uv.x`: how much the checker does for one does
/// not hang on how many others the program has, so that a show can have many of them.
#[test]
fn many_functions_that_read_fields_reach_no_limit() {
    let each = |of: fn(usize) -> String, many| (0..many).map(of).collect::<String>();
    let reads = each(|k| format!(" (* p.uv.x {k}.0)"), 30);
    let named: String = (0..150)
        .map(|k| format!("pic{k} (fn [p] (+ {k}.0{reads}))\n"))
        .collect();
    let shown = each(
        |k| format!(" (mean (generate (pixels 2 2) pic{k}) :else 0.0)"),
        150,
    );
    assert_eq!(stop(&format!("(let [{named}] (+{shown}))"), 1), None);
}
