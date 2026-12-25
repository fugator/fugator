//! The functions whose exact result the CPU rounds (NUM-20), and the noise, on the GPU: how far they are from
//! the CPU, and whether the GPU gives the bits it has to. No number stands here as what one of them gives
//! (AGENTS.md rule 30).

#[path = "shared/gpus.rs"]
mod gpus;

use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI, TAU};

use fugator::kernel::{Device, Given, Kernel, Outside, Raster, Refusal, Scalar, Slice, Traced};
use fugator::{Outcome, Program, Recording, Size, Texels, run_on};
use fugator_gpu::{Gpu, near};
use gpus::gpus;

/// By how many `Float` what the GPU has to give can miss what the CPU gives, where neither is subnormal.
const MISSES: [(&str, u32); 10] = [
    ("sin", 2),
    ("cos", 2),
    ("tan", 4),
    ("asin", 2),
    ("acos", 1),
    ("atan", 2),
    ("atan2", 3),
    ("exp", 1),
    ("log", 1),
    // The error of the logarithm counts as often as the exponent says.
    ("pow", 8),
];

/// How many numbers go through a function at once.
const SIDES: [u32; 3] = [1024, 512, 1];
const NUMBERS: usize = 1024 * 512;

/// A kernel over rasters, with the values that are the same in all texels.
struct Call {
    kernel: Kernel,
    values: Vec<Scalar>,
}

/// A device that keeps the last one.
#[derive(Default)]
struct Last(Option<Call>);

impl Device for Last {
    fn texels(
        &mut self,
        kernel: &Kernel,
        sides: &[u32],
        outside: Outside<'_>,
    ) -> Result<Given, Refusal> {
        if !outside.rasters.is_empty() {
            self.0 = Some(Call {
                kernel: kernel.clone(),
                values: outside.values.to_vec(),
            });
        }
        let all = sides.iter().map(|&side| side as usize).product();
        Ok(kernel.trace(sides, outside, 0..all).given)
    }
}

