//! A device that takes for granted that it can draw what it is given, and says only when the tick ends that it could not: then the
//! tick begins again (`Device::was_wrong`).

use fugator::Texels;
use fugator::drawing::Drawing;
use fugator::kernel::{Computed, Device, Given, Kernel, Outside, Refusal};

use crate::device::StepByStep;

/// A device that draws. Where the tick can begin again, some of its pictures are wrong, or it says so of all ticks.
#[derive(Default)]
pub struct Trusts {
    kernels: StepByStep,
    is_always_wrong: bool,
    one_of: Option<usize>,
    /// In which of the ticks that have begun it is gone as that ends, if in any.
    pub goes_in: Option<usize>,
    can_begin_again: bool,
    is_wrong: bool,
    /// How many ticks have begun, how many of these again, and how many drawings there were.
    pub begun: usize,
    pub again: usize,
    drawn: usize,
}

impl Trusts {
    /// Every tick is wrong at first, or of so many drawings that nobody asks about one, if any.
    pub fn new(is_always_wrong: bool, one_of: Option<usize>) -> Trusts {
        Trusts {
            is_always_wrong,
            one_of,
            ..Trusts::default()
        }
    }
}

impl Device for Trusts {
    fn texels(
        &mut self,
        kernel: &Kernel,
        sides: &[u32],
        outside: Outside<'_>,
    ) -> Result<Given, Refusal> {
        self.kernels.texels(kernel, sides, outside)
    }

    fn draw(&mut self, drawing: &Drawing<'_>) -> Result<Vec<Computed>, Refusal> {
        self.drawn += 1;
        let mut parts = drawing.on_the_cpu().map_err(Refusal::Lost)?;
        let is_one = |one_of| self.drawn.is_multiple_of(one_of);
        if self.can_begin_again && self.one_of.is_some_and(is_one) {
            self.is_wrong = true;
            for part in &mut parts {
                if let Texels::Float(numbers) = part {
                    numbers.fill(0.375);
                }
            }
        }
        Ok(parts.into_iter().map(Computed::Here).collect())
    }

    fn draws(&self) -> bool {
        self.is_always_wrong || self.drawn > 0
    }

    fn begins_a_tick(&mut self, can_begin_again: bool) {
        self.begun += 1;
        self.can_begin_again = can_begin_again;
        self.is_wrong = can_begin_again && self.is_always_wrong;
    }

    fn end_a_tick(&mut self) -> Result<(), String> {
        match self.goes_in == Some(self.begun) {
            true => Err("gone".into()),
            false => Ok(()),
        }
    }

    fn was_wrong(&mut self) -> bool {
        assert!(self.can_begin_again);
        self.again += usize::from(self.is_wrong);
        std::mem::take(&mut self.is_wrong)
    }
}
