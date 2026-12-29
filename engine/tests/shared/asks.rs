//! A host that asks what a program costs while it runs.

use std::ops::ControlFlow;
use std::sync::Arc;

use fugator::cost::Gathered;
use fugator::mode::Mode;
use fugator::play::{Host, Incoming, Seen};
use fugator::{Finding, Tick};

pub const TICKS: usize = 120;

/// Who asks what a program costs from this tick on and up to that one.
pub struct Asks {
    from: usize,
    to: usize,
    /// How many ticks there are, and whether someone looks at the values, too.
    pub many: usize,
    pub values: bool,
    pub told: Vec<Option<Arc<Gathered>>>,
    pub ticks: Vec<Tick>,
}

impl Asks {
    pub fn from_to(from: usize, to: usize) -> Asks {
        Asks {
            from,
            to,
            many: TICKS,
            values: false,
            told: Vec::new(),
            ticks: Vec::new(),
        }
    }
}

impl Host for Asks {
    fn begins(&mut self, _: &[Finding]) {}

    fn comes_in(&mut self, k: u64) -> Option<Vec<Incoming>> {
        (k < 2 * self.many as u64).then(Vec::new)
    }

    fn judged(&mut self, _: u64, _: &Incoming, _: &str, _: Result<(), &'static str>) {}

    fn mode(&self) -> Mode {
        Mode::Develop
    }

    fn looks(&self) -> bool {
        true
    }

    fn watches(&self) -> bool {
        self.values
    }

    fn measures(&self) -> bool {
        (self.from..self.to).contains(&self.ticks.len())
    }

    fn sees(&mut self, seen: Seen) {
        self.told.push(seen.costs);
    }

    fn gives(&mut self, tick: Tick) -> ControlFlow<()> {
        self.ticks.push(tick);
        ControlFlow::Continue(())
    }
}
