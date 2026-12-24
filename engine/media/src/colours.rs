//! What the colours of a file become: linear numbers of the space of `Color`, which is that of sRGB (FILE-38).

use std::sync::{Arc, LazyLock};

use moxcms::{
    CicpColorPrimaries, CicpProfile, ColorProfile, DataColorSpace, Layout, MatrixCoefficients,
    ToneReprCurve, TransferCharacteristics, TransformF32Executor, TransformOptions,
};

/// How many numbers a channel of 8 and of 16 bits has.
pub(crate) const EIGHT: usize = 1 << 8;
pub(crate) const SIXTEEN: usize = 1 << 16;

/// The linear number for each number of a channel.
type Curve = Arc<[f32]>;

/// How the numbers of the colours of a file become linear ones.
#[derive(Clone)]
pub(crate) enum Colours {
    /// Every channel by the same curve.
    Curve(Curve),
    /// Each channel by its own, and then the three together into the colours of sRGB, one row for each of them.
    Matrix(Box<([Curve; 3], [[f32; 3]; 3])>),
    /// A profile of tables: it gives the numbers of sRGB with its curve.
    Tables(Arc<TransformF32Executor>),
}

impl Colours {
    /// Those of a file with one or three channels for its colours, of so many numbers each, with the profile that it
    /// names. One that does not fit them, such as that of a printer, counts as none.
    pub(crate) fn of(channels: usize, numbers: usize, profile: Option<&[u8]>) -> Colours {
        let named = profile.and_then(|profile| Colours::named(channels, numbers, profile));
        named.unwrap_or_else(|| Colours::Curve(srgb(numbers)))
    }

    fn named(channels: usize, numbers: usize, profile: &[u8]) -> Option<Colours> {
        let profile = ColorProfile::new_from_slice(profile).ok()?;
        let curve = |of: &Option<ToneReprCurve>| -> Option<Curve> {
            let curve = of.as_ref()?.make_linear_evaluator().ok()?;
            let numbers = (0..numbers).map(|k| k as f32 / (numbers - 1) as f32);
            Some(numbers.map(|x| within(curve.evaluate_value(x))).collect())
        };
        let tables = [
            &profile.lut_a_to_b_perceptual,
            &profile.lut_a_to_b_colorimetric,
            &profile.lut_a_to_b_saturation,
        ];
        let colours = match profile.color_space {
            DataColorSpace::Gray => return curve(&profile.gray_trc).map(Colours::Curve),
            DataColorSpace::Rgb if tables.iter().any(|tables| tables.is_some()) => {
                let [of, to] = [&profile, &ColorProfile::new_srgb()];
                let options = TransformOptions::default();
                let tables = of.create_transform_f32(Layout::Rgb, to, Layout::Rgb, options);
                Colours::Tables(tables.ok()?)
            }
            DataColorSpace::Rgb if profile.is_matrix_shaper() => {
                let curves = [&profile.red_trc, &profile.green_trc, &profile.blue_trc];
                let [red, green, blue] = curves.map(curve);
                let matrix = profile.transform_matrix(&ColorProfile::new_srgb());
                let matrix = matrix.v.map(|row| row.map(|x| x as f32));
                Colours::Matrix(Box::new(([red?, green?, blue?], matrix)))
            }
            _ => return None,
        };
        if channels == 3 {
            return Some(colours);
        }
        // A file of greys may name a space of colours: its greys are the ones that count.
        let mut greys: Vec<[f32; 4]> = (0..numbers).map(|k| [k as f32; 4]).collect();
        colours.linear(&mut greys, numbers);
        Some(Colours::Curve(greys.iter().map(|grey| grey[1]).collect()))
    }

    /// Makes the colours of these texels linear, which are numbers of the file, of which there are so many.
    pub(crate) fn linear(&self, texels: &mut [[f32; 4]], numbers: usize) {
        match self {
            Colours::Curve(curve) => {
                for [red, green, blue, _] in texels {
                    [*red, *green, *blue] = [*red, *green, *blue].map(|x| curve[x as usize]);
                }
            }
            Colours::Matrix(of) => {
                let (curves, matrix) = &**of;
                for texel in texels {
                    let [red, green, blue] = [0, 1, 2].map(|k| curves[k][texel[k] as usize]);
                    for (channel, [r, g, b]) in texel.iter_mut().zip(matrix) {
                        *channel = within(r * red + g * green + b * blue);
                    }
                }
            }
            Colours::Tables(tables) => {
                let largest = (numbers - 1) as f32;
                let of: Vec<f32> = texels
                    .iter()
                    .flat_map(|&[red, green, blue, _]| [red, green, blue].map(|x| x / largest))
                    .collect();
                let mut with_a_curve = vec![0.0; of.len()];
                // It refuses only rows of other lengths.
                if tables.transform(&of, &mut with_a_curve).is_err() {
                    return texels.fill([0.0; 4]);
                }
                let curve = srgb(SIXTEEN);
                for (texel, of) in texels.iter_mut().zip(with_a_curve.as_chunks::<3>().0) {
                    for (channel, x) in texel.iter_mut().zip(of) {
                        *channel = curve[(within(*x) * (SIXTEEN - 1) as f32).round() as usize];
                    }
                }
            }
        }
    }
}

