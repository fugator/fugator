//! The last light of a program that is broken off, as with Ctrl-C (FALLBACK-19). Nothing in `play` gets to send it then, so
//! a process beside it does: it hears from `play` what is to go out, and once it hears no more, without that `play` has said
//! that it is done, it sends that.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::io::{self, BufRead, Write};
use std::net::{Ipv4Addr, SocketAddrV4, UdpSocket};
use std::path::Path;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

/// The argument with which a program of the engine is this process.
const BESIDE: &str = "--last-light";
/// The line that says that `play` has sent it itself.
const DONE: &str = ".";

/// Packets, each with where it goes, in their order.
pub(crate) type Packets = Vec<(SocketAddrV4, Vec<u8>)>;

/// Whether this executable answers to that argument, as every one is to that lets programs perform.
static ANSWERS: AtomicBool = AtomicBool::new(false);

/// If this process was begun to send the last light, does so, and says that it did. An executable asks this before it does
/// anything else; the light of one that does not stays as it is where it is broken off.
#[must_use]
pub fn sends_the_last_light() -> bool {
    ANSWERS.store(true, Relaxed);
    if std::env::args().nth(1).as_deref() != Some(BESIDE) {
        return false;
    }
    let last = heard(io::stdin().lock()).unwrap_or_default();
    // Nobody is left to hear that something did not get there.
    if let Ok(socket) = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)) {
        let _ = socket.set_broadcast(true);
        for (to, packet) in last {
            let _ = socket.send_to(&packet, to);
        }
    }
    true
}

/// What is to go out of what is said there; none where whoever says it is done.
fn heard(mut says: impl BufRead) -> Option<Packets> {
    let mut devices: BTreeMap<String, Packets> = BTreeMap::new();
    let mut line = String::new();
    loop {
        line.clear();
        // A line without an end was broken off itself: what stood before it counts.
        let is_whole = says.read_line(&mut line).is_ok() && line.ends_with('\n');
        let mut words = line.split_whitespace();
        match (is_whole, words.next()) {
            (false, _) => return Some(devices.into_values().flatten().collect()),
            (true, Some(DONE)) => return None,
            (true, Some(device)) => {
                let words: Vec<&str> = words.collect();
                let (packets, _) = words.as_chunks::<2>();
                let packets = packets.iter();
                let packets = packets.filter_map(|[to, of]| Some((to.parse().ok()?, bytes(of)?)));
                devices.insert(device.to_string(), packets.collect());
            }
            (true, None) => {}
        }
    }
}

const DIGITS: &[u8; 16] = b"0123456789abcdef";

fn line_of(device: &str, packets: &Packets) -> String {
    let mut line = device.to_string();
    for (to, packet) in packets {
        let _ = write!(line, " {to} ");
        let digits = packet.iter().flat_map(|byte| [byte >> 4, byte & 0xF]);
        line.extend(digits.map(|digit| char::from(DIGITS[usize::from(digit)])));
    }
    line.push('\n');
    line
}

fn bytes(written: &str) -> Option<Vec<u8>> {
    let pairs = written.as_bytes().chunks(2);
    let pairs = pairs.map(|pair| u8::from_str_radix(std::str::from_utf8(pair).ok()?, 16).ok());
    pairs.collect()
}

/// This executable, as one that goes on where it is asked to end: whoever stops an installation, such as `systemd`, asks each
/// of its processes for that, and this one ends once `play` does.
#[cfg(unix)]
fn outliving(itself: &Path) -> Command {
    let mut command = Command::new("/bin/sh");
    let shell = "trap '' HUP INT TERM; exec \"$0\" \"$@\"";
    command.args(["-c", shell]).arg(itself);
    command
}

#[cfg(not(unix))]
fn outliving(itself: &Path) -> Command {
    Command::new(itself)
}

/// The process beside this one. When this goes, it goes, too.
#[derive(Debug)]
pub(crate) struct Beside {
    process: Child,
    hears: Option<ChildStdin>,
}

impl Beside {
    /// Begins it: the same executable with another argument. None where it does not answer to that, or does not begin.
    pub(crate) fn begin() -> Option<Beside> {
        let itself = ANSWERS.load(Relaxed).then(std::env::current_exe)?.ok()?;
        Beside::of(outliving(&itself)).or_else(|| Beside::of(Command::new(&itself)))
    }

    fn of(mut command: Command) -> Option<Beside> {
        command
            .arg(BESIDE)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        // What breaks off `play` is not to break it off with it.
        #[cfg(unix)]
        std::os::unix::process::CommandExt::process_group(&mut command, 0);
        #[cfg(windows)]
        std::os::windows::process::CommandExt::creation_flags(&mut command, 0x0800_0000);
        let mut process = command.spawn().ok()?;
        let hears = process.stdin.take();
        Some(Beside { process, hears })
    }

    /// From now on this is what is to go out for this device, instead of what was said before.
    pub(crate) fn hears(&mut self, device: &str, packets: &Packets) {
        self.says(&line_of(device, packets));
    }

    fn says(&mut self, line: &str) {
        let hears = self.hears.as_mut();
        if hears.is_some_and(|hears| hears.write_all(line.as_bytes()).is_err()) {
            self.hears = None;
        }
    }
}

impl Drop for Beside {
    fn drop(&mut self) {
        self.says(&format!("{DONE}\n"));
        self.hears = None;
        let _ = self.process.wait();
    }
}

#[cfg(test)]
mod tests {
    use super::{DONE, Packets, heard, line_of};

    /// FALLBACK-19: of each device what was said last counts, but for a line that was broken off, and nothing once `play`
    /// has said that it is done.
    #[test]
    fn what_was_said_last_goes_out() {
        let packets = |levels: &[u8]| -> Packets {
            let to = |port: u16| format!("127.0.0.1:{port}").parse().unwrap();
            vec![(to(5568), levels.to_vec()), (to(6454), vec![0, 255])]
        };
        let [first, second] = [&[1, 2][..], &[3]].map(packets);
        let said = [("a", &first), ("b", &first), ("a", &second)];
        let mut said: String = said.map(|(of, packets)| line_of(of, packets)).concat();
        let both = Some([&second[..], &first].concat());
        assert_eq!(heard(said.as_bytes()), both);
        let whole = line_of("b", &second);
        let broken = format!("{said}{}", &whole[..whole.len() - 3]);
        assert_eq!(heard(broken.as_bytes()), both);
        said.push_str(&line_of("b", &Vec::new()));
        assert_eq!(heard(said.as_bytes()), Some(second));
        assert_eq!(heard(format!("{said}{DONE}\n").as_bytes()), None);
        assert_eq!(heard(&b""[..]), Some(Vec::new()));
    }
}
