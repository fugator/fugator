//! The pictures of a file, a film and a camera on their way to the GPU: they go up as they came, once. What a program
//! gives is not stated here (AGENTS.md rule 30): the CPU gives the same bits.

#[path = "../../tests/shared/device.rs"]
mod device;
#[path = "shared/gpus.rs"]
mod gpus;

use std::ops::ControlFlow;
use std::sync::{Arc, LazyLock, Mutex};
use std::time::{Duration, Instant};

use device::StepByStep;
use fugator::blocks::{InBlocks, Kind, Texture};
use fugator::kernel::Device;
use fugator::medium::{AsItCame, Inside, Medium, Onto, Picture, Placed};
use fugator::planes::{CURVE, Differences, Lie, Planes};
use fugator::play::{Host, Incoming, play};
use fugator::readers::Readers;
use fugator::{Finding, Outcome, Program, Recording, Size, Tick, run, run_on};
use fugator_gpu::Compared;
use gpus::gpus;

/// More texels than there are finite numbers of binary16, and an odd count of them: so many that the GPU adds them together.
const SIZE: [u32; 2] = [257, 257];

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

/// Texels of which a buffer of the software of Mesa holds two channels, which share their words, and not all of four.
struct Many;

impl Picture for Many {
    fn size(&self) -> [u32; 2] {
        [5003, 4001]
    }

    fn row(&self, y: u32, texels: &mut [[f32; 4]]) {
        for (x, texel) in texels.iter_mut().enumerate() {
            *texel = [x, y as usize, x + 1, x + y as usize].map(|part| (part % 64) as f32);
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

/// Plays a program for so many ticks of `show`, whose pictures `x` and `y` hold these, or whose camera `x` gives a new
/// picture before each.
struct Plays {
    ends: u64,
    media: Vec<Medium>,
    ticks: Vec<Tick>,
}

impl Host for Plays {
    fn begins(&mut self, _: &[Finding]) {}

    fn loaded(&mut self, _: bool) -> Option<Vec<Incoming>> {
        let media = ["x", "y"].into_iter().zip(self.media.clone());
        let media = media.map(|(name, medium)| Incoming::Medium(name.to_string(), Some(medium)));
        Some(media.collect())
    }

    fn comes_in(&mut self, k: u64) -> Option<Vec<Incoming>> {
        let onto = Onto {
            size: SIZE,
            fit: Default::default(),
        };
        let sees = || Arc::new(Placed::of(&Every(k as usize), onto, 1));
        let picture = match self.media.is_empty() {
            false => None,
            true => Some(Incoming::Picture("x".to_string(), sees())),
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
    played_on(SIZE, text, medium, device)
}

fn played_on(
    [width, height]: [u32; 2],
    text: &str,
    media: impl IntoIterator<Item = Medium>,
    device: Option<&mut (dyn Device + 'static)>,
) -> Vec<Tick> {
    let program = Program {
        text,
        size: Size::Of(width, height),
    };
    let mut host = Plays {
        ends: ENDS,
        media: media.into_iter().collect(),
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

/// Bodies that read the picture `c`, and how many of its channels a GPU gets for them: red and green go up together, and so do
/// blue and the opacity.
const BODIES: &[(&str, u64)] = &[
    ("(generate (rel 1.0) (fn [p] (texel c.g p.px)))", 2),
    ("(generate (rel 1.0) (fn [p] (texel c p.px)))", 4),
    // Two kernels that read the same, and one that reads what the CPU reads too.
    (
        "(let [r (generate (rel 1.0) (fn [p] (texel c.r p.px)))]
           (generate (rel 1.0) (fn [p] (if (< (texel r p.px) 0.0) (texel c.r p.px) 1.0))))",
        2,
    ),
    (
        "(let [b (texel c.b (ivec2 3 200))]
           (generate (rel 1.0) (fn [p] (if (< (texel c.b p.px) b) (texel c.b p.px) b))))",
        2,
    ),
    // One that reads the picture of the tick before too, which is there already.
    (
        "(let [d (prev c c)]
           (generate (rel 1.0) (fn [p] (if (< p.uv.x 0.5) (texel c.a p.px) (texel d.a p.px)))))",
        2,
    ),
    // So do other states over it, and one behind another form.
    (
        "(let [d (delay c 0.05)]
           (generate (rel 1.0) (fn [p] (if (< p.uv.x 0.5) (texel c.a p.px) (texel d.a p.px)))))",
        2,
    ),
    (
        "(let [d (or-else (at (history c :depth 2) 1) c)]
           (generate (rel 1.0) (fn [p] (if (< p.uv.x 0.5) (texel c.a p.px) (texel d.a p.px)))))",
        2,
    ),
    (
        "(let [n (+ (prev n 0) 1) d (if (= (mod n 2) 0) (prev d c) c)]
           (generate (rel 1.0) (fn [p] (if (< p.uv.x 0.5) (texel c.a p.px) (texel d.a p.px)))))",
        2,
    ),
    // It goes up while a kernel waits whose buffer the card fills with as many bytes as a channel of it has.
    (
        "(let [a (generate (pixels 200 160) (fn [p] p.uv.x)) all [a]
               b (generate (pixels 200 160) (fn [p] (* 2.0 (texel (or-else (at all p.px.x) a) p.px))))
               d (generate (rel 1.0) (fn [p] (+ (sample b p.uv) (texel c.r p.px))))]
           (generate (rel 1.0) (fn [p] (+ (texel d p.px) (sample b p.uv)))))",
        2,
    ),
    // The CPU alone reads it.
    ("(texel c (ivec2 256 248))", 0),
    ("(+ (texel c (ivec2 256 248)) (sample c (vec2 0.3 0.6)))", 0),
    // For it alone the GPU takes them together.
    ("(mean c.g :else 0.0)", 2),
    ("(+ (mean c :else (rgba 0.0 0.0 0.0 0.0)) (sum c))", 4),
];

