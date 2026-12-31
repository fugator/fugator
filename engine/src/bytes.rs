//! Values as bytes, for what an island leaves to the next start of its program (STORE-22, STORE-24): each number to the
//! bit, and what several values share once, so that they share it again.
//!
//! Only the engine that has written them can read them: the numbers of the nodes and what lies at each are its own.
//! `build.rs` says which one that is ([`ENGINE`]).

use std::any::{Any, TypeId};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::rc::Rc;
use std::sync::Arc;

use crate::civil::Civil;
use crate::column::Names;
use crate::lettering::{Layout, Picture, Sign};
use crate::medium::Medium;
use crate::typeface::Face;
use crate::{Events, Step, Texels, Value, Voice};

/// What this engine is built from.
pub(crate) const ENGINE: &str = env!("FUGATOR_BUILT_FROM");

/// How deep values may lie in one another: deeper than those that a program computes.
const DEEPEST: usize = 1 << 10;

/// Why the engine does not keep a value.
const TOO_DEEP: &str = "its values lie too deep in one another";
const A_FONT: &str = "it holds a text with the pictures of a font";
const A_FILE: &str = "it holds what stands in a file";

pub(crate) type Puts = Result<(), &'static str>;

/// What has bytes.
pub(crate) trait InBytes: Sized {
    /// Puts it behind the others, or says why it cannot be kept.
    fn puts(&self, out: &mut Out) -> Puts;
    /// The next one; none where the bytes are not those of one.
    fn takes(from: &mut In<'_>) -> Option<Self>;
}

/// What is written.
#[derive(Debug, Default)]
pub(crate) struct Out {
    pub(crate) bytes: Vec<u8>,
    /// The number of each thing that several may have, by what it is and its place in memory.
    shared: HashMap<(TypeId, *const ()), usize>,
    /// The first of each kind of mask that was written, for all that are like it.
    masks: HashSet<Rc<[bool]>>,
    depth: usize,
}

impl Out {
    /// What is written goes behind these bytes and is read by itself.
    pub(crate) fn behind(bytes: Vec<u8>) -> Out {
        Out {
            bytes,
            ..Out::default()
        }
    }

    /// What comes now is read by itself: what was written before may be gone, and something else may lie at its place in
    /// memory.
    pub(crate) fn begins_anew(&mut self) {
        self.shared.clear();
        self.masks.clear();
    }

    /// The first mask with these lanes: whether two cells have one and the same or each its own says only which way the
    /// ticks have computed them, and what is written says what they hold.
    fn the_same_mask(&mut self, mask: &Rc<[bool]>) -> *const [bool] {
        if let Some(first) = self.masks.get(mask) {
            return Rc::as_ptr(first);
        }
        self.masks.insert(Rc::clone(mask));
        Rc::as_ptr(mask)
    }

    /// A `T` at this place in memory, which others may have, too: as a whole for the first time, then its number.
    pub(crate) fn once<T: ?Sized + 'static>(
        &mut self,
        at: *const T,
        puts: impl FnOnce(&mut Out) -> Puts,
    ) -> Puts {
        let at = (TypeId::of::<T>(), at.cast());
        if let Some(number) = self.shared.get(&at) {
            return (number + 1).puts(self);
        }
        0_usize.puts(self)?;
        self.deeper(puts)?;
        self.shared.insert(at, self.shared.len());
        Ok(())
    }

    /// Something that lies in the value that is written.
    pub(crate) fn deeper(&mut self, puts: impl FnOnce(&mut Out) -> Puts) -> Puts {
        if self.depth == DEEPEST {
            return Err(TOO_DEEP);
        }
        self.depth += 1;
        puts(self)?;
        self.depth -= 1;
        Ok(())
    }

    /// Numbers of so many bytes each, one after the other.
    pub(crate) fn row<const N: usize>(&mut self, numbers: impl ExactSizeIterator<Item = [u8; N]>) {
        let begin = self.bytes.len();
        self.bytes.resize(begin + N * numbers.len(), 0);
        let (places, _) = self.bytes[begin..].as_chunks_mut::<N>();
        for (place, number) in places.iter_mut().zip(numbers) {
            *place = number;
        }
    }
}

