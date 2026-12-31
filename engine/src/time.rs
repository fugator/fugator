//! Time (`74-time`): what the scope, the checker and the tick share of `now`, `tick-dt`,
//! `tick-rate`, `wall-clock`, `seconds` and `cycle`, and how times of the show are computed; `civil`
//! computes those of the wall clock.
//!
//! A time is a whole number of units of show time (TIME-01): a `ShowTime` of 128 bits, a `Duration`
//! of 64 (TIME-02). What `seconds` and `cycle` give is rounded once from the exact fraction
//! (TIME-10, TIME-12), so it is computed with whole numbers here.

use std::cmp::Ordering;

use crate::Value;
use crate::civil::Civil;
use crate::island::SECOND;
use crate::message;
use crate::scope::Declared;

/// The reason to stop where more time has gone by than a `Duration` holds.
pub(crate) const LONG: &str = "longer times than the engine counts";

/// A name that the language gives a value (TIME-03, TIME-04, TIME-22, ISLAND-30).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Moment {
    Now,
    TickDt,
    TickRate,
    /// What the clock of the computer shows (TIME-22).
    WallClock,
}

impl Moment {
    pub(crate) fn of(name: &str) -> Option<Moment> {
        Some(match name {
            "now" => Moment::Now,
            "tick-dt" => Moment::TickDt,
            "tick-rate" => Moment::TickRate,
            "wall-clock" => Moment::WallClock,
            _ => return None,
        })
    }

    /// The type of its value.
    pub(crate) fn declared(self) -> Declared {
        match self {
            Moment::Now => Declared::ShowTime,
            Moment::TickDt => Declared::Duration,
            Moment::TickRate => Declared::Float,
            Moment::WallClock => Declared::Civil(Civil::WallTime),
        }
    }
}

/// A function of the library over times.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Timed {
    /// `(seconds x)` (TIME-09, TIME-10).
    Seconds,
    /// `(cycle t d)` (TIME-12).
    Cycle,
}

impl Timed {
    pub(crate) fn of(head: &str) -> Option<Timed> {
        Some(match head {
            "seconds" => Timed::Seconds,
            "cycle" => Timed::Cycle,
            _ => return None,
        })
    }

    /// How many arguments it takes.
    pub(crate) fn takes(self) -> usize {
        match self {
            Timed::Seconds => 1,
            Timed::Cycle => 2,
        }
    }
}

/// `num / den` as the nearest `Float`, at a tie the one with an even last digit (TIME-10). The
/// numbers are those of times: `num` of at most 127 bits, `den` of at most 100.
fn nearest(num: u128, den: u128) -> f32 {
    if num == 0 {
        return 0.0;
    }
    let bits = |n: u128| i32::try_from(u128::BITS - n.leading_zeros()).expect("at most 128");
    // So many places further to the left the quotient has 25 or 26 bits, two more than a `Float`.
    let places = 26 - (bits(num) - bits(den));
    let (num, den) = if places < 0 {
        (num, den << -places)
    } else {
        (num << places, den)
    };
    // What the division leaves over counts as one more bit, below that of a tie.
    let quotient = (num / den) << 1 | u128::from(!num.is_multiple_of(den));
    let rounded = u32::try_from(quotient).expect("at most 28 bits") as f32;
    // A power of two in the range of normal numbers: the product is exact.
    rounded * 2f32.powi(-places - 1)
}

/// The seconds of a time (TIME-10).
pub(crate) fn in_seconds(units: i128) -> f32 {
    let seconds = nearest(units.unsigned_abs(), SECOND.unsigned_abs());
    if units < 0 { -seconds } else { seconds }
}

/// The amount of a finite `Float`: a whole number of 24 bits times a power of two.
fn parts(of: f32) -> (i128, i32) {
    let bits = of.abs().to_bits();
    let (exponent, fraction) = (bits >> 23, i128::from(bits & 0x7f_ffff));
    match i32::try_from(exponent).expect("8 bits") {
        0 => (fraction, -149),
        e => (fraction | 1 << 23, e - 150),
    }
}

