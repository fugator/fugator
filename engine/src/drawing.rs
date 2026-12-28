//! What a device draws in the place of the CPU (ADR-0181): the shapes of a `draw` or a `draw-strokes` (`77-draw`), each
//! with its own colours, onto a raster of `Color`. The CPU has built the shapes; the device says which probes they cover
//! and mixes their colours there.

use std::fmt;

use crate::Texels;
use crate::draw::Drawn;
use crate::kernel::Slice;

pub use crate::draw::{Sheet, TILE};

/// A drawing before a device draws it.
pub struct Drawing<'a> {
    /// How many texels the target has to each side.
    pub sides: [u32; 2],
    /// The texels of the target before: a raster of `Float` for each part of their colours. None where all have one
    /// colour, which stands in the [`Sheet`].
    pub before: Option<[Slice<'a>; 4]>,
    drawn: Drawn<'a>,
    threads: usize,
    on_the_cpu: &'a dyn Fn() -> Result<Vec<Texels>, String>,
}

impl fmt::Debug for Drawing<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut drawing = f.debug_struct("Drawing");
        drawing.field("sides", &self.sides).finish_non_exhaustive()
    }
}

impl<'a> Drawing<'a> {
    pub(crate) fn new(
        drawn: Drawn<'a>,
        (sides, before): ([u32; 2], Option<[Slice<'a>; 4]>),
        threads: usize,
        on_the_cpu: &'a dyn Fn() -> Result<Vec<Texels>, String>,
    ) -> Drawing<'a> {
        Drawing {
            sides,
            before,
            drawn,
            threads,
            on_the_cpu,
        }
    }

    /// The same onto these texels.
    pub fn onto(&self, before: Option<[Slice<'a>; 4]>) -> Drawing<'a> {
        Drawing {
            sides: self.sides,
            before,
            ..*self
        }
    }

    /// The shapes in numbers; none where a device that computes in binary32 leaves the drawing to the CPU.
    pub fn sheet(&self) -> Option<Sheet> {
        self.drawn.sheet(self.threads)
    }

    /// What the CPU gives, which a comparison asks for: a raster for each part of the colours.
    pub fn on_the_cpu(&self) -> Result<Vec<Texels>, String> {
        (self.on_the_cpu)()
    }

    /// Whether some probe of the texel in this column and row lies so near an edge of a shape that a device may see it on
    /// the other side (GPU-90).
    pub fn is_near_an_edge(&self, texel: [usize; 2]) -> bool {
        self.drawn.is_near_an_edge(texel)
    }
}