/// What is read.
pub(crate) struct In<'b> {
    left: &'b [u8],
    /// The names of the types of the program: a value of one of them has the same ones.
    names: Vec<Arc<Names>>,
    /// What several may have, in the order in which it came.
    shared: Vec<Box<dyn Any>>,
    depth: usize,
}

impl<'b> In<'b> {
    pub(crate) fn of(bytes: &'b [u8], names: Vec<Arc<Names>>) -> In<'b> {
        In {
            left: bytes,
            names,
            shared: Vec::new(),
            depth: 0,
        }
    }

    /// What comes now is read by itself, as [`Out::begins_anew`] says.
    pub(crate) fn begins_anew(&mut self) {
        self.shared.clear();
    }

    /// What is left, which was written by itself.
    pub(crate) fn anew(self) -> In<'b> {
        In::of(self.left, self.names)
    }

    pub(crate) fn is_at_its_end(&self) -> bool {
        self.left.is_empty()
    }

    /// The next so many bytes.
    pub(crate) fn bytes(&mut self, many: usize) -> Option<&'b [u8]> {
        let (bytes, left) = self.left.split_at_checked(many)?;
        self.left = left;
        Some(bytes)
    }

    /// What [`Out::once`] has written.
    pub(crate) fn once<T: Clone + 'static>(
        &mut self,
        takes: impl FnOnce(&mut Self) -> Option<T>,
    ) -> Option<T> {
        if let Some(number) = usize::takes(self)?.checked_sub(1) {
            return self.shared.get(number)?.downcast_ref::<T>().cloned();
        }
        let of = self.deeper(takes)?;
        self.shared.push(Box::new(of.clone()));
        Some(of)
    }

    pub(crate) fn deeper<T>(&mut self, takes: impl FnOnce(&mut Self) -> Option<T>) -> Option<T> {
        if self.depth == DEEPEST {
            return None;
        }
        self.depth += 1;
        let of = takes(self);
        self.depth -= 1;
        of
    }

    /// So many numbers, which [`Out::row`] has written.
    pub(crate) fn row<const N: usize>(&mut self, many: usize) -> Option<&'b [[u8; N]]> {
        let bytes = self.bytes(many.checked_mul(N)?)?;
        Some(bytes.as_chunks::<N>().0)
    }

    /// The names of a type, the same ones for each of its values.
    pub(crate) fn names(&mut self) -> Option<Arc<Names>> {
        let names = Arc::<Names>::takes(self)?;
        let known = self.names.iter().find(|known| **known == names);
        if let Some(known) = known {
            return Some(Arc::clone(known));
        }
        self.names.push(Arc::clone(&names));
        Some(names)
    }
}

macro_rules! numbers {
    ($($of:ty),*) => {$(
        impl InBytes for $of {
            fn puts(&self, out: &mut Out) -> Puts {
                out.bytes.extend_from_slice(&self.to_le_bytes());
                Ok(())
            }

            fn takes(from: &mut In<'_>) -> Option<$of> {
                let bytes = from.bytes(size_of::<$of>())?;
                Some(<$of>::from_le_bytes(bytes.try_into().ok()?))
            }
        }
    )*};
}
numbers!(u8, i32, u32, f32, i64, u64, i128);

impl InBytes for usize {
    fn puts(&self, out: &mut Out) -> Puts {
        (*self as u64).puts(out)
    }

    fn takes(from: &mut In<'_>) -> Option<usize> {
        u64::takes(from)?.try_into().ok()
    }
}

impl InBytes for bool {
    fn puts(&self, out: &mut Out) -> Puts {
        u8::from(*self).puts(out)
    }

    fn takes(from: &mut In<'_>) -> Option<bool> {
        match u8::takes(from)? {
            0 => Some(false),
            1 => Some(true),
            _ => None,
        }
    }
}

impl InBytes for () {
    fn puts(&self, _: &mut Out) -> Puts {
        Ok(())
    }

    fn takes(_: &mut In<'_>) -> Option<()> {
        Some(())
    }
}

impl InBytes for String {
    fn puts(&self, out: &mut Out) -> Puts {
        puts_text(self, out)
    }

    fn takes(from: &mut In<'_>) -> Option<String> {
        takes_text(from).map(String::from)
    }
}

fn puts_text(text: &str, out: &mut Out) -> Puts {
    text.len().puts(out)?;
    out.bytes.extend_from_slice(text.as_bytes());
    Ok(())
}

