//! Meshes whose instances are the texels of a raster on a device (ADR-0184): it computes `:vertex` too, and draws from what lies
//! there. The picture is the one that comes out without a device, also where the device leaves the drawing to the CPU after all.
//! What that is, is not stated here (AGENTS.md rule 30).

use std::any::Any;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

use fugator::drawing::Drawing;
use fugator::kernel::{
    Beyond, Computed, Device, Given, Kept, Kernel, Kind, Outside, Raster, Refusal, Slice, There,
};
use fugator::{Outcome, Program, Recording, Size, Texels, run, run_on};

use super::figure::{MOVES, figure};
use super::scenes::Dice;

/// Texels that a device keeps, and how many times someone has asked for some of it.
#[derive(Debug)]
struct Mine {
    texels: Texels,
    read: Arc<AtomicUsize>,
}

fn slice(texels: &Texels) -> Slice<'_> {
    match texels {
        Texels::Int(texels) => Slice::Int(texels),
        Texels::Float(texels) => Slice::Float(texels),
        Texels::Bool(texels) => Slice::Bool(texels),
        _ => unreachable!("a kernel gives numbers and bits alone"),
    }
}

impl There for Mine {
    fn kind(&self) -> Kind {
        slice(&self.texels).kind()
    }

    fn len(&self) -> usize {
        slice(&self.texels).len()
    }

    fn read(&self) -> Result<Texels, String> {
        self.read.fetch_add(1, Relaxed);
        Ok(self.texels.clone())
    }

    fn beyond(&self) -> Beyond {
        Beyond::of(&self.texels)
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// What the device does with a drawing whose corners it has. Any other one it leaves to the CPU.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Does {
    /// It draws what the CPU would draw.
    Draws,
    /// The same without a look at it: it gives an empty picture.
    GivesNothing,
    Refuses,
    /// It is not ready yet, neither for this one nor for the same drawing with the shapes of the CPU.
    IsNotReady,
}

/// Keeps all that it computes.
struct Keeps {
    does: Does,
    /// How many numbers in rasters have come to it from here.
    given: usize,
    /// How many vertices each kernel over the vertices of several instances may give at most.
    most: usize,
    read: Arc<AtomicUsize>,
    /// How many drawings it was asked for with corners that it has, and how many with none.
    with_corners: usize,
    without: usize,
}

impl Keeps {
    fn new(does: Does) -> Keeps {
        Keeps {
            does,
            given: 0,
            most: usize::MAX,
            read: Arc::default(),
            with_corners: 0,
            without: 0,
        }
    }
}

impl Device for Keeps {
    fn texels(
        &mut self,
        kernel: &Kernel,
        sides: &[u32],
        outside: Outside<'_>,
    ) -> Result<Given, Refusal> {
        let from_here = outside.rasters.iter().map(|raster| match raster.texels {
            Slice::There(_) => 0,
            here => here.len(),
        });
        self.given += from_here.sum::<usize>();
        let rasters = outside.rasters.iter();
        let rasters = rasters.map(|&raster| match raster.texels {
            Slice::There(there) => {
                let mine = there.as_any().downcast_ref::<Mine>();
                Raster {
                    texels: slice(&mine.expect("nobody else keeps any").texels),
                    ..raster
                }
            }
            _ => raster,
        });
        let outside = Outside {
            rasters: &rasters.collect::<Vec<_>>(),
            ..outside
        };
        let all = sides.iter().map(|&side| side as usize).product();
        if all > self.most {
            return Err(Refusal::TooLarge);
        }
        Ok(kernel.trace(sides, outside, 0..all).given)
    }

    fn keep(
        &mut self,
        kernel: &Kernel,
        sides: &[u32],
        outside: Outside<'_>,
    ) -> Result<Kept, Refusal> {
        let Given { texels, needed } = self.texels(kernel, sides, outside)?;
        let mine = |texels| -> Arc<dyn There> {
            let read = Arc::clone(&self.read);
            Arc::new(Mine { texels, read })
        };
        Ok(Kept {
            texels: texels.into_iter().map(mine).map(Computed::There).collect(),
            needed,
        })
    }

