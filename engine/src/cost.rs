//! What the expressions of a program cost while it runs, for whoever wants to make it faster: how long the processor and the
//! graphics card take for each of them, and how much data goes from it to the next one and between the two. Both the graph
//! and an assistant that asks over MCP read it from here ([`Costs::of`]).
//!
//! All of it is what a tick of `main` takes on average over the last second or so. Where a kernel computes many expressions at
//! once, which part each has in it is an estimate.

use std::collections::HashMap;
use std::iter::repeat_n;
use std::ops::Range;
use std::sync::Arc;
use std::time::Duration;

use crate::island::SECOND;

/// The nodes at which calls led somewhere, without their order: each once, so that what calls itself has no end of them.
/// Number 0 is the one of none.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Chains {
    all: Vec<Vec<u32>>,
    next: HashMap<(u32, u32), u32>,
}

/// How many chains there are at most; beyond that a call goes with those around it.
const MOST_CHAINS: usize = 1 << 13;

impl Default for Chains {
    fn default() -> Chains {
        Chains {
            all: vec![Vec::new()],
            next: HashMap::new(),
        }
    }
}

impl Chains {
    /// This one, and then a call at this node.
    pub(crate) fn with(&mut self, chain: u32, node: u32) -> u32 {
        if let Some(&next) = self.next.get(&(chain, node)) {
            return next;
        }
        let nodes = &self.all[chain as usize];
        if nodes.contains(&node) || self.all.len() >= MOST_CHAINS {
            return chain;
        }
        let mut nodes = nodes.clone();
        nodes.push(node);
        self.all.push(nodes);
        let next = (self.all.len() - 1) as u32;
        self.next.insert((chain, node), next);
        next
    }
}

/// What something costs: times in nanoseconds, the rest in bytes.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Spent {
    pub(crate) cpu: f64,
    pub(crate) gpu: f64,
    pub(crate) waits: f64,
    pub(crate) up: f64,
    pub(crate) down: f64,
    pub(crate) gives: f64,
    /// How much of the two times is an estimate, as what was timed as a whole is divided among many. For whom that was
    /// computed has it below zero, so that with all its parts it is none.
    pub(crate) guessed: f64,
    pub(crate) guessed_there: f64,
}

impl Spent {
    fn parts(&mut self) -> [&mut f64; 8] {
        let Spent {
            cpu,
            gpu,
            waits,
            up,
            down,
            gives,
            guessed,
            guessed_there,
        } = self;
        [cpu, waits, up, down, gives, guessed, gpu, guessed_there]
    }

    pub(crate) fn halves(&mut self) {
        self.parts().into_iter().for_each(|part| *part /= 2.0);
    }

    /// Whether it is less than one would ever see.
    pub(crate) fn is_nothing(mut self) -> bool {
        self.parts().iter().all(|part| part.abs() < 1.0)
    }

    fn adds(&mut self, mut other: Spent, of: &Per) {
        // The last two are those of the device.
        let per = repeat_n(of.here, 6).chain(repeat_n(of.there, 2));
        let both = self.parts().into_iter().zip(other.parts());
        for ((part, more), per) in both.zip(per) {
            *part += per * *more;
        }
    }
}

/// By how much what was gathered is to be multiplied, so that it is that of a tick of `main`.
struct Per {
    here: f64,
    there: f64,
}

/// What was gathered in an island. The times are in nanoseconds, and those of the show in its units.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct OfAnIsland {
    pub(crate) name: String,
    /// How long one of its ticks lasts.
    pub(crate) every: f64,
    pub(crate) covers: f64,
    pub(crate) covers_there: f64,
    pub(crate) ticks: f64,
    pub(crate) took: f64,
    pub(crate) longest: f64,
    /// How long it waited for the device in them, how long that computed, and how many bytes went there and came back.
    pub(crate) waited: f64,
    pub(crate) took_there: f64,
    pub(crate) up: f64,
    pub(crate) down: f64,
    pub(crate) chains: Chains,
    pub(crate) of: Vec<(u32, u32, Spent)>,
}

/// Where the expressions of a program stand in its text, each with the one around it.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Stands {
    /// None for what stands nowhere in the text itself.
    pub(crate) at: Vec<Option<Range<usize>>>,
    pub(crate) around: Vec<Option<u32>>,
    /// What stands there once but runs beside several forms: each of them but the first, with the first one.
    pub(crate) same: Vec<(u32, u32)>,
}

/// All that is known by now, as the run hands it over: to sum it up takes time that the run does not have.
#[derive(Clone, Debug, PartialEq)]
pub struct Gathered {
    pub(crate) stands: Arc<Stands>,
    /// How long a tick of `main` lasts, in units of show time.
    pub(crate) tick: f64,
    pub(crate) islands: Vec<OfAnIsland>,
    /// Whether a device says how long it takes.
    pub(crate) is_known_there: bool,
}

