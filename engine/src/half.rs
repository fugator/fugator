//! Binary16, the format in which a raster of `Color` holds its channels, and a `(GpuValue Color)` too
//! (RASTER-50).

use crate::column::Data;
use crate::kernel::Blocks;
use crate::library::Vector;
use crate::row::Row;

/// `x` rounded to the nearest number of binary16, at a tie to the one with an even last digit; infinity where that
/// would be beyond the largest.
///
/// A sum in binary32 rounds in just this way at its own last digit. So the size goes into one whose last digit has the
/// place of the last of eleven digits of `x`, or that of the smallest number of binary16, and comes out of it again.
/// `round_ties_even` says the same, but is a call for each number on processors that have no instruction for it.
pub(crate) fn half(x: f32) -> f32 {
    let bits = x.to_bits();
    let (sign, size) = (bits & 0x8000_0000, bits & 0x7fff_ffff);
    let power = (size & 0x7f80_0000).max(113 << 23);
    // 2^13 times as large, and binary32 has thirteen digits more.
    let large = f32::from_bits(power + (13 << 23));
    let size = f32::from_bits(size);
    let rounded = match size >= BEYOND {
        true => f32::INFINITY,
        false => size + large - large,
    };
    f32::from_bits(rounded.to_bits() | sign)
}

/// Whether `x` is a number of binary16: 0, or one that is neither as small that it has fewer digits there nor infinite.
/// Of the small ones it does not know.
pub(crate) fn is_half(x: f32) -> bool {
    let size = x.to_bits() & 0x7fff_ffff;
    let is_common = (size >= 113 << 23) & (size <= LARGEST.to_bits());
    (size == 0) | (is_common & (size & 0x1fff == 0))
}

/// The sixteen bits of the number of binary16 that is nearest to `x`, at a tie of the one with an even last digit, and of
/// the largest one where that would be beyond it.
pub(crate) fn nearest(x: f32) -> u16 {
    let bits = x.to_bits();
    let size = (bits & 0x7fff_ffff).min(LARGEST.to_bits());
    // Thirteen digits go, and the power stands for another one.
    let to_even = 0xfff + (size >> 13 & 1);
    let common = size.wrapping_sub(112 << 23).wrapping_add(to_even) >> 13;
    // The smallest numbers all have the same last place, which is the one that 0.5 has too.
    let smallest = (f32::from_bits(size) + 0.5).to_bits() - 0.5f32.to_bits();
    let size = if size < 113 << 23 { smallest } else { common };
    (bits >> 16 & 0x8000 | size) as u16
}

/// The number with these bits, which is finite.
#[inline]
pub(crate) fn from_bits(bits: u16) -> f32 {
    let [bits, sign] = [bits & 0x7fff, bits & 0x8000].map(u32::from);
    // Its digits in their places in binary32, where the same power stands for another one: also for the smallest.
    let size = f32::from_bits(bits << 13) * f32::from_bits((127 + 112) << 23);
    f32::from_bits(size.to_bits() | sign << 16)
}

/// The sixteen bits of a number that binary16 has, of infinity or of NaN, of which the first digits stay.
#[inline]
pub fn narrowed(x: f32) -> u16 {
    debug_assert!(
        x.is_nan() || half(x).to_bits() == x.to_bits(),
        "{x} is no number of binary16"
    );
    let bits = x.to_bits();
    let size = bits & 0x7fff_ffff;
    let common = (size >> 13).wrapping_sub(112 << 10);
    // See [`nearest`].
    let smallest = (f32::from_bits(size) + 0.5).to_bits() - 0.5f32.to_bits();
    let of_none = u32::from(size > 0x7f80_0000) << 9;
    let beyond = 0x7c00 | (size >> 13 & 0x3ff) | of_none;
    let finite = if size < 113 << 23 { smallest } else { common };
    let size = if size < 0x7f80_0000 { finite } else { beyond };
    (bits >> 16 & 0x8000 | size) as u16
}

/// The number with these bits, also where it is infinite or none.
#[inline]
pub fn widened(bits: u16) -> f32 {
    let [size, sign] = [bits & 0x7fff, bits & 0x8000].map(u32::from);
    let finite = from_bits(size as u16).to_bits();
    let beyond = 0x7f80_0000 | size << 13;
    let size = if size < 0x7c00 { finite } else { beyond };
    f32::from_bits(size | sign << 16)
}

