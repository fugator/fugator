//! The pictures of a file, a film and a camera on their way to the GPU: they go up as they came, once. What a program
//! gives is not stated here (AGENTS.md rule 30): the CPU gives the same bits.

#[path = "../../tests/shared/device.rs"]
mod device;
#[path = "shared/gpus.rs"]
mod gpus;

use std::ops::ControlFlow;
use std::sync::Arc;

use device::StepByStep;
use fugator::kernel::Device;
use fugator::medium::{Inside, Medium, Onto, Picture, Placed};
use fugator::play::{Host, Incoming, play};
use fugator::{Finding, Outcome, Program, Size, Tick};
use fugator_gpu::Compared;
use gpus::gpus;

/// More texels than there are finite numbers of binary16, and an odd count of them.
const SIZE: [u32; 2] = [257, 249];

/// A picture in which every finite number of binary16 stands, in each channel and in each picture of a film elsewhere.
struct Every(usize);

impl Picture for Every {
    fn size(&self) -> [u32; 2] {
        SIZE
    }

    fn row(&self, y: u32, texels: &mut [[f32; 4]]) {
        for (x, texel) in texels.iter_mut().enumerate() {
            let place = y as usize * SIZE[0] as usize + x;
            *texel = [0, 1, 2, 3].map(|channel| finite(place + 101 * channel + 977 * self.0));
        }
    }
}

/// The finite numbers of binary16, over and over: those from zero on, and in turn with them those below.
fn finite(k: usize) -> f32 {
    const FINITE: usize = 31 << 10;
    let bits = k / 2 % FINITE;
    let (size, digits) = (bits >> 10, (bits & 0x3ff) as f32);
    let size = match size {
        0 => digits * 2f32.powi(-24),
        _ => (1024.0 + digits) * 2f32.powi(size as i32 - 25),
    };
    if k.is_multiple_of(2) { size } else { -size }
}

/// Pictures of parts of 64, of which binary16 holds the half, too.
struct Parts(usize);

impl Picture for Parts {
    fn size(&self) -> [u32; 2] {
        SIZE
    }

    fn row(&self, y: u32, texels: &mut [[f32; 4]]) {
        for (x, texel) in texels.iter_mut().enumerate() {
            let part = (x + y as usize + self.0) % 65;
            *texel = [part, 64 - part, part / 2, 64].map(|part| part as f32 / 64.0);
        }
    }
}

/// What stands in a file: these pictures.
#[derive(Debug)]
struct Shows(fn(usize) -> Box<dyn Picture>);

impl Inside for Shows {
    fn stands(&self, number: usize, _: Onto, _: u64) -> Option<usize> {
        Some(number)
    }

    fn placed(&self, number: usize, onto: Onto) -> Option<Arc<Placed>> {
        Some(Arc::new(Placed::of(&*self.0(number), onto, 1)))
    }
}

/// Plays a program for so many ticks of `show`, whose picture `x` holds this, or whose camera `x` gives a new picture
/// before each.
struct Plays {
    ends: u64,
    medium: Option<Medium>,
    ticks: Vec<Tick>,
}

impl Host for Plays {
    fn begins(&mut self, _: &[Finding]) {}

    fn loaded(&mut self, _: bool) -> Option<Vec<Incoming>> {
        let medium = self.medium.clone();
        let medium = medium.map(|medium| Incoming::Medium("x".to_string(), Some(medium)));
        Some(medium.into_iter().collect())
    }

    fn comes_in(&mut self, k: u64) -> Option<Vec<Incoming>> {
        let onto = Onto {
            size: SIZE,
            fit: Default::default(),
        };
        let sees = || Arc::new(Placed::of(&Every(k as usize), onto, 1));
        let picture = match self.medium {
            Some(_) => None,
            None => Some(Incoming::Picture("x".to_string(), sees())),
        };
        (k < self.ends).then(|| picture.into_iter().collect())
    }

    fn judged(&mut self, _: u64, of: &Incoming, _: &str, judged: Result<(), &'static str>) {
        assert_eq!(judged, Ok(()), "{of:?}");
    }

    fn gives(&mut self, tick: Tick) -> ControlFlow<()> {
        self.ticks.push(tick);
        ControlFlow::Continue(())
    }
}

