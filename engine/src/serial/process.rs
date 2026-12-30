//! A serial port that a process of its own holds open and that is read and written through it. On Windows that is one of
//! PowerShell, which every Windows has: what makes a serial port of a file there the standard library does not offer.

use std::collections::VecDeque;
use std::io::{self, ErrorKind, Read, Write};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, TryRecvError, sync_channel};
use std::time::Duration;

use super::ends_well;

/// How many parts of what came in wait at most until the program takes them.
const PARTS: usize = 32;
/// How many bytes go out at once.
const PART: usize = 4096;
/// How long the process may take to close the port.
const PATIENCE: Duration = Duration::from_secs(2);

/// What the first byte of a part says of the bytes in it: why the port cannot be opened now, that it is open, what came
/// in, and that what was to go out is out. Behind that it is open stands how the system calls the port.
const WHY: u8 = 0;
const OPEN: u8 = 1;
const CAME: u8 = 2;
const OUT: u8 = 3;

/// The process, once the port is open.
pub(crate) struct Process {
    /// None once it is to end.
    child: Option<Child>,
    /// Without it the process closes the port.
    asks: Option<ChildStdin>,
    parts: Receiver<Vec<u8>>,
    /// What of the parts nobody has read yet.
    came: VecDeque<u8>,
    /// Whether something goes out now; nothing else does until it is out.
    is_going_out: Arc<AtomicBool>,
}

#[cfg(windows)]
pub(crate) type Cable = Process;

#[cfg(windows)]
pub(super) fn open(
    named: &crate::named::Named,
    baud: u32,
    says: &mut dyn FnMut(io::Error) -> bool,
) -> io::Result<(String, Process)> {
    use crate::named::Named;
    use std::os::windows::process::CommandExt;
    // A name that is empty is no variable there.
    let (name, number) = match named {
        Named::By(name) => (name.as_str(), None),
        // None has the number -1.
        Named::Number(number) => (
            "",
            Some(number.and_then(|k| i32::try_from(k).ok()).unwrap_or(-1)),
        ),
    };
    let mut command = Command::new("powershell.exe");
    command
        .args(["-NoLogo", "-NoProfile", "-NonInteractive"])
        .args(["-InputFormat", "None", "-Command", include_str!("port.ps1")])
        .env("FUGATOR_PORT", name)
        .env(
            "FUGATOR_NUMBER",
            number.map_or(String::new(), |number| number.to_string()),
        )
        .env("FUGATOR_BAUD", baud.to_string())
        // CREATE_NO_WINDOW: a window of its own would come up for each port.
        .creation_flags(0x0800_0000);
    Process::begin(&mut command, says)
}

#[cfg(windows)]
pub(super) fn closes(process: Process) {
    drop(process);
}

impl Process {
    /// Starts it, and waits until the port is open: what it is called comes with it. Says each time why it is not; when
    /// that is false, nobody waits for the port any more.
    fn begin(
        command: &mut Command,
        says: &mut dyn FnMut(io::Error) -> bool,
    ) -> io::Result<(String, Process)> {
        let command = command.stdin(Stdio::piped()).stdout(Stdio::piped());
        let child = command.stderr(Stdio::piped()).spawn();
        let named = |e: io::Error| {
            let program = command.get_program().display();
            io::Error::new(e.kind(), format!("{program}: {e}"))
        };
        let mut child = child.map_err(named)?;
        let asks = child.stdin.take();
        let mut out = child.stdout.take().expect("it is piped");
        let (send, parts) = sync_channel(PARTS);
        let is_going_out = Arc::new(AtomicBool::new(false));
        let is_out = Arc::clone(&is_going_out);
        let mut process = Process {
            child: Some(child),
            asks,
            parts,
            came: VecDeque::new(),
            is_going_out,
        };
        let name = loop {
            match part(&mut out) {
                Ok((WHY, why)) => {
                    let why = String::from_utf8_lossy(&why).into_owned();
                    if !says(io::Error::other(why)) {
                        return Err(ErrorKind::NotConnected.into());
                    }
                }
                Ok((OPEN, name)) => break String::from_utf8_lossy(&name).into_owned(),
                Ok(_) => {}
                Err(problem) => {
                    // What it wrote on standard error says more, if it is over.
                    process.asks = None;
                    let mut child = process.child.take().expect("it has not ended");
                    ends_well(&mut child, PATIENCE)?;
                    return Err(problem);
                }
            }
        };
        std::thread::spawn(move || {
            while let Ok((kind, bytes)) = part(&mut out) {
                match kind {
                    CAME if send.send(bytes).is_err() => return,
                    OUT => is_out.store(false, Ordering::Release),
                    _ => {}
                }
            }
        });
        Ok((name, process))
    }
}

