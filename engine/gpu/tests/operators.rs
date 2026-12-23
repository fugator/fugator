//! The eight operators and the names of the library on the GPU against the same on the CPU
//! (ADR-0119 sentence 2): each computation goes to the GPU as a kernel over many lanes, and to the
//! engine as a program for each lane. What it gives is not stated here (AGENTS.md rule 30), only
//! that both give the same bits.
//!
//! Set aside, and counted, are the lanes that no rule judges:
//!
//! - those the engine stops at because a number leaves the finite ones (box `non-finite` of
//!   `20-expressions`);
//! - those in which a subnormal number occurs, also between two steps. WGSL lets a GPU take it as
//!   zero, and what that means at a comparison is open (NR-100; ADR-0119, "Folgen").
//!
//! Every GPU of this computer has to agree to the bit where no step rounds a `Float` (AN-03): over
//! `Int` and `Bool`, and at `<`, `=`, a change of the sign and most names of the library on the inputs
//! themselves. Where a step
//! rounds, also before a comparison, only a GPU made of software has to agree; of any other, the
//! test says how many lanes differ.

use fugator::{Op, Outcome, Program, Recording, Value, run};
use fugator_gpu::{Gpu, Kernel, Kind, Lanes, Step};

/// How many lanes hold numbers by chance, beside those at the edges.
const BY_CHANCE: usize = 6000;

/// The reason the engine names where a number is not finite.
const NON_FINITE: &str = "non-finite";

/// A computation over up to three inputs, as a kernel and as a program.
enum Tree {
    Input(usize),
    Call(&'static str, Vec<Tree>),
}

use Tree::{Call, Input};

impl Tree {
    /// This computation as steps of a kernel with these inputs.
    fn step(&self, kernel: &mut Kernel, inputs: &[Step]) -> Step {
        match self {
            Input(n) => inputs[*n],
            Call(head, arguments) => {
                let arguments: Vec<Step> =
                    arguments.iter().map(|a| a.step(kernel, inputs)).collect();
                kernel
                    .call(operator(head), &arguments)
                    .expect("the operator takes them")
            }
        }
    }

    /// This computation as a program, its inputs written as literals.
    fn text(&self, inputs: &[String]) -> String {
        match self {
            Input(n) => inputs[*n].clone(),
            Call(head, arguments) => {
                let arguments: Vec<String> = arguments.iter().map(|a| a.text(inputs)).collect();
                format!("({head} {})", arguments.join(" "))
            }
        }
    }

    /// The inputs it computes with.
    fn inputs(&self) -> Vec<usize> {
        match self {
            Input(n) => vec![*n],
            Call(_, arguments) => arguments.iter().flat_map(Tree::inputs).collect(),
        }
    }

    /// Whether a step of it rounds, over inputs of this type.
    fn rounds(&self, kind: Kind) -> bool {
        let Call(head, arguments) = self else {
            return false;
        };
        let rounds = match (*head, arguments.len()) {
            ("+" | "*" | "/", _) | ("-", 2..) => kind == Kind::Float,
            ("sqrt" | "float", _) => true,
            _ => false,
        };
        rounds || arguments.iter().any(|of| of.rounds(kind))
    }

    /// Every value computed on the way as a program of its own, the result first: that of each call
    /// in it, and of a call from the left over more than two arguments that of each step (LIB-04).
    fn texts(&self, inputs: &[String]) -> Vec<String> {
        let Call(head, arguments) = self else {
            return Vec::new();
        };
        let mut texts = vec![self.text(inputs)];
        let written: Vec<String> = arguments.iter().map(|a| a.text(inputs)).collect();
        if matches!(*head, "+" | "-" | "*" | "/") {
            let from_left = |n: usize| format!("({head} {})", written[..n].join(" "));
            texts.extend((2..written.len()).map(from_left));
        }
        texts.extend(arguments.iter().flat_map(|a| a.texts(inputs)));
        texts
    }
}

fn operator(head: &str) -> Op {
    Op::of(head).expect("an operator or a name of the library")
}

/// What the engine gives on the CPU; none where a number is not finite.
fn on_the_cpu(text: &str) -> Option<Value> {
    match run(&Program::new(text), &Recording::ticks(1)) {
        Outcome::Values { mut ticks, .. } => ticks.remove(0).value,
        Outcome::Stop { reason, .. } if reason == NON_FINITE => None,
        other => panic!("{text} has a value or stops at a number that is not finite: {other:?}"),
    }
}

fn is_subnormal(value: &Value) -> bool {
    matches!(value, Value::Float(x) if x.is_subnormal())
}

fn bits(value: &Value) -> u32 {
    match *value {
        Value::Int(x) => x.cast_unsigned(),
        Value::Float(x) => x.to_bits(),
        Value::Bool(x) => u32::from(x),
        ref other => panic!("{other:?} does not go to the GPU"),
    }
}

/// A value as a program writes it. The digits Rust gives a `Float` read back as the same number.
fn literal(value: &Value) -> String {
    match value {
        Value::Int(x) => x.to_string(),
        Value::Float(x) => {
            let digits = x.to_string();
            let point = if digits.contains('.') { "" } else { ".0" };
            digits + point
        }
        Value::Bool(x) => x.to_string(),
        other => panic!("{other:?} does not go to the GPU"),
    }
}

/// Numbers by chance, the same ones in every run.
struct Chance(u64);

impl Chance {
    fn word(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 16) as u32
    }
}

