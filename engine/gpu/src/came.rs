//! A picture that came from a file or a camera on its way to the card: its channels go up as they came, in binary16, and lie
//! there as those of every colour, two in a word.

use std::any::Any;

use std::sync::{Arc, Mutex};

use fugator::kernel::{Channel, Refusal, There};
use wgpu::BufferUsages;

use crate::blocks;
use crate::bound::Wish;
use crate::card::{Card, Lay, OnTheCard, Words};
use crate::gpu::Error;
use crate::lanes::Kind;
use crate::pass::refused;

/// Two channels of a picture that share their words: the reds and the greens, or the blues and the opacities.
pub(crate) type Two = [Arc<OnTheCard>; 2];

/// What of a picture lies on a card.
#[derive(Default)]
struct Came(Mutex<[Option<Two>; 2]>);

impl Came {
    fn on(&self, card: &Arc<Card>) -> [Option<Two>; 2] {
        let there = self.0.lock().unwrap().clone();
        there.map(|two| two.filter(|[of, _]| of.is_on(card) && of.result.are_on(card)))
    }
}

/// Those two channels of a picture on this card of which this is one. They go there once for all kernels that read them, and
/// where it says of both twos that a kernel reads them, both lie in one buffer.
pub(crate) fn brought(
    card: &Arc<Card>,
    channel: &Channel,
    read: [bool; 2],
) -> Result<Two, Refusal> {
    let kept = channel.kept();
    let kept = kept.and_then(|kept| kept.downcast::<Came>().ok());
    let came = kept.unwrap_or_else(|| {
        let came = Arc::new(Came::default());
        channel.keep(Arc::clone(&came) as Arc<dyn Any + Send + Sync>);
        came
    });
    let this = channel.number() / 2;
    let there = came.on(card);
    let are_together = match &there {
        [Some([a, _]), Some([b, _])] => Arc::ptr_eq(&a.result, &b.result),
        _ => false,
    };
    if let Some(two) = &there[this]
        && (are_together || !read[1 - this])
    {
        return Ok(two.clone());
    }
    let made = match channel
        .packed()
        .map(|picture| blocks::unpacked(card, picture))
    {
        Some(Ok(words)) => {
            Ok([0, 1].map(|n| Some(two_in(card, &words, n, channel.len(), there[n].as_ref()))))
        }
        // Then the CPU unpacks it.
        None | Some(Err(Error::TooLarge)) => match together(card, channel, read, &there) {
            // Then each two come alone.
            Err(Error::TooLarge) if read == [true; 2] => match &there[this] {
                Some(two) => return Ok(two.clone()),
                None => together(card, channel, [this == 0, this == 1], &there),
            },
            made => made,
        },
        Some(Err(error)) => Err(error),
    };
    let made = made.map_err(refused)?;
    let two = made[this].clone().expect("a kernel reads it");
    let mut keeps = came.0.lock().unwrap();
    for (keeps, made) in keeps.iter_mut().zip(made) {
        *keeps = made.or(keeps.take());
    }
    Ok(two)
}

/// The two of these numbers in the words of a picture. Of those that came before stays what the card has made of them.
fn two_in(
    card: &Arc<Card>,
    words: &Arc<Words>,
    number: usize,
    len: usize,
    before: Option<&Two>,
) -> Two {
    [0, 1].map(|k| {
        let lies = (Kind::Float, Lay::HALVES[k]);
        let of = OnTheCard::new(card, words, number * len, len, lies);
        if let Some(whole) = before.and_then(|two| two[k].whole.get()) {
            let _ = of.whole.set(Arc::clone(whole));
        }
        Arc::new(of)
    })
}

/// Brings those that a kernel reads to the card, one two behind the other. Those that came before for another kernel lie
/// elsewhere there, and the card copies them.
fn together(
    card: &Arc<Card>,
    channel: &Channel,
    read: [bool; 2],
    there: &[Option<Two>; 2],
) -> Result<[Option<Two>; 2], Error> {
    let len = channel.len();
    let bytes = |twos: usize| 4 * (twos * len) as u64;
    let twos = read.iter().filter(|&&read| read).count();
    if card.is_too_large(bytes(twos)) {
        return Err(Error::TooLarge);
    }
    let words = card.ask(|| {
        let usage = BufferUsages::STORAGE | BufferUsages::COPY_SRC | BufferUsages::COPY_DST;
        let words = card.lend_to_fill(Wish::default(), usage, bytes(twos))?;
        let (mut copies, mut writes) = (Vec::new(), Vec::new());
        for (place, n) in (0..2).filter(|&n| read[n]).enumerate() {
            match &there[n] {
                Some([of, _]) => copies.push((of.result.buffer()?, of.first, place)),
                None => writes.push((place * len, [2 * n, 2 * n + 1])),
            }
        }
        let said = card.add_a_pass(0, Wish::default(), |work, _, _| {
            for &(of, first, place) in &copies {
                let from = 4 * first as u64;
                work.copy_buffer_to_buffer(of, from, &words, bytes(place), bytes(1));
            }
        })?;
        card.has_copied(bytes(copies.len()));
        let words = Arc::new(Words::new((words, said)));
        // Another thread writes there from here on, so nothing may fail before the card knows of that.
        for &(first, two) in &writes {
            card.write_channels(&words, first, channel, two)?;
        }
        card.is_filled(bytes(writes.len()))?;
        Ok(words)
    });
    let words = words?;
    let mut place = 0;
    Ok([0, 1].map(|n| {
        read[n].then(|| {
            place += 1;
            let first = place - 1;
            two_in(card, &words, first, len, there[n].as_ref())
        })
    }))
}