/// FILE-28, RASTER-50, GPU-09: a GPU reads in a picture what the CPU reads there, to the bit. Of a picture that stays it
/// takes every channel once, in two bytes for a number, and of a film or a camera every channel of every picture, but none of
/// two that go up together where a program reads neither.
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

/// RASTER-50, GPU-09: the channels of a picture that no buffer holds together go up two by two, also where a kernel reads all
/// of them.
#[test]
fn a_large_picture_goes_up_too() {
    let photo = Medium::image(Many.size(), Arc::new(Shows(|_| Box::new(Many))));
    let text = "(Image x :file \"a.png\" :size :original)
         (let [c (texture x) d (texture x)] (generate (pixels 500 400) (fn [p]
           (let [at (* 10 p.px) q (texel c at) r (texel d at)] (rgba q.g r.a r.b q.r)))))";
    let without = played(text, Some(photo.clone()), None);
    for mut gpu in gpus() {
        let begun = gpu.travelled();
        let with = played(text, Some(photo.clone()), Some(&mut gpu));
        assert!(with == without, "{text}");
        let up = gpu.travelled().up - begun.up;
        let [width, height] = Many.size().map(u64::from);
        assert_eq!(up / (width * height * 2), 4, "{up} bytes go up");
    }
}

/// Pictures with so many texels that other threads write them for the GPU: each texel says in which picture it stands and where.
struct Large(usize);

impl Picture for Large {
    fn size(&self) -> [u32; 2] {
        [800, 600]
    }

    fn row(&self, y: u32, texels: &mut [[f32; 4]]) {
        for (x, texel) in texels.iter_mut().enumerate() {
            *texel = [x, y as usize, self.0, x + 7 * y as usize].map(|part| (part % 1024) as f32);
        }
    }
}

/// RASTER-50: many films go up in one tick, more than may wait for one handing over, and some of them for half of their
/// channels. Each kernel reads the picture of its own tick, whole.
#[test]
fn many_films_go_up_in_one_tick() {
    let film = || {
        let film = Medium::film(
            [800, 600],
            [60, 1],
            10_000,
            Arc::new(Shows(|number| Box::new(Large(number)))),
        );
        film.expect("a film")
    };
    let names = |of: fn(usize) -> String| (0..24).map(of).collect::<String>();
    let films = names(|k| {
        let of = ["x", "y"][k % 2];
        format!("\n v{k} (texture {of} (seconds (+ {k}.0 (/ (float n) 60.0))))")
    });
    let reads = names(|k| match k % 3 {
        0 => format!("\n (texel v{k}.b p.px)"),
        _ => format!("\n (let [c (texel v{k} p.px)] (+ c.r (+ (* 2.0 c.b) (* 3.0 (+ c.g c.a)))))"),
    });
    let text = format!(
        "(Video x :file \"a.mp4\")\n(Video y :file \"b.mp4\")
         (let [n (+ (prev n 0) 1){films}]
           (generate (rel 1.0) (fn [p] (+{reads}))))"
    );
    let without = played_on([800, 600], &text, [film(), film()], None);
    for mut gpu in gpus() {
        let with = played_on([800, 600], &text, [film(), film()], Some(&mut gpu));
        assert!(with == without, "{text}");
    }
}