impl Call {
    /// That of a call over the rasters `a`, `b` and `c`.
    fn of(call: &str) -> Call {
        let text = format!(
            "(let [a (generate (vox 2 2 1) (fn [p] p.uvw.x))
                   b (generate (vox 2 2 1) (fn [p] p.uvw.y))
                   c (generate (vox 2 2 1) (fn [p] p.uvw.z))]
               {call})"
        );
        let program = Program {
            text: &text,
            size: Size::Without,
        };
        let mut last = Last::default();
        let outcome = run_on(&program, &Recording::ticks(1), &mut last);
        let has_values = matches!(outcome, Outcome::Values { .. });
        assert!(has_values, "{call}: {outcome:?}");
        last.0.expect("a call over rasters is a kernel")
    }

    fn of_function(name: &str) -> Call {
        match name {
            "atan2" | "pow" => Call::of(&format!("({name} a b)")),
            _ => Call::of(&format!("({name} a)")),
        }
    }

    /// Computes something with these numbers as the rasters.
    fn over<R>(&self, numbers: &[Vec<f32>], compute: impl FnOnce(&Kernel, Outside<'_>) -> R) -> R {
        let rasters = numbers.iter().map(|numbers| Raster {
            sides: &SIDES,
            texels: Slice::Float(numbers),
        });
        let outside = Outside {
            values: &self.values,
            rasters: &rasters.collect::<Vec<_>>(),
        };
        compute(&self.kernel, outside)
    }

    /// What the CPU gives.
    fn exact(&self, numbers: &[Vec<f32>]) -> Traced {
        self.over(numbers, |kernel, outside| {
            kernel.trace(&SIDES, outside, 0..NUMBERS)
        })
    }

    /// What the GPU has to give.
    fn near(&self, numbers: &[Vec<f32>]) -> Traced {
        self.over(numbers, |kernel, outside| {
            kernel.trace_near(&SIDES, outside, 0..NUMBERS, near)
        })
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

    /// Any finite `Float` that is not subnormal.
    fn any(&mut self) -> f32 {
        let found = (0..).map(|_| f32::from_bits(self.word()));
        let mut found = found.filter(|x| x.is_normal());
        found.next().expect("most of them are")
    }

    /// One from `low` to `high`.
    fn between(&mut self, low: f32, high: f32) -> f32 {
        low + (high - low) * (self.word() >> 8) as f32 / (1 << 24) as f32
    }
}

/// Numbers at which something begins or ends.
const EDGES: [f32; 35] = [
    0.0,
    -0.0,
    1.0,
    -1.0,
    0.5,
    -0.5,
    2.0,
    -2.0,
    3.0,
    -3.0,
    0.1,
    0.785,
    FRAC_PI_4,
    0.99999994,
    1.0000001,
    FRAC_PI_2,
    PI,
    TAU,
    88.72283,
    88.72284,
    -87.33655,
    -103.97,
    -104.0,
    16777216.0,
    1e10,
    -1e10,
    1e38,
    -1e38,
    f32::MAX,
    f32::MIN,
    // So small that what lies between two of them is subnormal, which some cards take for 0.0.
    f32::MIN_POSITIVE,
    -f32::MIN_POSITIVE,
    1.25 * f32::MIN_POSITIVE,
    -1.5 * f32::MIN_POSITIVE,
    1e-30,
];

/// The arguments of `name`: every two of the edges, then numbers by chance.
fn numbers(name: &str) -> [Vec<f32>; 2] {
    let mut chance = Chance(0x9e37_79b9_7f4a_7c15);
    let edges = EDGES.iter().flat_map(|&a| EDGES.map(|b| [a, b]));
    let mut both: Vec<[f32; 2]> = edges.collect();
    while both.len() < NUMBERS {
        let one = match both.len() % 4 {
            0 => [chance.any(), chance.any()],
            1 => [chance.between(-1.0, 1.0), chance.between(-1.0, 1.0)],
            2 => [
                chance.between(-100.0, 100.0),
                chance.between(-10.0, 10.0).round(),
            ],
            // Where the exponent counts most.
            _ => [chance.between(0.7, 1.4), chance.between(-300.0, 300.0)],
        };
        both.push(one);
    }
    let both = [0, 1].map(|k| both.iter().map(|two| two[k]).collect::<Vec<f32>>());
    // Where the function has no value the program stops, and nothing is compared.
    let near = Call::of_function(name).near(&both);
    both.map(|mut numbers| {
        let all = numbers.iter_mut().zip(&near.not_finite);
        all.for_each(|(x, &is_without)| *x = if is_without { 0.5 } else { *x });
        numbers
    })
}

fn floats(of: &Given) -> &[f32] {
    match &of.texels[..] {
        [Texels::Float(of)] => of,
        _ => panic!("the function gives a Float"),
    }
}

/// How many `Float` lie between two numbers of the same sign.
fn apart(a: f32, b: f32) -> u32 {
    a.to_bits().abs_diff(b.to_bits())
}

/// AN-03, NUM-20, NUM-21: what the GPU has to give is near to what the CPU gives, and has its sign.
#[test]
fn the_functions_are_near() {
    for (name, misses) in MISSES {
        let call = Call::of_function(name);
        let numbers = numbers(name);
        let [exact, near] = [call.exact(&numbers), call.near(&numbers)];
        let mut most = 0;
        for (lane, (&a, &b)) in floats(&exact.given)
            .iter()
            .zip(floats(&near.given))
            .enumerate()
        {
            let at = [numbers[0][lane], numbers[1][lane]];
            // So it is for these numbers. By the greatest `Float` of all, `pow` may give one where the CPU has
            // none, and the other way round.
            assert!(a.is_finite() == b.is_finite(), "{name} at {at:?}");
            if a.is_subnormal() || b.is_subnormal() || !a.is_finite() {
                continue;
            }
            assert!(
                a.is_sign_negative() == b.is_sign_negative(),
                "{name} at {at:?}"
            );
            assert!(apart(a, b) <= misses, "{name} at {at:?}: {a} and {b}");
            most = most.max(apart(a, b));
        }
        println!("{name}: {most}");
    }
}

/// AN-03, GPU-16: the GPU gives the bits it has to.
#[test]
fn the_gpu_gives_these_bits() {
    let noises = [
        ("noise2", "(noise2 (vec2 a b) :seed 7)"),
        ("noise3", "(noise3 (vec3 a b c))"),
    ];
    let mut other = Vec::new();
    for mut gpu in gpus() {
        for (name, _) in MISSES {
            let numbers = numbers(name);
            if !gives_them(&mut gpu, &Call::of_function(name), name, &numbers) {
                other.push(name);
            }
        }
        for (name, call) in noises {
            let mut chance = Chance(0x2545_f491_4f6c_dd1d);
            let numbers = [0, 1, 2].map(|_| {
                let far = [1.0, 100.0, 1e8];
                let by_chance =
                    (EDGES.len()..NUMBERS).map(|k| chance.between(-far[k % 3], far[k % 3]));
                EDGES.into_iter().chain(by_chance).collect::<Vec<f32>>()
            });
            if !gives_them(&mut gpu, &Call::of(call), name, &numbers) {
                other.push(name);
            }
        }
    }
    assert!(other.is_empty(), "{other:?}");
}

/// Whether the GPU gives the bits it has to for these numbers. Of a graphics card it only says how many differ.
fn gives_them(gpu: &mut Gpu, call: &Call, name: &str, numbers: &[Vec<f32>]) -> bool {
    let near = call.near(numbers);
    let given = call.over(numbers, |kernel, outside| {
        gpu.texels(kernel, &SIDES, outside)
    });
    let given = given.unwrap_or_else(|refusal| panic!("{name}: {refusal:?}"));
    let both = floats(&near.given).iter().zip(floats(&given));
    let (mut other, mut first) = (0, None);
    for (lane, (a, b)) in both.enumerate() {
        if a.to_bits() != b.to_bits() && !near.subnormal[lane] {
            other += 1;
            first.get_or_insert((
                numbers.iter().map(|of| of[lane]).collect::<Vec<f32>>(),
                *a,
                *b,
            ));
        }
    }
    println!("{name}: {other} of {NUMBERS} other {first:?}");
    other == 0 || !gpu.is_software()
}

/// MATH-15, MATH-18, MATH-19: where one texel needs a number that is not finite, the GPU says so.
#[test]
fn one_number_without_a_value_stops_the_raster() {
    let without = [
        ("asin", 1.000_000_1, 0.0),
        ("acos", -1.5, 0.0),
        ("log", 0.0, 0.0),
        ("log", -0.0, 0.0),
        ("log", -1e-30, 0.0),
        ("exp", 88.722_84, 0.0),
        ("exp", f32::MAX, 0.0),
        ("pow", -2.0, 0.5),
        ("pow", -0.0, -1.0),
        ("pow", 10.0, 39.0),
        ("pow", 0.5, f32::MIN),
    ];
    for mut gpu in gpus() {
        for (name, a, b) in without {
            let call = Call::of_function(name);
            let mut numbers = [vec![0.5; NUMBERS], vec![0.5; NUMBERS]];
            for (numbers, x) in numbers.iter_mut().zip([a, b]) {
                numbers[NUMBERS / 3] = x;
            }
            assert!(call.exact(&numbers).not_finite[NUMBERS / 3], "{name}");
            let given = call.over(&numbers, |kernel, outside| {
                gpu.texels(kernel, &SIDES, outside)
            });
            let stops = matches!(given, Err(Refusal::NotFinite(_)));
            assert!(stops, "{name} at {a}, {b}");
        }
    }
}
