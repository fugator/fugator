//! What a device draws in the place of the CPU (ADR-0184): the shapes of a `draw` or a `draw-strokes` (`77-draw`) and
//! texts (`96-lettering`) onto the fields of a target. The CPU has built the shapes; the device says which probes they
//! cover and mixes their values there.

use std::cell::Cell;
use std::fmt;

use crate::Texels;
use crate::draw::{Drawn, MOST_ENTRIES};
use crate::kernel::{Kernel, Kind, Outside, Raster, Slice};

pub use crate::draw::{Are, FOR_THE_DEVICE, OF_A_TRIANGLE, Sheet, TILE};

/// So many steps for the values of texels the CPU makes in about a second, and no longer than that it draws in a tick in the
/// place of a device ([`Drawing::is_light`]).
pub(crate) const A_SECOND: f64 = 2147483648.0;

/// For so many of them counts a step of `:fragment`, for which the CPU walks through the program, and a number that a shape
/// has in a texel.
const OF_A_STEP: usize = 8;
const OF_A_NUMBER: usize = 4;

/// A drawing before a device draws it.
pub struct Drawing<'a> {
    /// How many texels the target has to each side.
    pub sides: [u32; 2],
    /// The fields of the target into which a value mixes.
    pub fields: Vec<Mixes>,
    /// The texels of the target before: a raster for each part of each field, and then one for their depths where it has
    /// some. Those of which all texels have the same stand in the [`Sheet`] in place of here. Where some tiles keep the last
    /// picture, all parts of that follow.
    pub before: Vec<Slice<'a>>,
    /// What gives the value of a shape in a texel, where the program says it.
    pub fragment: Option<Fragment<'a>>,
    /// The corners of its triangles, where the device has them already. Then these are not among the shapes in the [`Sheet`]: the
    /// device says itself what each of them covers.
    pub corners: Option<Corners<'a>>,
    drawn: Drawn<'a>,
    threads: usize,
    steps: &'a Steps,
    compares: Compares<'a>,
}

/// What a comparison asks for: what the CPU gives, and whether a probe of this texel lies near an edge.
#[derive(Clone, Copy)]
pub(crate) struct Compares<'a> {
    pub(crate) on_the_cpu: &'a dyn Fn() -> Result<Vec<Texels>, String>,
    pub(crate) is_near_an_edge: &'a dyn Fn([usize; 2]) -> bool,
}

/// The corners of the triangles of a mesh, once for each instance.
#[derive(Clone, Debug)]
pub struct Corners<'a> {
    /// For each of the two or three numbers of a place those of all vertices of the first instance, then of the next.
    pub places: Vec<Slice<'a>>,
    /// The same for the four of a colour, where no `:fragment` gives the value of a texel.
    pub colors: Vec<Slice<'a>>,
    /// How many vertices each instance has, and how many instances there are. One vertex or two that are left belong to no
    /// triangle.
    pub of_each: usize,
    pub count: usize,
    /// The bits of what they are seen with: width by height of the target, the eye, the directions forward, to the right and up,
    /// how high the target is at the depth 1, `near` and `far`.
    pub view: Vec<u32>,
    /// Whether the CPU has room for them, so that it can draw while the device gets ready.
    pub(crate) can_come: bool,
}

impl<'a> Corners<'a> {
    pub fn triangles(&self) -> usize {
        self.of_each / 3 * self.count
    }

    /// The same with each of these rasters as this gives it.
    pub fn with(&self, of: impl Fn(Slice<'a>) -> Slice<'a>) -> Corners<'a> {
        Corners {
            places: self.places.iter().map(|&texels| of(texels)).collect(),
            colors: self.colors.iter().map(|&texels| of(texels)).collect(),
            view: self.view.clone(),
            ..*self
        }
    }
}

/// How the values of a field mix into its texels, and of how many parts they are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mixes {
    /// A colour: four numbers, which its raster holds in binary16 (RASTER-50).
    AsAColor,
    /// So many numbers, which mix in each probe of a texel (DRAW-40).
    AsNumbers(usize),
    /// So many parts of this type that do not mix: those at the middle of the texel (DRAW-44).
    Never(usize, Kind),
}

impl Mixes {
    pub fn parts(self) -> usize {
        match self {
            Mixes::AsAColor => 4,
            Mixes::AsNumbers(parts) | Mixes::Never(parts, _) => parts,
        }
    }

