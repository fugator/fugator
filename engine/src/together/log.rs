//! What the leader writes down of its show, and how the followers get it.

use std::collections::{HashMap, VecDeque};
use std::fmt;
use std::io::{ErrorKind, Read, Write};
use std::net::{Ipv4Addr, Shutdown, SocketAddr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError, Weak};
use std::thread::JoinHandle;
use std::time::{Duration, Instant, SystemTime};

use super::wire::Item;
use super::{
    GREETING, IS_READY, IS_THERE, LONGEST, PATIENCE, SAYS_A_LINE, TO_FOLLOW, TO_KNOW_THE_TIME,
};
use crate::bytes::ENGINE;

/// How many bytes lie in each piece of the row, and how many of them stay for one that comes late: a show with nothing
/// from outside takes ten million a day.
const PIECE: usize = 1 << 20;
const MOST: usize = 512;

/// How many connections there may be: two for each follower.
const CONNECTIONS: usize = 128;

/// How many lines of the followers wait for the next tick.
const LINES: usize = 1000;

/// For how long a leader that goes waits for its followers to end the show.
const FAREWELL: Duration = Duration::from_secs(1);

/// How long the listener rests between two looks.
const REST: Duration = Duration::from_millis(20);

/// A leader: it listens for followers, whatever program performs.
#[derive(Clone)]
pub struct Leader(Arc<Listens>);

struct Listens {
    port: u16,
    now: Arc<Mutex<Option<Arc<Log>>>>,
    is_over: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl fmt::Debug for Leader {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Leader at port {}", self.0.port)
    }
}

impl PartialEq for Leader {
    fn eq(&self, other: &Leader) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

impl Eq for Leader {}

impl Drop for Listens {
    fn drop(&mut self) {
        self.is_over.store(true, Ordering::Relaxed);
        let log = held(&self.now).take();
        if let Some(log) = &log {
            log.is_over();
        }
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
        // With the whole program the connections end, too: whoever follows is to have the end of the show before.
        let begun = Instant::now();
        while log.as_ref().is_some_and(|log| log.followers() > 0) && begun.elapsed() < FAREWELL {
            std::thread::sleep(REST);
        }
    }
}

impl Leader {
    /// Listens at this port, or with 0 at one that is free, or says why it cannot.
    pub fn at(port: u16) -> Result<Leader, String> {
        let problem = |e| format!("port {port}: {e}");
        let listener = TcpListener::bind((Ipv4Addr::UNSPECIFIED, port)).map_err(problem)?;
        // So that the thread sees when nobody has the leader any more.
        listener.set_nonblocking(true).map_err(problem)?;
        let port = listener.local_addr().map_err(problem)?.port();
        let now = Arc::<Mutex<Option<Arc<Log>>>>::default();
        let is_over = Arc::new(AtomicBool::new(false));
        let (logs, ends) = (Arc::clone(&now), Arc::clone(&is_over));
        let thread = std::thread::spawn(move || {
            let connections = Arc::new(());
            while !ends.load(Ordering::Relaxed) {
                match listener.accept() {
                    Ok((stream, from)) if Arc::strong_count(&connections) <= CONNECTIONS => {
                        let (logs, one) = (Arc::downgrade(&logs), Arc::clone(&connections));
                        std::thread::spawn(move || {
                            let _one = one;
                            // Whatever goes wrong with it, the follower comes again.
                            let _ = serves(stream, from, &logs);
                        });
                    }
                    Ok(_) => {}
                    Err(_) => std::thread::sleep(REST),
                }
            }
        });
        Ok(Leader(Arc::new(Listens {
            port,
            now,
            is_over,
            thread: Some(thread),
        })))
    }

    pub fn port(&self) -> u16 {
        self.0.port
    }

    /// How many followers there are now.
    pub fn followers(&self) -> usize {
        let log = held(&self.0.now).clone();
        log.map_or(0, |log| log.followers())
    }

