//! A time zone as a file in the format TZif keeps it (RFC 9636).

use super::computer::zone_of;
use super::{Zone, rule};

/// A block of a file in the format TZif: how far the clocks of its zone are ahead of UTC at first, and the changes.
struct Block<'b> {
    first: i64,
    changes: Vec<(i64, i64)>,
    /// What stands behind it in the file.
    rest: &'b [u8],
}

impl<'b> Block<'b> {
    /// The block at the beginning of these bytes, whose points in time have so many bytes each.
    fn at(bytes: &'b [u8], size: usize) -> Option<Block<'b>> {
        const HEADER: usize = 44;
        /// The bytes of a period: how far ahead it is in four, whether it is summer time, and where its name stands.
        const PERIOD: usize = 6;
        let (header, bytes) = bytes.split_at_checked(HEADER)?;
        let mut counts = [0_usize; 6];
        for (count, &bytes) in counts.iter_mut().zip(header[20..].as_chunks().0) {
            *count = usize::try_from(i32::from_be_bytes(bytes)).ok()?;
        }
        let [utc, standard, leaps, times, periods, names] = counts;
        let (from, bytes) = bytes.split_at_checked(times.checked_mul(size)?)?;
        let (which, bytes) = bytes.split_at_checked(times)?;
        let (periods, bytes) = bytes.split_at_checked(periods.checked_mul(PERIOD)?)?;
        let leaps = leaps.checked_mul(size + 4)?;
        let (_, rest) = [names, leaps, standard, utc]
            .iter()
            .try_fold(0_usize, |sum, &of| sum.checked_add(of))
            .and_then(|behind| bytes.split_at_checked(behind))?;
        let (periods, _) = periods.as_chunks::<PERIOD>();
        let ahead: Vec<i64> = periods.iter().map(|of| number(&of[..4])).collect();
        let changes = from.chunks_exact(size).map(number).zip(which);
        let changes = changes.map(|(from, &k)| Some((from, *ahead.get(usize::from(k))?)));
        Some(Block {
            first: *ahead.first()?,
            changes: changes.collect::<Option<_>>()?,
            rest,
        })
    }
}

/// The number that these bytes hold, the highest first and in two's complement.
fn number(bytes: &[u8]) -> i64 {
    let is_negative = bytes.first().is_some_and(|&highest| highest > 127);
    let none = if is_negative { -1 } else { 0 };
    bytes
        .iter()
        .fold(none, |number, &byte| number << 8 | i64::from(byte))
}

/// The zone that a file in the format TZif names (RFC 9636).
pub(super) fn zone(bytes: &[u8]) -> Option<Zone> {
    if !bytes.starts_with(b"TZif") {
        return None;
    }
    let short = Block::at(bytes, 4)?;
    if bytes[4] == 0 {
        return zone_of(short.first, &short.changes);
    }
    // From the second version on the same stands there again with longer points in time, and behind it, between two
    // ends of a line, the rule for all that comes after the last of them.
    let Block {
        first,
        mut changes,
        rest,
    } = Block::at(short.rest, 8)?;
    let rule = std::str::from_utf8(rest).ok()?.strip_prefix('\n')?;
    let (rule, _) = rule.split_once('\n')?;
    if !rule.is_empty() {
        let last = changes.last().map(|&(from, _)| from);
        let later = rule::read(rule)?.changes().into_iter();
        changes.extend(later.filter(|&(from, _)| last.is_none_or(|last| from > last)));
    }
    zone_of(first, &changes)
}

#[cfg(test)]
mod tests {
    use super::*;

    const RULE: &str = "CET-1CEST,M3.5.0,M10.5.0/3";

    /// One block of a file of this version, with points in time of so many bytes: the distances of two periods, and
    /// the changes to one of them each.
    fn block(version: u8, size: usize, ahead: [i32; 2], changes: &[(i64, u8)]) -> Vec<u8> {
        let mut bytes = b"TZif".to_vec();
        bytes.push(version);
        bytes.extend([0; 15]);
        // How many marks there are of a kind that no one reads, of leap seconds, changes, periods and letters.
        let counts = [2, 2, 1, changes.len() as u32, 2, 8];
        bytes.extend(counts.iter().flat_map(|count| count.to_be_bytes()));
        for (from, _) in changes {
            bytes.extend(&from.to_be_bytes()[8 - size..]);
        }
        bytes.extend(changes.iter().map(|&(_, which)| which));
        for (k, ahead) in ahead.iter().enumerate() {
            bytes.extend(ahead.to_be_bytes());
            bytes.extend([k as u8, 4 * k as u8]);
        }
        bytes.extend(b"CET\0EST\0");
        bytes.extend(vec![0; size + 4 + 2 + 2]);
        bytes
    }

    /// The changes of the rule, as a file names them.
    fn changes() -> Vec<(i64, u8)> {
        let changes = rule::read(RULE).unwrap().changes();
        let of = |(from, ahead)| (from, u8::from(ahead == 7200));
        changes.into_iter().map(of).collect()
    }

    /// A file says the same whether it names all changes, only a rule, or some and behind them a rule.
    #[test]
    fn a_file_names_its_changes_or_a_rule() {
        let whole = rule::zone(RULE).unwrap();
        let ahead = [3600, 7200];
        let changes = changes();
        let first = block(0, 4, [0, 0], &[]);
        for (named, rule) in [
            (changes.as_slice(), ""),
            (&[], RULE),
            (&changes[..60], RULE),
        ] {
            let file = [&first[..4], b"2", &first[5..]].concat();
            let file = [file, block(b'2', 8, ahead, named)].concat();
            let file = [&file, "\n".as_bytes(), rule.as_bytes(), b"\n"].concat();
            assert_eq!(zone(&file), Some(whole.clone()), "{rule}");
            // A part of it is no file, and nothing in it ends the engine.
            for end in 0..file.len() {
                assert_eq!(zone(&file[..end]), None);
            }
            for at in 0..file.len().min(200) {
                let mut other = file.clone();
                other[at] ^= 0xff;
                zone(&other);
            }
        }
        // The oldest version has points of four bytes, which end in 2038, and no rule.
        let named = &changes[..100];
        let old = zone(&block(0, 4, ahead, named)).unwrap();
        assert_eq!(old.changes[..], whole.changes[..old.changes.len()]);
        assert_eq!(old.changes.len(), 98);
        assert_eq!(zone(b"CET-1CEST"), None);
    }
}
