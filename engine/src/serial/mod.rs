//! A serial port, at which an Arduino or another small computer hangs: lines of text come in and go out (DEVICE-06,
//! DEVICE-94). How a system opens one and hands it on byte by byte is in a file of its own.

use std::io::{self, ErrorKind, Read, Write};
use std::process::Child;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::time::{Duration, Instant};

use crate::named::Named;

#[cfg(not(windows))]
mod file;
#[cfg(any(windows, test))]
mod process;

#[cfg(not(windows))]
use file as system;
#[cfg(windows)]
use process as system;

/// How long the engine waits before it tries again to open a port.
const AGAIN: Duration = Duration::from_secs(1);
/// What comes in so soon after a port is open may belong to a line that began before. Some cables hold back what they
/// have for 16 milliseconds.
const SETTLES: Duration = Duration::from_millis(50);
/// How many bytes a port takes in within one tick of `show`; what is behind them waits for the next.
const BYTES: usize = 1 << 17;
/// The longest line, in bytes: something that sends so many without an end sends no lines.
const LONGEST: usize = 1 << 16;
/// How many bytes wait to go out: at 9600 baud those of about four seconds.
const WAITING: usize = 4096;

/// Why a line does not count.
const NO_TEXT: &str = "it is no text in UTF-8";
const TOO_LONG: &str = "it is longer than a line may be";
const A_REST: &str = "it may have begun before the port was open";
/// Why a message does not go out.
const FULL: &str = "the port takes no more now";
const NO_LINE: &str = "a text with a line break is more than one line";