/// Whether a time, which is not below zero, is shorter than so many seconds, exactly (FADE-43): than an infinite time
/// always, and as little than NaN as than 0 (STATE-42).
pub(crate) fn is_shorter(units: i128, seconds: f32) -> bool {
    if seconds.is_nan() || seconds <= 0.0 {
        return false;
    }
    let (whole, exponent) = parts(seconds);
    let whole = whole * SECOND;
    match exponent {
        // A whole number lies below another times a power of two where it does without the last
        // digits of that power.
        0.. => units >> exponent < whole,
        // Less than one unit.
        ..-100 => units == 0 && whole > 0,
        // The next whole number from there on.
        _ => units < (whole + (1 << -exponent) - 1) >> -exponent,
    }
}

/// Whether a time, which is not below zero, is at least so many seconds, exactly (STATE-28).
pub(crate) fn is_at_least(units: i128, seconds: f32) -> bool {
    !is_shorter(units, seconds)
}

/// Whether so many seconds lie as near to the older of two ages as to the newer, or nearer, exactly (NATIVE-06): not before
/// the middle between them. No age is below zero, and the seconds are a number.
pub(crate) fn is_as_near_to_the_older(newer: i128, older: i128, seconds: f32) -> bool {
    let (whole, exponent) = parts(seconds);
    let twice = 2 * whole * SECOND;
    let twice = match exponent {
        // Behind so many digits any two ages lie before it.
        0.. => twice << exponent.min(60),
        _ => twice >> (-exponent).min(127),
    };
    newer == older || seconds > 0.0 && newer + older <= twice
}

/// Whether a time that goes on from `before` to `now` reaches another multiple of one over `rate` seconds, exactly
/// (STATE-34). The rate is above zero; an infinite one has a multiple in each unit.
pub(crate) fn reaches_another(before: i128, now: i128, rate: f32) -> bool {
    let (whole, exponent) = parts(rate);
    match exponent {
        // So high a rate has a multiple in each unit.
        15.. => now > before,
        _ => {
            // From one point to the next the same multiples come again, so what lies before the last of these does not count.
            let again = SECOND << (-exponent).clamp(0, 60);
            let gone = before.div_euclid(again) * again;
            let multiples = |units: i128| {
                let all = (units - gone) * (whole << exponent.max(0));
                all.div_euclid(SECOND) >> (-exponent).clamp(0, 127)
            };
            multiples(now) > multiples(before)
        }
    }
}

/// So many seconds (TIME-09), outside the range of a `Duration` the nearer bound (TIME-17).
pub(crate) fn of_int(seconds: i32) -> i64 {
    bounded(i128::from(seconds) * SECOND)
}

/// A time that the engine counts and a program sees, so much longer: it does not go beyond its bound (TIME-49).
pub(crate) fn longer(before: i64, length: i128) -> i64 {
    bounded(length.saturating_add(before.into()))
}

/// A `Duration` as a program writes it: the nearest number of seconds, and how much is missing then as another one.
pub(crate) fn written(units: i64) -> String {
    let seconds = in_seconds(units.into());
    let text = format!("(seconds {})", message::written(&Value::Float(seconds)));
    match units.saturating_sub(of_float(seconds)) {
        0 => text,
        left => format!("(+ {text} {})", written(left)),
    }
}

/// So many units as a `Duration`, outside its range the nearer bound.
pub(crate) fn bounded(units: i128) -> i64 {
    let units = units.clamp(i128::from(i64::MIN), i128::from(i64::MAX));
    i64::try_from(units).expect("it lies in the range")
}

/// So many seconds as the nearest whole number of units, at a tie the even one (TIME-11), outside
/// the range of a `Duration` the nearer bound (LIB-25); NaN is 0 (LIB-26).
pub(crate) fn of_float(seconds: f32) -> i64 {
    match seconds.is_infinite() {
        true if seconds > 0.0 => i64::MAX,
        true => i64::MIN,
        false => bounded(later(0, SECOND, seconds)),
    }
}

