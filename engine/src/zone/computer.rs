//! The time zone of the computer that the engine runs on, as its system keeps it: in the variable `TZ` and the file
//! `/etc/localtime`, or on Windows in the registry.

use std::ops::RangeInclusive;

use super::Zone;
#[cfg(not(windows))]
use super::file;
#[cfg(windows)]
use super::registry;
#[cfg(not(windows))]
use super::rule;
use crate::civil::{DAY, MICROS, days_of};

/// The years whose changes the engine takes. A computer knows few before them, and nobody knows those behind them.
pub(super) const YEARS: RangeInclusive<i64> = 1970..=2099;

/// The zone of this computer, or why the engine does not know it.
#[cfg(not(windows))]
pub(super) fn zone() -> Result<Zone, String> {
    use std::env::VarError;
    use std::path::Path;

    const FILE: &str = "/etc/localtime";
    const ZONES: &str = "/usr/share/zoneinfo";
    let read = |path: &Path| {
        let none = || format!("{} names no time zone", path.display());
        // What is no file, such as a pipe, may never end.
        let bytes = match std::fs::metadata(path) {
            Ok(of) if !of.is_file() => return Err(none()),
            Ok(_) => std::fs::read(path),
            Err(error) => Err(error),
        };
        let bytes = bytes.map_err(|error| format!("{}: {error}", path.display()))?;
        file::zone(&bytes).ok_or_else(none)
    };
    let named = match std::env::var("TZ") {
        Ok(named) => named,
        // Without the file a system is in UTC.
        Err(VarError::NotPresent) if !Path::new(FILE).exists() => return Ok(Zone::fixed(0)),
        Err(VarError::NotPresent) => return read(Path::new(FILE)),
        Err(error) => return Err(format!("TZ: {error}")),
    };
    match named.strip_prefix(':').unwrap_or(&named) {
        // One that is there and empty names UTC.
        "" => Ok(Zone::fixed(0)),
        name => {
            // A path from the root on stands for itself.
            let file = Path::new(ZONES).join(name);
            // This one a system knows without a file.
            let of_a_name = if name == "UTC" { "UTC0" } else { name };
            match rule::zone(of_a_name) {
                Some(zone) if !file.is_file() => Ok(zone),
                _ => read(&file),
            }
        }
    }
}

/// The zone of this computer, or why the engine does not know it.
#[cfg(windows)]
pub(super) fn zone() -> Result<Zone, String> {
    use std::os::windows::process::CommandExt;

    const KEY: &str = r"HKLM\SYSTEM\CurrentControlSet\Control\TimeZoneInformation";
    /// `CREATE_NO_WINDOW`: a program without a console opens none for this.
    const WITHOUT_A_WINDOW: u32 = 0x0800_0000;
    let root = std::env::var_os("SystemRoot").unwrap_or_else(|| r"C:\Windows".into());
    let reg = std::path::Path::new(&root).join(r"System32\reg.exe");
    let mut query = std::process::Command::new(&reg);
    let query = query.args(["query", KEY]).creation_flags(WITHOUT_A_WINDOW);
    let read = query
        .output()
        .map_err(|error| format!("{}: {error}", reg.display()))?;
    let zone = registry::zone(&String::from_utf8_lossy(&read.stdout));
    zone.ok_or(format!("{KEY} names no time zone"))
}

/// The zone with these changes, in the order of time and each as from which second on its clocks are how far ahead, and
/// before them so far; as far as the engine takes them, and to the minute, as a line names them. None where a
/// clock is a day or more ahead or behind.
pub(super) fn zone_of(first: i64, changes: &[(i64, i64)]) -> Option<Zone> {
    let day = DAY / MICROS;
    let to_the_minute =
        |ahead: i64| Some((ahead + 30).div_euclid(60) * 60).filter(|of| of.abs() < day);
    let begin = days_of(*YEARS.start(), 1, 1) * day;
    let end = days_of(*YEARS.end() + 1, 1, 1) * day;
    let mut zone = Zone::fixed(to_the_minute(first)?);
    for &(from, ahead) in changes.iter().filter(|&&(from, _)| from < end) {
        let ahead = to_the_minute(ahead)?;
        if from <= begin {
            zone.first = ahead;
            continue;
        }
        // Of two at one point the later one holds.
        let from = from * MICROS;
        zone.changes.pop_if(|&mut (before, _)| before == from);
        if ahead != zone.changes.last().map_or(zone.first, |&(_, ahead)| ahead) {
            zone.changes.push((from, ahead));
        }
    }
    Some(zone)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn this_computer_is_in_a_zone() {
        zone().unwrap();
    }

    /// Of a clock whose seconds are not whole minutes ahead a line names the nearest minute, and of one that is a day
    /// ahead none.
    #[test]
    fn a_zone_is_one_that_a_line_can_name() {
        let day = DAY / MICROS;
        let zone = zone_of(-1521, &[(0, 0), (day, 29), (2 * day, 31), (i64::MAX, 7200)]).unwrap();
        assert_eq!(zone.first, 0);
        assert_eq!(zone.changes, [(2 * DAY, 60)]);
        assert_eq!(Zone::read(&zone.line(5)), Some((5, zone)));
        assert_eq!(zone_of(day, &[]), None);
        assert_eq!(zone_of(0, &[(day, -day)]), None);
    }
}
