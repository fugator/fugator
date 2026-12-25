//! A serial port that is a file for the system, which `stty` makes a serial port of; both Linux and macOS have it.

use std::fs::{File, TryLockError};
use std::io::{self, ErrorKind};
use std::process::{Command, Stdio};
use std::time::Duration;

use super::ends_well;

pub(crate) type Cable = File;

/// How long `stty` may take, so that a port that does not answer holds up nothing.
const PATIENCE: Duration = Duration::from_secs(2);

/// How the port is opened: `O_NOCTTY`, so that it does not become the terminal of the engine, and `O_NONBLOCK`, so that
/// nothing waits for it.
#[cfg(any(target_os = "linux", target_os = "android"))]
const FLAGS: i32 = 0o400 | 0o4000;
#[cfg(target_vendor = "apple")]
const FLAGS: i32 = 0x2_0000 | 0x4;

/// Opens the port with 8 bits to a sign, no parity and one stop bit, as an Arduino has it.
pub(super) fn open(
    name: &str,
    baud: u32,
    _: &mut dyn FnMut(io::Error) -> bool,
) -> io::Result<File> {
    let file = opened(name)?;
    match file.try_lock() {
        Err(TryLockError::WouldBlock) => {
            let problem = "another device or another program has it";
            return Err(io::Error::new(ErrorKind::ResourceBusy, problem));
        }
        // Not every system can lock a port.
        Ok(()) | Err(TryLockError::Error(_)) => {}
    }
    let words = "raw -echo -iexten cs8 -parenb -cstopb -crtscts clocal cread";
    // By its name and not as the standard input, so that `stty` never sets the terminal of whoever performs.
    let port = if cfg!(target_vendor = "apple") {
        "-f"
    } else {
        "-F"
    };
    let stty = Command::new("stty")
        .args([port, name])
        .arg(baud.to_string())
        .args(words.split(' '))
        .env("LC_ALL", "C")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn();
    let mut stty = stty.map_err(|e| io::Error::new(e.kind(), format!("stty: {e}")))?;
    ends_well(&mut stty, PATIENCE)?;
    Ok(file)
}

/// Closes the port. The system waits then until all that goes out is out, which whoever opens it next does not have to do.
pub(super) fn closes(file: File) {
    let _ = file.unlock();
    std::thread::spawn(move || drop(file));
}

#[cfg(any(target_os = "linux", target_os = "android", target_vendor = "apple"))]
fn opened(name: &str) -> io::Result<File> {
    use std::os::unix::fs::OpenOptionsExt;
    let mut options = File::options();
    options.read(true).write(true).custom_flags(FLAGS);
    options.open(name)
}

#[cfg(not(any(target_os = "linux", target_os = "android", target_vendor = "apple")))]
fn opened(_: &str) -> io::Result<File> {
    let problem = "the engine opens a serial port on Linux, macOS and Windows only";
    Err(io::Error::new(ErrorKind::Unsupported, problem))
}