/// The numbers with these bits, which are finite, in rows as long as these.
pub(crate) fn floats<const N: usize>(rows: [&[u16]; N]) -> [Row<f32>; N] {
    let mut floats = rows.map(|row| Row::any(0.0, row.len()));
    let of_each = floats.iter_mut().map(|floats| &mut **floats).zip(rows);
    write(of_each.collect(), |&bits| from_bits(bits));
    floats
}

/// The numbers whose bits begin at this byte of each of these words.
pub fn widened_in(words: &[[u8; 4]], at: usize) -> Vec<f32> {
    let mut floats = vec![0.0; words.len()];
    let bits = |word: &[u8; 4]| u16::from_le_bytes([word[at], word[at + 1]]);
    write(vec![(&mut floats, words)], |word| widened(bits(word)));
    floats
}

/// Writes into each of these rows the numbers that this makes of the other one, which is as long.
fn write<T: Sync>(rows: Vec<(&mut [f32], &[T])>, float: impl Fn(&T) -> f32 + Copy + Send) {
    /// For so many numbers more a thread more is worth its beginning.
    const FOR_A_THREAD: usize = 1 << 18;
    let all: usize = rows.iter().map(|(_, row)| row.len()).sum();
    let threads = Blocks::default().threads.min(all / FOR_A_THREAD).max(1);
    let mut parts: Vec<Vec<(&mut [f32], &[T])>> = (0..threads).map(|_| Vec::new()).collect();
    for (floats, row) in rows {
        let part = row.len().div_ceil(threads).max(1);
        let of_a_row = floats.chunks_mut(part).zip(row.chunks(part));
        parts
            .iter_mut()
            .zip(of_a_row)
            .for_each(|(parts, of)| parts.push(of));
    }
    let write = move |parts: Vec<(&mut [f32], &[T])>| {
        for (floats, row) in parts {
            let pairs = floats.iter_mut().zip(row);
            pairs.for_each(|(there, of)| *there = float(of));
        }
    };
    let mine = parts.pop();
    std::thread::scope(|scope| {
        for of_a_thread in parts {
            scope.spawn(move || write(of_a_thread));
        }
        mine.into_iter().for_each(write);
    });
}

/// The largest number of binary16.
const LARGEST: f32 = 65504.0;

/// From here on the nearest one would be beyond it.
const BEYOND: f32 = 65520.0;

/// Values as a raster holds them, and a value on the GPU is: each channel of a colour, also of one in a record,
/// in binary16. A lane that does not compute has 0.0 there.
pub(crate) fn in_format(values: Data, active: &[bool]) -> Data {
    if !has_a_colour(&values) {
        return values;
    }
    let Data::Record(record) = &values else {
        unreachable!("only a record holds colours")
    };
    let fields = record.fields().iter().map(|field| match field {
        Data::Float(channel) if is_a_colour(&values) => {
            let lanes = channel.iter().zip(active);
            let rounded = lanes.map(|(&x, &computes)| if computes { half(x) } else { 0.0 });
            Data::Float(rounded.collect())
        }
        other => in_format(other.clone(), active),
    });
    Data::record(record.names(), fields.collect(), active.len())
}

fn is_a_colour(values: &Data) -> bool {
    let names = values.vector();
    names.is_some_and(|names| names.parts.len() == Vector::COLOR.count)
}

