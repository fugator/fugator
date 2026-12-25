//! Relations between a pool on the GPU and the same one on the CPU (AGENTS.md rule 30). What the
//! programs give is not stated here; the comparison with the model judges that.

#[path = "shared/pools.rs"]
mod pools;

use fugator::{Outcome, Program, Recording, Value, run};

/// The values of the ticks; a panic where there are none.
fn values(text: &str) -> Vec<Value> {
    values_or_a_stop(text).unwrap_or_else(|| panic!("{text}\nit stops"))
}

/// The values of the ticks; None where the engine stops at a swap of what a cell holds on the GPU (#703).
fn values_or_a_stop(text: &str) -> Option<Vec<Value>> {
    match run(&Program::new(text), &Recording::of_block(text, 7)) {
        Outcome::Values { ticks, .. } => {
            let value = |t: fugator::Tick| t.value.expect("main has an expression");
            Some(ticks.into_iter().map(value).collect())
        }
        Outcome::Stop { reason, .. } if reason == "gpu-state" => None,
        outcome => panic!("{text}\nno values: {outcome:?}"),
    }
}

/// By what is shown, so that 0.0 and -0.0 are two.
fn shown(values: &[Value]) -> String {
    format!("{values:?}")
}

/// The same value on the CPU: a pool on the other side, and a value of no dimension on the GPU
/// (RASTER-33) as the one that it holds.
fn on_the_cpu(value: Value) -> Value {
    match value {
        Value::Pool { places, .. } => Value::Pool {
            places,
            on_the_gpu: false,
        },
        Value::Raster { size, texels } if size.is_empty() => texels.value(0),
        other => other,
    }
}

/// GPU-03: a pool that says no side lies on the GPU.
#[test]
fn a_pool_lies_on_the_gpu_by_itself() {
    let named = pools::programs(":domain :gpu");
    for (text, named) in pools::programs("").zip(named) {
        assert_eq!(shown(&values(&text)), shown(&values(&named)), "{text}");
    }
}

/// GPU-04, GPU-61, GPU-62: what a pool holds, at which places, and what goes over it do not hang on
/// the side on which it lies; at a swap that asks for state on the GPU the engine stops (SWAP-58).
#[test]
fn a_pool_holds_the_same_on_both_sides() {
    let mut pooled = 0;
    let of = |side| {
        let all = pools::programs(side).chain(pools::swapped(side));
        all.chain(pools::heard(side))
    };
    for (text, there) in of("").zip(of(":domain :cpu")) {
        let Some(here) = values_or_a_stop(&text) else {
            assert!(text.contains(";; === swap"), "{text}");
            continue;
        };
        for value in &here {
            match value {
                Value::Pool { on_the_gpu, .. } => {
                    assert!(on_the_gpu, "{text}");
                    pooled += 1;
                }
                Value::Raster { size, .. } => assert!(size.is_empty(), "{text}"),
                other => panic!("{text}\nnot on the GPU: {other:?}"),
            }
        }
        let here: Vec<Value> = here.into_iter().map(on_the_cpu).collect();
        assert_eq!(shown(&here), shown(&values(&there)), "{text}");
    }
    assert!(pooled > 0, "some programs give a pool");
}

/// GPU-79, LET-01: a `fn` that computes in a GPU body gives what its body gives where it is called, also where it reads
/// its parameter more than once.
#[test]
fn a_function_in_a_gpu_body_gives_what_its_body_gives() {
    let pools = [
        (
            "Float",
            "0.25 0.75",
            ["(+ x x)", "(- (* x 3.0) x)", "(if (< x 0.5) x 1.0)"],
        ),
        (
            "Vec2",
            "(vec2 1.0 2.0) (vec2 0.5 0.25)",
            [
                "(+ x.x x.y)",
                "(- x.x (* x.y 2.0))",
                "(let [y x] (* y.x y.y))",
            ],
        ),
    ];
    for (of, elements, bodies) in pools {
        for body in bodies {
            let around = |of_each: &str| {
                let pool = format!("(append (pool {of} :capacity 4 :domain :gpu) [{elements}])");
                let each = format!("(for-each [x {pool}] {of_each})");
                [format!("(sum {each})"), each]
            };
            let written = around(body);
            let named = around(&format!("(let [f (fn [x] {body})] (f x))"));
            let within = around(&format!(
                "(let [f (let [g (fn [x] {body})] (fn [x] (g x)))] (f x))"
            ));
            for (k, text) in named.iter().chain(&within).enumerate() {
                assert_eq!(
                    shown(&values(text)),
                    shown(&values(&written[k % 2])),
                    "{text}"
                );
            }
        }
    }
}

/// GPU-51, GPU-55: `readback` brings the value of an aggregate back, each time one tick later.
#[test]
fn a_readback_of_an_aggregate_is_its_last_value() {
    let binding = "(let [t (+ (prev t 0) 1) ps (append (prev ps (pool Int :capacity 5)) [t])
      s (sum ps)]";
    let read = values(&format!("{binding} (readback s 0))"));
    let sums: Vec<Value> = values(&format!("{binding} s)"));
    let sums: Vec<Value> = sums.into_iter().map(on_the_cpu).collect();
    assert_eq!(shown(&read[1..]), shown(&sums[..sums.len() - 1]));
}

/// ZS-10: the same program gives the same bits again.
#[test]
fn twice_the_same() {
    for text in pools::programs("").chain(pools::in_a_raster()) {
        assert_eq!(shown(&values(&text)), shown(&values(&text)), "{text}");
    }
}

/// PORT-04, ADR-0053 sentence 5: a trigger, a control and a pool of the CPU that nothing reads change nothing
/// at what is counted, on whichever side it lies, nor at what a `readback` brings back.
#[test]
fn what_nothing_reads_changes_no_count() {
    let pool = "(append (prev ps (pool Int :capacity 4 SIDE)) [1])";
    let of = |last: &str, more: &str| {
        let raster = "(generate (vox 2 1 1) (fn [p] 1))";
        let pool = pool.replace("SIDE", ":domain :gpu");
        format!("(let [ps {pool} xs [1 2 3] r {raster} {more}]\n  {last})")
    };
    let unread = "own (append (prev own (pool Int :capacity 3 :domain :cpu)) [7 8])";
    for last in [
        "(count xs)",
        "(count r)",
        "(count ps)",
        "(readback (count ps) 0)",
        "(readback (sum ps) 0 :delay 2)",
        "(+ (readback (count r) 0) (count xs))",
    ] {
        let alone = shown(&values(&of(last, "")));
        for before in ["", "(Trigger taste)\n", "(Control c :default 1)\n"] {
            for more in ["", unread] {
                let text = format!("{before}{}", of(last, more));
                assert_eq!(shown(&values(&text)), alone, "{text}");
            }
        }
    }
}
