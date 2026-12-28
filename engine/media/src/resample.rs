//! Samples between the samples of a file: a sound of one rate at a device of another one, and a little faster or slower.

use std::f64::consts::PI;
use std::sync::{Arc, Mutex, Weak};

use crate::locked;

/// How many samples count on each side of a place, of a sound that has no more of them than the device.
const HALF: usize = 16;
/// And how many at the most. So for a rate lower than one in 128 samples some of what is too high for it is left.
const LONGEST: usize = 2_048;
/// For how many places between two samples the weights are computed; between these they go in a straight line.
const PHASES: usize = 512;
/// How steep the window of Kaiser is: what does not belong there is more than 90 dB below.
const STEEP: f64 = 9.0;

/// The weights of the samples around a place.
#[derive(Debug)]
pub(crate) struct Kernel {
    /// How many samples count on each side.
    pub(crate) half: usize,
    /// The other rate is no lower, so that at a sample of the first one stands just that.
    pub(crate) keeps: bool,
    /// For so many places between two samples the weights of `2 * half` of them; a last row is that of the next one.
    phases: usize,
    weights: Vec<f32>,
}

impl Kernel {
    /// From a rate to another one, both in samples per second.
    pub(crate) fn of(from: u32, to: u32) -> Kernel {
        // A device with fewer samples does not play what lies above half its rate.
        let part = f64::from(to) / f64::from(from);
        let part = part.clamp(HALF as f64 / LONGEST as f64, 1.0);
        let half = (HALF as f64 / part).ceil() as usize;
        // The more samples count, the less their weights change from one place to the next.
        let phases = (PHASES as f64 * part).ceil() as usize;
        let mut weights = Vec::with_capacity((phases + 1) * 2 * half);
        for phase in 0..=phases {
            let place = phase as f64 / phases as f64;
            let weight = |k: usize| {
                let far = k as f64 + 1.0 - half as f64 - place;
                sinc(far * part) * window(far / half as f64)
            };
            let row: Vec<f64> = (0..2 * half).map(weight).collect();
            let sum: f64 = row.iter().sum();
            weights.extend(row.iter().map(|weight| (weight / sum) as f32));
        }
        Kernel {
            half,
            keeps: from <= to,
            phases,
            weights,
        }
    }

    /// The same, computed once for all who have it at the same time.
    pub(crate) fn between(from: u32, to: u32) -> Arc<Kernel> {
        static KERNELS: Mutex<Vec<([u32; 2], Weak<Kernel>)>> = Mutex::new(Vec::new());
        let mut kernels = locked(&KERNELS);
        kernels.retain(|(_, kernel)| kernel.strong_count() > 0);
        let here = kernels.iter().find(|(rates, _)| *rates == [from, to]);
        if let Some(kernel) = here.and_then(|(_, kernel)| kernel.upgrade()) {
            return kernel;
        }
        let kernel = Arc::new(Kernel::of(from, to));
        kernels.push(([from, to], Arc::downgrade(&kernel)));
        kernel
    }

    /// The sample at this part of the way from the sample `half - 1` of these to the next one.
    pub(crate) fn at(&self, samples: &[[f32; 2]], place: f64) -> [f32; 2] {
        let count = 2 * self.half;
        let phase = place * self.phases as f64;
        let row = (phase as usize).min(self.phases - 1);
        let on = (phase - row as f64) as f32;
        let (first, second) = self.weights[row * count..][..2 * count].split_at(count);
        let mut sums = [[0.0f32; 2]; 8];
        let weights = first.iter().zip(second);
        let weights = weights.map(|(first, second)| first + (second - first) * on);
        for (k, (sample, weight)) in samples[..count].iter().zip(weights).enumerate() {
            let sum = &mut sums[k % 8];
            sum[0] += sample[0] * weight;
            sum[1] += sample[1] * weight;
        }
        let add = |of: [f32; 2], sum: &[f32; 2]| [of[0] + sum[0], of[1] + sum[1]];
        sums.iter().fold([0.0; 2], add)
    }
}