const EVERY: Shows = Shows(|number| Box::new(Every(number)));

/// How many ticks of `show` a program plays here.
const ENDS: u64 = 8;

fn played(
    text: &str,
    medium: Option<Medium>,
    device: Option<&mut (dyn Device + 'static)>,
) -> Vec<Tick> {
    let [width, height] = SIZE;
    let program = Program {
        text,
        size: Size::Of(width, height),
    };
    let mut host = Plays {
        ends: ENDS,
        medium,
        ticks: Vec::new(),
    };
    let outcome = play(&program, device, &mut host);
    assert!(
        matches!(outcome, Outcome::Values { .. }),
        "{text}: {outcome:?}"
    );
    assert!(!host.ticks.is_empty(), "{text}");
    host.ticks
}

/// Bodies that read the picture `c`, and how many of its channels a GPU needs for them.
const BODIES: &[(&str, u64)] = &[
    ("(generate (rel 1.0) (fn [p] (texel c.g p.px)))", 1),
    ("(generate (rel 1.0) (fn [p] (texel c p.px)))", 4),
    // Two kernels that read the same, and one that reads what the CPU reads too.
    (
        "(let [r (generate (rel 1.0) (fn [p] (texel c.r p.px)))]
           (generate (rel 1.0) (fn [p] (if (< (texel r p.px) 0.0) (texel c.r p.px) 1.0))))",
        1,
    ),
    (
        "(let [b (texel c.b (ivec2 3 200))]
           (generate (rel 1.0) (fn [p] (if (< (texel c.b p.px) b) (texel c.b p.px) b))))",
        1,
    ),
    // One that reads the picture of the tick before too, which is there already.
    (
        "(let [d (prev c c)]
           (generate (rel 1.0) (fn [p] (if (< p.uv.x 0.5) (texel c.a p.px) (texel d.a p.px)))))",
        1,
    ),
    // It goes up while a kernel waits that reads as many bytes as a channel of it has.
    (
        "(let [a (generate (pixels 200 160) (fn [p] p.uv.x))
               b (generate (pixels 200 160) (fn [p] (* 2.0 (texel a p.px))))
               d (generate (rel 1.0) (fn [p] (+ (sample b p.uv) (texel c.r p.px))))]
           (generate (rel 1.0) (fn [p] (+ (texel d p.px) (sample b p.uv)))))",
        1,
    ),
    // The CPU alone reads it.
    ("(texel c (ivec2 256 248))", 0),
];

/// FILE-28, RASTER-50, GPU-09: a GPU reads in a picture what the CPU reads there, to the bit. Of a picture that stays it
/// takes every channel once, in two bytes for a number, and of a film or a camera every channel of every picture.
#[test]
fn a_picture_goes_up_as_it_came_and_once() {
    let photo = Medium::image(SIZE, Arc::new(EVERY));
    // As many pictures in a second as `main` has ticks.
    let film = Medium::film(SIZE, [60, 1], 100, Arc::new(EVERY));
    assert!(film.is_some());
    let camera = format!("(Camera x :size [{} {}])", SIZE[0], SIZE[1]);
    let sources = [
        (
            "(Image x :file \"a.png\")",
            "(texture x)",
            Some(photo),
            true,
        ),
        ("(Video x :file \"a.mp4\")", "(texture x)", film, false),
        (&camera, "(port x image)", None, false),
    ];
    let channel = u64::from(SIZE[0] * SIZE[1] * 2);
    for mut gpu in gpus() {
        for (source, reads, medium, stays) in &sources {
            for (body, channels) in BODIES {
                let text = format!("{source}\n(let [c {reads}] {body})");
                let without = played(&text, medium.clone(), None);
                let begun = gpu.travelled();
                let with = played(&text, medium.clone(), Some(&mut gpu));
                let up = gpu.travelled().up - begun.up;
                let pictures = if *stays { 1 } else { with.len() as u64 };
                // A device that takes no channels gets the numbers.
                let slowly = played(&text, medium.clone(), Some(&mut StepByStep::default()));
                assert!(slowly == without, "{text}");
                let [with, without] = [with, without].map(|ticks| format!("{ticks:?}"));
                assert!(with == without, "{text}");
                // Beside the pictures only the few words go up that say what a kernel computes.
                assert_eq!(
                    up / channel,
                    pictures * channels,
                    "{text}: {up} bytes go up"
                );
            }
        }
        // And every kernel gives what the CPU gives.
        let mut compared = Compared::on(gpu);
        for (source, reads, medium, _) in &sources {
            for (body, _) in BODIES {
                let text = format!("{source}\n(let [c {reads}] {body})");
                played(&text, medium.clone(), Some(&mut compared));
            }
        }
        assert!(
            compared.rasters > 0 && !compared.differs(),
            "{}",
            compared.counted()
        );
    }
}

