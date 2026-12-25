//! The time zone as Windows keeps it in the registry.

use super::{Zone, rule};

/// The zone in what `reg query` writes of the key `TimeZoneInformation`: distances in minutes to the west, and each
/// change of the clocks as eight numbers of 16 bits: a year that is 0, the month, the week in it, the hour, the minute,
/// the second, the milliseconds and the day of the week.
pub(super) fn zone(text: &str) -> Option<Zone> {
    let value = |name: &str| {
        text.lines().find_map(|line| {
            let mut words = line.split_whitespace();
            // Behind the name stands the kind of the value.
            (words.next() == Some(name)).then(|| words.nth(1))?
        })
    };
    let number = |name: &str| {
        let bits = u32::from_str_radix(value(name)?.strip_prefix("0x")?, 16).ok()?;
        Some(i64::from(bits.cast_signed()))
    };
    let change = |name: &str| {
        let bytes = value(name)?;
        let byte = |k: usize| u32::from_str_radix(bytes.get(2 * k..2 * k + 2)?, 16).ok();
        let part = |k: usize| Some(byte(2 * k)? + 256 * byte(2 * k + 1)?);
        let (year, month, week, day) = (part(0)?, part(1)?, part(2)?, part(7)?);
        let (hour, minute, second) = (part(3)?, part(4)?, part(5)?);
        // Without summer time the month is 0.
        let is_one = year == 0 && month != 0;
        is_one.then(|| format!("M{month}.{week}.{day}/{hour}:{minute}:{second}"))
    };
    let bias = number("Bias")?;
    // Both count to the west, as POSIX does.
    let west = |name: &str| {
        let minutes = bias + number(name).unwrap_or(0);
        let sign = if minutes < 0 { "-" } else { "" };
        let minutes = minutes.unsigned_abs();
        format!("{sign}{}:{}", minutes / 60, minutes % 60)
    };
    let mut written = format!("<standard>{}", west("StandardBias"));
    let has_one = number("DynamicDaylightTimeDisabled").unwrap_or(0) == 0;
    if let (true, Some(begins), Some(ends)) =
        (has_one, change("DaylightStart"), change("StandardStart"))
    {
        written += &format!("<summer>{},{begins},{ends}", west("DaylightBias"));
    }
    rule::zone(&written)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What `reg query` writes on a computer in Berlin.
    const BERLIN: &str = "\r
HKEY_LOCAL_MACHINE\\SYSTEM\\CurrentControlSet\\Control\\TimeZoneInformation\r
    Bias    REG_DWORD    0xffffffc4\r
    DaylightBias    REG_DWORD    0xffffffc4\r
    DaylightName    REG_SZ    @tzres.dll,-321\r
    DaylightStart    REG_BINARY    00000300050002000000000000000000\r
    StandardBias    REG_DWORD    0x0\r
    StandardName    REG_SZ    @tzres.dll,-322\r
    StandardStart    REG_BINARY    00000A00050003000000000000000000\r
    TimeZoneKeyName    REG_SZ    W. Europe Standard Time\r
    DynamicDaylightTimeDisabled    REG_DWORD    0x0\r
    ActiveTimeBias    REG_DWORD    0xffffffc4\r
\r
";

    #[test]
    fn the_registry_names_a_rule() {
        assert_eq!(zone(BERLIN), rule::zone("CET-1CEST,M3.5.0,M10.5.0/3"));
        // Without summer time, because the zone has none or because someone has switched it off.
        let winter = rule::zone("CET-1");
        let none = "00000000000000000000000000000000";
        let without = BERLIN.replace("00000300050002000000000000000000", none);
        assert_eq!(zone(&without), winter);
        let off = BERLIN.replace(
            "Disabled    REG_DWORD    0x0",
            "Disabled    REG_DWORD    0x1",
        );
        assert_eq!(zone(&off), winter);
        let west = BERLIN.replace(
            " Bias    REG_DWORD    0xffffffc4",
            " Bias    REG_DWORD    0xd2",
        );
        assert_eq!(zone(&west), rule::zone("NST3:30NDT,M3.5.0,M10.5.0/3"));
        assert_eq!(zone(""), None);
        assert_eq!(zone(&BERLIN.replace(" Bias ", " Basis ")), None);
    }
}