/// The values of three inputs of this type, for each lane: every three of the numbers at the edges,
/// then numbers by chance.
fn values(kind: Kind) -> Vec<[Value; 3]> {
    let mut chance = Chance(0x9e37_79b9_7f4a_7c15);
    let edges: Vec<Value> = match kind {
        Kind::Bool => vec![Value::Bool(false), Value::Bool(true)],
        Kind::Int => [
            i32::MIN,
            i32::MIN + 1,
            -46341,
            -7,
            -2,
            -1,
            0,
            1,
            2,
            7,
            65536,
            i32::MAX - 1,
            i32::MAX,
        ]
        .map(Value::Int)
        .to_vec(),
        Kind::Float => [
            0.0,
            -0.0,
            1.0,
            -1.0,
            0.1,
            0.3,
            0.5,
            5.0,
            16_777_217.0,
            1e-38,
            1e-45,
            f32::MIN_POSITIVE,
            f32::MAX,
            f32::MIN,
        ]
        .map(Value::Float)
        .to_vec(),
    };
    let mut lanes = Vec::new();
    for a in &edges {
        for b in &edges {
            for c in &edges {
                lanes.push([a.clone(), b.clone(), c.clone()]);
            }
        }
    }
    for n in 0..BY_CHANCE {
        lanes.push([0; 3].map(|_| match kind {
            Kind::Bool => Value::Bool(chance.word().is_multiple_of(2)),
            // Any number, and in every second lane a small one, so that a division leaves something.
            Kind::Int if n % 2 == 0 => Value::Int(chance.word().cast_signed()),
            Kind::Int => Value::Int(chance.word().cast_signed() >> 20),
            // Any finite bits, and in two lanes of three a number between -10 and 10.
            Kind::Float if n % 3 == 0 => loop {
                let x = f32::from_bits(chance.word());
                if x.is_finite() {
                    break Value::Float(x);
                }
            },
            Kind::Float => {
                let part = (chance.word() >> 8) as f32 / (1 << 24) as f32;
                Value::Float(part * 20.0 - 10.0)
            }
        }));
    }
    lanes
}

/// One input over all lanes, as it goes to the GPU.
fn lanes(kind: Kind, values: &[[Value; 3]], input: usize) -> Lanes {
    let column = values.iter().map(|lane| bits(&lane[input]));
    match kind {
        Kind::Int => Lanes::Int(column.map(u32::cast_signed).collect()),
        Kind::Float => Lanes::Float(column.map(f32::from_bits).collect()),
        Kind::Bool => Lanes::Bool(column.map(|x| x != 0).collect()),
    }
}

