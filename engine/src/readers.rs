//! Who makes the texels of the pictures that a film or a camera gives one after the other: the CPU, as someone reads them here,
//! or only a device, which makes them itself of what came. No one says so beforehand, but whoever reads some does so again.

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed};

/// What the pictures of one film or camera know of that in common. Each tells it as it is read, however late that is.
#[derive(Debug, Default)]
pub struct Readers {
    were_here: AtomicBool,
    /// How many pictures in a row have gone to a device, since which nobody has needed texels here.
    alone: AtomicUsize,
}

impl Readers {
    /// So many have to be until the next ones are left to the device: at the begin, and after someone has read some here.
    pub const ALONE: [usize; 2] = [4, 600];

    /// Whether the texels of the next pictures are to be made here, before someone needs them. Without a device it is always so.
    pub fn are_here(&self) -> bool {
        let were_here = self.were_here.load(Relaxed);
        self.alone.load(Relaxed) < Readers::ALONE[usize::from(were_here)]
    }

    /// Someone reads texels of a picture here.
    pub(crate) fn read_one(&self) {
        self.were_here.store(true, Relaxed);
        self.help_with_one();
    }

    /// One more picture goes to a device, which makes its texels itself if it can.
    pub(crate) fn leave_one(&self) {
        self.alone.fetch_add(1, Relaxed);
    }

    /// It cannot, or not yet.
    pub(crate) fn help_with_one(&self) {
        self.alone.store(0, Relaxed);
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;
    use crate::blocks::{InBlocks, Kind, Texture};
    use crate::medium::{Fit, Onto, Placed};

    /// Pictures that come as a film holds them tell who reads them, and a small raster, whose texels no device makes, does not.
    #[test]
    fn who_reads_some_here_does_so_again() {
        let readers = Arc::<Readers>::default();
        let picture = |side: u32| {
            let block = Texture::of(Kind::Colours, &[0; 128 * 128 / 2]);
            let blocks = InBlocks::new([128; 2], vec![block], vec![0.0; 256].into());
            let onto = Onto {
                size: [side; 2],
                fit: Fit::Contain,
            };
            let placed = Placed::as_it_came(blocks.expect("no block is missing"), onto, 1);
            Arc::new(placed.among(&readers))
        };
        // How many go to a device until the next ones are left to it. However often one goes there, it counts once.
        let alone = || {
            let pictures = std::iter::repeat_with(|| {
                let picture = picture(128);
                (0..3).for_each(|_| _ = picture.data(true));
                readers.are_here()
            });
            1 + pictures.take_while(|&are_here| are_here).count()
        };
        let [few, many] = Readers::ALONE;
        assert!(readers.are_here());
        assert_eq!(alone(), few);
        // One that the device cannot make says that it needs help, and not that someone reads it.
        picture(128).halves(0);
        assert_eq!(alone(), few);
        picture(1).texel(0, 0);
        assert!(!readers.are_here());
        let reads: [fn(&Arc<Placed>); 4] = [
            |of| _ = of.texel(0, 0),
            |of| _ = of.data(false),
            |of| _ = of.channel(2),
            |of| _ = of.channels(),
        ];
        for read in reads {
            read(&picture(128));
            assert_eq!(alone(), many);
        }
    }
}