/// What a program costs in a tick of `main`, and what its expressions do.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Costs {
    /// How long a tick of `main` may take: the time to the next one.
    pub tick: Duration,
    /// How long the processor takes for it, with all islands that run meanwhile.
    pub cpu: Duration,
    /// How long it waits for the graphics card meanwhile, beside that.
    pub waits: Duration,
    /// How long the graphics card computes for it; none where nobody knows.
    pub gpu: Option<Duration>,
    /// What of the two times belongs to no expression: beginning and ending the ticks, and what the graphics card does
    /// beside them. With what each expression takes on its way it is the whole time.
    pub cpu_beside: Duration,
    pub gpu_beside: Option<Duration>,
    /// How many bytes go to the graphics card and come back.
    pub up: u64,
    pub down: u64,
    pub islands: Vec<Island>,
    /// The expressions, in the order of the text.
    pub of: Vec<Cost>,
}

/// What an island costs.
#[derive(Clone, Debug, PartialEq)]
pub struct Island {
    pub name: String,
    /// The time from one of its ticks to the next one.
    pub every: Duration,
    /// How long one of its ticks takes on average, and the longest of late.
    pub takes: Duration,
    pub longest: Duration,
}

/// What an expression costs.
#[derive(Clone, Debug, PartialEq)]
pub struct Cost {
    /// Where it stands in the text; of a stage of a `|>` where it begins.
    pub at: Range<usize>,
    /// What it takes by itself and in what it calls, without what is computed for it before.
    pub own: Takes,
    /// What all takes that stands in it, with what is called there.
    pub whole: Takes,
    /// How many bytes it gives to what reads it.
    pub gives: u64,
}

/// What an expression takes in a tick of `main`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Takes {
    pub cpu: Duration,
    pub gpu: Duration,
    /// How long the processor waits there for the graphics card.
    pub waits: Duration,
    /// How many bytes go to the graphics card for it and come back.
    pub up: u64,
    pub down: u64,
    /// Whether the two times are an estimate, by the steps of what was timed as a whole. How long it waits never is.
    pub is_an_estimate: bool,
}

/// What part of a time can be an estimate before it is called one.
const A_GUESS: f64 = 0.05;

impl Takes {
    fn of(spent: &Spent) -> Takes {
        Takes {
            cpu: nanoseconds(spent.cpu),
            gpu: nanoseconds(spent.gpu),
            waits: nanoseconds(spent.waits),
            up: spent.up as u64,
            down: spent.down as u64,
            is_an_estimate: is_a_guess(spent),
        }
    }

    /// The longer one of the two times, by which one sees where time goes: both compute beside each other.
    pub fn longest(&self) -> Duration {
        self.cpu.max(self.gpu)
    }
}

fn nanoseconds(of: f64) -> Duration {
    Duration::from_nanos(of.max(0.0).round() as u64)
}

fn lasts(units: f64) -> Duration {
    Duration::from_secs_f64((units / SECOND as f64).max(0.0))
}