    /// The type of its parts.
    pub fn kind(self) -> Kind {
        match self {
            Mixes::AsAColor | Mixes::AsNumbers(_) => Kind::Float,
            Mixes::Never(_, kind) => kind,
        }
    }
}

/// `:fragment` (DRAW-34, DRAW-65): a kernel, of which each texel that a shape covers is a lane. It gives the parts of the
/// value that mixes into the target there.
#[derive(Clone, Copy, Debug)]
pub struct Fragment<'a> {
    pub kernel: &'a Kernel,
    pub outside: Outside<'a>,
    /// For the first rasters from outside what stands for the texel of the lane ([`crate::kernel::Step::Texel`]); none for one
    /// of which no such texel is read, and all behind these are such.
    pub takes: &'a [Option<Takes>],
}

/// What stands for the texel of a raster in a texel that a shape covers. The raster has a number for each vertex of all
/// instances of a mesh, or one for each instance or element; what of them belongs to a shape, its numbers in the [`Sheet`]
/// say.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Takes {
    /// The number between those of the three corners (DRAW-35).
    Between,
    /// That of the first corner, of a field that does not mix.
    First,
    /// A part of the point of a stroke (DRAW-65): four of its colour, the share, and three of the normal.
    Point(usize),
    /// That of the instance or the element.
    Element,
}

/// The steps that the values of the shapes take.
#[derive(Debug)]
pub(crate) struct Steps {
    /// How many `:fragment` makes at most in a texel for each shape that covers it.
    pub(crate) of_a_hit: u64,
    /// How many numbers the shape has there.
    pub(crate) numbers: usize,
    /// How many all of them may make, and how many they make at most, once the [`Sheet`] is there.
    pub(crate) most: u64,
    pub(crate) made: Cell<u64>,
    /// How many the CPU may still make in this tick for the [`Sheet`]s of its drawings, and how many it makes for this one.
    pub(crate) most_for_the_sheet: u64,
    pub(crate) for_the_sheet: Cell<u64>,
    /// How many the CPU may still make in this tick in the place of a device, and how many it makes for this drawing, once
    /// the device has asked.
    pub(crate) left: f64,
    pub(crate) takes: Cell<f64>,
}

impl fmt::Debug for Drawing<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut drawing = f.debug_struct("Drawing");
        drawing.field("sides", &self.sides).finish_non_exhaustive()
    }
}