/// The next part of what the process says.
fn part(out: &mut ChildStdout) -> io::Result<(u8, Vec<u8>)> {
    let mut head = [0; 3];
    out.read_exact(&mut head)?;
    let [kind, length @ ..] = head;
    let mut bytes = vec![0; u16::from_le_bytes(length).into()];
    out.read_exact(&mut bytes)?;
    Ok((kind, bytes))
}

/// What has come in, without waiting for it.
impl Read for Process {
    fn read(&mut self, into: &mut [u8]) -> io::Result<usize> {
        if self.came.is_empty() {
            match self.parts.try_recv() {
                Ok(bytes) => self.came = bytes.into(),
                Err(TryRecvError::Empty) => return Err(ErrorKind::WouldBlock.into()),
                // The process is over: the port is gone.
                Err(TryRecvError::Disconnected) => return Ok(0),
            }
        }
        self.came.read(into)
    }
}

/// What goes out, without waiting until it is out.
impl Write for Process {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let asks = self.asks.as_mut().ok_or(ErrorKind::BrokenPipe)?;
        if self.is_going_out.swap(true, Ordering::Acquire) {
            return Err(ErrorKind::WouldBlock.into());
        }
        let bytes = &bytes[..bytes.len().min(PART)];
        asks.write_all(bytes)?;
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl Drop for Process {
    fn drop(&mut self) {
        self.asks = None;
        if let Some(mut child) = self.child.take() {
            // One that does not end by itself is ended; nobody waits for that.
            std::thread::spawn(move || ends_well(&mut child, PATIENCE));
        }
    }
}

#[cfg(all(test, unix))]
mod tests {
    use std::time::Instant;

    use super::*;

    /// A process that says this and then hands back, as what came in, each line that goes out, before it says that it is
    /// out.
    fn begun(
        first: &str,
        says: &mut dyn FnMut(io::Error) -> bool,
    ) -> io::Result<(String, Process)> {
        let then =
            r"while read -r line; do printf '\002\005\000%s' $line; printf '\003\000\000'; done";
        Process::begin(
            Command::new("sh").args(["-c", &(first.to_string() + then)]),
            says,
        )
    }

    const OPENS: &str = r"printf '\001\004\000COM3';";

    /// Reads so many bytes, however long they take.
    fn read(process: &mut Process, count: usize) -> Vec<u8> {
        let (begun, mut came) = (Instant::now(), Vec::new());
        while came.len() < count && begun.elapsed() < Duration::from_secs(10) {
            let mut byte = [0];
            match process.read(&mut byte) {
                Ok(0) => break,
                Ok(_) => came.extend(byte),
                Err(problem) => assert_eq!(problem.kind(), ErrorKind::WouldBlock),
            }
        }
        came
    }

    #[test]
    fn bytes_go_both_ways_without_waiting() {
        let (name, mut process) = begun(OPENS, &mut |_| false).unwrap();
        assert_eq!(name, "COM3");
        let mut writes = |line: &[u8]| {
            let begun = Instant::now();
            loop {
                match process.write(line) {
                    Ok(length) => break assert_eq!(length, line.len()),
                    Err(problem) => assert_eq!(problem.kind(), ErrorKind::WouldBlock),
                }
                assert!(begun.elapsed() < Duration::from_secs(10));
            }
        };
        writes(b"12345\n");
        writes(b"abcde\n");
        assert_eq!(read(&mut process, 10), b"12345abcde");
        // Without the process there is no port.
        process.child.as_mut().unwrap().kill().unwrap();
        assert_eq!(read(&mut process, 1), b"");
        assert_eq!(process.read(&mut [0]).unwrap(), 0);
    }

    #[test]
    fn it_says_why_the_port_is_not_open() {
        let why = r"printf '\000\003\000one'; printf '\000\004\000nope';".to_string();
        let mut said = Vec::new();
        let mut hears = |why: io::Error| {
            said.push(why.to_string());
            true
        };
        assert!(begun(&(why.clone() + OPENS), &mut hears).is_ok());
        assert_eq!(said, ["one", "nope"]);
        // Nobody waits for it any more.
        assert!(begun(&(why + OPENS), &mut |_| false).is_err());
        let ends = begun("echo no port >&2; exit 1;", &mut |_| true);
        assert_eq!(ends.err().unwrap().to_string(), "no port");
        let nothing = Process::begin(&mut Command::new("gibt-es-nicht"), &mut |_| true);
        assert!(nothing.is_err_and(|why| why.to_string().starts_with("gibt-es-nicht: ")));
    }
}