/// Every operator, and every name of the library that is one step, with every number of arguments
/// it treats differently, and some of them in one kernel, where a GPU could draw steps together.
fn computations(kind: Kind) -> Vec<Tree> {
    let [a, b, c] = [|| Input(0), || Input(1), || Input(2)];
    let mut all = vec![Call("=", vec![a(), b()])];
    if kind == Kind::Bool {
        all.push(Call("not", vec![a()]));
        all.push(Call(
            "=",
            vec![Call("not", vec![a()]), Call("=", vec![b(), c()])],
        ));
        for head in ["and", "or"] {
            all.push(Call(head, vec![a(), b()]));
            all.push(Call(head, vec![a(), b(), c()]));
        }
        return all;
    }
    for head in ["+", "-", "*", "/"] {
        all.push(Call(head, vec![a(), b()]));
        all.push(Call(head, vec![a(), b(), c()]));
    }
    all.push(Call("-", vec![a()]));
    all.push(Call("abs", vec![a()]));
    for head in ["<", ">", "<=", ">=", "min", "max"] {
        all.push(Call(head, vec![a(), b()]));
    }
    all.push(Call("clamp", vec![a(), b(), c()]));
    all.push(Call("+", vec![Call("*", vec![a(), b()]), c()]));
    all.push(Call("-", vec![c(), Call("*", vec![a(), b()])]));
    all.push(Call("*", vec![Call("/", vec![a(), b()]), b()]));
    all.push(Call(
        "not",
        vec![Call(
            "<",
            vec![Call("*", vec![a(), b()]), Call("+", vec![b(), c()])],
        )],
    ));
    // A compiler for shaders could take these for less work, such as the first one for `a`.
    for (outer, inner) in [("+", "-"), ("-", "+"), ("/", "*"), ("<", "*"), ("=", "/")] {
        all.push(Call(outer, vec![Call(inner, vec![a(), b()]), b()]));
    }
    all.push(Call("-", vec![Call("-", vec![a(), b()])]));
    all.push(Call("*", vec![a(), Call("/", vec![c(), b()])]));
    all.push(Call(
        "+",
        vec![Call("*", vec![a(), b()]), Call("*", vec![a(), c()])],
    ));
    all.push(Call(
        "+",
        vec![Call("/", vec![a(), b()]), Call("/", vec![c(), b()])],
    ));
    if kind == Kind::Float {
        for head in ["floor", "ceil", "round"] {
            all.push(Call(head, vec![a()]));
            all.push(Call("-", vec![a(), Call(head, vec![a()])]));
        }
        for head in ["int", "floor-int", "ceil-int", "round-int"] {
            all.push(Call(head, vec![a()]));
        }
        all.push(Call("sqrt", vec![Call("abs", vec![a()])]));
        let magnitude = || Call("abs", vec![a()]);
        all.push(Call("/", vec![b(), Call("sqrt", vec![magnitude()])]));
        all.push(Call("min", vec![Call("*", vec![a(), b()]), c()]));
    }
    if kind == Kind::Int {
        all.push(Call("float", vec![a()]));
        all.push(Call("int", vec![Call("float", vec![a()])]));
        all.push(Call("mod", vec![a(), b()]));
        all.push(Call("/", vec![a(), Call("mod", vec![b(), c()])]));
    }
    all
}

/// The GPUs of this computer. Without one nothing was compared, so the test fails.
fn gpus() -> Vec<Gpu> {
    let gpus: Vec<Gpu> = Gpu::all()
        .into_iter()
        .map(|gpu| gpu.expect("a GPU gives a device"))
        .collect();
    assert!(
        !gpus.is_empty(),
        "wgpu finds no GPU, so nothing was compared; under Linux, Mesa brings one made of software (README.md)"
    );
    gpus
}

fn compare(kind: Kind) {
    let mut gpus = gpus();
    let given = values(kind);
    let inputs: Vec<Lanes> = (0..3).map(|n| lanes(kind, &given, n)).collect();
    let literals: Vec<Vec<String>> = given
        .iter()
        .map(|lane| lane.iter().map(literal).collect())
        .collect();
    for tree in computations(kind) {
        let mut kernel = Kernel::new();
        let steps = [0; 3].map(|_| kernel.input(kind));
        tree.step(&mut kernel, &steps);
        let shown = tree.text(&["a", "b", "c"].map(String::from));
        let used = tree.inputs();
        let exact = !tree.rounds(kind);

        let (mut not_finite, mut subnormal, mut judged) = (0, 0, Vec::new());
        for (lane, (values, literals)) in given.iter().zip(&literals).enumerate() {
            let computed: Option<Vec<Value>> = tree
                .texts(literals)
                .iter()
                .map(|text| on_the_cpu(text))
                .collect();
            let mut given = used.iter().map(|&n| &values[n]);
            match computed {
                None => not_finite += 1,
                Some(all) if given.any(is_subnormal) || all.iter().any(is_subnormal) => {
                    subnormal += 1;
                }
                Some(all) => judged.push((lane, bits(&all[0]))),
            }
        }
        assert!(
            2 * judged.len() > given.len(),
            "{shown}: most lanes are compared"
        );

        for gpu in &mut gpus {
            let result = gpu.compute(&kernel, &inputs).expect("the GPU computes");
            let result = result.bits();
            assert_eq!(result.len(), given.len());
            let other: Vec<usize> = judged
                .iter()
                .filter(|&&(lane, bits)| result[lane] != bits)
                .map(|&(lane, _)| lane)
                .collect();
            println!(
                "{kind:?} {shown}: {} lanes compared, {} with other bits; set aside {subnormal} subnormal, {not_finite} not finite; {}",
                judged.len(),
                other.len(),
                gpu.name()
            );
            if let Some(&lane) = other.first()
                && (exact || gpu.is_software())
            {
                panic!(
                    "{} gives the bits {:08x} on {}, other than the CPU",
                    tree.text(&literals[lane]),
                    result[lane],
                    gpu.name()
                );
            }
        }
    }
}

