//! Kernels that compute themselves what others would give them as rasters. What a program gives is not stated here (AGENTS.md
//! rule 30): a kernel with others in it gives the same as they do one after the other.

use std::any::Any;
use std::sync::Arc;

use fugator::kernel::{
    Beyond, Computed, Device, Given, Inner, Kept, Kernel, Kind, Outside, Raster, Refusal, Scalar,
    Slice, There,
};
use fugator::{Outcome, Program, Recording, Size, Texels, run, run_on};

/// A kernel that was computed, with what it took from outside.
#[derive(Debug)]
struct Done {
    kernel: Kernel,
    sides: Vec<u32>,
    values: Vec<Scalar>,
    rasters: Vec<(Vec<u32>, Texels)>,
    gave: Vec<Texels>,
}

/// The numbers of the rasters of a kernel that another one gave, each with which of its values it is.
type Gives = Vec<(usize, usize)>;

/// One of the values that it gave.
#[derive(Debug)]
struct Lies {
    of: Arc<Done>,
    value: usize,
}

impl There for Lies {
    fn kind(&self) -> Kind {
        slice(&self.of.gave[self.value]).kind()
    }

    fn len(&self) -> usize {
        slice(&self.of.gave[self.value]).len()
    }

    fn read(&self) -> Result<Texels, String> {
        Ok(self.of.gave[self.value].clone())
    }

    fn beyond(&self) -> Beyond {
        Beyond::of(&self.of.gave[self.value])
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

fn slice(texels: &Texels) -> Slice<'_> {
    match texels {
        Texels::Int(texels) => Slice::Int(texels),
        Texels::Float(texels) => Slice::Float(texels),
        Texels::Bool(texels) => Slice::Bool(texels),
        _ => unreachable!("a kernel gives numbers and bits alone"),
    }
}

fn owned(texels: Slice<'_>) -> Texels {
    match texels {
        Slice::Int(texels) => Texels::Int(texels.to_vec()),
        Slice::Float(texels) => Texels::Float(texels.to_vec()),
        Slice::Bool(texels) => Texels::Bool(texels.to_vec()),
        Slice::There(there) => there.read().unwrap(),
    }
}

fn raster((sides, texels): &(Vec<u32>, Texels)) -> Raster<'_> {
    let texels = slice(texels);
    Raster { sides, texels }
}

fn lies(texels: Slice<'_>) -> Option<&Lies> {
    match texels {
        Slice::There(there) => there.as_any().downcast_ref(),
        _ => None,
    }
}

fn bits(given: &Given) -> String {
    let texels = given.texels.iter().map(|texels| match texels {
        // Each NaN is the same one.
        Texels::Float(all) => {
            let bits = all.iter().map(|x| if x.is_nan() { f32::NAN } else { *x });
            format!("{:?}", bits.map(f32::to_bits).collect::<Vec<_>>())
        }
        other => format!("{other:?}"),
    });
    format!("{:?} {:?}", texels.collect::<Vec<_>>(), given.needed)
}

/// Computes each kernel as it is, and once more with those in it that gave its rasters.
#[derive(Default)]
struct Twice {
    with_others: usize,
}

impl Device for Twice {
    fn texels(
        &mut self,
        kernel: &Kernel,
        sides: &[u32],
        outside: Outside<'_>,
    ) -> Result<Given, Refusal> {
        let here = |of: &Raster<'_>| (of.sides.to_vec(), owned(of.texels));
        let rasters: Vec<_> = outside.rasters.iter().map(here).collect();
        let all = sides.iter().map(|&side| side as usize).product();
        let computed = |kernel: &Kernel, values: &[Scalar], rasters: &[(Vec<u32>, Texels)]| {
            let rasters: Vec<Raster<'_>> = rasters.iter().map(raster).collect();
            let rasters = &rasters;
            let outside = Outside { values, rasters };
            kernel.trace(sides, outside, 0..all).given
        };
        let given = computed(kernel, outside.values, &rasters);
        // All that it reads at its own place, of rasters of its size.
        let mut inner: Vec<(&Arc<Done>, Gives)> = Vec::new();
        for k in kernel.at_its_place() {
            let of = lies(outside.rasters[k].texels);
            let of = of.filter(|of| of.of.sides == sides && outside.rasters[k].sides == sides);
            let Some(of) = of.filter(|of| {
                let (_, notes) = of.of.kernel.gives();
                notes.is_empty() && of.of.kernel.asks().is_empty()
            }) else {
                continue;
            };
            match inner.iter_mut().find(|(done, _)| Arc::ptr_eq(done, &of.of)) {
                Some((_, gives)) => gives.push((k, of.value)),
                None => inner.push((&of.of, vec![(k, of.value)])),
            }
        }
        if !inner.is_empty() {
            self.with_others += 1;
            let kernels = inner.iter().map(|(done, gives)| Inner {
                kernel: &done.kernel,
                takes: [done.values.len(), done.rasters.len()],
                gives,
            });
            let kernels: Vec<Inner<'_>> = kernels.collect();
            let takes = [outside.values.len(), rasters.len()];
            let whole = kernel.with_inner(takes, &kernels);
            let mut values = outside.values.to_vec();
            let mut all = rasters.clone();
            for (done, gives) in &inner {
                // Nobody reads these any more.
                for &(k, _) in gives {
                    all[k].1 = match all[k].1 {
                        Texels::Int(_) => Texels::Int(Vec::new()),
                        Texels::Bool(_) => Texels::Bool(Vec::new()),
                        _ => Texels::Float(Vec::new()),
                    };
                }
                values.extend(&done.values);
                all.extend(done.rasters.iter().cloned());
            }
            let whole = computed(&whole, &values, &all);
            assert_eq!(bits(&whole), bits(&given));
        }
        Ok(given)
    }