/// The lines that have come in, each without its end, LF or CR LF; and why one does not count, if there is such a one.
type Lines = (Vec<String>, Option<&'static str>);

/// A port that is open, or whatever else a test puts in its place.
pub(crate) struct Port<F = system::Cable> {
    /// As the system calls it.
    pub(crate) name: String,
    cable: F,
    /// The lines that came in while it was opened, and why one of them does not count.
    first: Lines,
    /// What came behind the last end of a line.
    came: Vec<u8>,
    /// Of the line that comes, the beginning may be missing.
    is_a_rest: bool,
    /// The line that comes is too long, and its rest does not count either.
    is_too_long: bool,
    /// What the port has not taken yet of what goes out.
    goes: Vec<u8>,
}

/// A port that is being opened. When it is dropped, nobody tries any longer.
pub(crate) struct Opening {
    hear: Receiver<io::Result<Port>>,
    _asks: Sender<()>,
}

impl Opening {
    /// Opens the first port that this means and that can be opened (PLUG-02) at so many bits a second, again and again
    /// until there is one. That takes a while, so it is done beside the program.
    pub(crate) fn begin(named: &Named, baud: u32) -> Opening {
        let (send, hear) = channel();
        let (asks, is_asked) = channel();
        let named = named.clone();
        std::thread::spawn(move || {
            let mut says = |why| send.send(Err(why)).is_ok();
            loop {
                let port = system::open(&named, baud, &mut says);
                let port = port.map(|(name, cable)| Port::over(name, cable));
                match port.and_then(|port| port.settled(SETTLES)) {
                    Ok(port) => {
                        // If nobody hears it, it closes with this thread.
                        let _ = send.send(Ok(port));
                        return;
                    }
                    Err(why) => drop(says(why)),
                }
                // Else it would take the port for a moment from whoever opens it next.
                if is_asked.recv_timeout(AGAIN) != Err(RecvTimeoutError::Timeout) {
                    return;
                }
            }
        });
        Opening { hear, _asks: asks }
    }

    /// The port, or why it cannot be opened yet, if there is something new.
    pub(crate) fn hears(&self) -> Option<io::Result<Port>> {
        self.hear.try_recv().ok()
    }
}

impl Port {
    /// Closes the port, without waiting until it is closed.
    pub(crate) fn closes(self) {
        system::closes(self.cable);
    }
}

/// Waits until the command is over; what it said on standard error is the problem if it did not go well.
fn ends_well(command: &mut Child, patience: Duration) -> io::Result<()> {
    let begun = Instant::now();
    let status = loop {
        if let Some(status) = command.try_wait()? {
            break status;
        }
        if begun.elapsed() > patience {
            command.kill()?;
            command.wait()?;
            return Err(io::Error::new(
                ErrorKind::TimedOut,
                "the port does not answer",
            ));
        }
        std::thread::sleep(Duration::from_millis(1));
    };
    if status.success() {
        return Ok(());
    }
    let mut said = String::new();
    if let Some(mut from) = command.stderr.take() {
        from.read_to_string(&mut said)?;
    }
    let first = said.lines().next().unwrap_or("it failed without a word");
    Err(io::Error::other(first.to_string()))
}

impl<F: Read + Write> Port<F> {
    fn over(name: String, cable: F) -> Port<F> {
        Port {
            name,
            cable,
            first: Lines::default(),
            is_a_rest: false,
            came: Vec::new(),
            is_too_long: false,
            goes: Vec::new(),
        }
    }

    /// Waits for so long. What comes in meanwhile may be the rest of a line whose beginning nobody has seen, and a number
    /// without its first digits is another number: that line does not count.
    fn settled(mut self, time: Duration) -> io::Result<Port<F>> {
        std::thread::sleep(time);
        self.is_a_rest = true;
        self.first = self.lines()?;
        // As long as the first line has not come, `is_a_rest` stands.
        self.is_a_rest &= !self.came.is_empty() || self.is_too_long;
        Ok(self)
    }

    /// What has come in since the last time. What waits to go out goes on its way.
    pub(crate) fn lines(&mut self) -> io::Result<Lines> {
        self.goes_out()?;
        let ((mut lines, mut reason), mut bytes) = (std::mem::take(&mut self.first), 0);
        let mut part = [0; 4096];
        while bytes < BYTES {
            let length = match self.cable.read(&mut part) {
                Ok(0) => return Err(io::Error::new(ErrorKind::UnexpectedEof, "it was unplugged")),
                Ok(length) => length,
                Err(problem) if problem.kind() == ErrorKind::WouldBlock => break,
                Err(problem) if problem.kind() == ErrorKind::Interrupted => continue,
                Err(problem) => return Err(problem),
            };
            bytes += length;
            for part in part[..length].split_inclusive(|&byte| byte == b'\n') {
                match self.takes(part) {
                    Some(Ok(line)) => lines.push(line),
                    Some(Err(why)) => reason = Some(why),
                    None => {}
                }
            }
        }
        Ok((lines, reason))
    }

    /// Takes in a part of a line, with its end if it has come, and gives the line then.
    fn takes(&mut self, part: &[u8]) -> Option<Result<String, &'static str>> {
        let (part, is_whole) = match part.strip_suffix(b"\n") {
            Some(part) => (part, true),
            None => (part, false),
        };
        self.is_too_long |= self.came.len() + part.len() > LONGEST;
        match self.is_too_long {
            true => self.came.clear(),
            false => self.came.extend_from_slice(part),
        }
        if !is_whole {
            return None;
        }
        let mut line = std::mem::take(&mut self.came);
        let is_too_long = std::mem::take(&mut self.is_too_long);
        if std::mem::take(&mut self.is_a_rest) {
            return Some(Err(A_REST));
        }
        if is_too_long {
            return Some(Err(TOO_LONG));
        }
        line.pop_if(|last| *last == b'\r');
        Some(String::from_utf8(line).map_err(|_| NO_TEXT))
    }

    /// Sends a line, or says why it does not go out; what the port does not take at once goes with one of the next ticks.
    pub(crate) fn sends(&mut self, line: &str) -> io::Result<Option<&'static str>> {
        if line.contains(['\n', '\r']) {
            return Ok(Some(NO_LINE));
        }
        if !self.goes.is_empty() && self.goes.len() + line.len() >= WAITING {
            return Ok(Some(FULL));
        }
        self.goes.extend_from_slice(line.as_bytes());
        self.goes.push(b'\n');
        self.goes_out().map(|()| None)
    }

    fn goes_out(&mut self) -> io::Result<()> {
        while !self.goes.is_empty() {
            match self.cable.write(&self.goes) {
                Ok(0) => return Err(ErrorKind::WriteZero.into()),
                Ok(length) => drop(self.goes.drain(..length)),
                Err(problem) if problem.kind() == ErrorKind::WouldBlock => break,
                Err(problem) if problem.kind() == ErrorKind::Interrupted => {}
                Err(problem) => return Err(problem),
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A port at which this comes in, read by read, and which takes three bytes of each write, but of the first ones none.
    struct Fake {
        comes: Vec<Vec<u8>>,
        is_busy: usize,
        got: Vec<u8>,
    }

    impl Read for Fake {
        fn read(&mut self, into: &mut [u8]) -> io::Result<usize> {
            if self.comes.is_empty() {
                return Err(ErrorKind::WouldBlock.into());
            }
            let part = self.comes.remove(0);
            into[..part.len()].copy_from_slice(&part);
            Ok(part.len())
        }
    }

    impl Write for Fake {
        fn write(&mut self, from: &[u8]) -> io::Result<usize> {
            if self.is_busy > 0 {
                self.is_busy -= 1;
                return Err(ErrorKind::WouldBlock.into());
            }
            let length = from.len().min(3);
            self.got.extend_from_slice(&from[..length]);
            Ok(length)
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    fn port(comes: Vec<Vec<u8>>) -> Port<Fake> {
        let cable = Fake {
            comes,
            is_busy: 0,
            got: Vec::new(),
        };
        Port::over("COM3".to_string(), cable)
    }

    #[test]
    fn a_line_is_the_same_however_it_is_cut() {
        let bytes = "0.4 1\r\n\n\r\nH\u{e4}nsel\r x\nund".as_bytes();
        let whole = port(vec![bytes.to_vec()]).lines().unwrap();
        assert_eq!(whole.0, ["0.4 1", "", "", "H\u{e4}nsel\r x"]);
        for length in 1..bytes.len() {
            let parts = bytes.chunks(length).map(<[u8]>::to_vec).collect();
            assert_eq!(port(parts).lines().unwrap(), whole, "{length}");
        }
    }

    #[test]
    fn a_line_that_began_before_the_port_was_open_does_not_count() {
        let settled = |comes: &[&[u8]]| {
            let comes = comes.iter().map(|part| part.to_vec()).collect();
            port(comes).settled(Duration::ZERO).unwrap()
        };
        let mut port = settled(&[b"25 1\n0.5 1\n0."]);
        port.cable.comes = vec![b"75 1\n".to_vec()];
        let lines = vec!["0.5 1".into(), "0.75 1".into()];
        assert_eq!(port.lines().unwrap(), (lines, Some(A_REST)));
        let mut port = settled(&[b"25"]);
        assert_eq!(port.lines().unwrap(), (Vec::new(), None));
        port.cable.comes = vec![b" 1\n1\n".to_vec()];
        assert_eq!(port.lines().unwrap(), (vec!["1".into()], Some(A_REST)));
        // Where nothing has come, the first line comes whole.
        let mut port = settled(&[]);
        port.cable.comes = vec![b"bereit\n".to_vec()];
        assert_eq!(port.lines().unwrap(), (vec!["bereit".into()], None));
    }

    #[test]
    fn what_is_no_line_does_not_count() {
        let mut comes = vec![vec![b'1'; LONGEST / 16]; 17];
        comes.push(b"2\n3\n".to_vec());
        let mut port = port(comes);
        assert_eq!(port.lines().unwrap(), (vec!["3".into()], Some(TOO_LONG)));
        port.cable.comes = vec![b"4\n\xff\n5\n".to_vec()];
        let lines = vec!["4".into(), "5".into()];
        assert_eq!(port.lines().unwrap(), (lines, Some(NO_TEXT)));
        // A read that gives nothing is the end.
        port.cable.comes = vec![Vec::new()];
        assert!(port.lines().is_err());
    }

    #[test]
    fn lines_go_out_in_their_order() {
        let mut port = port(Vec::new());
        port.cable.is_busy = 2;
        for line in ["eins", "zwei", "drei"] {
            assert_eq!(port.sends(line).unwrap(), None);
        }
        assert_eq!(port.cable.got, b"eins\nzwei\ndrei\n");
        assert_eq!(port.sends("a\nb").unwrap(), Some(NO_LINE));
        port.cable.is_busy = usize::MAX;
        assert_eq!(port.sends(&"x".repeat(WAITING)).unwrap(), None);
        assert_eq!(port.sends("y").unwrap(), Some(FULL));
        port.cable.is_busy = 0;
        port.lines().unwrap();
        assert_eq!(port.sends("z").unwrap(), None);
        assert!(port.cable.got.ends_with(b"x\nz\n"));
    }
}
