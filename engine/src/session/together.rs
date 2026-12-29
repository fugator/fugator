//! Islands whose ticks begin at one time compute at the same time (ISLAND-04): no such tick reads what another one of them
//! sends (ISLAND-03), so they give the same as one after the other. What they give is told in their order behind them.

use std::ops::Deref;
use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use super::hands::Hands;
use super::{Begun, Reckoned, Running, Version};
use crate::drawing::Drawing;
use crate::island::Moment;
use crate::kernel::{self, Blocks, By, Computed, Device, Kept, Kernel, Outside, Refusal};
use crate::port::Post;
use crate::row;

/// What computes them.
pub(super) struct Together<'h, 's, 'e, 'v> {
    pub(super) hands: &'h mut Hands<'s, 'e>,
    pub(super) version: Lent<'s, 'v>,
    pub(super) with: &'s dyn Lends,
}

/// The version that they compute, as several threads have it.
#[derive(Clone)]
pub(super) enum Lent<'s, 'v> {
    /// It stays longer than the threads.
    For(&'s Version<'v>),
    Shared(Arc<Version<'v>>),
}

impl<'v> Deref for Lent<'_, 'v> {
    type Target = Version<'v>;

    fn deref(&self) -> &Version<'v> {
        match self {
            Lent::For(version) => version,
            Lent::Shared(version) => version,
        }
    }
}

/// What computes, for several threads: a device does one thing after the other, and what an island computes on the CPU does
/// not wait for it.
pub(super) struct Processors<'d> {
    blocks: Blocks,
    device: Option<Mutex<&'d mut (dyn Device + 'd)>>,
}

impl<'d> Processors<'d> {
    pub(super) fn of(by: By<'d>) -> Self {
        let blocks = by.on_the_cpu();
        let device = match by {
            By::Device(device) => Some(Mutex::new(device)),
            By::Cpu(_) => None,
        };
        Processors { blocks, device }
    }
}

/// Someone who has them.
pub(super) trait Lends: Sync {
    /// What one thread uses.
    fn lends(&self) -> Loan<'_>;
}

impl Lends for Processors<'_> {
    fn lends(&self) -> Loan<'_> {
        let device = self
            .device
            .as_ref()
            .map(|device| Box::new(Borrowed(device)));
        Loan {
            blocks: self.blocks,
            device: device.map(|device| device as Box<dyn Device>),
        }
    }
}

pub(super) struct Loan<'p> {
    blocks: Blocks,
    device: Option<Box<dyn Device + 'p>>,
}

impl Loan<'_> {
    pub(super) fn by(&mut self) -> By<'_> {
        match &mut self.device {
            Some(device) => By::Device(&mut **device),
            None => By::Cpu(self.blocks),
        }
    }
}

/// The device, for as long as one thing takes.
struct Borrowed<'p, 'd>(&'p Mutex<&'d mut (dyn Device + 'd)>);

impl<'d> Borrowed<'_, 'd> {
    fn device(&self) -> MutexGuard<'_, &'d mut (dyn Device + 'd)> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Device for Borrowed<'_, '_> {
    fn texels(
        &mut self,
        kernel: &Kernel,
        sides: &[u32],
        outside: Outside<'_>,
    ) -> Result<kernel::Given, Refusal> {
        self.device().texels(kernel, sides, outside)
    }

    fn keep(
        &mut self,
        kernel: &Kernel,
        sides: &[u32],
        outside: Outside<'_>,
    ) -> Result<Kept, Refusal> {
        self.device().keep(kernel, sides, outside)
    }

    fn draw(&mut self, drawing: &Drawing<'_>) -> Result<Vec<Computed>, Refusal> {
        self.device().draw(drawing)
    }

    fn takes_channels(&self) -> bool {
        self.device().takes_channels()
    }
}

/// Which of the islands other threads compute at this time, and the number of the thread; none where that is no gain.
pub(super) fn shares(running: &[Running], now: Moment, by: &By<'_>) -> Option<Vec<Option<usize>>> {
    let Blocks {
        threads, beside, ..
    } = by.on_the_cpu();
    let is_long = |of: &Running| of.moment() == now && of.takes >= beside;
    if threads < 2 || running.iter().filter(|of| is_long(of)).nth(1).is_none() {
        return None;
    }
    // The first of them stays here with all that take next to no time.
    let mut others = (0..threads - 1).cycle();
    let mut is_first = true;
    let shares = running.iter().map(|of| {
        let goes = is_long(of) && !std::mem::take(&mut is_first);
        goes.then(|| others.next()).flatten()
    });
    Some(shares.collect())
}

type Given = Result<Reckoned, &'static str>;

impl<'s> Together<'_, 's, '_, 's> {
    /// Computes the ticks of these islands that have begun, each where it is said.
    pub(super) fn reckon(
        self,
        run: u64,
        running: &mut Vec<Running>,
        begun: &[Option<Begun>],
        shares: &[Option<usize>],
        (post, mut by): (&mut Post, By<'_>),
    ) -> Vec<Option<Given>> {
        let Together {
            hands,
            version,
            with,
        } = self;
        let shared = Arc::new(std::mem::take(post));
        let mut there: Vec<Option<Running>> = running.drain(..).map(Some).collect();
        let mut given: Vec<Option<Given>> = there.iter().map(|_| None).collect();
        let (says, said) = channel();
        let ticks = begun.iter().zip(shares).enumerate();
        let mut here = Vec::new();
        for (k, begun, share) in ticks.filter_map(|(k, (of, share))| Some((k, (*of)?, *share))) {
            let Some(hand) = share else {
                here.push((k, begun));
                continue;
            };
            let mut island = there[k].take().expect("each stands there once");
            let (version, post, says) = (version.clone(), Arc::clone(&shared), says.clone());
            let work = move || {
                let mut loan = with.lends();
                let given = island.reckons(&version, run, &begun, &post, loan.by(), true);
                row::a_tick_is_over();
                drop(post);
                // Who has asked for it waits for it.
                let _ = says.send((k, island, given));
            };
            hands.does(hand, Box::new(work));
        }
        drop(says);
        for (k, begun) in here {
            let island = there[k].as_mut().expect("it has stayed here");
            given[k] = Some(island.reckons(&version, run, &begun, &shared, by.again(), true));
        }
        for (k, island, of) in said {
            (there[k], given[k]) = (Some(island), Some(of));
        }
        let all = there.into_iter();
        running.extend(all.map(|of| of.expect("another thread of the engine has failed")));
        *post = Arc::into_inner(shared).expect("each has given it back");
        given
    }
}