impl<'a> Drawing<'a> {
    pub(crate) fn new(
        (drawn, fragment, corners): (Drawn<'a>, Option<Fragment<'a>>, Option<Corners<'a>>),
        (sides, fields, before): ([u32; 2], Vec<Mixes>, Vec<Slice<'a>>),
        threads: usize,
        steps: &'a Steps,
        compares: Compares<'a>,
    ) -> Drawing<'a> {
        Drawing {
            sides,
            fields,
            before,
            fragment,
            corners,
            drawn,
            threads,
            steps,
            compares,
        }
    }

    /// The same onto these texels, with these rasters for what `:fragment` takes from outside and these corners.
    pub fn with(
        &self,
        before: Vec<Slice<'a>>,
        rasters: &'a [Raster<'a>],
        corners: Option<Corners<'a>>,
    ) -> Drawing<'a> {
        let fragment = self.fragment.map(|of| Fragment {
            outside: Outside {
                rasters,
                ..of.outside
            },
            ..of
        });
        Drawing {
            fields: self.fields.clone(),
            before,
            fragment,
            corners,
            ..*self
        }
    }

    /// The shapes in numbers; none where a device that computes in binary32 leaves the drawing to the CPU.
    pub fn sheet(&self) -> Option<Sheet> {
        let steps = self.drawn.steps() as u64;
        if steps > self.steps.most_for_the_sheet {
            return None;
        }
        self.steps.for_the_sheet.set(steps);
        let sheet = self.drawn.sheet(self.threads)?;
        (self.makes(sheet.entries) <= self.steps.most).then_some(sheet)
    }

    /// The same where the device has the corners of its triangles: it makes what the sheet says of these, with room for so many
    /// parts in the lists of all tiles.
    pub fn sheet_beside(&self, entries: usize) -> Option<Sheet> {
        let sheet = self.drawn.sheet_without_shapes(entries)?;
        (self.makes(entries) <= self.steps.most).then_some(sheet)
    }

    /// For how many parts of shapes in the lists of all tiles there can be room.
    pub fn most_entries(&self) -> usize {
        let steps = self.steps.of_a_hit.saturating_mul((TILE * TILE) as u64);
        let most = self.steps.most.checked_div(steps).unwrap_or(u64::MAX);
        usize::try_from(most).map_or(MOST_ENTRIES, |most| most.min(MOST_ENTRIES))
    }

    /// How many steps the texels make where the lists name so many parts of shapes, which counts for this drawing.
    pub fn makes(&self, entries: usize) -> u64 {
        let hits = (entries * TILE * TILE) as u64;
        let made = hits.saturating_mul(self.steps.of_a_hit);
        self.steps.made.set(made);
        made
    }

    /// Whether the CPU draws it, with all that it draws in this tick in the place of a device, in less than about a second.
    /// Only such a drawing may a device that is not ready yet leave to it ([`crate::kernel::Refusal::NotYet`]): for any other
    /// one it is better to wait until the device is ready.
    pub fn is_light(&self) -> bool {
        if let Some(corners) = &self.corners {
            // Once they have come it asks again.
            return corners.can_come;
        }
        let of_a_hit = usize::try_from(self.steps.of_a_hit).unwrap_or(usize::MAX);
        let of_a_hit = of_a_hit.saturating_mul(OF_A_STEP);
        let of_a_hit = of_a_hit.saturating_add(self.steps.numbers * OF_A_NUMBER);
        let takes = self.drawn.takes(of_a_hit);
        self.steps.takes.set(takes);
        takes <= self.steps.left
    }

    /// Whether the target has depths (DRAW-47). Then the device gives them, too, behind the parts of the fields.
    pub fn has_depths(&self) -> bool {
        self.drawn.has_depths
    }

    /// What its shapes are.
    pub fn are(&self) -> Are {
        self.drawn.are()
    }

    /// Whether the value of some stroke hangs on the place of its centre line to which a texel belongs (DRAW-65).
    pub fn needs_the_place(&self) -> bool {
        self.drawn.needs_places()
    }

    /// What the CPU gives, which a comparison asks for: a raster for each part of each field, and then the depths.
    pub fn on_the_cpu(&self) -> Result<Vec<Texels>, String> {
        (self.compares.on_the_cpu)()
    }

    /// Whether some probe of the texel in this column and row lies so near an edge of a shape that a device may see it on
    /// the other side (GPU-90).
    pub fn is_near_an_edge(&self, texel: [usize; 2]) -> bool {
        (self.compares.is_near_an_edge)(texel)
    }
}

#[cfg(test)]
mod tests {
    use super::Drawing;
    use crate::kernel::{Computed, Device, Given, Kernel, Outside, Refusal};
    use crate::{Outcome, Program, Recording, Size, run_on};

    /// A device that leaves each drawing to the CPU once it has its shapes. It keeps how many steps the CPU might make for them
    /// and how many it made.
    #[derive(Default)]
    struct Leaves(Vec<[u64; 2]>);

    impl Device for Leaves {
        fn texels(&mut self, _: &Kernel, _: &[u32], _: Outside<'_>) -> Result<Given, Refusal> {
            Err(Refusal::TooLarge)
        }

        fn draw(&mut self, drawing: &Drawing<'_>) -> Result<Vec<Computed>, Refusal> {
            assert!(drawing.sheet().is_some());
            let steps = drawing.steps;
            self.0
                .push([steps.most_for_the_sheet, steps.for_the_sheet.get()]);
            Err(Refusal::TooLarge)
        }
    }

    /// What one text takes, the next ones of the tick no longer have, also where the CPU draws it after all.
    #[test]
    fn the_texts_of_a_tick_share_their_steps() {
        let program = Program {
            text: "(text \"a\" :into (text \"bc\" :size 0.5 :into (text \"def\")))",
            size: Size::Of(64, 36),
        };
        let mut device = Leaves::default();
        let outcome = run_on(&program, &Recording::ticks(1), &mut device);
        assert!(matches!(outcome, Outcome::Values { .. }), "{outcome:?}");
        let of_each = &device.0;
        assert_eq!(of_each.len(), 3);
        assert!(of_each.iter().all(|&[_, made]| made > 0), "{of_each:?}");
        for both in of_each.windows(2) {
            assert_eq!(both[1][0], both[0][0] - both[0][1], "{of_each:?}");
        }
    }
}