fn has_a_colour(values: &Data) -> bool {
    match values {
        Data::Record(record) => is_a_colour(values) || record.fields().iter().any(has_a_colour),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Of the numbers of binary16 [`is_half`] knows all but the smallest, and no other; and sixteen times one of them has
    /// it as its mean, step by step.
    #[test]
    fn a_number_of_binary16_is_the_mean_of_itself() {
        for bits in 0..=u16::MAX {
            let power = bits >> 10 & 0x1f;
            let is_one = power < 0x1f && (power > 0 || bits & 0x3ff == 0);
            // Infinity and NaN have no number here.
            let x = if power < 0x1f {
                from_bits(bits)
            } else {
                f32::NAN
            };
            assert_eq!(is_half(x), is_one, "{x}");
            assert!(!is_one || x == 0.0 || !is_half(x.next_up()), "{x}");
            if is_one {
                assert_eq!(half(crate::draw::mean(&[x; 16])).to_bits(), x.to_bits());
            }
        }
        assert!(!is_half(f32::INFINITY) && !is_half(65536.0));
    }

    /// However many threads share the rows, each number is that of its bits.
    #[test]
    fn rows_have_the_numbers_of_their_bits() {
        for len in [0, 1, 5, 63_489, 300_001] {
            let row = |k: usize| (0..len).map(|x| ((x + 9 * k) % 0x7c00) as u16).collect();
            let rows: [Vec<u16>; 4] = [0, 1, 2, 3].map(row);
            let given = floats(rows.each_ref().map(Vec::as_slice));
            for (row, given) in rows.iter().zip(given) {
                let due = row.iter().map(|&bits| from_bits(bits));
                assert!(due.map(f32::to_bits).eq(given.iter().map(|x| x.to_bits())));
            }
        }
    }

    /// Every number of binary16 comes back from its bits, the infinite ones too, and each NaN with its first digits: that of a
    /// cell that was never finite is still the same.
    #[test]
    fn a_number_comes_back_from_its_bits() {
        for bits in 0..=u16::MAX {
            let is_none = bits & 0x7fff > 0x7c00;
            // One that says that it is a fault of its own becomes a common one.
            let due = bits | u16::from(is_none) << 9;
            assert_eq!(narrowed(widened(bits)), due, "{bits:#x}");
            assert_eq!(widened(bits).is_nan(), is_none);
            if bits & 0x7fff < 0x7c00 {
                assert_eq!(widened(bits).to_bits(), from_bits(bits).to_bits());
            }
        }
        assert_eq!(
            [0x7c00, 0xfc00].map(widened),
            [f32::INFINITY, -f32::INFINITY]
        );
        assert_eq!(narrowed(f32::from_bits(0x7f80_0001)), 0x7e00);
        let never = f32::from_bits(crate::kernel::NEVER);
        assert_eq!(widened(narrowed(never)).to_bits(), crate::kernel::NEVER);
        assert_ne!(narrowed(never), narrowed(f32::NAN));
    }

    /// `x` rounded in units of its last place.
    fn by_division(x: f32) -> f32 {
        // The place of the last of eleven digits, or that of the smallest number of binary16.
        let last = ((x.to_bits() >> 23 & 0xff) as i32 - 127).max(-14) - 10;
        let part = f32::from_bits(((127 + last) as u32) << 23);
        (x / part).round_ties_even() * part
    }

    /// Each finite number of binary16 has its own bits, those of the standard, and what lies between two of them becomes
    /// the nearest one.
    #[test]
    fn the_bits_are_those_of_the_nearest() {
        let known = [1.0, 2f32.powi(-24), -LARGEST];
        assert_eq!([0x3c00, 0x0001, 0xfbff].map(from_bits), known);
        for bits in (0..=u16::MAX).filter(|bits| bits >> 10 & 0x1f < 0x1f) {
            let x = from_bits(bits);
            assert_eq!(nearest(x), bits);
            assert_eq!(half(x).to_bits(), x.to_bits());
            if bits & 0x7fff == 0x7bff {
                continue;
            }
            let middle = (x + from_bits(bits + 1)) / 2.0;
            for x in [middle.next_down(), middle, middle.next_up()] {
                let [given, rounded] = [half(x), from_bits(nearest(x))];
                assert_eq!(given.to_bits(), by_division(x).to_bits(), "{x}");
                assert_eq!(given.to_bits(), rounded.to_bits(), "{x}");
            }
        }
        for x in [65519.0, 65520.0, 1e9, f32::INFINITY] {
            assert_eq!([x, -x].map(nearest).map(from_bits), [LARGEST, -LARGEST]);
        }
    }

    /// RASTER-50: the number given has at most eleven digits, none after the 24th place, and none that
    /// has is nearer; it stays as it is when rounded again, and the sign stays too. Beyond them it is infinity (NUM-22).
    #[test]
    fn a_number_becomes_the_nearest_of_binary16() {
        let bits = (0..0x7f80_0000u32).step_by(40_503).chain([
            0,
            1,
            0x477f_e000,
            0x477f_efff,
            0x477f_f000,
        ]);
        for x in bits.map(f32::from_bits) {
            let given = half(x);
            assert_eq!(given.is_infinite(), x >= 65520.0);
            assert_eq!(half(given), given);
            assert_eq!(half(-x).to_bits(), (-given).to_bits());
            if given.is_infinite() {
                continue;
            }
            let last =
                (f64::from(given.max(f32::MIN_POSITIVE)).log2().floor() as i32).max(-14) - 10;
            let part = 2f64.powi(last);
            assert_eq!(f64::from(given) / part % 1.0, 0.0);
            assert!((f64::from(x) - f64::from(given)).abs() <= part / 2.0);
        }
    }
}
