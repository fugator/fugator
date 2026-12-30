//! What stands at each place of a sound, for the islands that compute with its samples (FILE-19). A program reads it
//! wherever it likes, and at many places at once: what it reads is unpacked ahead of it, and nothing waits for that.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use crate::locked;
use crate::mixer::{AHEAD, Source};
use crate::resample::Kernel;
use crate::sound::{BLOCK, Block, Sound};

/// A sound that is read so.
#[derive(Debug)]
pub(crate) struct Places {
    pub(crate) sound: Arc<Sound>,
    /// How many of its samples there are until it ends or begins again.
    lasts: f64,
    state: Mutex<State>,
}

#[derive(Debug, Default)]
struct State {
    /// How it is read: with so many samples in a second, and from its begin again behind the end or not.
    sources: Vec<(u32, bool, Source)>,
    /// The blocks that were read since the last tick of `show` began; none where one is not unpacked.
    blocks: HashMap<u64, Option<Arc<Block>>>,
    around: Vec<[f32; 2]>,
}

impl Places {
    pub(crate) fn of(sound: Arc<Sound>, lasts: f64) -> Places {
        Places {
            sound,
            lasts,
            state: Mutex::default(),
        }
    }

    /// The sample with this number from the begin on, where so many lie in a second; none where it is not unpacked.
    pub(crate) fn sample(&self, number: u64, rate: u32, loops: bool) -> Option<[f32; 2]> {
        let mut state = locked(&self.state);
        let State {
            sources,
            blocks,
            around,
        } = &mut *state;
        let is_it = |of: &(u32, bool, Source)| (of.0, of.1) == (rate, loops);
        let here = sources.iter().position(is_it).unwrap_or_else(|| {
            let kernel = Kernel::between(self.sound.shape.rate, rate);
            sources.push((rate, loops, self.source(kernel, loops)));
            sources.len() - 1
        });
        let source = &sources[here].2;
        let own = self.sound.shape.rate;
        let place = u128::from(number) * u128::from(own);
        let first = i64::try_from(place / u128::from(rate)).ok()?;
        around.clear();
        let block = |block: u64| self.block(blocks, source, first, block);
        // Of the same rate it gives its samples as they are.
        if rate == own {
            return source.reads(first, 1, around, block).then(|| around[0]);
        }
        let half = source.kernel.half;
        let is_there = source.reads(first + 1 - half as i64, 2 * half, around, block);
        let on = (place % u128::from(rate)) as f64 / f64::from(rate);
        is_there.then(|| source.kernel.at(around, on))
    }

    /// A tick of `show` begins.
    pub(crate) fn ticks(&self) {
        locked(&self.state).blocks.clear();
    }

    /// The sound as it is played with this kernel, and from its begin again behind the end or not.
    pub(crate) fn source(&self, kernel: Arc<Kernel>, loops: bool) -> Source {
        Source::of(Arc::clone(&self.sound), kernel, self.lasts, loops)
    }