/// RASTER-50, GPU-09: a channel that came for one kernel does not go up again for another one, whether that reads it alone or
/// others with it. To these the card copies it, once.
#[test]
fn the_channels_of_a_picture_come_together_once() {
    let film = Medium::film(SIZE, [60, 1], 100, Arc::new(EVERY));
    let together = "one (generate (rel 1.0) (fn [p] (let [q (texel c p.px)] (- q.r (+ q.g (texel c.r (ivec2 p.px.y 0)))))))
              two (generate (rel 1.0) (fn [p] (let [q (texel c p.px)] (max q.b (max q.g q.a)))))
              three (generate (rel 1.0) (fn [p] (let [q (texel c p.px)] (min q.g (min q.a q.b)))))
              four (generate (rel 1.0) (fn [p] (- (texel c.g p.px))))";
    let apart = "one (generate (rel 1.0) (fn [p] (let [q (texel c p.px)] q.r)))
              two (generate (rel 1.0) (fn [p] (let [q (texel c p.px)] q.b)))
              three (generate (rel 1.0) (fn [p] (let [q (texel c p.px)] (- q.g))))
              four (generate (rel 1.0) (fn [p] (let [q (texel c p.px)] (* 0.5 q.a))))";
    let channel = u64::from(SIZE[0] * SIZE[1] * 2);
    // Of the first ones red and green come before the others.
    for (kernels, copies) in [(together, 1), (apart, 0)] {
        let text = format!(
            "(Video x :file \"a.mp4\")
             (let [c (texture x) {kernels}] (+ one two three four))"
        );
        let without = played(&text, film.clone(), None);
        for mut gpu in gpus() {
            let begun = gpu.travelled().up;
            let with = played(&text, film.clone(), Some(&mut gpu));
            assert!(with == without, "{text}");
            let pictures = with.len() as u64;
            let up = gpu.travelled().up - begun;
            assert_eq!(up / channel, 4 * pictures, "{text}: {up} bytes go up");
            let copied = gpu.copied();
            assert_eq!(copied, copies * 2 * channel * pictures, "{text}");
        }
    }
}

/// RASTER-50, GPU-09: a kernel that reads two pictures of other sizes gets the texels of each.
#[test]
fn a_kernel_reads_two_pictures() {
    let photos = [SIZE, [63, 41]].map(|size| Medium::image(size, Arc::new(EVERY)));
    let text = "(Image x :file \"a.png\")\n(Image y :file \"b.png\" :size :original)
        (let [c (texture x) d (texture y)] (generate (rel 1.0) (fn [p]
          (let [q (texel d (ivec2 p.px.y p.px.x) :edge :wrap) r (texel c p.px)] (rgba q.b r.g r.r q.a)))))";
    let without = played_on(SIZE, text, photos.clone(), None);
    for mut gpu in gpus() {
        let with = played_on(SIZE, text, photos.clone(), Some(&mut gpu));
        assert!(with == without);
    }
}

