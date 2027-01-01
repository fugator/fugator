//! Who makes the texels of the pictures that a film or a camera gives one after the other: the CPU, as someone reads them here,
//! or only a device, which makes them itself of what came. No one says so beforehand, but whoever reads some does so again.

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed};

/// What the pictures of one film or camera know of that in common. Each tells it as it is read, however late that is.
#[derive(Debug, Default)]
pub struct Readers {
    were_here: AtomicBool,
    /// Of how many pictures in a row a device has made the texels itself since someone has read some here.
    alone: AtomicUsize,
}

impl Readers {
    /// So many have to be until the next ones are left to the device: at the begin, and after someone has read some here.
    pub const ALONE: [usize; 2] = [4, 600];

    /// Whether the texels of the next pictures are to be made here, before someone needs them. It is so where no device makes
    /// any, also as long as nobody reads them.
    pub fn are_here(&self) -> bool {
        let were_here = self.were_here.load(Relaxed);
        self.alone.load(Relaxed) < Readers::ALONE[usize::from(were_here)]
    }

    /// Someone reads texels of a picture here.
    pub(crate) fn read_one(&self) {
        self.were_here.store(true, Relaxed);
        self.alone.store(0, Relaxed);
    }

    /// A device has made the texels of one more picture itself.
    pub(crate) fn leave_one(&self) {
        self.alone.fetch_add(1, Relaxed);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn who_reads_some_here_does_so_again() {
        let readers = Readers::default();
        let [few, many] = Readers::ALONE;
        for alone in [few, many, many] {
            assert!((0..alone).all(|_| {
                let are_here = readers.are_here();
                readers.leave_one();
                are_here
            }));
            assert!(!readers.are_here());
            readers.read_one();
        }
    }
}
