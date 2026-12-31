//! A follower: it gets what the leader writes down, and finds out what time its show has.

use std::collections::VecDeque;
use std::fmt;
use std::io::{ErrorKind, Read, Write};
use std::net::{Shutdown, TcpStream, ToSocketAddrs};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{RecvTimeoutError, channel};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, OnceLock, PoisonError};
use std::time::{Duration, Instant};

use super::wire::{Item, Programme};
use super::{
    GREETING, IS_READY, IS_THERE, LONGEST, PATIENCE, PORT, SAYS_A_LINE, TO_FOLLOW, TO_KNOW_THE_TIME,
};
use crate::Size;
use crate::bytes::ENGINE;
use crate::project::Project;

/// Why a leader does not go on with a show.
pub(super) const ANOTHER: &str = "another show performs there now";

/// Why nobody can follow a leader with another engine.
pub(super) const ANOTHER_ENGINE: &str = "it is another version of Fugator";

/// How long a follower waits before it tries again to reach the leader.
const AGAIN: Duration = Duration::from_millis(250);

/// So many times it looks meanwhile whether it still is to.
const SLICES: u32 = 5;

/// So many looks at the clock of the leader follow each other quickly, and then one in such a time. The quickest of the
/// last ones counts: the way there and back took least, so least is unknown.
const QUICK: usize = 10;
const EACH: [Duration; 2] = [Duration::from_millis(20), Duration::from_millis(500)];
const LOOKS: usize = 20;

/// How often it says that it is still there.
const SIGN: Duration = Duration::from_millis(500);

/// How much one takes in at once.
const PIECE: usize = 1 << 16;

/// Whoever wants to follow the show of the leader at an address.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Follower {
    address: String,
}

impl Follower {
    /// The address is a name or a number of the leader in the network, with `:` and the port where that is another one than
    /// [`PORT`].
    pub fn of(address: &str) -> Follower {
        let has_a_port = address
            .rsplit_once(':')
            .is_some_and(|(_, port)| port.parse::<u16>().is_ok());
        Follower {
            address: match has_a_port {
                true => address.to_string(),
                false => format!("{address}:{PORT}"),
            },
        }
    }

    pub fn address(&self) -> &str {
        &self.address
    }

    /// The same as soon as there is one to join, or why there will be none. It asks from time to time whether to wait on, with
    /// the reason for that where it is another one than before; if not it gives none.
    pub fn waits(
        &self,
        here: &Project,
        mut goes_on: impl FnMut(Option<&str>) -> bool,
    ) -> Result<Option<(Project, Size)>, String> {
        let mut last = String::new();
        loop {
            // An answer can take seconds, and whoever does not want to wait any more goes at once.
            let (send, answer) = channel();
            let (leader, project) = (self.clone(), here.clone());
            std::thread::spawn(move || {
                let _ = send.send(leader.joins(&project));
            });
            let answer = loop {
                match answer.recv_timeout(AGAIN / SLICES) {
                    Ok(answer) => break answer,
                    Err(RecvTimeoutError::Disconnected) => break Err(Refusal::now(NOT_UNDERSTOOD)),
                    Err(RecvTimeoutError::Timeout) if goes_on(None) => {}
                    Err(RecvTimeoutError::Timeout) => return Ok(None),
                }
            };
            let why = match answer {
                Ok(joined) => return Ok(Some(joined)),
                Err(refusal) if refusal.stays() => {
                    return Err(format!("{}: {}", self.address, refusal.why));
                }
                Err(refusal) => refusal.why,
            };
            let is_new = why != last;
            last = why;
            if !goes_on(is_new.then_some(&last)) {
                return Ok(None);
            }
            for _ in 0..SLICES {
                std::thread::sleep(AGAIN / SLICES);
                if !goes_on(None) {
                    return Ok(None);
                }
            }
        }
    }

