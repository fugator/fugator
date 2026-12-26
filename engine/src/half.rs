//! Binary16, the format in which a raster of `Color` holds its channels, and a `(GpuValue Color)` too
//! (RASTER-50).

use crate::column::Data;
use crate::library::Vector;

/// `x` rounded to the nearest number of binary16, at a tie to the one with an even last digit; None
/// where that would be beyond the largest.
pub(crate) fn half(x: f32) -> Option<f32> {
    // The place of the last of eleven digits, or that of the smallest number of binary16.
    let last = ((x.to_bits() >> 23 & 0xff) as i32 - 127).max(-14) - 10;
    let part = f32::from_bits(((127 + last) as u32) << 23);
    let rounded = (x / part).round_ties_even() * part;
    (rounded.abs() <= 65504.0).then_some(rounded)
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
pub(crate) fn from_bits(bits: u16) -> f32 {
    let [bits, sign] = [bits & 0x7fff, bits & 0x8000].map(u32::from);
    // Its digits in their places in binary32, where the same power stands for another one: also for the smallest.
    let size = f32::from_bits(bits << 13) * f32::from_bits((127 + 112) << 23);
    f32::from_bits(size.to_bits() | sign << 16)
}

/// The largest number of binary16.
const LARGEST: f32 = 65504.0;

/// Values as a raster holds them, and a value on the GPU is: each channel of a colour, also of one in a record,
/// in binary16; None where one is beyond that in a lane that computes.
pub(crate) fn in_format(values: Data, active: &[bool]) -> Option<Data> {
    if !has_a_colour(&values) {
        return Some(values);
    }
    let Data::Record(record) = &values else {
        unreachable!("only a record holds colours")
    };
    let fields = record.fields().iter().map(|field| match field {
        Data::Float(channel) if is_a_colour(&values) => {
            let mut fits = true;
            let lanes = channel.iter().zip(active);
            let rounded = lanes.map(|(&x, &computes)| match computes {
                true => half(x).unwrap_or_else(|| {
                    fits = false;
                    0.0
                }),
                false => 0.0,
            });
            let rounded = rounded.collect();
            fits.then_some(Data::Float(rounded))
        }
        other => in_format(other.clone(), active),
    });
    let fields: Option<Vec<Data>> = fields.collect();
    Some(Data::record(record.names(), fields?, active.len()))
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

    /// Each finite number of binary16 has its own bits, those of the standard, and what lies between two of them becomes
    /// the one that `half` says.
    #[test]
    fn the_bits_are_those_of_the_nearest() {
        let known = [1.0, 2f32.powi(-24), -LARGEST];
        assert_eq!([0x3c00, 0x0001, 0xfbff].map(from_bits), known);
        for bits in (0..=u16::MAX).filter(|bits| bits >> 10 & 0x1f < 0x1f) {
            let x = from_bits(bits);
            assert_eq!(nearest(x), bits);
            assert_eq!(half(x).map(f32::to_bits), Some(x.to_bits()));
            if bits & 0x7fff == 0x7bff {
                continue;
            }
            let middle = (x + from_bits(bits + 1)) / 2.0;
            for x in [middle.next_down(), middle, middle.next_up()] {
                let of = half(x).expect("it is not beyond the largest");
                assert_eq!(from_bits(nearest(x)).to_bits(), of.to_bits(), "{x}");
            }
        }
        for x in [65519.0, 65520.0, 1e9, f32::INFINITY] {
            assert_eq!([x, -x].map(nearest).map(from_bits), [LARGEST, -LARGEST]);
        }
    }

    /// RASTER-50: the number given has at most eleven digits, none after the 24th place, and none that
    /// has is nearer; it stays as it is when rounded again, and the sign stays too.
    #[test]
    fn a_number_becomes_the_nearest_of_binary16() {
        let bits = (0..0x7f80_0000u32)
            .step_by(40_503)
            .chain([0, 1, 0x477f_e000, 0x477f_efff]);
        for x in bits.map(f32::from_bits) {
            let Some(given) = half(x) else {
                assert!(x >= 65520.0);
                continue;
            };
            assert!(x < 65520.0);
            assert_eq!(half(given), Some(given));
            assert_eq!(half(-x).map(f32::to_bits), Some((-given).to_bits()));
            let last =
                (f64::from(given.max(f32::MIN_POSITIVE)).log2().floor() as i32).max(-14) - 10;
            let part = 2f64.powi(last);
            assert_eq!(f64::from(given) / part % 1.0, 0.0);
            assert!((f64::from(x) - f64::from(given)).abs() <= part / 2.0);
        }
    }
}