    fn keep(
        &mut self,
        kernel: &Kernel,
        sides: &[u32],
        outside: Outside<'_>,
    ) -> Result<Kept, Refusal> {
        let given = self.texels(kernel, sides, outside)?;
        let rasters = outside.rasters.iter();
        let done = Arc::new(Done {
            kernel: kernel.clone(),
            sides: sides.to_vec(),
            values: outside.values.to_vec(),
            rasters: rasters
                .map(|of| (of.sides.to_vec(), owned(of.texels)))
                .collect(),
            gave: given.texels,
        });
        let texels = (0..done.gave.len()).map(|value| {
            let of = Arc::clone(&done);
            Computed::There(Arc::new(Lies { of, value }))
        });
        Ok(Kept {
            texels: texels.collect(),
            needed: given.needed,
        })
    }
}

/// Bodies over rasters that are others in each tick, each of which has a kernel that reads what another one gives.
const BODIES: &[&str] = &[
    "(+ (* 0.9 f) (* h g))",
    "(let [a (+ f g)] (* a (- a h)))",
    "(let [s (+ (* 0.9 (prev s f)) (* 0.1 g))] s)",
    "(let [d (mix c (* h c) 0.3)] (+ d.r (* 0.5 d.g)))",
    "(select (> f g) (* 0.5 f) (+ h g))",
    // In a body, beside texels elsewhere, in a loop and under a condition.
    "(let [a (* 0.5 f)] (generate (rel 1.0) (fn [p] (+ (texel a p.px) (texel g (+ p.px 1))))))",
    "(let [a (generate (rel 1.0) (fn [p] (fold h (range 3) (fn [s i] (* 0.5 (+ s (texel f p.px)))))))]
       (generate (rel 1.0) (fn [p] (fold 0.0 (range 3) (fn [s i] (+ s (* (float i) (texel a p.px))))))))",
    "(let [q (generate (rel 1.0) (fn [p] (Of :n (+ p.px.x t) :b (> (texel f p.px) 0.0) :x (texel g p.px) :c (texel c p.px))))]
       (generate (rel 1.0) (fn [p] (let [o (texel q p.px)] (if o.b (* o.x o.c) (* (float o.n) o.c))))))",
    "(let [a (generate (rel 1.0) (fn [p] (sample f (* 0.5 p.uv)))) b (generate (rel 1.0) (fn [p] (vec2 (texel a p.px) h)))] (* 2.0 b))",
    // Beside texels at a place made of others of the same place, or of the size.
    "(let [a (* 0.5 f) b (* 0.5 g)] (generate (rel 1.0) (fn [p] (+ (texel a p.px) (texel b p.px) (texel b (ivec2 p.px.y p.px.x))))))",
    "(let [a (* 0.5 f) b (* 0.5 g)] (generate (rel 1.0) (fn [p] (+ (texel a p.px) (texel b (ivec2 p.size.x p.px.y))))))",
    // One in it reads a raster of another size.
    "(let [k (generate (pixels 3 2) (fn [p] (+ h p.uv.x))) a (generate (rel 1.0) (fn [p] (sample k p.uv)))] (+ g a))",
    // Each texel chooses its raster.
    "(let [a (* 0.5 f) b (* 0.5 g) all [a b f]] (generate (rel 1.0) (fn [p] (+ (texel a p.px) (texel (or-else (at all (mod p.px.x 3)) g) p.px)))))",
    "(let [all [f g] a (generate (rel 1.0) (fn [p] (texel (or-else (at all (mod p.px.x 2)) f) (+ p.px (ivec2 1 0)))))] (+ a (* 2.0 g)))",
    "(let [a (generate (vox 3 2 2) (fn [p] (+ h p.uvw.x)))] (generate (vox 3 2 2) (fn [p] (* 2.0 (texel a p.px)))))",
];

#[test]
fn a_kernel_with_others_in_it_gives_the_same() {
    for body in BODIES {
        let text = format!(
            "(defrecord Of (n Int) (b Bool) (x Float) (c Color))
             (let [t (+ (prev t 0) 1) h (* 0.25 (float t))
                   f (generate (rel 1.0) (fn [p] (- p.uv.x h))) g (generate (rel 1.0) (fn [p] (/ p.uv.y (- h 0.5))))
                   c (generate (rel 1.0) (fn [p] (rgba h p.uv.x p.uv.y 0.5)))]
               {body})"
        );
        let program = Program {
            size: Size::Of(5, 4),
            ..Program::new(&text)
        };
        let ticks = Recording::ticks(4);
        let due = run(&program, &ticks);
        assert!(matches!(due, Outcome::Values { .. }), "{due:?}\n{body}");
        let mut device = Twice::default();
        assert_eq!(run_on(&program, &ticks, &mut device), due, "{body}");
        assert!(device.with_others >= 4, "{body}");
    }
}