fn sinc(x: f64) -> f64 {
    if x == 0.0 {
        1.0
    } else if x.fract() == 0.0 {
        0.0
    } else {
        (PI * x).sin() / (PI * x)
    }
}

/// The window of Kaiser, from -1 to 1.
fn window(x: f64) -> f64 {
    if x.abs() >= 1.0 {
        return 0.0;
    }
    bessel(STEEP * (1.0 - x * x).sqrt()) / bessel(STEEP)
}

/// The modified Bessel function of the first kind and the order 0.
fn bessel(x: f64) -> f64 {
    let (mut sum, mut part, mut k) = (1.0, 1.0, 1.0);
    while part > 1e-12 * sum {
        part *= (x / (2.0 * k)) * (x / (2.0 * k));
        sum += part;
        k += 1.0;
    }
    sum
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A sine of so many Hertz at one rate, asked for at another one: how far the samples are from the sine there.
    fn far(from: u32, to: u32, hertz: f64) -> f64 {
        let kernel = Kernel::of(from, to);
        let sine = |seconds: f64| (2.0 * PI * hertz * seconds).sin();
        let samples: Vec<[f32; 2]> = (0..24_000)
            .map(|k| [sine(f64::from(k) / f64::from(from)) as f32, 0.0])
            .collect();
        let mut far = 0.0f64;
        for k in 100..2_000 {
            let place = 1_000.0 + f64::from(k) * f64::from(from) / f64::from(to);
            let first = place as usize + 1 - kernel.half;
            let [left, right] = kernel.at(&samples[first..], place.fract());
            assert_eq!(right, 0.0);
            far = far.max((f64::from(left) - sine(place / f64::from(from))).abs());
        }
        far
    }

    #[test]
    fn a_sine_stays_a_sine_at_another_rate() {
        assert!(far(44_100, 48_000, 1_000.0) < 1e-4);
        assert!(far(44_100, 48_000, 15_000.0) < 1e-3);
        assert!(far(96_000, 48_000, 10_000.0) < 1e-3);
        assert!(far(48_000, 44_100, 440.0) < 1e-4);
    }

    #[test]
    fn at_a_sample_stands_the_sample() {
        let kernel = Kernel::of(48_000, 48_000);
        let samples: Vec<[f32; 2]> = (0..32).map(|k| [k as f32, 1.0]).collect();
        assert_eq!(kernel.at(&samples, 0.0), [15.0, 1.0]);
    }

    /// An island may have very few ticks in a second, and it computes with the others of the show.
    #[test]
    fn a_rate_much_lower_takes_no_more_room() {
        let most = Kernel::of(48_000, 48_000).weights.len();
        for rate in [1, 7, 60, 480, 8_000] {
            let kernel = Kernel::of(48_000, rate);
            assert!(kernel.half <= LONGEST && kernel.weights.len() <= 2 * most);
            assert!((kernel.at(&vec![[1.0; 2]; 2 * kernel.half], 0.3)[0] - 1.0).abs() < 1e-5);
        }
        assert!(far(48_000, 4_800, 440.0) < 1e-4);
        let kernel = Kernel::between(7, 8);
        assert!(Arc::ptr_eq(&kernel, &Kernel::between(7, 8)));
    }

    #[test]
    fn what_a_device_cannot_play_does_not_come_back_as_another_tone() {
        let kernel = Kernel::of(96_000, 48_000);
        let sine = |k: u32| (2.0 * PI * 30_000.0 * f64::from(k) / 96_000.0).sin() as f32;
        let samples: Vec<[f32; 2]> = (0..4_000).map(|k| [sine(k), sine(k)]).collect();
        for k in 0..1_500 {
            let [left, _] = kernel.at(&samples[2 * k..], 0.0);
            assert!(left.abs() < 1e-3, "{left}");
        }
    }
}