/// FILE-34, GPU-09: each texel, each element of a pool and each instance of a drawing reads of another picture of a folder
/// what the CPU reads there. Every picture goes up once, only with the channels that are read and those that share their words.
#[test]
fn each_one_chooses_its_picture_of_a_folder() {
    const MANY: usize = 5;
    let names: Vec<String> = (0..MANY).map(|k| format!("{k}.png")).collect();
    let folder = Medium::images(&names, &[], SIZE, Arc::new(EVERY));
    let channel = u64::from(SIZE[0] * SIZE[1] * 2);
    for gpu in gpus() {
        let mut gpu = gpu.that_waits();
        for (body, channels) in [
            (
                "(generate (rel 1.0) (fn [p] (let [c (texel (texture x (- (+ p.px.x (* 3 p.px.y)) 40)) p.px)] c.g)))",
                2,
            ),
            (
                "(generate (rel 1.0) (fn [p] (sample (texture x (+ n (floor-int (* 7.0 p.uv.x)))) (vec2 p.uv.y p.uv.x))))",
                4,
            ),
            (
                "(for-each [k (pool Int :capacity 9 :domain :gpu :init (fn [k] (- k 3)))]
                   (let [c (texel (texture x (+ k n)) (ivec2 (* 20 (+ k 3)) 77))] c.b))",
                2,
            ),
            (
                "(draw (mesh [(V :pos (vec2 -0.313 -0.807)) (V :pos (vec2 0.297 -0.793)) (V :pos (vec2 0.011 0.913))])
                   :instances [-1 0 1 2] :vertex (fn [v k] (with v :pos (+ v.pos (vec2 (* 0.4 (- (float k) 0.5)) 0.0))))
                   :fragment (fn [f k] (sample (texture x (+ k n)) (vec2 (+ 0.5 f.pos.x) f.pos.y))))",
                4,
            ),
        ] {
            let text = format!(
                "(Images x :folder \"x/\" :size :original)\n(defrecord V (pos Vec2))\n(let [n (+ (prev n 0) 1)] {body})"
            );
            let without = played(&text, Some(folder.clone()), None);
            let begun = gpu.travelled();
            let with = played(&text, Some(folder.clone()), Some(&mut gpu));
            let up = gpu.travelled().up - begun.up;
            let [with, without] = [with, without].map(|ticks| format!("{ticks:?}"));
            assert!(with == without, "{text}");
            // Beside the pictures only what says what is computed or drawn goes up: less than two channels in all ticks.
            let pictures = MANY as u64 * channels;
            let is_once = (pictures..pictures + 2).contains(&(up / channel));
            assert!(is_once, "{text}: {up} bytes go up");
        }
    }
}

/// GPU-09: of a list in which a picture is twice, and from which each texel chooses, the card copies it once.
#[test]
fn a_list_may_hold_a_picture_twice() {
    let names = ["a.png", "b.png"].map(String::from);
    let folder = Medium::images(&names, &[], SIZE, Arc::new(EVERY));
    for mut gpu in gpus() {
        let copied = ["[a b]", "[a b a b a]"].map(|list| {
            let text = format!(
                "(Images x :folder \"x/\" :size :original)
                 (let [a (texture x 0) b (texture x 1) all {list}]
                   (generate (rel 1.0) (fn [p] (let [c (texel (or-else (at all (mod p.px.x (count all))) a) p.px)] c.g))))"
            );
            let without = played(&text, Some(folder.clone()), None);
            let begun = gpu.copied();
            let with = played(&text, Some(folder.clone()), Some(&mut gpu));
            assert!(with == without, "{text}");
            gpu.copied() - begun
        });
        assert!(copied[0] > 0);
        assert_eq!(copied[0], copied[1]);
    }
}

/// LINE-17, LINE-19, LINE-34: a GPU lays the pictures of a track over each other as the CPU does, each to the bit, and
/// what reads the track gets the same. Of a picture that came for it nothing goes back.
#[test]
fn a_gpu_lays_clips_over_each_other() {
    const CLIPS: &[&str] = &[
        "(Clip x 0 :fade-in 0.1)",
        "(Clip x 0) (Clip x 0.02 :fade-in 0.06)",
        "(Clip x 0 :until 0.1 :fade-in 0.07 :fade-out 0.05) (Clip y 0.03 :fade-in 0.2) (Clip x 0.05 :from 1)",
        "(Clip y 0) (Clip x 0.05)",
    ];
    let film = |shows| Medium::film(SIZE, [60, 1], 100, Arc::new(Shows(shows))).unwrap();
    let parts: fn(usize) -> Box<dyn Picture> = |k| Box::new(Parts(k));
    let every: fn(usize) -> Box<dyn Picture> = |k| Box::new(Every(k));
    for mut gpu in gpus() {
        for clips in CLIPS {
            for (body, comes_back) in [
                ("c", true),
                ("(generate (rel 1.0) (fn [p] (texel c.g p.px)))", true),
                (
                    "(generate (rel 1.0) (fn [p] (+ (texel (texture t.v (seconds 0.05)) p.px) (texel c p.px))))",
                    true,
                ),
                (
                    "(generate (pixels 4 4) (fn [p] (texel c.g (* 60 p.px))))",
                    false,
                ),
            ] {
                for shows in [parts, every] {
                    let text = format!(
                        "(Video x :file \"a.mp4\")\n(Video y :file \"b.mp4\")\n(Timeline t (Track v {clips}))\n\
                         (let [c (texture t.v (playhead t))] {body})"
                    );
                    let films = [film(shows), film(parts)];
                    let without = played_on(SIZE, &text, films.clone(), None);
                    let begun = gpu.travelled();
                    let with = played_on(SIZE, &text, films, Some(&mut gpu));
                    assert!(with == without, "{text}");
                    let down = gpu.travelled().down - begun.down;
                    let picture = u64::from(SIZE[0] * SIZE[1] * 2);
                    assert!(
                        comes_back || down < picture,
                        "{text}: {down} bytes come back"
                    );
                }
            }
        }
    }
}

