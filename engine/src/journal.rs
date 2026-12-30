//! What an island that goes on over a restart reads from outside in its ticks: with it the next start computes them once more
//! behind the last snapshot, to the same bit, and executes nothing (STORE-22, STORE-23, STORE-27).
//!
//! What it reads does not depend on where in the tick it does. So a tick goes in as the answers to what it asks, each only
//! where it is another one than before, and most ticks as nothing but their number.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::Arc;

use crate::bytes::{In, InBytes, Out, Puts, in_bytes};
use crate::carried::same;
use crate::port::{Owner, Sent};
use crate::scope::Status;
use crate::{Events, Value};

/// The reason to stop where a tick that is computed once more asks what it did not ask before. Then the island goes on after
/// the snapshot.
const NOT_ASKED: &str = "a tick that is computed once more asks for something else";

/// What a tick asks for outside its island.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Asked {
    /// What comes to the reader at this node.
    Port(usize),
    /// The weights that a cue gives the cases there (CUE-29).
    Weights(usize),
    /// What it learns of this device.
    Status(usize, Status),
    /// What stands in the file of this source.
    Content(usize),
    /// What lies in this `Stored`.
    Stored(usize),
}
in_bytes!(Asked: 0 Port(node), 1 Weights(node), 2 Status(device, status), 3 Content(device), 4 Stored(of));
in_bytes!(Status: 0 Ok, 1 Ready, 2 Age);

/// An answer.
#[derive(Clone, Debug)]
pub(crate) enum Told {
    Nothing,
    Value(Value),
    Events(Events),
}
in_bytes!(Told: 0 Nothing, 1 Value(of), 2 Events(of));

/// The same, where it lies.
#[derive(Clone, Copy)]
pub(crate) enum Answer<'v> {
    Nothing,
    Value(&'v Value),
    Events(&'v Events),
    /// A picture that a camera has brought.
    Picture,
}

/// Why a journal ends.
const A_PICTURE: &str = "it reads the pictures of a camera";

impl Answer<'_> {
    fn puts(self, out: &mut Out) -> Puts {
        match self {
            Answer::Nothing => 0_u8.puts(out),
            Answer::Value(value) => 1_u8.puts(out).and_then(|()| value.puts(out)),
            Answer::Events(events) => 2_u8.puts(out).and_then(|()| events.puts(out)),
            Answer::Picture => Err(A_PICTURE),
        }
    }
}

/// By what an answer is known again, without a look into one that may be large.
#[derive(Clone, Debug)]
pub(crate) enum Known {
    /// There is none.
    Nothing,
    /// It stands so for as long as the version performs.
    Lasting,
    /// The message that was sent then brings it.
    Message(Sent),
    /// What was saved lies here.
    Saved(Arc<Value>),
    /// This number, or something else that is small.
    Small(Value),
    /// It is another one each time.
    New,
}

impl PartialEq for Known {
    fn eq(&self, other: &Known) -> bool {
        match (self, other) {
            (Known::Nothing, Known::Nothing) | (Known::Lasting, Known::Lasting) => true,
            (Known::Message(this), Known::Message(that)) => this == that,
            (Known::Saved(this), Known::Saved(that)) => Arc::ptr_eq(this, that),
            // Also -0.0 is another one than 0.0.
            (Known::Small(this), Known::Small(that)) => same(this, that),
            _ => false,
        }
    }
}

/// What the ticks of a run do with it.
#[derive(Debug, Default)]
pub(crate) enum Journal {
    /// Nothing.
    #[default]
    Closed,
    /// They write into it.
    Written(Box<Writes>),
    /// They are computed once more, as it says.
    Read(Reads),
}

/// What is read.
#[derive(Debug, Default)]
pub(crate) struct Reads {
    /// What each island has been told last.
    known: HashMap<(usize, Asked), Rc<Told>>,
    /// A tick has asked for something that does not stand there.
    lacks: bool,
}

/// How a row of ticks of one island begins, and what one of them was told.
const TICKS: u8 = 0;
const TOLD: u8 = 1;

/// What is written.
#[derive(Debug, Default)]
pub(crate) struct Writes {
    /// The islands that go on over a restart.
    islands: HashSet<usize>,
    out: Out,
    /// The island that computes, if it is one of them.
    at: Option<usize>,
    /// How many of its ticks stand in no row yet: all but the last of them have asked for nothing new.
    ticks: u32,
    /// What each has read last, since the snapshot.
    known: HashMap<(usize, Asked), Known>,
    /// Why it cannot be gone on with.
    broken: Option<&'static str>,
}

impl Writes {
    pub(crate) fn of(islands: HashSet<usize>) -> Writes {
        Writes {
            islands,
            ..Writes::default()
        }
    }

