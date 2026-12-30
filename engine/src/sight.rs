//! What someone sees of the expressions of a program that performs: what they give and what they cost. Several can look at
//! the same time, such as the graph of the window and an assistant that asks over MCP ([`Sight::asked`]), and all of them
//! see the same. The run gathers something only while one of them does.
//!
//! Who asks from another process on the same computer finds the program through [`beside`].

pub mod beside;
mod nodes;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use crate::cost::{Costs, Gathered};
use crate::glance::Looked;
use crate::json::Json;
use crate::play::Seen;
use crate::project::Project;

pub use nodes::{By, Question};

/// For how long the run goes on to gather after a question, as another one often follows.
const LASTS: Duration = Duration::from_secs(10);

/// For how long a question waits at most, and how often the run has said by then what the expressions cost: the first time
/// it knows only of a few ticks.
const PATIENCE: Duration = Duration::from_secs(6);
const OFTEN: usize = 2;

/// What there is to see of a program that performs, for all who look at it.
#[derive(Debug, Default)]
pub struct Sight {
    values: AtomicBool,
    costs: AtomicBool,
    is_asked: AtomicBool,
    known: Mutex<Known>,
    changed: Condvar,
}

#[derive(Debug, Default)]
struct Known {
    /// Whether someone sees the values all the time, and the costs.
    shows: [bool; 2],
    /// How long the run gathers for those who have asked.
    until: Option<Instant>,
    /// The program that performs, or the version of it.
    project: Option<Arc<Project>>,
    values: Arc<[Looked]>,
    costs: Option<Arc<Gathered>>,
    /// How often it was said anew what they cost.
    often: usize,
}

impl Sight {
    fn known(&self) -> MutexGuard<'_, Known> {
        // Nothing here is half done where a thread panics.
        self.known.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Whether someone wants to see what the expressions give ([`Host::watches`](crate::play::Host::watches)), and what they
    /// cost ([`Host::measures`](crate::play::Host::measures)).
    pub fn values(&self) -> &AtomicBool {
        &self.values
    }

    pub fn costs(&self) -> &AtomicBool {
        &self.costs
    }

    /// Someone sees the values from now on all the time, or nobody does, and so for the costs.
    pub fn shows(&self, values: bool, costs: bool) {
        let mut known = self.known();
        known.shows = [values, costs];
        self.gathers(&known);
    }

    fn gathers(&self, known: &Known) {
        let is_asked = known.until.is_some();
        self.is_asked.store(is_asked, Ordering::Relaxed);
        let [values, costs] = known.shows.map(|shows| shows || is_asked);
        self.values.store(values, Ordering::Relaxed);
        self.costs.store(costs, Ordering::Relaxed);
    }

    /// This program performs from now on, or this version of it; none where it has ended.
    pub fn has(&self, project: Option<&Project>) {
        let mut known = self.known();
        known.project = project.map(|of| Arc::new(of.clone()));
        known.forgets();
        self.changed.notify_all();
    }

    /// What there is to see behind a tick. Where nobody has asked, this is no more than a look whether someone has.
    pub fn sees(&self, seen: &Seen) {
        if !self.is_asked.load(Ordering::Relaxed) {
            return;
        }
        let mut known = self.known();
        if known.until.is_some_and(|until| until <= Instant::now()) {
            known.until = None;
            known.forgets();
            self.gathers(&known);
            return;
        }
        known.values = Arc::clone(&seen.values);
        let is_new = match (&known.costs, &seen.costs) {
            (Some(old), Some(new)) => !Arc::ptr_eq(old, new),
            (_, new) => new.is_some(),
        };
        if is_new {
            known.often += 1;
            known.costs.clone_from(&seen.costs);
            self.changed.notify_all();
        }
    }

    /// What the expressions of the program give and what they cost, once enough is known of it.
    pub fn asked(&self, question: &Question) -> Result<Json, String> {
        let begun = Instant::now();
        let mut known = self.known();
        known.until = Some(begun + PATIENCE + LASTS);
        self.gathers(&known);
        while known.project.is_some() && known.often < OFTEN {
            let Some(left) = PATIENCE.checked_sub(begun.elapsed()) else {
                break;
            };
            let waited = self.changed.wait_timeout(known, left);
            known = waited.unwrap_or_else(PoisonError::into_inner).0;
        }
        known.until = Some(Instant::now() + LASTS);
        let project = known.project.clone();
        let project = project.ok_or("no program performs just now")?;
        let (values, costs) = (Arc::clone(&known.values), known.costs.clone());
        // To sum it up takes a while, and the run does not wait for that.
        drop(known);
        let costs = costs.ok_or_else(|| {
            let seconds = PATIENCE.as_secs();
            format!("nothing is known yet after {seconds} seconds: the ticks of the program take too long, or none is computed")
        })?;
        Ok(nodes::told(&project, &values, &Costs::of(&costs), question))
    }
}

impl Known {
    fn forgets(&mut self) {
        (self.values, self.costs, self.often) = (Arc::default(), None, 0);
    }
}