    /// Joins the show that performs there now, and gives its program in the place of this project, whose folder holds the
    /// pictures, films and sounds, with the size of its picture. Or says why that is not possible now.
    pub fn joins(&self, here: &Project) -> Result<(Project, Size), Refusal> {
        let (stream, id) = connects(&self.address, TO_FOLLOW, 0, 0)?;
        let joined = Joined(Arc::new(Lives(Arc::new(Show {
            address: self.address.clone(),
            id,
            come: Mutex::default(),
            grows: Condvar::new(),
            looks: Mutex::default(),
            begins_late: Mutex::default(),
            says: Mutex::new(stream.try_clone().ok()),
            has: AtomicU64::new(0),
            begins: OnceLock::new(),
            ends: AtomicBool::new(false),
        }))));
        let show = Arc::clone(&joined.0.0);
        std::thread::spawn(move || show.hears(stream));
        let show = Arc::clone(&joined.0.0);
        std::thread::spawn(move || show.looks_at_the_clock());
        let begun = Instant::now();
        let first = loop {
            match joined.next(AGAIN) {
                Next::Item(item) => break item,
                Next::Over(why) => return Err(Refusal::now(&why)),
                Next::Nothing if begun.elapsed() > PATIENCE => {
                    return Err(Refusal::now("nothing comes from there"));
                }
                Next::Nothing => {}
            }
        };
        let Item::Begins(programme) = first else {
            return Err(Refusal::now(NOT_UNDERSTOOD));
        };
        let size = programme.size;
        let _ = (joined.0.0.begins).set((programme.confirm, programme.wants));
        let project = joined.project(programme, here);
        Ok((project.ok_or(Refusal::now(NOT_UNDERSTOOD))?, size))
    }
}

/// Why a show ends that this computer does not follow any more.
const LEFT: &str = "it is not followed any more";

const NOT_UNDERSTOOD: &str = "what comes from there is no show";

/// A show that a follower has joined. Once nobody has it any more the connection ends.
#[derive(Clone)]
pub struct Joined(Arc<Lives>);

/// The two threads have the show, too, but not this.
struct Lives(Arc<Show>);

impl Drop for Lives {
    fn drop(&mut self) {
        self.0.is_left();
    }
}

impl fmt::Debug for Joined {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Joined at {}", self.address())
    }
}

impl PartialEq for Joined {
    fn eq(&self, other: &Joined) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

impl Eq for Joined {}

struct Show {
    address: String,
    /// What tells the show from every other.
    id: u64,
    come: Mutex<Come>,
    grows: Condvar,
    looks: Mutex<VecDeque<Look>>,
    /// When the leader last said that the show has no time yet.
    begins_late: Mutex<Option<Instant>>,
    /// Where it tells the leader something.
    says: Mutex<Option<TcpStream>>,
    /// How many versions of the program are read here.
    has: AtomicU64,
    /// Whether the program that performs first may lose something of the one before, and how many ticks the show is to have.
    begins: OnceLock<(bool, Option<usize>)>,
    ends: AtomicBool,
}

#[derive(Default)]
struct Come {
    /// What has come and is not read yet, from this place on.
    bytes: Vec<u8>,
    read: usize,
    /// How many bytes have come in all.
    all: u64,
    /// Why nothing comes now.
    gone: Option<String>,
    /// Why nothing comes any more.
    over: Option<String>,
    /// Whether this computer could not go on for that.
    is_lost: bool,
}

/// A look at the clock of the leader.
struct Look {
    /// The middle of the look, and what the show had then.
    at: Instant,
    time: Duration,
    took: Duration,
}

/// What comes next.
pub(crate) enum Next {
    Item(Item),
    /// Nothing is there yet.
    Nothing,
    Over(String),
}

impl Joined {
    pub(crate) fn address(&self) -> &str {
        &self.0.0.address
    }

    /// Nobody waits any more for what comes: the show ends here.
    pub fn leaves(&self) {
        held(&self.0.0.come)
            .over
            .get_or_insert_with(|| LEFT.to_string());
        self.0.0.is_left();
    }

    /// This computer cannot go on with the show for this reason, unless there is one already.
    pub(crate) fn loses(&self, why: &str) {
        let mut come = held(&self.0.0.come);
        come.over.get_or_insert_with(|| why.to_string());
        come.is_lost = true;
    }

    /// Whether the show has gone on without this computer, so that it is to join anew.
    pub fn has_lost_it(&self) -> bool {
        held(&self.0.0.come).is_lost
    }

    /// Whether the program that performs first may lose something of the one before.
    pub(crate) fn confirms(&self) -> bool {
        self.0.0.begins.get().is_some_and(|of| of.0)
    }

    /// How many ticks the show is to have, where that is known.
    pub(crate) fn wants(&self) -> Option<usize> {
        self.0.0.begins.get()?.1
    }

    /// The project of a program that the leader performs.
    pub(crate) fn project(&self, of: Programme, here: &Project) -> Option<Project> {
        let here = here.clone();
        let together = Some(super::Together::Follows(self.clone()));
        of.project(&here.with_together(together))
    }