/// GPU-16, AN-03: steps with `Int` do not differ, also at the ends of the range (NUM-03) and at a
/// divisor zero (NUM-15).
#[test]
fn int_is_the_same_on_the_gpu() {
    compare(Kind::Int);
}

/// GPU-16, NUM-11, NUM-17, NUM-18, LIB-14 to LIB-26.
#[test]
fn float_is_the_same_on_the_gpu() {
    compare(Kind::Float);
}

/// GPU-16, AN-03.
#[test]
fn bool_is_the_same_on_the_gpu() {
    compare(Kind::Bool);
}

/// A kernel takes a call that the checker of the engine passes, and no other. Where the engine stops
/// because no rule says how many findings a call has, or in which line, there is one.
#[test]
fn a_kernel_takes_what_the_checker_takes() {
    // A call with `mod` is an `Int` whatever stands beside it; a literal `1` is not (NUM-06).
    let samples = [
        (Kind::Int, "(mod 7 4)"),
        (Kind::Float, "0.5"),
        (Kind::Bool, "true"),
    ];
    let operators = ["+", "-", "*", "/", "mod", "<", "=", "not"];
    // `fract` and `mix` are several steps, which the part for the CPU writes down.
    let names = [
        "and",
        "or",
        ">",
        "<=",
        ">=",
        "min",
        "max",
        "clamp",
        "abs",
        "sqrt",
        "floor",
        "ceil",
        "round",
        "floor-int",
        "ceil-int",
        "round-int",
        "int",
        "float",
    ];
    for head in operators.into_iter().chain(names) {
        for count in 0..=3 {
            for choice in 0..samples.len().pow(count) {
                let chosen: Vec<_> = (0..count)
                    .map(|k| samples[choice / samples.len().pow(k) % samples.len()])
                    .collect();
                let mut kernel = Kernel::new();
                let steps: Vec<Step> = chosen.iter().map(|&(kind, _)| kernel.input(kind)).collect();
                let taken = kernel.call(operator(head), &steps).is_some();
                let texts: Vec<&str> = chosen.iter().map(|&(_, text)| text).collect();
                let text = format!("({})", [&[head], &texts[..]].concat().join(" "));
                let outcome = run(&Program::new(&text), &Recording::ticks(1));
                let passed = matches!(outcome, Outcome::Values { .. });
                assert_eq!(taken, passed, "{text}: {outcome:?}");
            }
        }
    }
}

/// Every lane comes back, whether or not the lanes fill the workgroups.
#[test]
fn every_lane_comes_back() {
    for mut gpu in gpus() {
        for count in [0, 1, 255, 256, 257, 70_000] {
            let mut kernel = Kernel::new();
            kernel.input(Kind::Int);
            let given = Lanes::Int((0..count).collect());
            let back = gpu
                .compute(&kernel, std::slice::from_ref(&given))
                .expect("the GPU computes");
            assert_eq!((back.kind(), back.bits()), (Kind::Int, given.bits()));
        }
    }
}

/// More lanes than one pass takes are refused, or all of them are computed.
#[test]
fn no_lane_is_cut_off() {
    for mut gpu in gpus() {
        let mut kernel = Kernel::new();
        kernel.input(Kind::Bool);
        // One lane more than a device has to take in one pass; it may take more.
        let given = Lanes::Bool(vec![true; 256 * 65_535 + 1]);
        match gpu.compute(&kernel, std::slice::from_ref(&given)) {
            Err(error) => assert_eq!(error, fugator_gpu::Error::TooLarge),
            Ok(back) => assert!(back.bits() == given.bits(), "every lane is computed"),
        }
    }
}

/// ADR-0117 sentence 3: the engine without this folder needs no crate from outside.
#[test]
fn the_cpu_needs_no_crate_from_outside() {
    let lock = include_str!("../../Cargo.lock");
    let outside: Vec<&str> = lock.lines().filter(|l| l.starts_with("source")).collect();
    assert_eq!(outside, [""; 0]);
}