fn takes_text<'b>(from: &mut In<'b>) -> Option<&'b str> {
    let many = usize::takes(from)?;
    std::str::from_utf8(from.bytes(many)?).ok()
}

impl InBytes for Rc<str> {
    fn puts(&self, out: &mut Out) -> Puts {
        puts_text(self, out)
    }

    fn takes(from: &mut In<'_>) -> Option<Rc<str>> {
        takes_text(from).map(Rc::from)
    }
}

pub(crate) fn puts_all<T: InBytes>(all: &[T], out: &mut Out) -> Puts {
    all.len().puts(out)?;
    all.iter().try_for_each(|of| of.puts(out))
}

impl<T: InBytes> InBytes for Vec<T> {
    fn puts(&self, out: &mut Out) -> Puts {
        puts_all(self, out)
    }

    fn takes(from: &mut In<'_>) -> Option<Vec<T>> {
        let many = usize::takes(from)?;
        // Bytes that are no list of so many end before that.
        let mut all = Vec::with_capacity(many.min(from.left.len()));
        for _ in 0..many {
            all.push(T::takes(from)?);
        }
        Some(all)
    }
}

/// Several can have the same one.
impl<T: InBytes + 'static> InBytes for Rc<[T]> {
    fn puts(&self, out: &mut Out) -> Puts {
        match (self as &dyn Any).downcast_ref() {
            Some(mask) => {
                let first = out.the_same_mask(mask);
                out.once(first, |out| puts_all(self, out))
            }
            None => out.once(Rc::as_ptr(self), |out| puts_all(self, out)),
        }
    }

    fn takes(from: &mut In<'_>) -> Option<Rc<[T]>> {
        from.once(|from| Vec::takes(from).map(Rc::from))
    }
}

/// Several can have the same one.
impl<T: InBytes + 'static> InBytes for Rc<T> {
    fn puts(&self, out: &mut Out) -> Puts {
        out.once(Rc::as_ptr(self), |out| T::puts(self, out))
    }

    fn takes(from: &mut In<'_>) -> Option<Rc<T>> {
        from.once(|from| T::takes(from).map(Rc::new))
    }
}

/// The same: these are of the version, which another thread has read.
impl InBytes for Arc<Names> {
    fn puts(&self, out: &mut Out) -> Puts {
        out.once(Arc::as_ptr(self), |out| Names::puts(self, out))
    }

    fn takes(from: &mut In<'_>) -> Option<Arc<Names>> {
        from.once(|from| Names::takes(from).map(Arc::new))
    }
}

impl<T: InBytes> InBytes for Box<T> {
    fn puts(&self, out: &mut Out) -> Puts {
        T::puts(self, out)
    }

    fn takes(from: &mut In<'_>) -> Option<Box<T>> {
        T::takes(from).map(Box::new)
    }
}

impl<T: InBytes, const N: usize> InBytes for [T; N] {
    fn puts(&self, out: &mut Out) -> Puts {
        self.iter().try_for_each(|of| of.puts(out))
    }

    fn takes(from: &mut In<'_>) -> Option<[T; N]> {
        let all: Option<Vec<T>> = (0..N).map(|_| T::takes(from)).collect();
        all?.try_into().ok()
    }
}

impl<T: InBytes> InBytes for Option<T> {
    fn puts(&self, out: &mut Out) -> Puts {
        self.is_some().puts(out)?;
        self.iter().try_for_each(|of| of.puts(out))
    }

    fn takes(from: &mut In<'_>) -> Option<Option<T>> {
        Some(match bool::takes(from)? {
            true => Some(T::takes(from)?),
            false => None,
        })
    }
}

impl<A: InBytes, B: InBytes> InBytes for (A, B) {
    fn puts(&self, out: &mut Out) -> Puts {
        self.0.puts(out)?;
        self.1.puts(out)
    }

    fn takes(from: &mut In<'_>) -> Option<(A, B)> {
        Some((A::takes(from)?, B::takes(from)?))
    }
}

impl<K: InBytes + Ord, V: InBytes> InBytes for BTreeMap<K, V> {
    fn puts(&self, out: &mut Out) -> Puts {
        self.len().puts(out)?;
        self.iter().try_for_each(|(key, value)| {
            key.puts(out)?;
            value.puts(out)
        })
    }

