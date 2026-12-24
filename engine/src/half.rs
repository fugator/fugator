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

/// The sixteen bits of a number that is one of binary16.
pub(crate) fn to_bits(x: f32) -> u16 {
    let bits = x.to_bits();
    let sign = (bits >> 16 & 0x8000) as u16;
    match (bits >> 23 & 0xff) as i32 - 127 {
        // One of the smallest, all of which have the same last place.
        ..-14 => sign | (x.abs() * SMALLEST.recip()) as u16,
        power => sign | ((power + 15) as u16) << 10 | (bits >> 13 & 0x3ff) as u16,
    }
}

/// The number with these bits, which is finite.
pub(crate) fn from_bits(bits: u16) -> f32 {
    let [bits, sign] = [bits & 0x7fff, bits & 0x8000].map(u32::from);
    // Its digits in their places in binary32, where the same power stands for another one: also for the smallest.
    let size = f32::from_bits(bits << 13) * f32::from_bits((127 + 112) << 23);
    f32::from_bits(size.to_bits() | sign << 16)
}

/// The smallest number of binary16 above 0.
const SMALLEST: f32 = 1.0 / (1 << 24) as f32;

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
            let rounded = channel
                .iter()
                .zip(active)
                .map(|(&x, &computes)| match computes {
                    true => half(x),
                    false => Some(0.0),
                });
            rounded.collect::<Option<Vec<f32>>>().map(Data::Float)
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

    /// Each finite number of binary16 has its own bits, and these are the ones of the standard.
    #[test]
    fn the_bits_of_a_number_are_its_own() {
        for bits in (0..=u16::MAX).filter(|bits| bits >> 10 & 0x1f < 0x1f) {
            let x = from_bits(bits);
            assert_eq!(to_bits(x), bits);
            assert_eq!(half(x).map(f32::to_bits), Some(x.to_bits()));
            // The numbers lie in the order of their bits.
            let next = bits + 1;
            assert!(next >> 10 & 0x1f == 0x1f || from_bits(next).abs() > x.abs() || next == 0x8000);
        }
        assert_eq!(
            [0x3c00, 0x0001, 0xfbff].map(from_bits),
            [1.0, SMALLEST, -65504.0]
        );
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