    /// This block, which is read around this place. In each tick of `show` the first read of it has those unpacked that
    /// are read next, whether that goes on or back.
    fn block(
        &self,
        blocks: &mut HashMap<u64, Option<Arc<Block>>>,
        source: &Source,
        place: i64,
        block: u64,
    ) -> Option<Arc<Block>> {
        let there = blocks.entry(block).or_insert_with(|| {
            let ahead = AHEAD * f64::from(self.sound.shape.rate) / BLOCK as f64;
            let block = block as i64;
            for wanted in block..=block + ahead.ceil() as i64 {
                if let Some(wanted) = source.turned(wanted) {
                    self.sound.wants(wanted);
                }
            }
            // The last block of a sound may be short, and one that begins again has it before its first. There a place just
            // behind the begin lies behind the end for it.
            let mut before = block;
            let mut covers = source.within((place - block * BLOCK as i64) as f64);
            while covers < BLOCK as f64 / 2.0 {
                before -= 1;
                let Some(wanted) = source.turned(before).filter(|of| *of != block as u64) else {
                    break;
                };
                self.sound.wants(wanted);
                let left = self.lasts - wanted as f64 * BLOCK as f64;
                covers += left.min(BLOCK as f64);
            }
            self.sound.block(block as u64)
        });
        there.clone()
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::io;
    use std::ops::Range;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::{Duration, Instant};

    use fugator::media::Lies;

    use super::*;
    use crate::container::Cut;
    use crate::mixer::tests::{file, sine};

    /// Waits until this is there, for some seconds.
    fn as_soon_as<T>(mut is_there: impl FnMut() -> Option<T>) -> T {
        let begin = Instant::now();
        loop {
            if let Some(there) = is_there() {
                return there;
            }
            assert!(begin.elapsed() < Duration::from_secs(20), "it never comes");
            std::thread::yield_now();
        }
    }

    /// The samples with these numbers, each as soon as it is unpacked.
    fn read(of: &Places, numbers: Range<u64>, rate: u32, loops: bool) -> Vec<[f32; 2]> {
        let read = |number| {
            as_soon_as(|| {
                let sample = of.sample(number, rate, loops);
                if sample.is_none() {
                    of.ticks();
                }
                sample
            })
        };
        numbers.map(read).collect()
    }

    /// A sound with these samples, whose file is there as long as someone reads it.
    struct Kept {
        places: Places,
        path: PathBuf,
        is_shut: Arc<AtomicBool>,
    }

    /// A file that cannot be opened for as long as this says so, or for ten seconds: whoever waits for it is found out.
    #[derive(Debug)]
    struct Shuts(PathBuf, Arc<AtomicBool>);

    impl Lies for Shuts {
        fn opens(&self, name: Option<&str>) -> io::Result<fs::File> {
            let begin = Instant::now();
            while self.1.load(Ordering::Relaxed) && begin.elapsed() < Duration::from_secs(10) {
                std::thread::sleep(Duration::from_millis(1));
            }
            self.0.opens(name)
        }

        fn beside(&self, name: &str) -> io::Result<fs::File> {
            self.0.beside(name)
        }
    }

    impl Drop for Kept {
        fn drop(&mut self) {
            let _ = fs::remove_file(&self.path);
        }
    }

    fn kept(channels: u16, rate: u32, samples: &[f32]) -> Kept {
        let path = file(channels, rate, samples);
        let is_shut = Arc::default();
        let lies = Shuts(path.clone(), Arc::clone(&is_shut));
        let sound = Sound::of(&(Arc::new(lies) as _), Cut::default()).unwrap();
        let lasts = samples.len() as f64 / f64::from(channels);
        let places = Places::of(sound, lasts);
        Kept {
            places,
            path,
            is_shut,
        }
    }

    /// FILE-07, FILE-13.
    #[test]
    fn the_samples_of_the_same_rate_are_as_they_are() {
        let samples: Vec<f32> = (0..100_000).map(|k| k as f32 / 1e6).collect();
        let two = kept(2, 48_000, &samples);
        let of = &two.places;
        let read_all = read(of, 0..50_000, 48_000, false);
        let of_all: Vec<[f32; 2]> = samples.chunks(2).map(|of| [of[0], of[1]]).collect();
        assert!(read_all == of_all);
        assert_eq!(read(of, 50_000..50_010, 48_000, false), [[0.0; 2]; 10]);
        // Backwards and at places far from each other they are the same.
        for k in [49_999, 0, 40_000, 16_384, 16_383, 32_768] {
            assert_eq!(read(of, k..k + 1, 48_000, false), [of_all[k as usize]]);
        }
        let one = kept(1, 48_000, &samples);
        assert_eq!(read(&one.places, 7..8, 48_000, false), [[samples[7]; 2]]);
    }

    #[test]
    fn a_sine_stays_a_sine_at_the_rate_of_an_island() {
        for (rate, island) in [(44_100, 48_000), (48_000, 44_100), (96_000, 48_000)] {
            let of = &kept(1, rate, &sine(rate as usize, 1_000.0, rate)).places;
            // It begins again with the end of a period, and so there is no seam.
            let read = read(of, 0..u64::from(island), island, true);
            let far = read.iter().zip(sine(island as usize, 1_000.0, island));
            let far = far.map(|(is, was)| (is[0] - was).abs().max((is[1] - was).abs()));
            let far = far.fold(0.0, f32::max);
            assert!(far < 1e-3, "{rate} at {island}: {far}");
        }
        // One above half the rate of the island would come back as another.
        let of = &kept(1, 96_000, &sine(16, 30_000.0, 96_000).repeat(6_000)).places;
        let read = read(of, 1_000..20_000, 48_000, false);
        assert!(read.iter().all(|of| of[0].abs() < 1e-3));
    }

    /// Whoever reads on or back finds what comes next unpacked.
    #[test]
    fn what_is_read_next_is_unpacked() {
        let samples = vec![0.5; 40 * BLOCK];
        let of = &kept(1, 48_000, &samples).places;
        let block = BLOCK as u64;
        let first = as_soon_as(|| {
            of.ticks();
            of.sample(20 * block, 48_000, false)
        });
        assert_eq!(first, [0.5; 2]);
        for next in 19..=22 {
            as_soon_as(|| of.sound.block(next));
        }
        // What no one reads is not unpacked. As soon as the last one is there that was wanted, all others are, too.
        let unpacks_all = |of: &Places| {
            of.sound.wants(5);
            as_soon_as(|| of.sound.block(5));
        };
        unpacks_all(of);
        assert!(of.sound.block(18).is_none() && of.sound.block(25).is_none());
        // Nothing waits: what is not there is not heard.
        let far = kept(1, 48_000, &samples);
        far.is_shut.store(true, Ordering::Relaxed);
        let of = &far.places;
        assert_eq!(of.sample(30 * block + block / 2, 48_000, false), None);
        far.is_shut.store(false, Ordering::Relaxed);
        as_soon_as(|| of.sound.block(30));
        unpacks_all(of);
        assert!(of.sound.block(25).is_none() && of.sound.block(29).is_none());
        // Behind the end of a loop comes its begin, and before that its end.
        let _ = of.sample(0, 48_000, true);
        as_soon_as(|| of.sound.block(39));
        // That end may be just a few samples of a block.
        let of = &kept(1, 48_000, &samples[..39 * BLOCK + 100]).places;
        let _ = of.sample(0, 48_000, true);
        as_soon_as(|| of.sound.block(39));
        as_soon_as(|| of.sound.block(38));
        // For another rate the begin is computed with samples of the end; all others are asked for by no one.
        let of = &kept(1, 44_100, &samples).places;
        as_soon_as(|| {
            of.ticks();
            of.sample(0, 48_000, true)
        });
        of.sound.wants(5);
        as_soon_as(|| of.sound.block(5));
        assert!((6..38).all(|block| of.sound.block(block).is_none()));
        // And the whole loop may be a few samples.
        let of = &kept(1, 48_000, &samples[..100]).places;
        assert_eq!(read(of, 0..300, 48_000, true), [[0.5; 2]; 300]);
    }

    /// Backwards and over the begin of a loop, what comes in the next ticks is asked for before.
    #[test]
    fn what_goes_back_is_there_in_time() {
        let samples: Vec<f32> = (0..5 * BLOCK + 100).map(|k| k as f32 / 1e6).collect();
        let of = &kept(1, 48_000, &samples).places;
        let count = samples.len() as u64;
        let begins = 2 * count + 2_000;
        as_soon_as(|| {
            of.ticks();
            of.sample(begins % count, 48_000, true)
        });
        for tick in 0..400 {
            of.ticks();
            for k in tick * 400..(tick + 1) * 400 {
                let place = (begins - k) % count;
                let sample = of.sample(place, 48_000, true).expect("it is unpacked");
                assert_eq!(sample, [samples[place as usize]; 2], "{place}");
            }
            let soon = (begins - (tick + 10) * 400) % count;
            as_soon_as(|| of.sound.block(soon / BLOCK as u64));
        }
    }

    /// An island may have very few ticks in a second, and it computes with the others of the show.
    #[test]
    fn an_island_with_few_samples_reads_too() {
        let of = &kept(1, 48_000, &[0.5; 3 * BLOCK]).places;
        for rate in [4_800, 480, 60, 8, 5] {
            let middle = u64::from(rate) / 2;
            let read = read(of, middle..middle + 1, rate, false);
            assert!((read[0][0] - 0.5).abs() < 1e-4, "{rate}: {read:?}");
        }
        let state = locked(&of.state);
        assert!(state.sources.iter().all(|of| of.2.kernel.half <= BLOCK / 8));
    }
}