/// A time that goes on by a span, which is not below zero, times a number: by the nearest whole number of units, at a tie
/// the even one (STATE-49), and by none where the number is not finite (STATE-50). Beyond its bounds it does not go
/// (TIME-49), so the step itself may be as long as from one of them to the other.
pub(crate) fn later(before: i128, span: i128, by: f32) -> i128 {
    let step = match by.is_finite() {
        true => stretched(span.unsigned_abs(), by),
        false => 0,
    };
    match by < 0.0 {
        true => before.saturating_sub_unsigned(step),
        false => before.saturating_add_unsigned(step),
    }
}

/// How many units a span times the amount of a finite number has; the most that can be said where there are more.
fn stretched(span: u128, by: f32) -> u128 {
    let (whole, exponent) = parts(by);
    let units = span * whole.unsigned_abs();
    match exponent {
        0.. if units == 0 || exponent.unsigned_abs() <= units.leading_zeros() => {
            units << exponent.min(127)
        }
        0.. => u128::MAX,
        // Less than half a unit.
        ..-120 => 0,
        _ => {
            let (kept, rest) = (units >> -exponent, units & ((1 << -exponent) - 1));
            match rest.cmp(&(1 << (-exponent - 1))) {
                Ordering::Less => kept,
                Ordering::Equal => kept + (kept & 1),
                Ordering::Greater => kept + 1,
            }
        }
    }
}

/// The share of the period that the time has reached (TIME-12), 0.0 without one (TIME-13); where it
/// rounds to 1.0 the greatest `Float` below that (TIME-20).
pub(crate) fn share(time: i128, period: i64) -> f32 {
    if period <= 0 {
        return 0.0;
    }
    let period = i128::from(period);
    let share = nearest(
        time.rem_euclid(period).unsigned_abs(),
        period.unsigned_abs(),
    );
    share.min(1f32.next_down())
}

/// The share of the way from one time to a later one at which a time between them lies (ANIM-09).
pub(crate) fn share_between(from: i64, to: i64, time: i64) -> f32 {
    let since = |of: i64| i128::from(of) - i128::from(from);
    part_of(since(time), since(to))
}

/// The share of a time in a longer one, rounded once (LINE-33, LINE-34). Neither is below zero.
pub(crate) fn part_of(part: i128, whole: i128) -> f32 {
    nearest(part.unsigned_abs(), whole.unsigned_abs())
}

