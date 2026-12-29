//! A picture that came from a file or a camera, for a device that reads it so
//! ([`takes_channels`](crate::kernel::Device::takes_channels)): it stays as it came, in binary16, and the CPU makes `Float`
//! of a channel only where it reads one.

use std::any::Any;
use std::sync::Arc as Rc;
use std::sync::Arc;
use std::sync::Mutex;

use crate::Texels;
use crate::kernel::{Kind, There};
use crate::medium::Placed;
use crate::row::Row;

/// One channel of such a picture, a `Float` for each texel. Whoever does not know it reads it with
/// [`There::read`].
#[derive(Debug)]
pub struct Channel {
    placed: Arc<Placed>,
    number: usize,
    /// What a device has made of it.
    there: Mutex<Option<Rc<dyn Any + Send + Sync>>>,
}

impl Channel {
    /// The reds, the greens, the blues and the opacities of a picture.
    pub(crate) fn all_of(placed: &Arc<Placed>) -> [Channel; 4] {
        [0, 1, 2, 3].map(|number| Channel {
            placed: Arc::clone(placed),
            number,
            there: Mutex::default(),
        })
    }

    /// Its numbers as they came, in binary16 and all finite, row by row.
    pub fn halves(&self) -> &[u16] {
        self.placed.halves(self.number)
    }

    /// Its numbers, for the CPU.
    pub(crate) fn row(&self) -> Row<f32> {
        self.placed.channel(self.number)
    }

    /// What a device left here with [`Channel::keep`].
    pub fn kept(&self) -> Option<Rc<dyn Any + Send + Sync>> {
        self.there.lock().unwrap().clone()
    }

    /// Leaves here what a device has made of it, for the next kernel that reads it. It goes with the channel.
    pub fn keep(&self, there: Rc<dyn Any + Send + Sync>) {
        *self.there.lock().unwrap() = Some(there);
    }
}

impl There for Channel {
    fn kind(&self) -> Kind {
        Kind::Float
    }

    fn len(&self) -> usize {
        self.halves().len()
    }

    fn read(&self) -> Result<Texels, String> {
        Ok(Texels::Float(self.row().into()))
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}