    fn takes(from: &mut In<'_>) -> Option<BTreeMap<K, V>> {
        Vec::takes(from).map(BTreeMap::from_iter)
    }
}

impl<T: InBytes + Ord> InBytes for BTreeSet<T> {
    fn puts(&self, out: &mut Out) -> Puts {
        self.len().puts(out)?;
        self.iter().try_for_each(|of| of.puts(out))
    }

    fn takes(from: &mut In<'_>) -> Option<BTreeSet<T>> {
        Vec::takes(from).map(BTreeSet::from_iter)
    }
}

/// Gives bytes to a type out of its fields, or out of its cases with a number for each.
macro_rules! in_bytes {
    ($of:ident { $($field:ident),* }) => {
        impl $crate::bytes::InBytes for $of {
            fn puts(&self, out: &mut $crate::bytes::Out) -> $crate::bytes::Puts {
                let $of { $($field),* } = self;
                $($crate::bytes::InBytes::puts($field, out)?;)*
                Ok(())
            }

            fn takes(from: &mut $crate::bytes::In<'_>) -> Option<$of> {
                Some($of { $($field: $crate::bytes::InBytes::takes(from)?),* })
            }
        }
    };
    ($of:ident: $($number:literal $case:ident $(($($part:ident),*))? $({$($field:ident),*})?),*) => {
        impl $crate::bytes::InBytes for $of {
            fn puts(&self, out: &mut $crate::bytes::Out) -> $crate::bytes::Puts {
                match self {
                    $($of::$case $(($($part),*))? $({$($field),*})? => {
                        <u8 as $crate::bytes::InBytes>::puts(&$number, out)?;
                        $($($crate::bytes::InBytes::puts($part, out)?;)*)?
                        $($($crate::bytes::InBytes::puts($field, out)?;)*)?
                    })*
                }
                Ok(())
            }

            fn takes(from: &mut $crate::bytes::In<'_>) -> Option<$of> {
                Some(match <u8 as $crate::bytes::InBytes>::takes(from)? {
                    $($number => {
                        $($(let $part = $crate::bytes::InBytes::takes(from)?;)*)?
                        $($(let $field = $crate::bytes::InBytes::takes(from)?;)*)?
                        $of::$case $(($($part),*))? $({$($field),*})?
                    })*
                    _ => return None,
                })
            }
        }
    };
}
pub(crate) use in_bytes;

in_bytes!(Value:
    0 Int(of), 1 Float(of), 2 Bool(of), 3 String(of), 4 Keyword(of), 5 List(of), 6 Pair(of), 7 Map(of),
    8 Pool { places, on_the_gpu }, 9 Record { name, fields }, 10 Vector(of), 11 Stereo(of),
    12 Case { name, payload }, 13 Unit, 14 ShowTime(of), 15 Duration(of), 16 Civil(of, count), 17 Id(of),
    18 Events(of), 19 Size(of), 20 Raster { size, texels }, 21 Layers(of), 22 Curve(of), 23 Mesh(of), 24 Anim(of),
    25 Audio(of), 26 Layout(of), 27 ToWrite { name, content }, 28 OscMessage { address, arguments }, 29 Medium(of));
in_bytes!(Texels: 0 Int(of), 1 Float(of), 2 Bool(of), 3 Vector(of), 4 Others(of));
in_bytes!(Events { values, at });
in_bytes!(Civil: 0 WallTime, 1 Date, 2 TimeOfDay);
in_bytes!(Voice {
    name,
    time,
    factor,
    places,
    call
});
in_bytes!(Step: 0 At(node), 1 Element(key, rank), 2 Clip(number));
in_bytes!(Layout {
    size,
    signs,
    pictures,
    extent
});
in_bytes!(Sign {
    text,
    across,
    up,
    is_filled
});
in_bytes!(Picture { of, number, at });

/// What stands in it lies in a file, and the next start may find another one there.
impl InBytes for Face {
    fn puts(&self, _: &mut Out) -> Puts {
        Err(A_FONT)
    }

    fn takes(_: &mut In<'_>) -> Option<Face> {
        None
    }
}

/// The same.
impl InBytes for Arc<Medium> {
    fn puts(&self, _: &mut Out) -> Puts {
        Err(A_FILE)
    }

    fn takes(_: &mut In<'_>) -> Option<Arc<Medium>> {
        None
    }
}