    /// A show begins, and the one before is over.
    pub(crate) fn begins(&self) -> Arc<Log> {
        static NUMBER: AtomicU64 = AtomicU64::new(1);
        let since = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH);
        let nanos = since.map_or(0, |since| since.as_nanos() as u64);
        // Also the one of a leader that starts again on the same computer is another one; 0 stands for none.
        let id = nanos
            .wrapping_add(NUMBER.fetch_add(1, Ordering::Relaxed))
            .max(1);
        let log = Arc::new(Log {
            id,
            row: Mutex::default(),
            grows: Condvar::new(),
            members: Mutex::default(),
            lines: Mutex::default(),
        });
        if let Some(before) = held(&self.0.now).replace(Arc::clone(&log)) {
            before.is_over();
        }
        log
    }
}

/// What a show has written down.
pub(crate) struct Log {
    /// What tells it from every other.
    id: u64,
    row: Mutex<Row>,
    grows: Condvar,
    /// The followers, by the numbers of their connections, and how many versions of the program each has read.
    members: Mutex<HashMap<SocketAddr, u64>>,
    /// What they say.
    lines: Mutex<Vec<String>>,
}

#[derive(Default)]
struct Row {
    pieces: VecDeque<Vec<u8>>,
    /// How many bytes were before them.
    gone: u64,
    begun: Option<Instant>,
    is_over: bool,
}

impl Row {
    fn end(&self) -> u64 {
        let last = self.pieces.back().map_or(0, Vec::len);
        self.gone + (self.pieces.len().saturating_sub(1) * PIECE + last) as u64
    }

    fn takes(&mut self, mut bytes: &[u8]) {
        while !bytes.is_empty() {
            if self.pieces.back().is_none_or(|piece| piece.len() == PIECE) {
                self.pieces.push_back(Vec::with_capacity(PIECE));
            }
            let piece = self.pieces.back_mut().expect("one was put there");
            let (now, left) = bytes.split_at(bytes.len().min(PIECE - piece.len()));
            piece.extend_from_slice(now);
            bytes = left;
        }
        while self.pieces.len() > MOST {
            self.gone += PIECE as u64;
            self.pieces.pop_front();
        }
    }

    /// What stands from this byte on, as far as the end of a piece; none where that is gone already.
    fn from(&self, at: u64) -> Option<&[u8]> {
        let at = usize::try_from(at.checked_sub(self.gone)?).ok()?;
        let piece = self.pieces.get(at / PIECE);
        Some(
            piece
                .and_then(|piece| piece.get(at % PIECE..))
                .unwrap_or_default(),
        )
    }
}

impl Log {
    /// Writes this down, or says why it has no bytes.
    pub(crate) fn tells(&self, item: &Item) -> Result<(), &'static str> {
        let bytes = item.bytes()?;
        held(&self.row).takes(&bytes);
        self.grows.notify_all();
        Ok(())
    }

    /// The show has begun then.
    pub(crate) fn has_begun(&self, at: Instant) {
        held(&self.row).begun = Some(at);
    }

    /// Nothing follows.
    pub(crate) fn is_over(&self) {
        held(&self.row).is_over = true;
        self.grows.notify_all();
    }

    /// Whether every follower that is there has read so many versions.
    pub(crate) fn all_have(&self, versions: u64) -> bool {
        held(&self.members).values().all(|&has| has >= versions)
    }

    /// How many followers there are now.
    pub(crate) fn followers(&self) -> usize {
        held(&self.members).len()
    }

    /// What the followers have said since the last time.
    pub(crate) fn lines(&self) -> Vec<String> {
        std::mem::take(&mut *held(&self.lines))
    }

    /// How long ago the show has begun; none before that and once it is over.
    fn time(&self) -> Option<Duration> {
        let row = held(&self.row);
        row.begun.filter(|_| !row.is_over).map(|at| at.elapsed())
    }
}

/// A follower as long as it is connected.
struct Member<'l>(&'l Log, SocketAddr);

impl Drop for Member<'_> {
    fn drop(&mut self) {
        held(&self.0.members).remove(&self.1);
    }
}