    /// The next item, for which it waits so long.
    pub(crate) fn next(&self, patience: Duration) -> Next {
        let until = Instant::now() + patience;
        let mut come = held(&self.0.0.come);
        loop {
            match Item::first(&come.bytes[come.read..]) {
                Ok(Some((item, many))) => {
                    come.read += many;
                    if come.read == come.bytes.len() {
                        come.bytes.clear();
                        come.read = 0;
                    }
                    return Next::Item(item);
                }
                Err(()) => return Next::Over(NOT_UNDERSTOOD.to_string()),
                Ok(None) => {}
            }
            if let Some(why) = &come.over {
                return Next::Over(why.clone());
            }
            let left = until.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return Next::Nothing;
            }
            let waited = self.0.0.grows.wait_timeout(come, left);
            come = waited.unwrap_or_else(PoisonError::into_inner).0;
        }
    }

    /// Whether anything can still come.
    pub(crate) fn is_over(&self) -> Next {
        match &held(&self.0.0.come).over {
            Some(why) => Next::Over(why.clone()),
            None => Next::Nothing,
        }
    }

    /// Why nothing comes now.
    pub(crate) fn is_gone(&self) -> Option<String> {
        held(&self.0.0.come).gone.clone()
    }

    /// What time the show has at this moment; none as long as the leader has not said it.
    pub(crate) fn time(&self, now: Instant) -> Option<Duration> {
        let looks = held(&self.0.0.looks);
        let look = looks.iter().min_by_key(|look| look.took)?;
        Some(look.time + now.saturating_duration_since(look.at))
    }

    /// When the leader last said that the show has no time yet, as in a first tick that takes long.
    pub(crate) fn begins_late(&self) -> Option<Instant> {
        *held(&self.0.0.begins_late)
    }

    /// Tells the leader that so many versions of the program are read here.
    pub(crate) fn has(&self, versions: u64) {
        self.0.0.has.store(versions, Ordering::Relaxed);
        self.says(IS_READY, versions, &[]);
    }

    /// Hands a line to the leader, whose show takes it, or says why that is not possible.
    pub(crate) fn hands_on(&self, line: &str) -> Result<(), &'static str> {
        if line.len() > LONGEST || line.contains(char::is_control) {
            return Err("it is too long for the leader, or has signs that are no text");
        }
        match self.says(SAYS_A_LINE, line.len() as u64, line.as_bytes()) {
            true => Ok(()),
            false => Err("the leader cannot be reached"),
        }
    }

    fn says(&self, kind: u8, number: u64, more: &[u8]) -> bool {
        self.0.0.says(kind, number, more)
    }
}

impl Show {
    fn says(&self, kind: u8, number: u64, more: &[u8]) -> bool {
        let bytes = [&[kind][..], &number.to_le_bytes(), more].concat();
        let mut says = held(&self.says);
        says.as_mut()
            .is_some_and(|stream| stream.write_all(&bytes).is_ok())
    }

    fn is_left(&self) {
        self.ends.store(true, Ordering::Relaxed);
        if let Some(stream) = held(&self.says).take() {
            let _ = stream.shutdown(Shutdown::Both);
        }
    }

    fn has_ended(&self) -> bool {
        self.ends.load(Ordering::Relaxed) || held(&self.come).over.is_some()
    }

    /// Takes what the leader has written down, and connects again wherever that breaks off.
    fn hears(&self, mut stream: TcpStream) {
        let mut piece = vec![0; PIECE];
        let mut said = Instant::now();
        while !self.has_ended() {
            let why = match stream.read(&mut piece) {
                Ok(0) => "the connection has ended".to_string(),
                Err(e) if e.kind() == ErrorKind::Interrupted => continue,
                // In a show something comes with each tick.
                Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => {
                    "it says nothing".to_string()
                }
                Err(e) => e.to_string(),
                Ok(many) => {
                    let mut come = held(&self.come);
                    // What was read makes room, but not each time.
                    if come.read > come.bytes.len() / 2 {
                        let read = std::mem::take(&mut come.read);
                        come.bytes.drain(..read);
                    }
                    come.bytes.extend_from_slice(&piece[..many]);
                    come.all += many as u64;
                    come.gone = None;
                    drop(come);
                    self.grows.notify_all();
                    if said.elapsed() > SIGN {
                        said = Instant::now();
                        self.says(IS_THERE, 0, &[]);
                    }
                    continue;
                }
            };
            held(&self.come).gone = Some(why);
            *held(&self.says) = None;
            // A leader that has ended the show waits for that.
            let _ = stream.shutdown(Shutdown::Both);
            self.grows.notify_all();
            stream = loop {
                if self.has_ended() {
                    return;
                }
                let all = held(&self.come).all;
                match connects(&self.address, TO_FOLLOW, self.id, all) {
                    Ok((stream, _)) => break stream,
                    Err(Refusal { why, is_final }) => {
                        let mut come = held(&self.come);
                        match is_final {
                            true => come.over = Some(why),
                            false => come.gone = Some(why),
                        }
                    }
                }
                self.grows.notify_all();
                std::thread::sleep(AGAIN);
            };
            *held(&self.says) = stream.try_clone().ok();
            // To the leader this is another follower.
            self.says(IS_READY, self.has.load(Ordering::Relaxed), &[]);
        }
    }

