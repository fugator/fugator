//! Islands whose ticks begin at one time compute at the same time (ISLAND-04): no such tick reads what another one of them
//! sends (ISLAND-03), so they give the same as one after the other. What they give is told in their order behind them.

use std::ops::Deref;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;
use std::sync::mpsc::channel;
use std::thread;

use super::apart::Apart;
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
    /// Where a program plays, what goes on beside the others while they compute what comes behind it.
    pub(super) apart: Option<&'h mut Apart<'s, 'e>>,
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

/// Where a tick of an island that begins now is computed.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Share {
    /// After what comes before it by its name has been told, as on one thread; or none begins.
    InTurn,
    /// Before anything is told, here or on the thread of this number.
    Here,
    On(usize),
}

impl Share {
    pub(super) fn is_ahead(self) -> bool {
        self != Share::InTurn
    }
}

/// Where each of the islands is computed at this time; none where it is no gain that several threads do.
pub(super) fn shares(running: &[Running], now: Moment, by: &By<'_>) -> Option<Vec<Share>> {
    let Blocks {
        threads, beside, ..
    } = by.on_the_cpu();
    // Each tick of a block reads what the one before it has sent (ISLAND-22), so a block is computed in its turn.
    let is_ahead = |of: &Running| of.moment() == now && of.pulse.clock().block() == 1;
    let is_long = |of: &Running| is_ahead(of) && of.takes >= beside;
    // Some of the processors may compute what goes on beside all of these.
    let threads = threads.saturating_sub(running.iter().filter(|of| of.away.is_some()).count());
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
        match goes.then(|| others.next()).flatten() {
            Some(thread) => Share::On(thread),
            None if is_ahead(of) => Share::Here,
            None => Share::InTurn,
        }
    });
    Some(shares.collect())
}

/// What a tick has given, or the fault of the engine that it has met: that goes on where the tick is told, as if it had been
/// computed there.
pub(super) type Given = thread::Result<Result<Reckoned, &'static str>>;

pub(super) fn given_by(tick: impl FnOnce() -> Result<Reckoned, &'static str>) -> Given {
    catch_unwind(AssertUnwindSafe(tick))
}

impl<'s> Together<'_, 's, '_, 's> {
    /// Computes the ticks of these islands that have begun, each where it is said.
    pub(super) fn reckon(
        self,
        run: u64,
        running: &mut Vec<Running>,
        begun: &[Option<Begun>],
        shares: &[Share],
        (post, mut by): (&mut Post, By<'_>),
    ) -> Vec<Option<Given>> {
        let Together { hands, version, .. } = self;
        let blocks = by.on_the_cpu();
        let shared = Arc::new(std::mem::take(post));
        let mut there: Vec<Option<Running>> = running.drain(..).map(Some).collect();
        let mut given: Vec<Option<Given>> = there.iter().map(|_| None).collect();
        let (says, said) = channel();
        let ticks = begun.iter().zip(shares).enumerate();
        let mut here = Vec::new();
        for (k, begun, share) in ticks.filter_map(|(k, (of, share))| Some((k, of.clone()?, *share)))
        {
            let Share::On(hand) = share else {
                here.push((k, begun));
                continue;
            };
            let mut island = there[k].take().expect("each stands there once");
            let (version, post, says) = (version.clone(), Arc::clone(&shared), says.clone());
            let work = move || {
                let by = By::Cpu(blocks);
                let given = given_by(|| island.reckons(&version, run, &begun, &post, by, true));
                row::a_tick_is_over();
                drop((version, post));
                says.send((k, island, given)).expect("someone waits for it");
            };
            hands.does(hand, Box::new(work));
        }
        drop(says);
        for (k, begun) in here {
            let island = there[k].as_mut().expect("it has stayed here");
            let by = by.again();
            let tick = || island.reckons(&version, run, &begun, &shared, by, true);
            given[k] = Some(given_by(tick));
        }
        for (k, island, of) in said {
            (there[k], given[k]) = (Some(island), Some(of));
        }
        let all = there.into_iter();
        running.extend(all.map(|of| of.expect("each has come back")));
        *post = Arc::into_inner(shared).expect("each has given it back");
        given
    }
}

/// As on one thread, the first one by its name says how a program stops, also where one behind it meets a fault of the engine:
/// here that is a version in which it does not stand.
#[test]
fn a_fault_of_the_engine_waits_for_its_turn() {
    use super::{Computer, Session};
    use crate::{Given, Program, Recording, of_versions};

    let mut met = Vec::new();
    for sends in ["1", "(count (range 1000000000))"] {
        let head = format!("(defisland a :tick 60 :out [(n Int :init 0)] (send {sends} -> n))");
        let both =
            format!("{head}\n(defisland b :tick 60 :out [(n Int :init 0)] (send (+ 1 2) -> n))\n1");
        let (texts, given) = ([&*both, &*head], Given::new(Program::new(&both)));
        let of = of_versions(&texts, &[], given, &Recording::ticks(1), |block, _, _| {
            let [both, less] = block.versions else {
                panic!("each has been read");
            };
            for threads in [1, 3] {
                let blocks = Blocks {
                    threads,
                    beside: std::time::Duration::ZERO,
                    ..Blocks::NONE
                };
                let mut session = Session::begin(both, 0, 0, false, &Computer::default())?;
                let now = session.main().moment();
                let tick = || {
                    thread::scope(|scope| {
                        let together = Together {
                            hands: &mut Hands::new(scope),
                            version: Lent::For(less),
                            apart: None,
                        };
                        let given = &mut super::Given::default();
                        session.compute(less, now, given, &mut By::Cpu(blocks), Some(together))
                    })
                };
                let given = catch_unwind(AssertUnwindSafe(tick));
                met.push(given.map(|of| of.is_err()).ok());
            }
            Ok(())
        });
        assert!(of.is_ok(), "{of:?}");
    }
    assert_eq!(met, [None, None, Some(true), Some(true)]);
}
