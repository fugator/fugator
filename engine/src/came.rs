//! A picture that came from a file or a camera, for a device that reads it so
//! ([`takes_channels`](crate::kernel::Device::takes_channels)): it stays as it came, in binary16 or in blocks
//! ([`crate::blocks`]), and the CPU makes `Float` of a channel only where it reads one.

use std::any::Any;
use std::sync::{Arc, Mutex};

use crate::Texels;
use crate::kernel::{Beyond, Kind, There};
use crate::medium::{Packed, Placed};
use crate::row::Row;

/// One channel of such a picture, a `Float` for each texel. Whoever does not know it reads it with
/// [`There::read`].
#[derive(Debug)]
pub struct Channel {
    placed: Arc<Placed>,
    number: usize,
    /// What a device has made of it, and of all four.
    there: Kept,
    all: Arc<Kept>,
}

type Kept = Mutex<Option<Arc<dyn Any + Send + Sync>>>;

impl Channel {
    /// The reds, the greens, the blues and the opacities of a picture.
    pub(crate) fn all_of(placed: &Arc<Placed>) -> [Channel; 4] {
        let all = Arc::new(Kept::default());
        [0, 1, 2, 3].map(|number| Channel {
            placed: Arc::clone(placed),
            number,
            there: Kept::default(),
            all: Arc::clone(&all),
        })
    }

    /// The blocks in which the picture came, where a device can unpack it itself, and which of its four channels this is.
    pub fn packed(&self) -> Option<(&Packed, usize)> {
        Some((self.placed.packed()?, self.number))
    }

    /// Its numbers as they came, in binary16 and all finite, row by row.
    pub fn halves(&self) -> &[u16] {
        self.placed.halves(self.number)
    }

    /// Its numbers, for the CPU.
    pub(crate) fn row(&self) -> Row<f32> {
        self.placed.channel(self.number)
    }

    /// Whether the other one is a channel of the same picture.
    pub fn is_beside(&self, other: &Channel) -> bool {
        Arc::ptr_eq(&self.all, &other.all)
    }

    /// What a device left here with [`Channel::keep`].
    pub fn kept(&self) -> Option<Arc<dyn Any + Send + Sync>> {
        self.there.lock().unwrap().clone()
    }

    /// Leaves here what a device has made of it, for the next kernel that reads it. It goes with the channel.
    pub fn keep(&self, there: Arc<dyn Any + Send + Sync>) {
        *self.there.lock().unwrap() = Some(there);
    }

    /// What a device left at one of the four channels of the picture with [`Channel::keep_all`].
    pub fn all_kept(&self) -> Option<Arc<dyn Any + Send + Sync>> {
        self.all.lock().unwrap().clone()
    }

    /// The same as [`Channel::keep`] with what it has made of all four at once.
    pub fn keep_all(&self, there: Arc<dyn Any + Send + Sync>) {
        *self.all.lock().unwrap() = Some(there);
    }
}

impl There for Channel {
    fn kind(&self) -> Kind {
        Kind::Float
    }

    fn len(&self) -> usize {
        self.placed
            .size()
            .iter()
            .map(|&side| side as usize)
            .product()
    }

    fn read(&self) -> Result<Texels, String> {
        Ok(Texels::Float(self.row().into()))
    }

    fn beyond(&self) -> Beyond {
        Beyond::Nothing
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}