/// How many ticks of this length a second has, rounded once (ISLAND-30); without a length infinitely many.
pub(crate) fn rate(tick_dt: i128) -> f32 {
    match tick_dt {
        0 => f32::INFINITY,
        _ => part_of(SECOND, tick_dt),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// TIME-10: the nearest `Float`, at a tie the one with an even last digit. Where a `Float`
    /// holds both numbers, the division of IEEE 754 is the same.
    #[test]
    fn a_fraction_is_rounded_once() {
        let numbers = [1u32, 2, 3, 5, 7, 10, 255, 4097, 65_535, 1 << 20, 0xff_ffff];
        for num in numbers {
            for den in numbers {
                let exact = num as f32 / den as f32;
                assert_eq!(nearest(num.into(), den.into()), exact, "{num} / {den}");
                // The same fraction in other numbers.
                let (long, den) = (u128::from(num) << 60, u128::from(den) << 30);
                assert_eq!(nearest(long >> 30, den), exact);
            }
        }
        assert_eq!(nearest((1 << 24) + 1, 1), 16_777_216.0);
        assert_eq!(nearest((1 << 24) + 3, 1), 16_777_220.0);
        assert_eq!(nearest(1 << 126, 1), 2f32.powi(126));
        assert_eq!(nearest(1, 1 << 62), 2f32.powi(-62));
    }

    /// TIME-11, LIB-25 and TIME-17: the nearest unit, at a tie the even one, and the nearer bound outside.
    #[test]
    fn seconds_are_whole_units() {
        for seconds in [0, 1, 2, 60, 3600, 86_400, 16_777_216] {
            assert_eq!(of_float(seconds as f32), of_int(seconds), "{seconds}");
            assert_eq!(of_float(-seconds as f32), of_int(-seconds), "{seconds}");
        }
        // 254 016 000 000 is 2^13 times 31 007 812.5.
        let tie = 2f32.powi(-13);
        assert_eq!(of_float(tie) % 2, 0);
        assert_eq!(of_float(tie) * 2 + 1, of_float(2.0 * tie));
        assert_eq!(of_float(3.0 * tie) * 2 - 1, of_float(6.0 * tie));
        assert_eq!(of_float(f32::MAX), i64::MAX);
        assert_eq!(of_float(-f32::MAX), i64::MIN);
        assert_eq!(of_float(f32::MIN_POSITIVE), 0);
        assert_eq!(of_int(i32::MAX), i64::MAX);
        assert_eq!(of_int(i32::MIN), i64::MIN);
    }

    /// TIME-12, TIME-13 and TIME-20: from 0 to below 1, the same a whole number of periods later.
    #[test]
    fn a_share_lies_below_one() {
        for period in [1, 3, 1000, i64::MAX] {
            for time in [0i128, 1, 2, 999, 12_345_678_901] {
                let here = share(time, period);
                for later in [-3, 1, 1 << 40] {
                    assert_eq!(share(time + later * i128::from(period), period), here);
                }
                assert!((0.0..1.0).contains(&here));
            }
        }
        assert_eq!(share(5, 0), 0.0);
        assert_eq!(share(5, -1), 0.0);
        assert_eq!(share(-1, i64::MAX), 1f32.next_down());
    }

    /// STATE-49, STATE-50: so many times as long, to the nearest unit and at a tie to the even one; nothing for what is no
    /// finite number, and what is too much stays at the bound.
    #[test]
    fn a_span_is_stretched_to_the_nearest_unit() {
        let stretched = |span, by| later(0, span, by);
        for span in [0i128, 1, 2, 3, 5, 4_233_600_000, 1 << 76] {
            for by in [1u8, 2, 3, 200] {
                let whole = span * i128::from(by);
                assert_eq!(stretched(span, by.into()), whole);
                assert_eq!(stretched(span, -f32::from(by)), -whole);
                // Half of it, a quarter and so on: never further than half a unit away.
                for places in [1, 2, 7, 60] {
                    let least = f32::from(by) * 2f32.powi(-places);
                    let near = stretched(span, least);
                    let away = (near << places) - whole;
                    assert!(away.abs() <= 1 << (places - 1), "{span} times {least}");
                    assert!(away.abs() < 1 << (places - 1) || near % 2 == 0);
                    assert_eq!(stretched(span, -least), -near);
                }
            }
            for none in [0.0, -0.0, f32::NAN, f32::INFINITY, f32::NEG_INFINITY, 1e-45] {
                assert_eq!(stretched(span, none), 0);
            }
        }
        assert_eq!(stretched(SECOND, f32::MAX), i128::MAX);
        assert_eq!(stretched(SECOND, -f32::MAX), i128::MIN);
        // From one bound a step of any length goes as far as its two halves, the first of which reaches no other.
        for by in [1e20f32, 6e26, 7e26, 9e26, 1.2e27, 1.3e27, 1.4e27, 1e30] {
            let twice = |bound, by: f32| later(later(bound, SECOND, by / 2.0), SECOND, by / 2.0);
            assert_eq!(later(i128::MIN, SECOND, by), twice(i128::MIN, by), "{by}");
            assert_eq!(later(i128::MAX, SECOND, -by), twice(i128::MAX, -by), "{by}");
        }
    }

    /// STATE-34: as many multiples come after any whole number of them, however far out.
    #[test]
    fn a_rate_beats_far_out_as_at_the_start() {
        let tick = SECOND / 60;
        for rate in [0.3f32, 1.0, 7.5, 59.0, 60.0, 1e6, 1e-7] {
            let (whole, exponent) = parts(rate);
            // After so many seconds every rate has come to a multiple again.
            let far = SECOND << (-exponent).max(0);
            assert!(whole > 0);
            for k in 0..200 {
                let here = reaches_another(k * tick, (k + 1) * tick, rate);
                let there = reaches_another(far + k * tick, far + (k + 1) * tick, rate);
                assert_eq!(here, there, "{rate}, {k}");
            }
        }
    }
}