/// LINE-19, LINE-34: more clips at once than a GPU lays over each other the CPU does, also out of pictures that are there for
/// a GPU, and what reads the track gets the same.
#[test]
fn the_cpu_fades_what_came_for_a_gpu() {
    let film = Medium::film(SIZE, [60, 1], 100, Arc::new(Shows(|k| Box::new(Parts(k)))));
    assert!(film.is_some());
    let clips = "(Clip x 0 :until 1 :fade-in 0.1)".repeat(32) + "(Clip x 0.02 :fade-in 0.06)";
    for mut gpu in gpus() {
        for body in ["c", "(generate (rel 1.0) (fn [p] (texel c.g p.px)))"] {
            let text = format!(
                "(Video x :file \"a.mp4\")\n(Timeline t (Track v {clips}))\n\
                 (let [c (texture t.v (seconds 0.05))] {body})"
            );
            let without = played(&text, film.clone(), None);
            let begun = gpu.travelled();
            let with = played(&text, film.clone(), Some(&mut gpu));
            assert!(with == without, "{text}");
            // The CPU reads the pictures as they came, and what it makes of them goes up for the body.
            let up = gpu.travelled().up - begun.up;
            let channels = u64::from(SIZE[0] * SIZE[1] * 2) * 2;
            assert!(body == "c" || up >= channels, "{text}: {up} bytes go up");
        }
    }
}

/// FILE-65, RASTER-50: a film that nobody has read shows the number of its picture, and a GPU reads it as the CPU does, also
/// where that has more digits than a colour holds.
#[test]
fn a_gpu_reads_a_number_of_many_digits() {
    const BODIES: &[&str] = &[
        "c",
        "(* 0.17625 c)",
        "(mean c :else (rgba 0.0 0.0 0.0 0.0))",
        "(texture t.v (seconds 0.05))",
        "(generate (rel 1.0) (fn [p] (texel c.g p.px)))",
        "(generate (rel 1.0) (fn [p] (sample c p.uv)))",
        "(generate (rel 1.0) (fn [p] (texel (if (< p.uv.x 0.5) c d) p.px)))",
        "(let [ds [d c]] (generate (rel 1.0) (fn [p] (texel (or-else (at ds (mod p.px.x 2)) c) p.px))))",
    ];
    for mut gpu in gpus() {
        for body in BODIES {
            for from in ["0.05", "35.25", "1100.0"] {
                let text = format!(
                    "(Video f :file \"a.mp4\")\n(Timeline t (Track v (Clip f 0 :from {from} :fade-in 0.1)))\n\
                     (let [c (texture f (seconds {from})) d (texture f (seconds 0))] {body})\n\
                     ;; @ 0 f (Video :size 33 257 :fps 60 :duration 3000.0)"
                );
                let program = Program {
                    text: &text,
                    size: Size::Of(SIZE[0], SIZE[1]),
                };
                let recording = Recording::of_block(&text, 4);
                let without = run(&program, &recording);
                assert!(
                    matches!(without, Outcome::Values { .. }),
                    "{text}: {without:?}"
                );
                assert!(run_on(&program, &recording, &mut gpu) == without, "{text}");
            }
        }
    }
}