    fn draw(&mut self, drawing: &Drawing<'_>) -> Result<Vec<Computed>, Refusal> {
        let Some(corners) = &drawing.corners else {
            self.without += 1;
            return Err(match self.does {
                Does::IsNotReady if drawing.is_light() => Refusal::NotYet,
                _ => Refusal::TooLarge,
            });
        };
        self.with_corners += 1;
        let vertices = corners.of_each * corners.count;
        let mut columns = corners.places.iter().chain(&corners.colors);
        assert!(columns.all(|of| (of.kind(), of.len()) == (Kind::Float, vertices)));
        assert_eq!(
            corners.colors.len(),
            4 * usize::from(drawing.fragment.is_none())
        );
        match self.does {
            Does::Draws => {
                let sheet = drawing.sheet_beside(0).expect("it has one");
                let of_the_tiles = drawing.sides.map(|side| side.div_ceil(8) as usize);
                assert_eq!(sheet.tiles, of_the_tiles[0] * of_the_tiles[1]);
                assert!(sheet.made > sheet.tiles, "the parts lie before the tiles");
                let parts = drawing.on_the_cpu().map_err(Refusal::Lost)?;
                Ok(parts.into_iter().map(Computed::Here).collect())
            }
            Does::GivesNothing => {
                let texels = drawing.sides.iter().product::<u32>() as usize;
                let kinds = drawing
                    .fields
                    .iter()
                    .flat_map(|of| vec![of.kind(); of.parts()]);
                let kinds = kinds.chain(drawing.has_depths().then_some(Kind::Float));
                let empty = kinds.map(|kind| match kind {
                    Kind::Int => Texels::Int(vec![0; texels]),
                    Kind::Float => Texels::Float(vec![0.0; texels]),
                    Kind::Bool => Texels::Bool(vec![false; texels]),
                });
                Ok(empty.map(Computed::Here).collect())
            }
            Does::Refuses => Err(Refusal::TooLarge),
            Does::IsNotReady => Err(Refusal::NotYet),
        }
    }
}

/// Runs it with this device and without one, and what comes out is the same.
fn assert_the_same((text, size): (&str, Size), ticks: usize, device: &mut Keeps) {
    let program = Program { text, size };
    let recording = Recording::ticks(ticks);
    let with = run_on(&program, &recording, device);
    let without = run(&program, &recording);
    assert!(
        matches!(without, Outcome::Values { .. }),
        "{without:?}\n{text}"
    );
    // By what is shown, so that 0.0 and -0.0 are two.
    assert_eq!(format!("{with:?}"), format!("{without:?}"), "{text}");
}

/// DRAW-26, DRAW-29, DRAW-34, DRAW-41, ADR-0119: whether the device draws from the corners that it has, refuses that or is not
/// ready yet, the picture is the same.
#[test]
fn a_picture_is_the_same_wherever_its_corners_are() {
    for does in [Does::Draws, Does::Refuses, Does::IsNotReady] {
        let mut device = Keeps::new(does);
        for seed in 1..=120 {
            let (text, [width, height]) = Dice::new(seed).crowd();
            assert_the_same((&text, Size::Of(width, height)), 1, &mut device);
        }
        assert!(
            device.with_corners > 110,
            "{does:?}: {}",
            device.with_corners
        );
        let comes_again = does != Does::Draws;
        assert_eq!(
            device.without > 110,
            comes_again,
            "{does:?}: {}",
            device.without
        );
    }
}

/// A mesh of three corners or so many, for each instance, with these options of `draw`.
fn crowd(corners: usize, options: &str) -> String {
    let corner = |n: usize| format!("(V :pos (vec2 {}.0 {}.5))", n % 2, n % 3);
    let corners: Vec<String> = (0..corners).map(corner).collect();
    format!(
        "(defrecord V (pos Vec2))
         (let [n (+ (prev n 0.0) 1.0)
         ps (generate (rel 0.5) (fn [p] (vec2 (- p.uv.x (* 0.1 n)) (- p.uv.y 0.5))))]
         (draw (mesh [{}]) :instances ps {options}))",
        corners.join(" ")
    )
}

const SIZE: Size = Size::Of(16, 9);
const FRAGMENT: &str = ":fragment (fn [f i] (rgb f.pos.x i.y 0.5))";

/// ADR-0184 sentence 3: neither the instances nor the corners come to the CPU where the device draws.
#[test]
fn nothing_comes_to_the_cpu() {
    let mut device = Keeps::new(Does::GivesNothing);
    let text = crowd(
        6,
        &format!(":vertex (fn [v i] (with v :pos (+ i (* 0.1 v.pos)))) {FRAGMENT}"),
    );
    let program = Program {
        text: &text,
        size: SIZE,
    };
    let outcome = run_on(&program, &Recording::ticks(3), &mut device);
    assert!(matches!(outcome, Outcome::Values { .. }), "{outcome:?}");
    assert_eq!((device.with_corners, device.without), (3, 0));
    assert_eq!(device.read.load(Relaxed), 0);
}

/// DRAW-26, DRAW-29, DRAW-34, ADR-0119: a device also computes the corners of a mesh that has very many of them, whatever its
/// instances are. Where the mesh stands, it goes there once more after its first tick, and then no more.
#[test]
fn a_large_mesh_that_stands_goes_to_the_device_once() {
    let corners = 3 * 1500;
    let grows = ":vertex (fn [c i] (with c :pos (* t c.pos)))";
    let bends = ":vertex (fn [c i] (with c :pos (* (sin (+ t c.uv.x)) c.pos)))";
    let in_their_order = ":instances [1.0 0.0] :order (fn [i] i)";
    let stands = |instances: &str, options: &str| figure(corners / 3, instances, options);
    let moves = stands("", MOVES).replace("(- (* 2.0 y) 0.8)", "(- (* 2.0 y) t)");
    // How often the device has its corners in five ticks, and how often the mesh goes there.
    for (text, with_corners, goes) in [
        (stands("", MOVES), 5, 2),
        (stands(":instances [0.0 1.0]", MOVES), 5, 2),
        (stands(":instances [0.0]", grows), 5, 2),
        // It is another one in each tick.
        (moves, 5, 5),
        // What nothing moves is worth it once it stands there.
        (stands("", ""), 4, 1),
        (stands(in_their_order, MOVES), 0, 0),
        // A card may be off by a last digit there.
        (stands("", bends), 0, 0),
    ] {
        let mut device = Keeps::new(Does::Draws);
        assert_the_same((&text, SIZE), 5, &mut device);
        assert_eq!(device.with_corners, with_corners, "{text}");
        // Seven numbers for each corner, and those of the bones or the instances.
        assert_eq!(device.given / (7 * corners), goes, "{text}");
        assert!(device.given % (7 * corners) < 500, "{text}");
        for does in [Does::Refuses, Does::IsNotReady] {
            assert_the_same((&text, SIZE), 5, &mut Keeps::new(does));
        }
        // One that has no room for so many.
        let mut device = Keeps::new(Does::Draws);
        device.most = corners - 1;
        assert_the_same((&text, SIZE), 3, &mut device);
    }
    // A mesh of few corners the CPU draws, as before.
    let mut device = Keeps::new(Does::Draws);
    assert_the_same((&figure(100, "", MOVES), SIZE), 3, &mut device);
    assert_eq!((device.with_corners, device.given), (0, 0));
}

/// IF-02: a device wants all that a slot reads from outside before it begins. Where a port has no value yet, the CPU draws, as
/// perhaps nothing needs that.
#[test]
fn what_nothing_needs_may_lack_a_value() {
    let port = "(defisland a :tick 60 :out [(w Float :init (at! [0.5] 3))]
        (let [m (+ (prev m 0) 1)] (if (> m 3) (send 0.2 -> w) (nothing))))";
    let vertex =
        ":vertex (fn [c i] (with c :pos (if (> c.a 99) (* (port a w) c.pos) (* t c.pos))))";
    let fragment = ":fragment (fn [f i] (if (> f.uv.x 99.0) (rgb (port a w) 0.0 0.0) ";
    let moves = ":vertex (fn [v i] (with v :pos (if (> v.pos.x 99.0) (* (port a w) i) (+ i (* 0.1 v.pos)))))";
    let reads = figure(1500, "", MOVES).replace(":fragment (fn [f i] ", fragment);
    for text in [
        figure(1500, "", vertex),
        figure(1500, ":instances [0.0 1.0]", vertex),
        reads.replace("t))))", "t)))))"),
        crowd(6, &format!("{moves} {FRAGMENT}")),
    ] {
        let text = format!("{port} {text}");
        let mut device = Keeps::new(Does::Draws);
        assert_the_same((&text, SIZE), 6, &mut device);
        // The port has a value from the fifth tick on.
        assert_eq!(device.with_corners, 2, "{text}");
    }
}

