//! Who reads the texels of the pictures that a film or a camera gives: someone here, or only a device, which makes them itself
//! of what came. No one says so beforehand, but whoever reads some here does so again.

/// How many times in a row no one has to read them here until they are left to the device: at the begin, and after someone has
/// read some.
pub(crate) const UNREAD: [usize; 2] = [4, 600];

/// What is known of them.
#[derive(Debug, Default)]
pub(crate) struct Readers {
    were_here: bool,
    unread: usize,
}

impl Readers {
    /// Pictures were shown, and this says whether someone has read texels of theirs here.
    pub(crate) fn have_seen(&mut self, is_read: bool) {
        *self = match is_read {
            true => Readers {
                were_here: true,
                unread: 0,
            },
            false => Readers {
                unread: self.unread + 1,
                ..*self
            },
        };
    }

    /// Whether the texels of what comes next are to be made here, before someone needs them.
    pub(crate) fn are_here(&self) -> bool {
        self.unread < UNREAD[usize::from(self.were_here)]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn who_reads_once_does_so_again() {
        let mut readers = Readers::default();
        // How many times no one reads until it is left to the device.
        let mut alone = || {
            let shown = std::iter::repeat_with(|| {
                readers.have_seen(false);
                readers.are_here()
            });
            let alone = 1 + shown.take_while(|&are_here| are_here).count();
            readers.have_seen(true);
            assert!(readers.are_here());
            alone
        };
        assert_eq!(
            [alone(), alone(), alone()],
            [UNREAD[0], UNREAD[1], UNREAD[1]]
        );
    }
}