/// LINE-17: in the ticks in which no clip of a track shows, nothing goes to the GPU but what says what it computes.
#[test]
fn a_track_without_a_clip_brings_nothing() {
    let film = Medium::film(SIZE, [60, 1], 100, Arc::new(EVERY));
    assert!(film.is_some());
    let text =
        "(Video x :file \"a.mp4\")\n(Timeline t (Track v (Clip x 1)) (Track w (Clip x 2)))\n\
        (let [k (playhead t) c (texture t.v k) d (texture t.w k)]
           (generate (rel 1.0) (fn [p] (+ (texel c.g p.px) (texel d.b p.px)))))";
    let without = played(text, film.clone(), None);
    for mut gpu in gpus() {
        let begun = gpu.travelled();
        assert!(played(text, film.clone(), Some(&mut gpu)) == without);
        let up = gpu.travelled().up - begun.up;
        // Two channels go up together, and those of the first tick stay for all others and for both tracks.
        let channel = u64::from(SIZE[0] * SIZE[1] * 2);
        assert!((4..6).contains(&(up / channel)), "{up} bytes go up");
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

/// What a film holds of its pictures.
#[derive(Clone, Copy, Debug)]
enum Holds {
    Blocks(&'static [Kind]),
    /// A brightness and two differences, whose colours go through a matrix or not, and whose numbers take all the range that
    /// their bits have or not.
    Planes {
        lie: Lie,
        has_matrix: bool,
        is_full: bool,
    },
}

/// Pictures as they come out of a film, in which everything stands by chance, and what became of them.
#[derive(Debug)]
struct Came {
    size: [u32; 2],
    holds: Holds,
    placed: Mutex<Vec<Arc<Placed>>>,
    readers: Arc<Readers>,
}

impl Came {
    fn film(size: [u32; 2], holds: Holds) -> (Arc<Came>, Option<Medium>) {
        let came = Arc::new(Came {
            size,
            holds,
            placed: Mutex::default(),
            readers: Arc::default(),
        });
        let film = Medium::film(size, [60, 1], 100, Arc::clone(&came) as Arc<dyn Inside>);
        assert!(film.is_some());
        (came, film)
    }

    fn picture(&self, number: usize) -> AsItCame {
        let mut state = 88_172_645_463_325_252 + number as u64;
        let mut chance = || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            (state >> 16) as i32
        };
        match self.holds {
            Holds::Blocks(kinds) => {
                let blocks: u32 = self.size.iter().map(|side| side.div_ceil(4)).product();
                let texture = |&kind: &Kind| {
                    let words = blocks as usize * kind.words();
                    let words = (0..words).map(|_| chance()).collect();
                    Texture { kind, words }
                };
                let textures = kinds.iter().map(texture).collect();
                let curve = (0..256).map(|k| (k as f32 / 255.0).powf(2.2)).collect();
                let blocks = InBlocks::new(self.size, textures, curve);
                blocks.expect("no block is missing").into()
            }
            Holds::Planes {
                lie,
                has_matrix,
                is_full,
            } => {
                let [width, height] = self.size.map(|side| side as usize);
                let rows = if lie.shares_rows { height / 2 } else { height };
                let of_differences = width / 2 * rows;
                let planes = [width * height, of_differences, of_differences];
                let planes = planes.map(|count| {
                    let numbers = (0..count).map(|_| chance());
                    match lie.is_wide {
                        true => numbers
                            .flat_map(|x| (x.cast_unsigned() as u16 & 0x3ff).to_le_bytes())
                            .collect(),
                        false => numbers.map(|x| x as u8).collect(),
                    }
                });
                let step = if lie.is_wide { 4.0 } else { 1.0 };
                let matrix = [
                    [1.6605, -0.5876, -0.0728],
                    [-0.1246, 1.1329, -0.0083],
                    [-0.0182, -0.1006, 1.1187],
                ];
                let most = 256.0 * step - 1.0;
                let (brightness, difference) = match is_full {
                    true => ([0.0, 1.0 / most], 1.0 / most),
                    false => ([16.0 * step, 1.0 / (219.0 * step)], 1.0 / (224.0 * step)),
                };
                let of = Differences {
                    brightness,
                    difference: [128.0 * step, difference],
                    parts: [1.5748, -0.187_324, -0.468_124, 1.8556],
                    curve: Arc::clone(&CURVE_OF_FILMS),
                    matrix: has_matrix.then_some(matrix),
                };
                let planes = Planes::new(self.size, lie, planes, of);
                planes.expect("no number is missing").into()
            }
        }
    }
}

static CURVE_OF_FILMS: LazyLock<Arc<[f32]>> = LazyLock::new(|| {
    let numbers = (0..CURVE).map(|k| (k as f32 / (CURVE - 1) as f32).powf(2.2));
    numbers.collect()
});

impl Inside for Came {
    fn stands(&self, number: usize, _: Onto, _: u64) -> Option<usize> {
        Some(number)
    }

    fn placed(&self, number: usize, onto: Onto) -> Option<Arc<Placed>> {
        let placed = Placed::as_it_came(self.picture(number), onto, 1);
        let placed = Arc::new(placed.among(&self.readers));
        self.placed.lock().unwrap().push(Arc::clone(&placed));
        Some(placed)
    }
}

/// Every way in which a film of H.264 holds them.
fn planes() -> impl Iterator<Item = Holds> + Clone {
    (0..8u32).map(|k| {
        let lie = Lie {
            shares_rows: k & 1 == 0,
            is_wide: k & 2 != 0,
        };
        Holds::Planes {
            lie,
            has_matrix: k & 4 != 0,
            // So each of the two comes with each of the others.
            is_full: k.count_ones() % 2 != 0,
        }
    })
}

const TEXTURES: &[&[Kind]] = &[
    &[Kind::Colours],
    &[Kind::WithOpacity],
    &[Kind::Differences],
    &[Kind::Differences, Kind::Opacity],
    &[Kind::Opacity],
];

/// FILE-28, RASTER-50, GPU-09: a GPU unpacks a picture that came in blocks itself, and lays it on the raster, and finds what the
/// CPU finds, to the bit. Only the blocks go up, once for all channels, and the CPU unpacks none.
#[test]
fn a_gpu_unpacks_a_picture_in_blocks() {
    unpacks(TEXTURES.iter().map(|kinds| Holds::Blocks(kinds)));
}

/// The same for one as a brightness and two differences of colour: the planes go up as they came.
#[test]
fn a_gpu_makes_the_colours_of_a_picture_in_planes() {
    unpacks(planes());
}

fn unpacks(films: impl Iterator<Item = Holds> + Clone) {
    const FITS: [&str; 3] = [":contain", ":cover", ":stretch"];
    // As large as the raster, larger and smaller ones, and one that is far from it.
    let sizes = [SIZE, [600, 333], [61, 130], [3, 40]];
    for gpu in gpus() {
        let mut gpu = gpu.that_waits();
        for (k, holds) in films.clone().enumerate() {
            for (n, size) in sizes.into_iter().enumerate() {
                let (came, film) = Came::film(size, holds);
                let fit = FITS[(k + n) % 3];
                let text = format!(
                    "(Video x :file \"a.mov\" :fit {fit})
                     (let [c (texture x)
                           r (generate (rel 1.0) (fn [p] (texel c.g p.px)))]
                       (generate (rel 1.0) (fn [p] (+ (texel c p.px) (rgba 0.0 (texel r p.px) 0.0 0.0)))))"
                );
                let without = played(&text, film.clone(), None);
                let are_unpacked = |of: &Came| {
                    let placed = std::mem::take(&mut *of.placed.lock().unwrap());
                    assert!(!placed.is_empty(), "{text}");
                    placed.iter().filter(|placed| placed.is_unpacked()).count()
                };
                assert!(are_unpacked(&came) > 0, "{text}");
                let begun = gpu.travelled();
                let with = played(&text, film, Some(&mut gpu));
                let up = gpu.travelled().up - begun.up;
                assert!(with == without, "{holds:?} of {size:?}: {text}");
                assert_eq!(are_unpacked(&came), 0, "{text}");
                // Each part of it in whole words, and once the curve that all planes have.
                let bytes = came.picture(0).bytes() + 12;
                let curve = match holds {
                    Holds::Blocks(_) => 0,
                    Holds::Planes { .. } => 4 * CURVE,
                };
                let most = with.len() * (bytes + 24_000) + curve;
                assert!(up <= most as u64, "{up} bytes go up: {text}");
            }
        }
    }
}

/// Until a thread has compiled the shader for that the CPU makes the texels, the same ones, and no tick waits for the compiler.
#[test]
fn the_cpu_unpacks_a_picture_until_its_shader_is_there() {
    let text = "(Video x :file \"a.mov\")\n(let [c (texture x)] (generate (rel 1.0) (fn [p] (texel c p.px))))";
    for holds in [Holds::Blocks(TEXTURES[0]), planes().next().unwrap()] {
        for mut gpu in gpus() {
            let (came, film) = Came::film(SIZE, holds);
            let without = played(text, film.clone(), None);
            let mut are_unpacked = || {
                came.placed.lock().unwrap().clear();
                assert!(
                    played(text, film.clone(), Some(&mut gpu)) == without,
                    "{holds:?}"
                );
                let placed = came.placed.lock().unwrap();
                let are_unpacked: Vec<bool> =
                    placed.iter().map(|placed| placed.is_unpacked()).collect();
                are_unpacked
            };
            assert!(are_unpacked()[0], "{holds:?}");
            let begun = Instant::now();
            while are_unpacked().contains(&true) {
                assert!(begun.elapsed() < Duration::from_secs(60), "{holds:?}");
            }
            // The card needs no more help, and so a film leaves the next ones to it.
            assert!(!came.readers.are_here(), "{holds:?}");
        }
    }
}

/// LINE-17, LINE-19: so it does where a track lays two of them over each other, one of which fades.
#[test]
fn a_gpu_lays_pictures_in_blocks_over_each_other() {
    lays_over_each_other(TEXTURES.iter().map(|kinds| Holds::Blocks(kinds)));
}

/// The same for those in planes.
#[test]
fn a_gpu_lays_pictures_in_planes_over_each_other() {
    lays_over_each_other(planes().step_by(3));
}

fn lays_over_each_other(films: impl Iterator<Item = Holds> + Clone) {
    for gpu in gpus() {
        let mut gpu = gpu.that_waits();
        for holds in films.clone() {
            let [(below, x), (above, y)] = [SIZE, [61, 130]].map(|size| Came::film(size, holds));
            let text = "(Video x :file \"a.mov\")\n(Video y :file \"b.mov\" :fit :cover)\n\
                (Timeline t (Track v (Clip x 0) (Clip y 0.03 :fade-in 0.06)))\n\
                (let [c (texture t.v (playhead t))] (generate (rel 1.0) (fn [p] (texel c p.px))))";
            let films = [x, y].map(|film| film.expect("it has pictures"));
            let without = played_on(SIZE, text, films.clone(), None);
            let are_unpacked = || {
                let placed =
                    [&below, &above].map(|of| std::mem::take(&mut *of.placed.lock().unwrap()));
                placed
                    .iter()
                    .flatten()
                    .filter(|placed| placed.is_unpacked())
                    .count()
            };
            assert!(are_unpacked() > 0);
            assert!(
                played_on(SIZE, text, films, Some(&mut gpu)) == without,
                "{holds:?}"
            );
            assert_eq!(are_unpacked(), 0, "{holds:?}");
        }
    }
}

/// The same where the CPU unpacks it: a texel of the raster shows very many of the picture, there are more textures than
/// any film has, or a part of the program that the CPU computes reads it.
#[test]
fn the_cpu_unpacks_a_picture_in_blocks_where_it_has_to() {
    const READS: &str = "(generate (rel 1.0) (fn [p] (texel c p.px)))";
    const BOTH: &str =
        "(let [b (texel c.b (ivec2 0 0))] (generate (rel 1.0) (fn [p] (* b (texel c.r p.px)))))";
    const MANY: &[Kind] = &[Kind::Colours, Kind::Opacity, Kind::Opacity];
    let films = [
        ([3, 2], [400, 300], TEXTURES[0], READS),
        (SIZE, [64, 40], MANY, READS),
        (SIZE, SIZE, TEXTURES[3], BOTH),
        (SIZE, SIZE, TEXTURES[1], "c"),
    ];
    let in_blocks =
        films.map(|(raster, size, kinds, body)| (raster, size, Holds::Blocks(kinds), body));
    let in_planes = planes().flat_map(|holds| {
        [
            ([3, 2], [400, 300], holds, READS),
            (SIZE, [400, 300], holds, BOTH),
            (SIZE, SIZE, holds, "c"),
        ]
    });
    let films: Vec<_> = in_blocks.into_iter().chain(in_planes).collect();
    for mut gpu in gpus() {
        for &(raster, size, holds, body) in &films {
            let (came, film) = Came::film(size, holds);
            let text = format!("(Video x :file \"a.mov\")\n(let [c (texture x)] {body})");
            let without = played_on(raster, &text, film.clone(), None);
            came.placed.lock().unwrap().clear();
            let with = played_on(raster, &text, film.clone(), Some(&mut gpu));
            assert!(with == without, "{text}");
            let placed = std::mem::take(&mut *came.placed.lock().unwrap());
            assert!(placed.iter().all(|placed| placed.is_unpacked()), "{text}");
            let slowly = played_on(raster, &text, film, Some(&mut StepByStep::default()));
            assert!(slowly == without, "{text}");
        }
    }
}