fn serves(
    mut stream: TcpStream,
    from: SocketAddr,
    logs: &Weak<Mutex<Option<Arc<Log>>>>,
) -> std::io::Result<()> {
    stream.set_nonblocking(false)?;
    stream.set_nodelay(true)?;
    stream.set_read_timeout(Some(PATIENCE))?;
    stream.set_write_timeout(Some(PATIENCE))?;
    let mut greeting = [0; GREETING.len()];
    stream.read_exact(&mut greeting)?;
    if greeting != *GREETING {
        return Ok(());
    }
    let mut engine = [0; ENGINE.len()];
    let mut wish = [0; 17];
    stream.read_exact(&mut engine)?;
    stream.read_exact(&mut wish)?;
    let number = |at: usize| u64::from_le_bytes(std::array::from_fn(|k| wish[at + k]));
    let (id, at) = (number(1), number(9));
    if engine != *ENGINE.as_bytes() {
        return refuses(&mut stream, super::join::ANOTHER_ENGINE);
    }
    let log = logs.upgrade().and_then(|logs| held(&logs).clone());
    let Some(log) = log.filter(|log| !held(&log.row).is_over) else {
        return refuses(&mut stream, "no program performs there");
    };
    if id != 0 && id != log.id {
        return refuses(&mut stream, super::join::ANOTHER);
    }
    if wish[0] == TO_FOLLOW && held(&log.row).from(at).is_none() {
        return refuses(
            &mut stream,
            "its show goes on for too long to follow it from the beginning",
        );
    }
    stream.write_all(&[1])?;
    stream.write_all(&log.id.to_le_bytes())?;
    match wish[0] {
        TO_FOLLOW => {
            held(&log.members).insert(from, 0);
            let _member = Member(&log, from);
            let ends = AtomicBool::new(false);
            let mut hears = stream.try_clone()?;
            std::thread::scope(|scope| {
                scope.spawn(|| {
                    let _ = listens(&mut hears, from, &log, &ends);
                    ends.store(true, Ordering::Relaxed);
                });
                let sent = sends(&mut stream, at, &log, &ends);
                // Who has the whole show ends it and goes then, and until then all is read that comes from there: Windows
                // takes away from the other side what it has not read yet of a connection that ends with something unread.
                let ends_there = matches!(sent, Ok(true));
                ends.store(!ends_there, Ordering::Relaxed);
                let _ = stream.shutdown(match ends_there {
                    true => Shutdown::Write,
                    false => Shutdown::Both,
                });
                sent.map(|_| ())
            })
        }
        TO_KNOW_THE_TIME => {
            while !held(&log.row).is_over {
                stream.read_exact(&mut [0])?;
                let time = log.time().map(|time| time.as_nanos() as u64);
                stream.write_all(&time.unwrap_or(u64::MAX).to_le_bytes())?;
            }
            Ok(())
        }
        _ => Ok(()),
    }
}

fn refuses(stream: &mut TcpStream, why: &str) -> std::io::Result<()> {
    stream.write_all(&[0])?;
    stream.write_all(&(why.len() as u64).to_le_bytes())?;
    stream.write_all(why.as_bytes())
}

/// Sends the row from this byte on, until the show is over, and says whether that was all of it.
fn sends(
    stream: &mut TcpStream,
    mut at: u64,
    log: &Log,
    ends: &AtomicBool,
) -> std::io::Result<bool> {
    let mut bytes = Vec::new();
    while !ends.load(Ordering::Relaxed) {
        bytes.clear();
        {
            let mut row = held(&log.row);
            if row.end() <= at && !row.is_over {
                let waits = log.grows.wait_timeout(row, PATIENCE / 8);
                row = waits.unwrap_or_else(PoisonError::into_inner).0;
            }
            match row.from(at) {
                Some(more) => bytes.extend_from_slice(more),
                // It has fallen so far behind that what it needs is gone.
                None => return Ok(false),
            }
            if bytes.is_empty() && row.is_over {
                return Ok(true);
            }
        }
        stream.write_all(&bytes)?;
        at += bytes.len() as u64;
    }
    Ok(false)
}

/// Takes what a follower says, as long as it says anything: from one whose cable is pulled out nothing else would tell.
fn listens(
    stream: &mut TcpStream,
    from: SocketAddr,
    log: &Log,
    ends: &AtomicBool,
) -> std::io::Result<()> {
    let mut kind = [0];
    while !ends.load(Ordering::Relaxed) {
        match stream.read(&mut kind) {
            Ok(0) => return Ok(()),
            Err(e) if e.kind() == ErrorKind::Interrupted => continue,
            Err(e) => return Err(e),
            Ok(_) => {}
        }
        let mut number = [0; 8];
        stream.read_exact(&mut number)?;
        let number = u64::from_le_bytes(number);
        match kind[0] {
            IS_READY => {
                if let Some(has) = held(&log.members).get_mut(&from) {
                    *has = number;
                }
            }
            IS_THERE => {}
            SAYS_A_LINE if number <= LONGEST as u64 => {
                let mut line = vec![0; number as usize];
                stream.read_exact(&mut line)?;
                let mut lines = held(&log.lines);
                // A recording has one line for each.
                if let Ok(line) = String::from_utf8(line)
                    && !line.contains(char::is_control)
                    && lines.len() < LINES
                {
                    lines.push(line);
                }
            }
            _ => return Ok(()),
        }
    }
    Ok(())
}