/// GPU-05, DRAW-29, NUM-20: a `:vertex` that a card would only come near to is computed here, also where it reads what lies there.
#[test]
fn what_lies_there_comes_here_for_the_corners() {
    for pos in [
        "(vec2 (sample field c.uv) 0.0)",
        "(vec2 (texel field (ivec2 c.a c.b)) 0.0)",
        "(vec2 0.1 (match (texel tones (ivec2 c.a c.b)) ((Rot) 0.2) ((Blau) t)))",
        "(vec2 (sample field c.uv) (match (texel tones (ivec2 c.a c.b)) ((Rot) i) ((Blau) 0.3)))",
    ] {
        let vertex = format!(":vertex (fn [c i] (with c :pos (+ c.pos (* (sin t) {pos}))))");
        let text = figure(1500, ":instances [0.0 1.0]", &vertex);
        let text = text.replace(
            "(defrecord Bone",
            "(defenum Tone (Rot) (Blau)) (defrecord Bone",
        );
        let text = text.replace(
            "bones (bounded",
            "field (generate (rel 0.5) (fn [p] (* t p.uv.x)))
             tones (generate (rel 0.5) (fn [p] (if (< p.uv.x t) (Rot) (Blau))))
             bones (bounded",
        );
        let mut device = Keeps::new(Does::Draws);
        assert_the_same((&text, SIZE), 3, &mut device);
        assert_eq!(device.with_corners, 0, "{text}");
        assert!(device.read.load(Relaxed) > 0, "{text}");
    }
}

/// DRAW-20, DRAW-27, NUM-20: what the CPU orders or computes itself, and what has no triangle, lies here as before.
#[test]
fn what_a_device_cannot_give_to_the_bit_the_cpu_computes() {
    let there = ":vertex (fn [v i] (with v :pos (+ i (* 0.1 v.pos))))";
    let pos = |pos: &str| format!(":vertex (fn [v i] (with v :pos {pos}))");
    for (corners, options, are_there) in [
        (6, there.to_string(), true),
        (7, there.to_string(), true),
        (2, there.to_string(), false),
        (6, format!("{there} :order (fn [i] i.x)"), false),
        (6, pos("(+ i (* (sin i.x) v.pos))"), false),
        // A card may be off by a last digit there.
        (6, pos("(+ i (/ v.pos (+ i.x 3.0)))"), false),
        (6, pos("(+ i (* (sqrt (abs i.x)) v.pos))"), false),
    ] {
        let text = crowd(corners, &format!("{options} {FRAGMENT}"));
        let mut device = Keeps::new(Does::Draws);
        assert_the_same((&text, SIZE), 2, &mut device);
        assert_eq!(device.with_corners, 2 * usize::from(are_there), "{text}");
    }
    // One that has no room for so many vertices.
    let text = crowd(6, &format!("{there} {FRAGMENT}"));
    let mut device = Keeps::new(Does::Draws);
    device.most = 16 * 9;
    assert_the_same((&text, SIZE), 2, &mut device);
    assert_eq!(device.with_corners, 0);
}

/// ENUM-01, DRAW-26, DRAW-34: an enum of an instance and one of a vertex are numbers there, and here their cases again.
#[test]
fn an_enum_goes_the_same_way() {
    for (vertex, fragment) in [
        (
            "(match i.tone ((Rot) i.at) ((Blau) (vec2 0.1 0.2)))",
            "(rgb i.at.x 0.5 0.25)",
        ),
        (
            "i.at",
            "(match i.tone ((Rot) (rgb 1.0 0.5 0.0)) ((Blau) (rgb 0.0 f.pos.x 1.0)))",
        ),
        (
            "i.at",
            "(match f.tone ((Rot) (rgb 1.0 0.5 0.0)) ((Blau) (rgb 0.0 i.at.y 1.0)))",
        ),
    ] {
        let text = format!(
            "(defenum Tone (Rot) (Blau))
             (defrecord V (pos Vec2) (tone Tone))
             (defrecord I (at Vec2) (tone Tone))
             (let [is (generate (rel 0.5) (fn [p] (I :at (- p.uv 0.5) :tone (if (< p.uv.x 0.4) (Rot) (Blau)))))]
               (draw (mesh [(V :pos (vec2 0.0 0.5) :tone (Rot)) (V :pos (vec2 0.5 0.0) :tone (Rot)) (V :pos (vec2 0.0 0.0) :tone (Blau))])
                 :instances is :vertex (fn [v i] (with v :pos (+ v.pos {vertex}) :tone i.tone))
                 :fragment (fn [f i] {fragment})))"
        );
        for does in [Does::Draws, Does::Refuses, Does::IsNotReady] {
            let mut device = Keeps::new(does);
            assert_the_same((&text, SIZE), 1, &mut device);
            assert_eq!(device.with_corners, 1, "{does:?}: {text}");
        }
    }
}

/// ADR-0054: more triangles than the CPU may have at once. They count as no elements where they lie on the device, nor while the
/// CPU draws them only until this is ready. What comes to the CPU to stay there counts, but for what only its own steps take.
#[test]
fn only_what_stays_on_the_cpu_counts_as_elements() {
    for (does, columns, is_there) in [
        (Does::Draws, 400, true),
        (Does::IsNotReady, 400, true),
        (Does::Refuses, 1000, false),
    ] {
        let text = format!(
            "(defrecord I (at Vec2) (a Color) (b Color) (c Color))
             (let [is (generate (pixels {columns} 400) (fn [p] (I :at (- p.uv 0.5) :a (rgb p.uv.x 0.5 0.0)
                                                            :b (rgb 0.0 p.uv.y 0.0) :c (rgb 0.0 0.0 p.uv.x))))]
               (draw (mesh [(vec2 0.0 0.0) (vec2 0.00001 0.0) (vec2 0.0 0.00001)]) :instances is
                 :vertex (fn [v i] (+ v i.at)) :fragment (fn [f i] (+ i.a i.b i.c))))"
        );
        let program = Program {
            text: &text,
            size: SIZE,
        };
        let tick = Recording::ticks(1);
        let mut device = Keeps::new(does);
        let with = run_on(&program, &tick, &mut device);
        assert_eq!(device.with_corners, 1, "{does:?}");
        let has_too_many = |outcome: &Outcome| matches!(outcome, Outcome::Stop { reason, .. } if reason.contains("more elements"));
        assert!(has_too_many(&run(&program, &tick)), "{does:?}");
        assert_eq!(has_too_many(&with), !is_there, "{does:?}");
        assert_eq!(matches!(with, Outcome::Values { .. }), is_there, "{does:?}");
    }
}