/// LINE-19, LINE-34: a fade of a `Timeline` the CPU computes, also out of a picture that is there for a GPU, and what
/// reads the track gets the same.
#[test]
fn the_cpu_fades_what_came_for_a_gpu() {
    let film = Medium::film(SIZE, [60, 1], 100, Arc::new(Shows(|k| Box::new(Parts(k)))));
    assert!(film.is_some());
    for mut gpu in gpus() {
        for clips in [
            "(Clip x 0 :fade-in 0.1)",
            "(Clip x 0) (Clip x 0.02 :fade-in 0.06)",
        ] {
            for body in ["c", "(generate (rel 1.0) (fn [p] (texel c.g p.px)))"] {
                let text = format!(
                    "(Video x :file \"a.mp4\")\n(Timeline t (Track v {clips}))\n\
                     (let [c (texture t.v (seconds 0.05))] {body})"
                );
                let without = played(&text, film.clone(), None);
                let with = played(&text, film.clone(), Some(&mut gpu));
                assert!(with == without, "{text}");
            }
        }
    }
}

/// What draws onto the picture `c`.
const ONTO: &[&str] = &[
    "(draw dreieck :into c)",
    "(draw-strokes strich :into c)",
    // Onto one of the tick before too, and then again.
    "(draw-strokes strich :into (draw dreieck :into (prev c c) :blend :add) :blend :max)",
    "(hud (text \"ab\" :size 0.8 :into c) \"fps 60\")",
    // And its colours in the shapes, too.
    "(draw dreieck :fragment (fn [f i] (* (sample c (vec2 f.color.a 0.5)) f.color)))",
    "(draw-strokes strich :into c
         :fragment (fn [f i] (+ (sample (prev c c) (vec2 f.u 0.25)) (rgba (texel c.g (ivec2 7 40)) 0.0 0.0 0.5))))",
];

/// DRAW-22, FILE-28, GPU-09: a GPU draws onto a picture that came for it, and where it does not draw, the CPU does.
#[test]
fn a_gpu_draws_onto_what_came() {
    const SHAPES: &str = "(defrecord V (pos Vec2) (color Color))
(defrecord S (curve (Curve Vec2)) (width Float) (color Color))
(let [c (texture x)
      dreieck (mesh [(V :pos (vec2 -1.0 -0.7) :color (rgba 0.5 0.25 1.0 0.5))
                     (V :pos (vec2 0.9 -0.5) :color (rgba 0.5 0.25 1.0 0.5))
                     (V :pos (vec2 0.1 0.8) :color (rgba 0.5 0.25 1.0 0.5))])
      strich [(S :width 0.2 :color (rgba 1.0 0.5 0.0 0.5)
                 :curve (curve [(vec2 -1.0 0.0) (vec2 -0.5 1.0) (vec2 0.5 -1.0) (vec2 1.0 0.0)]))]]";
    let film = Medium::film(SIZE, [60, 1], 100, Arc::new(Shows(|k| Box::new(Parts(k)))));
    assert!(film.is_some());
    for gpu in gpus() {
        let mut compared = Compared::on(gpu);
        for draws in ONTO {
            let text = format!("(Video x :file \"a.mp4\")\n{SHAPES}\n{draws})");
            let without = played(&text, film.clone(), None);
            let with = played(&text, film.clone(), Some(&mut compared));
            assert!(with == without, "{text}");
            let slowly = played(&text, film.clone(), Some(&mut StepByStep::default()));
            assert!(slowly == without, "{text}");
        }
        let drawn = &compared.drawn;
        assert!(drawn.drawings >= ONTO.len(), "{drawn:?}");
        assert_eq!([drawn.refused, drawn.other], [0, 0], "{drawn:?}");
    }
}