/// What a lock holds. Where the other thread broke down holding it, it is still whole.
fn held<T>(of: &Mutex<T>) -> MutexGuard<'_, T> {
    of.lock().unwrap_or_else(PoisonError::into_inner)
}

#[test]
fn a_row_gives_each_byte_once_and_forgets_the_oldest() {
    let mut row = Row::default();
    let bytes: Vec<u8> = (0..PIECE + 10).map(|k| (k % 251) as u8).collect();
    row.takes(&bytes[..7]);
    row.takes(&bytes[7..]);
    assert_eq!((row.end(), row.pieces.len()), (bytes.len() as u64, 2));
    let first = row.from(5).unwrap().to_vec();
    let second = row.from(PIECE as u64).unwrap();
    assert_eq!([&first, second].concat(), bytes[5..]);
    assert!(row.from(row.end()).unwrap().is_empty());
    for _ in 0..MOST {
        row.takes(&bytes[..PIECE]);
    }
    assert_eq!((row.pieces.len(), row.gone), (MOST, 2 * PIECE as u64));
    assert!(row.from(row.gone - 1).is_none() && row.from(row.gone).is_some());
}

/// Someone who follows this leader from the beginning of its show.
#[cfg(test)]
fn follows(leader: &Leader) -> TcpStream {
    let mut stream = TcpStream::connect((Ipv4Addr::LOCALHOST, leader.port())).unwrap();
    let hello = [&GREETING[..], ENGINE.as_bytes(), &[TO_FOLLOW], &[0; 16]].concat();
    stream.write_all(&hello).unwrap();
    let mut welcome = [0; 9];
    stream.read_exact(&mut welcome).unwrap();
    assert_eq!(welcome[0], 1);
    waits_until(|| leader.followers() == 1);
    stream
}

#[cfg(test)]
fn waits_until(is_so: impl Fn() -> bool) {
    let begun = Instant::now();
    while !is_so() {
        assert!(begun.elapsed() < 5 * PATIENCE);
        std::thread::sleep(REST);
    }
}

/// The leader reads what a follower says until that goes, also where it has the end of the show already.
#[test]
fn a_connection_ends_with_the_follower() {
    let leader = Leader::at(0).unwrap();
    let log = leader.begins();
    let mut follower = follows(&leader);
    log.tells(&Item::Ends(7)).unwrap();
    log.is_over();
    let mut all = Vec::new();
    follower.read_to_end(&mut all).unwrap();
    assert_eq!(all, Item::Ends(7).bytes().unwrap());
    let is_there = [&[IS_THERE][..], &[0; 8]].concat();
    for _ in 0..3 {
        // Nobody who had gone would take a second one.
        follower.write_all(&is_there).unwrap();
        std::thread::sleep(REST);
    }
    assert_eq!(log.followers(), 1);
    drop(follower);
    waits_until(|| log.followers() == 0);
}

/// A leader goes only once its followers have had the end of the show, but it does not wait for ever for one that stays.
#[test]
fn a_leader_goes_behind_its_followers() {
    for stays in [false, true] {
        let leader = Leader::at(0).unwrap();
        let log = leader.begins();
        let mut follower = follows(&leader);
        log.tells(&Item::Ends(7)).unwrap();
        let (says, hears) = std::sync::mpsc::channel::<()>();
        let there = std::thread::spawn(move || {
            follower.read_to_end(&mut Vec::new()).unwrap();
            std::thread::sleep(2 * REST);
            if stays {
                let _ = hears.recv();
            }
        });
        let begun = Instant::now();
        drop(leader);
        assert_eq!(log.followers(), usize::from(stays));
        assert!(stays || begun.elapsed() >= 2 * REST);
        drop(says);
        there.join().unwrap();
    }
}