/// What a film says of its colours, in the numbers of ITU-T H.273.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Coded {
    pub(crate) primaries: u8,
    pub(crate) transfer: u8,
    pub(crate) matrix: u8,
    /// Whether its numbers go from the least to the largest, without the room that a film leaves at both ends.
    pub(crate) is_full: bool,
}

/// How a brightness and two differences of colour become a linear colour.
pub(crate) struct Differences {
    /// What is taken off each number, and what the rest is multiplied with: for the brightness, and for a difference.
    brightness: [f32; 2],
    difference: [f32; 2],
    /// What the second difference gives to red, both to green, and the first one to blue.
    parts: [f32; 4],
    /// From the colours of the film into those of sRGB, where they are others.
    matrix: Option<[[f32; 3]; 3]>,
    curve: Curve,
}

impl Differences {
    /// For numbers of so many bits, in pictures of this height.
    pub(crate) fn of(coded: Coded, bits: u8, height: u32) -> Result<Differences, String> {
        if matches!(coded.transfer, 16 | 18) {
            return Err("its colours are brighter than white (HDR), which is not read".to_string());
        }
        // How much of the brightness is red, and how much of it is blue.
        let [red, blue] = match coded.matrix {
            1 => [0.2126, 0.0722],
            4 => [0.30, 0.11],
            5 | 6 => [0.299, 0.114],
            7 => [0.212, 0.087],
            9 | 10 => [0.2627, 0.0593],
            2 | 3 if height >= 720 => [0.2126, 0.0722],
            // A small film without a word on it comes from the time before HD.
            2 | 3 => [0.299, 0.114],
            _ => return Err("its colours are coded in a way that is not read".to_string()),
        };
        let green = 1.0 - red - blue;
        let step = f32::from(1u16 << (bits - 8));
        let largest = f32::from(1u16 << bits.min(15)) - 1.0;
        let middle = 128.0 * step;
        let (brightness, difference) = match coded.is_full {
            true => ([0.0, 1.0 / largest], [middle, 1.0 / largest]),
            false => {
                let brightness = [16.0 * step, 1.0 / (219.0 * step)];
                (brightness, [middle, 1.0 / (224.0 * step)])
            }
        };
        Ok(Differences {
            brightness,
            difference,
            parts: [
                2.0 * (1.0 - red),
                -2.0 * blue * (1.0 - blue) / green,
                -2.0 * red * (1.0 - red) / green,
                2.0 * (1.0 - blue),
            ],
            matrix: primaries(coded.primaries),
            curve: srgb(SIXTEEN),
        })
    }

    /// The linear colour of a brightness and two differences, which are numbers of the file.
    #[inline]
    pub(crate) fn linear(&self, brightness: f32, blue: f32, red: f32) -> [f32; 4] {
        let y = (brightness - self.brightness[0]) * self.brightness[1];
        let [b, r] = [blue, red].map(|x| (x - self.difference[0]) * self.difference[1]);
        let [of_red, first, second, of_blue] = self.parts;
        let colour = [y + of_red * r, y + first * b + second * r, y + of_blue * b];
        let [red, green, blue] = colour.map(|x| through(&self.curve, x));
        let [red, green, blue] = match &self.matrix {
            None => [red, green, blue],
            Some(rows) => rows.map(|[r, g, b]| within(r * red + g * green + b * blue)),
        };
        [red, green, blue, 1.0]
    }
}

/// A number from 0 to 1 through a curve of 16 bits.
#[inline]
fn through(curve: &Curve, x: f32) -> f32 {
    // What is no number does not come here, and what lies outside becomes the nearest one.
    curve[(x * (SIXTEEN - 1) as f32 + 0.5).clamp(0.0, (SIXTEEN - 1) as f32) as usize]
}

/// The way from colours with these primaries to those of sRGB; none where they are the same or the film names none.
fn primaries(primaries: u8) -> Option<[[f32; 3]; 3]> {
    let primaries = CicpColorPrimaries::try_from(primaries).ok()?;
    if primaries == CicpColorPrimaries::Bt709 {
        return None;
    }
    let mut space = ColorProfile::new_srgb();
    let is_known = space.update_rgb_colorimetry_from_cicp(CicpProfile {
        color_primaries: primaries,
        transfer_characteristics: TransferCharacteristics::Srgb,
        matrix_coefficients: MatrixCoefficients::Bt709,
        full_range: true,
    });
    let matrix = space.transform_matrix(&ColorProfile::new_srgb());
    is_known.then(|| matrix.v.map(|row| row.map(|x| x as f32)))
}

/// A colour that the space of `Color` does not hold becomes one at its edge.
fn within(x: f32) -> f32 {
    x.clamp(0.0, 1.0)
}

