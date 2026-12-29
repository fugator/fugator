//! Islands whose ticks begin at one time compute at the same time (ISLAND-04): no such tick reads what another one of them
//! sends (ISLAND-03), so they give the same as one after the other. What they give is told in their order behind them.

use std::ops::Deref;
use std::sync::Arc;
use std::sync::mpsc::channel;

use super::hands::Hands;
use super::{Begun, Reckoned, Running, Version};
use crate::island::Moment;
use crate::kernel::{Blocks, By};
use crate::port::{Owner, Post};
use crate::row;

/// What computes them.
pub(super) struct Together<'h, 's, 'e, 'v> {
    pub(super) hands: &'h mut Hands<'s, 'e>,
    pub(super) version: Lent<'s, 'v>,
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

/// Which of the islands other threads compute at this time, and the number of the thread; none where that is no gain.
pub(super) fn shares(running: &[Running], now: Moment, by: &By<'_>) -> Option<Vec<Option<usize>>> {
    let Blocks {
        threads, beside, ..
    } = by.on_the_cpu();
    let is_long = |of: &Running| of.moment() == now && of.takes >= beside;
    if threads < 2 || running.iter().filter(|of| is_long(of)).nth(1).is_none() {
        return None;
    }
    // `main` stays here with the device: no other island makes a raster yet (box `island-rasters`). Where it takes next to no
    // time, the first of the others stays, too.
    let is_main = |of: &Running| of.owner == Owner::Main;
    let mut one_stays = !running.iter().any(|of| is_main(of) && is_long(of));
    let mut others = (0..threads - 1).cycle();
    let shares = running.iter().map(|of| {
        let goes = is_long(of) && !is_main(of) && !std::mem::take(&mut one_stays);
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
        let Together { hands, version } = self;
        let blocks = by.on_the_cpu();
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
                let given = island.reckons(&version, run, &begun, &post, By::Cpu(blocks), true);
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