impl Costs {
    /// Sums up what was gathered.
    pub fn of(gathered: &Gathered) -> Costs {
        let Stands { at, around, same } = &*gathered.stands;
        let mut own = vec![Spent::default(); at.len()];
        let mut whole = own.clone();
        let (mut all, mut known) = (Spent::default(), Spent::default());
        let mut islands = Vec::new();
        let mut is_known_there = gathered.is_known_there;
        // The nodes around those of a chain, by the number of the one for which they were found last.
        let mut marks = vec![usize::MAX; at.len()];
        let mut number = 0;
        for island in &gathered.islands {
            if island.covers <= 0.0 {
                continue;
            }
            let there = island.covers_there;
            is_known_there &= there > 0.0;
            let per = Per {
                here: gathered.tick / island.covers,
                there: if there > 0.0 {
                    gathered.tick / there
                } else {
                    0.0
                },
            };
            let of_all = Spent {
                cpu: island.took - island.waited,
                gpu: island.took_there,
                waits: island.waited,
                up: island.up,
                down: island.down,
                ..Spent::default()
            };
            all.adds(of_all, &per);
            island.of.iter().for_each(|of| known.adds(of.2, &per));
            let takes = nanoseconds(island.took / island.ticks.max(1e-9));
            islands.push(Island {
                name: island.name.clone(),
                every: lasts(island.every),
                takes,
                longest: nanoseconds(island.longest).max(takes),
            });
            let mut by_chain: Vec<&(u32, u32, Spent)> = island.of.iter().collect();
            by_chain.sort_unstable_by_key(|of| (of.0, of.1));
            for of in by_chain.chunk_by(|a, b| a.0 == b.0) {
                let chain = &island.chains.all[of[0].0 as usize];
                let mut led = Spent::default();
                for (_, node, spent) in of {
                    let node = *node as usize;
                    led.adds(*spent, &per);
                    own[node].adds(*spent, &per);
                }
                led.gives = 0.0;
                let here = Per {
                    here: 1.0,
                    there: 1.0,
                };
                // What the calls that led there stand in has all of it, each once.
                for &node in chain {
                    let mut next = Some(node);
                    while let Some(node) = next {
                        let k = node as usize;
                        if marks[k] == number {
                            break;
                        }
                        marks[k] = number;
                        whole[k].adds(led, &here);
                        next = around[k];
                    }
                }
                for (_, node, spent) in of {
                    let mut next = Some(*node);
                    while let Some(node) = next {
                        let k = node as usize;
                        if marks[k] == number {
                            break;
                        }
                        whole[k].adds(*spent, &per);
                        next = around[k];
                    }
                }
                for &node in chain {
                    let mut led = led;
                    // What it does itself in a chain that leads over it is there already.
                    for (_, _, spent) in of.iter().filter(|(_, k, _)| *k == node) {
                        let mut less = *spent;
                        less.parts().into_iter().for_each(|part| *part = -*part);
                        less.gives = 0.0;
                        led.adds(less, &per);
                    }
                    own[node as usize].adds(led, &here);
                }
                number += 1;
            }
        }
        let once = Per {
            here: 1.0,
            there: 1.0,
        };
        for &(of, first) in same {
            for all in [&mut own, &mut whole] {
                let more = std::mem::take(&mut all[of as usize]);
                all[first as usize].adds(more, &once);
            }
        }
        let seen = at.iter().zip(own.iter().zip(&whole));
        let seen = seen.filter(|(_, (_, whole))| !is_little(whole));
        // What has all of it was measured as a whole, whatever of that is whose.
        let has_all = |of: &Spent| of.cpu + of.gpu > 0.999 * (known.cpu + known.gpu);
        let takes = |of: &Spent| Takes {
            is_an_estimate: is_a_guess(of) && !has_all(of),
            ..Takes::of(of)
        };
        let seen = seen.filter_map(|(at, (own, whole))| {
            Some(Cost {
                at: at.clone()?,
                own: takes(own),
                whole: takes(whole),
                gives: own.gives as u64,
            })
        });
        let mut of: Vec<Cost> = seen.collect();
        of.sort_by_key(|of| (of.at.start, std::cmp::Reverse(of.at.end)));
        // What is written out from one form stands at one place: the outer one has all of it, and any of them does it.
        of.dedup_by(|more, of| {
            let is_the_same = more.at == of.at;
            if is_the_same {
                of.own = of.own.and(&more.own);
                of.gives = of.gives.max(more.gives);
            }
            is_the_same
        });
        Costs {
            tick: lasts(gathered.tick),
            cpu: nanoseconds(all.cpu),
            waits: nanoseconds(all.waits),
            gpu: is_known_there.then(|| nanoseconds(all.gpu)),
            cpu_beside: nanoseconds(all.cpu - known.cpu),
            gpu_beside: is_known_there.then(|| nanoseconds(all.gpu - known.gpu)),
            up: all.up as u64,
            down: all.down as u64,
            islands,
            of,
        }
    }

    /// What the expression costs that stands there, or the stage of a `|>` that begins there.
    pub fn at(&self, at: &Range<usize>) -> Option<&Cost> {
        let find = |end: usize| {
            let place = (at.start, std::cmp::Reverse(end));
            let key = |of: &Cost| (of.at.start, std::cmp::Reverse(of.at.end));
            self.of.binary_search_by_key(&place, key).ok()
        };
        let found = find(at.end).or_else(|| find(at.start))?;
        Some(&self.of[found])
    }
}

/// Whether its times are an estimate.
fn is_a_guess(of: &Spent) -> bool {
    of.guessed + of.guessed_there > A_GUESS * (of.cpu + of.gpu)
}

/// Whether nobody would see it.
fn is_little(of: &Spent) -> bool {
    of.cpu.max(of.gpu).max(of.waits) < 1.0 && of.up.max(of.down) < 1.0
}

impl Takes {
    fn and(&self, other: &Takes) -> Takes {
        Takes {
            cpu: self.cpu + other.cpu,
            gpu: self.gpu + other.gpu,
            waits: self.waits + other.waits,
            up: self.up + other.up,
            down: self.down + other.down,
            is_an_estimate: self.is_an_estimate || other.is_an_estimate,
        }
    }
}