    /// A tick of this island begins.
    fn begins(&mut self, owner: Owner) {
        let island = match owner {
            Owner::Island(island) if self.islands.contains(&island) => Some(island),
            _ => None,
        };
        if self.at != island || self.ticks == 0 {
            self.ends_the_row();
            self.at = island;
        }
        self.ticks += u32::from(island.is_some());
    }

    /// What comes now belongs to the last tick that has begun.
    fn ends_the_row(&mut self) {
        let ticks = std::mem::take(&mut self.ticks);
        if let Some(island) = self.at.filter(|_| ticks > 0) {
            let puts = TICKS.puts(&mut self.out);
            let puts = puts.and_then(|()| (island, ticks).puts(&mut self.out));
            puts.expect("numbers can always be kept");
        }
    }

    fn notes(&mut self, island: usize, asked: Asked, known: Known, answer: Answer<'_>) {
        let key = (island, asked);
        if self.broken.is_some() || self.known.get(&key) == Some(&known) {
            return;
        }
        self.ends_the_row();
        let out = &mut self.out;
        out.begins_anew();
        let puts = TOLD.puts(out).and_then(|()| asked.puts(out));
        match puts.and_then(|()| answer.puts(out)) {
            Ok(()) => drop(self.known.insert(key, known)),
            Err(why) => self.broken = Some(why),
        }
    }

    /// What has come since the last time, or why nothing can come any more.
    pub(crate) fn takes(&mut self) -> Result<Vec<u8>, &'static str> {
        self.ends_the_row();
        self.at = None;
        let came = std::mem::take(&mut self.out);
        self.broken.map_or(Ok(came.bytes), Err)
    }
}

/// What stands next in a journal.
pub(crate) struct Row {
    pub(crate) island: usize,
    /// So many ticks of it.
    pub(crate) ticks: u32,
    /// What the last of them was told that is new.
    told: Vec<(Asked, Told)>,
}

impl Row {
    /// The rows of these bytes in their order; none where they are no journal.
    pub(crate) fn all(from: &mut In<'_>) -> Option<Vec<Row>> {
        let mut rows: Vec<Row> = Vec::new();
        while !from.is_at_its_end() {
            match u8::takes(from)? {
                TICKS => {
                    let (island, ticks) = InBytes::takes(from)?;
                    let told = Vec::new();
                    rows.push(Row {
                        island,
                        ticks,
                        told,
                    });
                }
                TOLD => {
                    from.begins_anew();
                    let told = (Asked::takes(from)?, Told::takes(from)?);
                    rows.last_mut()?.told.push(told);
                }
                _ => return None,
            }
        }
        Some(rows)
    }
}

/// The journal of a run, into which the readers of a tick write.
#[derive(Debug, Default)]
pub(crate) struct Book(RefCell<Journal>);

impl Book {
    pub(crate) fn journal(&mut self) -> &mut Journal {
        self.0.get_mut()
    }

    /// A tick of this island begins.
    pub(crate) fn begins(&mut self, owner: Owner) {
        if let Journal::Written(writes) = self.journal() {
            writes.begins(owner);
        }
    }

    /// The last tick of this row is computed next.
    pub(crate) fn tells(&mut self, row: Row) {
        if let Journal::Read(reads) = self.0.get_mut() {
            let told = row.told.into_iter();
            let told = told.map(|(asked, told)| ((row.island, asked), Rc::new(told)));
            reads.known.extend(told);
        }
    }

    /// Whether ticks are computed once more: they can ask only for what they asked for then.
    pub(crate) fn is_read(&self) -> bool {
        matches!(&*self.0.borrow(), Journal::Read(_))
    }

    /// Whether a tick that was computed once more has asked for something that does not stand there.
    pub(crate) fn lacks(&mut self) -> bool {
        matches!(self.0.get_mut(), Journal::Read(reads) if reads.lacks)
    }

    /// Whether ticks are computed once more, and then what one is told.
    pub(crate) fn told(
        &self,
        owner: Owner,
        asked: Asked,
    ) -> Option<Result<Rc<Told>, &'static str>> {
        let Journal::Read(reads) = &mut *self.0.borrow_mut() else {
            return None;
        };
        let told = match owner {
            Owner::Island(island) => reads.known.get(&(island, asked)).map(Rc::clone),
            _ => None,
        };
        reads.lacks |= told.is_none();
        Some(told.ok_or(NOT_ASKED))
    }

    /// The tick of this island that has begun last is told this.
    pub(crate) fn notes(
        &self,
        owner: Owner,
        asked: Asked,
        known: impl FnOnce() -> Known,
        answer: Answer<'_>,
    ) {
        if let Journal::Written(writes) = &mut *self.0.borrow_mut()
            && let Some(island) = writes.at.filter(|&at| owner == Owner::Island(at))
        {
            writes.notes(island, asked, known(), answer);
        }
    }
}
