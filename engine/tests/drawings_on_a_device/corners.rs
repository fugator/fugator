//! Meshes whose instances are the texels of a raster on a device (ADR-0184): it computes `:vertex` too, and draws from what lies
//! there. The picture is the one that comes out without a device, also where the device leaves the drawing to the CPU after all.
//! What that is, is not stated here (AGENTS.md rule 30).

use std::any::Any;
use std::cell::Cell;
use std::rc::Rc;

use fugator::drawing::Drawing;
use fugator::kernel::{
    Beyond, Computed, Device, Given, Kept, Kernel, Kind, Outside, Raster, Refusal, Slice, There,
};
use fugator::{Outcome, Program, Recording, Size, Texels, run, run_on};

use super::scenes::Dice;

/// Texels that a device keeps, and how many times someone has asked for some of it.
#[derive(Debug)]
struct Mine {
    texels: Texels,
    read: Rc<Cell<usize>>,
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
        self.read.update(|read| read + 1);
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
    /// How many vertices each kernel over the vertices of several instances may give at most.
    most: usize,
    read: Rc<Cell<usize>>,
    /// How many drawings it was asked for with corners that it has, and how many with none.
    with_corners: usize,
    without: usize,
}

impl Keeps {
    fn new(does: Does) -> Keeps {
        Keeps {
            does,
            most: usize::MAX,
            read: Rc::default(),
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
        let mine = |texels| -> Rc<dyn There> {
            let read = Rc::clone(&self.read);
            Rc::new(Mine { texels, read })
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
    assert_eq!(device.read.get(), 0);
}

/// DRAW-20, DRAW-27, NUM-20: what the CPU orders or computes itself, and what has no triangle, lies here as before.
#[test]
fn what_a_device_cannot_give_to_the_bit_the_cpu_computes() {
    let there = ":vertex (fn [v i] (with v :pos (+ i (* 0.1 v.pos))))";
    for (corners, options, are_there) in [
        (6, there.to_string(), true),
        (7, there.to_string(), true),
        (2, there.to_string(), false),
        (6, format!("{there} :order (fn [i] i.x)"), false),
        (
            6,
            ":vertex (fn [v i] (with v :pos (+ i (* (sin i.x) v.pos))))".to_string(),
            false,
        ),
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
