//! Which lanes compute.

use std::fmt;
use std::ops::Deref;
use std::sync::Arc;

use crate::bytes::{In, InBytes, Out, Puts};

/// Lanes, each on or off. Whoever computes under the same lanes shares it.
///
/// Most of a program stands in no loop and computes in one lane. That is the same everywhere, and nobody has to share it.
#[derive(Clone)]
pub(crate) struct Mask(Option<Arc<[bool]>>);

impl Mask {
    /// The only lane, which computes.
    pub(crate) const ONE: Mask = Mask(None);

    /// The lanes, for someone who switches some.
    pub(crate) fn to_mut(&mut self) -> &mut [bool] {
        Arc::make_mut(self.0.get_or_insert_with(|| [true].into()))
    }
}

impl InBytes for Mask {
    fn puts(&self, out: &mut Out) -> Puts {
        self.0.is_some().puts(out)?;
        self.0.iter().try_for_each(|lanes| out.mask(lanes))
    }

    fn takes(from: &mut In<'_>) -> Option<Mask> {
        InBytes::takes(from).map(Mask)
    }
}

impl Deref for Mask {
    type Target = [bool];

    fn deref(&self) -> &[bool] {
        self.0.as_deref().unwrap_or(&[true])
    }
}

impl From<&[bool]> for Mask {
    fn from(lanes: &[bool]) -> Mask {
        match lanes {
            [true] => Mask::ONE,
            _ => Mask(Some(lanes.into())),
        }
    }
}

impl From<Vec<bool>> for Mask {
    fn from(lanes: Vec<bool>) -> Mask {
        match lanes[..] {
            [true] => Mask::ONE,
            _ => Mask(Some(lanes.into())),
        }
    }
}

impl<const N: usize> From<[bool; N]> for Mask {
    fn from(lanes: [bool; N]) -> Mask {
        Mask::from(&lanes[..])
    }
}

impl FromIterator<bool> for Mask {
    fn from_iter<I: IntoIterator<Item = bool>>(lanes: I) -> Mask {
        lanes.into_iter().collect::<Vec<bool>>().into()
    }
}

impl PartialEq for Mask {
    fn eq(&self, other: &Mask) -> bool {
        **self == **other
    }
}

impl fmt::Debug for Mask {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&**self, f)
    }
}