/// The curve of sRGB (IEC 61966-2-1) for a channel of so many numbers.
pub(crate) fn srgb(numbers: usize) -> Curve {
    static OF_8: LazyLock<Curve> = LazyLock::new(|| computed(EIGHT));
    static OF_16: LazyLock<Curve> = LazyLock::new(|| computed(SIXTEEN));
    fn computed(numbers: usize) -> Curve {
        let linear = |k: usize| {
            let c = k as f64 / (numbers - 1) as f64;
            match c <= 0.04045 {
                true => (c / 12.92) as f32,
                false => ((c + 0.055) / 1.055).powf(2.4) as f32,
            }
        };
        (0..numbers).map(linear).collect()
    }
    Arc::clone(if numbers == EIGHT { &OF_8 } else { &OF_16 })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The colours of a file with this profile, computed from numbers of 8 bits.
    fn through(profile: &ColorProfile, texels: &[[u8; 3]]) -> Vec<[f32; 3]> {
        let profile = profile.encode().unwrap();
        let colours = Colours::of(3, EIGHT, Some(&profile));
        assert!(matches!(colours, Colours::Matrix(_)));
        let numbers = |&[r, g, b]: &[u8; 3]| [r, g, b, 0].map(f32::from);
        let mut texels: Vec<[f32; 4]> = texels.iter().map(numbers).collect();
        colours.linear(&mut texels, EIGHT);
        texels.iter().map(|&[r, g, b, _]| [r, g, b]).collect()
    }

    fn is_near(a: f32, b: f32) -> bool {
        (a - b).abs() <= 2e-4 + b * 1e-3
    }

    #[test]
    fn a_file_that_names_srgb_looks_as_one_that_names_none() {
        let greys: Vec<[u8; 3]> = (0..=255).map(|k| [k, 255 - k, k / 2]).collect();
        let named = through(&ColorProfile::new_srgb(), &greys);
        let curve = srgb(EIGHT);
        for (named, numbers) in named.iter().zip(&greys) {
            for (x, k) in named.iter().zip(numbers) {
                let own = curve[usize::from(*k)];
                assert!(is_near(*x, own), "{x} for {own}");
            }
        }
    }

    #[test]
    fn a_wider_space_keeps_its_greys_and_moves_its_colours() {
        let wide = ColorProfile::new_display_p3();
        let [grey, red, dull] = through(&wide, &[[128; 3], [255, 0, 0], [180, 100, 100]])[..]
        else {
            panic!()
        };
        assert!(grey.iter().all(|&x| is_near(x, 0.21586)), "{grey:?}");
        // Its red is beyond that of sRGB.
        assert_eq!(red, [1.0, 0.0, 0.0]);
        // Computed with the matrix of the primaries of Display P3 and those of sRGB.
        let by_hand = [0.53041, 0.11360, 0.12098];
        for (x, own) in dull.iter().zip(by_hand) {
            assert!(is_near(*x, own), "{dull:?}");
        }
    }

    #[test]
    fn a_film_has_a_brightness_and_two_differences() {
        let coded = Coded {
            primaries: 1,
            transfer: 1,
            matrix: 1,
            is_full: false,
        };
        let of = Differences::of(coded, 8, 1080).unwrap();
        let near = |a: [f32; 4], b: [f32; 3]| {
            assert!(
                a.iter().zip(b).all(|(a, b)| (a - b).abs() < 0.01),
                "{a:?} {b:?}"
            );
        };
        near(of.linear(16.0, 128.0, 128.0), [0.0; 3]);
        near(of.linear(235.0, 128.0, 128.0), [1.0; 3]);
        // The full red of BT.709 in 8 bits, and its full blue in 10.
        near(of.linear(63.0, 102.0, 240.0), [1.0, 0.0, 0.0]);
        let of = Differences::of(coded, 10, 1080).unwrap();
        near(of.linear(127.0, 960.0, 471.0), [0.0, 0.0, 1.0]);
        // A small film that says nothing has the numbers of BT.601.
        let silent = Coded {
            primaries: 2,
            transfer: 2,
            matrix: 2,
            is_full: false,
        };
        let of = Differences::of(silent, 8, 576).unwrap();
        near(of.linear(81.0, 90.0, 240.0), [1.0, 0.0, 0.0]);
        // The white of other primaries stays white.
        let wide = Coded {
            primaries: 9,
            ..coded
        };
        let of = Differences::of(wide, 8, 1080).unwrap();
        near(of.linear(235.0, 128.0, 128.0), [1.0; 3]);
        assert!(
            Differences::of(
                Coded {
                    transfer: 16,
                    ..coded
                },
                10,
                1080
            )
            .is_err()
        );
    }

    #[test]
    fn a_file_of_greys_has_one_curve() {
        let gamma = ColorProfile::new_gray_with_gamma(2.2).encode().unwrap();
        let Colours::Curve(curve) = Colours::of(1, EIGHT, Some(&gamma)) else {
            panic!()
        };
        assert!(is_near(curve[128], (128f32 / 255.0).powf(2.2)));
        // Also with a profile for colours, and with one that is none.
        for profile in [&ColorProfile::new_srgb().encode().unwrap()[..], b"none"] {
            let Colours::Curve(curve) = Colours::of(1, SIXTEEN, Some(profile)) else {
                panic!()
            };
            assert!(is_near(curve[32896], 0.21586), "{}", curve[32896]);
        }
    }
}
