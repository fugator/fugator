//! A serial port that is a file for the system, which `stty` makes a serial port of; both Linux and macOS have it.

use std::fs::{File, TryLockError, read_dir, read_to_string};
use std::io::{self, ErrorKind};
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::Duration;

use super::ends_well;
use crate::named::Named;

pub(crate) type Cable = File;

/// How long `stty` may take, so that a port that does not answer holds up nothing.
const PATIENCE: Duration = Duration::from_secs(2);

/// How the port is opened: `O_NOCTTY`, so that it does not become the terminal of the engine, and `O_NONBLOCK`, so that
/// nothing waits for it.
#[cfg(any(target_os = "linux", target_os = "android"))]
const FLAGS: i32 = 0o400 | 0o4000;
#[cfg(target_vendor = "apple")]
const FLAGS: i32 = 0x2_0000 | 0x4;

/// Where one sees which serial ports there are, and how the names of their files begin.
#[cfg(target_vendor = "apple")]
const THERE: (&str, &str) = ("/dev", "cu.");
#[cfg(not(target_vendor = "apple"))]
const THERE: (&str, &str) = ("/sys/class/tty", "tty");

/// The terminal of whoever performs, which is no port.
const TERMINAL: &str = "/dev/tty";

/// Opens the first port that a program means and that can be opened, and says what it is called.
pub(super) fn open(
    named: &Named,
    baud: u32,
    _: &mut dyn FnMut(io::Error) -> bool,
) -> io::Result<(String, File)> {
    let mut problem = None;
    for name in meant(named, ports(THERE))? {
        match opens(&name, baud) {
            Ok(file) => return Ok((name, file)),
            Err(why) => problem = problem.or(Some(why)),
        }
    }
    Err(problem.unwrap_or_else(|| ErrorKind::NotFound.into()))
}

/// The ports that a program means, of those that are there; the error says that there is none.
fn meant(named: &Named, there: Vec<String>) -> io::Result<Vec<String>> {
    let meant = named.among(&there);
    if let Named::By(name) = named
        && meant.is_empty()
        && Path::new(name).is_absolute()
        && Path::new(name).exists()
        && name != TERMINAL
    {
        // A port has more names than the system lists, such as one that says what hangs at it.
        return Ok(vec![name.clone()]);
    }
    match (meant.is_empty(), there.is_empty()) {
        (false, _) => Ok(meant.into_iter().map(|k| there[k].clone()).collect()),
        (true, true) => Err(io::Error::other("there is no serial port")),
        (true, false) => Err(io::Error::other(named.is_none_of(there))),
    }
}

/// The serial ports that there are, in the order of their names and of the numbers behind them.
fn ports((folder, begins): (&str, &str)) -> Vec<String> {
    let there = read_dir(folder).into_iter().flatten().flatten();
    let there = there.filter_map(|of| of.file_name().into_string().ok());
    let is_one = |name: &String| {
        let of = Path::new(folder).join(name);
        // For Linux each terminal is a tty. One with a device behind it is a port, and one of type 0 a port for which
        // this computer has no part.
        let is_a_port = cfg!(target_vendor = "apple")
            || of.join("device").exists()
                && read_to_string(of.join("type")).map_or(true, |of| of.trim() != "0");
        name.starts_with(begins) && is_a_port
    };
    let mut there: Vec<String> = there.filter(is_one).collect();
    there.sort_by_cached_key(|name| {
        let word = name.trim_end_matches(|sign: char| sign.is_ascii_digit());
        let number: Option<u64> = name[word.len()..].parse().ok();
        (word.to_string(), number, name.clone())
    });
    there.iter().map(|name| format!("/dev/{name}")).collect()
}

/// Opens this port with 8 bits to a sign, no parity and one stop bit, as an Arduino has it.
fn opens(name: &str, baud: u32) -> io::Result<File> {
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

#[cfg(test)]
mod tests {
    use super::*;

    /// PLUG-01, PLUG-04: what a person writes behind `:device` means the ports that the system lists.
    #[test]
    #[cfg(not(target_vendor = "apple"))]
    fn a_part_of_a_name_finds_the_port() {
        let folder = std::env::temp_dir().join(format!("fugator-ports-{}", std::process::id()));
        let port = |name: &str, has: &[(&str, &str)]| {
            std::fs::create_dir_all(folder.join(name)).unwrap();
            for (file, says) in has {
                std::fs::write(folder.join(name).join(file), says).unwrap();
            }
        };
        for name in ["ttyUSB10", "ttyUSB2", "ttyACM0"] {
            port(name, &[("device", "")]);
        }
        port("ttyS0", &[("device", ""), ("type", "4\n")]);
        port("ttyS1", &[("device", ""), ("type", "0\n")]);
        port("tty1", &[]);
        port("hvc0", &[("device", "")]);
        let there = ports((folder.to_str().unwrap(), "tty"));
        std::fs::remove_dir_all(&folder).unwrap();
        let names = [
            "/dev/ttyACM0",
            "/dev/ttyS0",
            "/dev/ttyUSB2",
            "/dev/ttyUSB10",
        ];
        assert_eq!(there, names);

        let by = |name: &str| meant(&Named::By(name.to_string()), there.clone());
        assert_eq!(by("USB").unwrap(), names[2..]);
        assert_eq!(by("/dev/ttyUSB2").unwrap(), [names[2]]);
        // It is there, though it is not on the list.
        assert_eq!(by("/dev/null").unwrap(), ["/dev/null"]);
        // So is the terminal of whoever performs, but it is no port.
        assert_eq!(by(TERMINAL).unwrap(), names);
        assert!(meant(&Named::By(TERMINAL.to_string()), Vec::new()).is_err());
        assert_eq!(
            meant(&Named::Number(Some(1)), there.clone()).unwrap(),
            [names[1]]
        );
        let none = by("usb").unwrap_err().to_string();
        assert!(names.iter().all(|name| none.contains(name)), "{none}");
        assert!(meant(&Named::Number(None), Vec::new()).is_err());
    }
}
