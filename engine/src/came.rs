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
    /// What a device has made of the picture.
    there: Arc<Kept>,
}

type Kept = Mutex<Option<Arc<dyn Any + Send + Sync>>>;

impl Channel {
    /// The reds, the greens, the blues and the opacities of a picture.
    pub(crate) fn all_of(placed: &Arc<Placed>) -> [Channel; 4] {
        let there = Arc::new(Kept::default());
        [0, 1, 2, 3].map(|number| Channel {
            placed: Arc::clone(placed),
            number,
            there: Arc::clone(&there),
        })
    }

    /// Which of the four channels of its picture this is.
    pub fn number(&self) -> usize {
        self.number
    }

    /// The picture, without what a device has made of it.
    pub fn placed(&self) -> &Arc<Placed> {
        &self.placed
    }

    /// The blocks in which the picture came, where a device can unpack it itself.
    pub fn packed(&self) -> Option<&Packed> {
        self.placed.packed()
    }

    /// The numbers of this channel of the picture as they came, in binary16 and all finite, row by row.
    pub fn halves(&self, number: usize) -> &[u16] {
        self.placed.halves(number)
    }

    /// Its numbers, for the CPU.
    pub(crate) fn row(&self) -> Row<f32> {
        self.placed.channel(self.number)
    }

    /// What tells the picture from others as long as someone holds this.
    pub fn picture(&self) -> *const () {
        Arc::as_ptr(&self.there).cast()
    }

    /// What a device left at one of the channels of the picture with [`Channel::keep`].
    pub fn kept(&self) -> Option<Arc<dyn Any + Send + Sync>> {
        self.there.lock().unwrap().clone()
    }

    /// Leaves here what a device has made of the picture, for the next kernel that reads one of its channels. It goes with
    /// them.
    pub fn keep(&self, there: Arc<dyn Any + Send + Sync>) {
        *self.there.lock().unwrap() = Some(there);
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

    fn are_known_as_finite(&self) -> bool {
        true
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}