    /// Looks at the clock of the leader, again and again.
    fn looks_at_the_clock(&self) {
        while !self.has_ended() {
            if let Ok((mut stream, _)) = connects(&self.address, TO_KNOW_THE_TIME, self.id, 0) {
                let mut number = 0;
                while !self.has_ended()
                    && let Ok(has_a_time) = self.looks_once(&mut stream)
                {
                    std::thread::sleep(EACH[usize::from(number >= QUICK)]);
                    number += usize::from(has_a_time);
                }
            }
            std::thread::sleep(AGAIN);
        }
    }

    /// Whether the show has a time yet.
    fn looks_once(&self, stream: &mut TcpStream) -> std::io::Result<bool> {
        let begun = Instant::now();
        stream.write_all(&[0])?;
        let mut nanos = [0; 8];
        stream.read_exact(&mut nanos)?;
        let took = begun.elapsed();
        let nanos = u64::from_le_bytes(nanos);
        if nanos == u64::MAX {
            *held(&self.begins_late) = Some(Instant::now());
            return Ok(false);
        }
        let mut looks = held(&self.looks);
        looks.push_back(Look {
            at: begun + took / 2,
            time: Duration::from_nanos(nanos),
            took,
        });
        if looks.len() > LOOKS {
            looks.pop_front();
        }
        Ok(true)
    }
}

/// Why there is no connection.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal {
    pub why: String,
    /// Whether the leader has said so, and not the network.
    is_final: bool,
}

impl Refusal {
    fn now(why: &str) -> Refusal {
        Refusal {
            why: why.to_string(),
            is_final: false,
        }
    }

    /// Whether it is of no use to try it again.
    pub fn stays(&self) -> bool {
        self.why == ANOTHER_ENGINE
    }
}

impl From<std::io::Error> for Refusal {
    fn from(of: std::io::Error) -> Refusal {
        let is_late = matches!(of.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut);
        Refusal {
            why: match is_late {
                true => "it does not answer".to_string(),
                false => of.to_string(),
            },
            is_final: false,
        }
    }
}

/// Connects to a leader for this, and for the show of this id or, with 0, the one that performs now, from this byte on.
/// Gives the id of the show.
fn connects(address: &str, wish: u8, id: u64, at: u64) -> Result<(TcpStream, u64), Refusal> {
    let mut last = None;
    let mut connected = None;
    for to in address.to_socket_addrs()? {
        match TcpStream::connect_timeout(&to, PATIENCE / 4) {
            Ok(stream) => {
                connected = Some(stream);
                break;
            }
            Err(e) => last = Some(e),
        }
    }
    let Some(mut stream) = connected else {
        let nothing = || Refusal {
            why: format!("{address} is nowhere in the network"),
            is_final: false,
        };
        return Err(last.map_or_else(nothing, Refusal::from));
    };
    stream.set_nodelay(true)?;
    stream.set_read_timeout(Some(PATIENCE))?;
    stream.set_write_timeout(Some(PATIENCE))?;
    let hello = [
        &GREETING[..],
        ENGINE.as_bytes(),
        &[wish],
        &id.to_le_bytes(),
        &at.to_le_bytes(),
    ];
    stream.write_all(&hello.concat())?;
    let (mut is_welcome, mut number) = ([0], [0; 8]);
    stream.read_exact(&mut is_welcome)?;
    stream.read_exact(&mut number)?;
    let number = u64::from_le_bytes(number);
    if is_welcome == [1] {
        return Ok((stream, number));
    }
    let mut why = Vec::new();
    stream
        .take(number.min(LONGEST as u64))
        .read_to_end(&mut why)?;
    Err(Refusal {
        why: String::from_utf8_lossy(&why).into_owned(),
        is_final: true,
    })
}

fn held<T>(of: &Mutex<T>) -> MutexGuard<'_, T> {
    of.lock().unwrap_or_else(PoisonError::into_inner)
}
