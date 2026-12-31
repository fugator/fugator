//! A picture that came from outside as its file holds it ([`AsItCame`]) on its way to the card: its bytes go up as they are, and
//! a shader makes the words of its four channels, those that the CPU would find.

use std::sync::{Arc, Mutex, PoisonError};

use fugator::medium::{AsItCame, Placed, Shares};
use wgpu::BufferUsages;

use crate::bound::Wish;
use crate::card::{Card, Lent, Words, copy};
use crate::gpu::Error;
use crate::own::Lying;
use crate::pass::{Pass, Plane};
use crate::wgsl::{BUFFERS, HALVES, Shader, WORKGROUP, buffers_for_rasters};
use crate::{blocks, planes};

/// What a shader has to know of such a picture.
pub(crate) struct Told {
    /// The one that finds the texels of such a picture ([`shader`]).
    pub(crate) shader: Shader,
    /// What it is given for that, behind what every such shader is given ([`OF_ALL`]).
    pub(crate) given: Vec<u32>,
    /// The curve of its numbers, where that is too long to go up with each picture.
    pub(crate) curve: Option<Arc<[f32]>>,
}

/// How many words every such shader is given first: two 0, how wide and how high the raster is, and where the shares of the
/// columns and those of the rows begin.
const OF_ALL: usize = 6;
const COLUMNS: usize = 4;
const ROWS: usize = 5;

/// The curve that lies on a card: all films have the same one.
#[derive(Default)]
pub(crate) struct Curves(Mutex<Option<Curve>>);

struct Curve {
    of: Arc<[f32]>,
    words: Arc<Words>,
}

impl Curves {
    fn on(&self, card: &Arc<Card>, curve: &Arc<[f32]>) -> Result<Arc<Words>, Error> {
        let mut there = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(Curve { of, words }) = &*there
            && Arc::ptr_eq(of, curve)
            && words.are_on(card)
        {
            return Ok(Arc::clone(words));
        }
        let words = sent(card, curve.len(), |there| {
            let curve = Arc::clone(curve);
            card.write_large(there, 0, curve.len(), move |there| {
                copy(&curve, f32::to_bits, there);
            });
        })?;
        *there = Some(Curve {
            of: Arc::clone(curve),
            words: Arc::clone(&words),
        });
        Ok(words)
    }
}

/// The reds and greens of a picture that came so on the card, two in a word, and behind them the blues and opacities. None
/// where it did not come so, and too large where the CPU has to do it.
pub(crate) fn unpacked(
    card: &Arc<Card>,
    placed: &Arc<Placed>,
) -> Option<Result<Arc<Words>, Error>> {
    placed.packed()?;
    Some(made(card, placed))
}

fn made(card: &Arc<Card>, placed: &Arc<Placed>) -> Result<Arc<Words>, Error> {
    let packed = placed.packed().expect("whoever asks has looked");
    let [width, height] = placed.size();
    let texels = width as usize * height as usize;
    let words = words_of(&packed.picture).iter().sum();
    let told = match &packed.picture {
        AsItCame::InBlocks(blocks) => blocks::told(blocks),
        AsItCame::InPlanes(planes) => Some(planes::told(planes)),
    };
    let told = told.filter(|told| {
        let bytes = [8 * texels, 4 * words].map(|bytes| bytes as u64);
        !bytes.iter().any(|&bytes| card.is_too_large(bytes)) && told.shader.own <= card.most_own()
    });
    let Told {
        shader,
        given: own,
        curve,
    } = told.ok_or(Error::TooLarge)?;
    // A compiler can take seconds, in which no tick may stand still: until then the CPU does it, too.
    if !card.is_ready(&shader, true) {
        return Err(Error::TooLarge);
    }
    let mut given = vec![0, 0, width, height, 0, 0];
    debug_assert_eq!(given.len(), OF_ALL);
    given.extend(own);
    for (place, shares) in [(COLUMNS, &packed.across), (ROWS, &packed.down)] {
        given[place] = given.len() as u32;
        adds(shares, &mut given);
    }
    let picture = sent(card, words, |there| {
        let placed = Arc::clone(placed);
        card.write_large(there, 0, words, move |mut there| {
            let packed = placed.packed().expect("nobody takes that away");
            let mut first = 0;
            for (part, words) in words_of(&packed.picture).into_iter().enumerate() {
                let bytes = 4 * first..4 * (first + words);
                writes(&packed.picture, part, there.slice(bytes));
                first += words;
            }
        });
    })?;
    let mut own = vec![Some(Lying {
        words: picture,
        end: words,
    })];
    if let Some(curve) = curve {
        let words = card.curves.on(card, &curve)?;
        let end = curve.len();
        own.push(Some(Lying { words, end }));
    }
    let (results, _) = card.run(Pass {
        shader,
        given: &given,
        rasters: &[],
        own: &own,
        groups: texels.div_ceil(WORKGROUP),
        lanes: texels,
        results: &[Plane::Halves; 2],
        // It never says that a number is not finite.
        together: 1,
        asks: false,
        stay: true,
    })?;
    placed.has_gone_up();
    Ok(Arc::clone(&results.there()[0].result))
}

/// The shader that finds a texel so. It has one buffer for the picture, and one for the curve where it has one.
pub(crate) fn shader(texel: &str, has_curve: bool) -> Shader {
    let own = 1 + usize::from(has_curve);
    let compute = include_str!("unpacked.wgsl");
    let compute = compute.replace("WORKGROUP", &WORKGROUP.to_string());
    let buffers = buffers_for_rasters(own);
    Shader::new(format!("{BUFFERS}{buffers}{HALVES}{texel}{compute}"), own)
}

/// How many words each part of such a picture takes, one behind the other.
fn words_of(picture: &AsItCame) -> Vec<usize> {
    match picture {
        AsItCame::InBlocks(of) => of.textures().iter().map(|of| of.words.len()).collect(),
        AsItCame::InPlanes(of) => of.planes().iter().map(|of| of.len().div_ceil(4)).collect(),
    }
}

/// Writes one of its parts there.
fn writes(picture: &AsItCame, part: usize, mut there: wgpu::WriteOnly<'_, [u8]>) {
    match picture {
        AsItCame::InBlocks(of) => copy(&of.textures()[part].words, i32::cast_unsigned, there),
        AsItCame::InPlanes(of) => {
            let bytes = &of.planes()[part];
            there.slice(..bytes.len()).copy_from_slice(bytes);
            // Up to three more, which nobody reads.
            there.slice(bytes.len()..).fill(0);
        }
    }
}

/// So many words on the card, which this lets the queue write.
fn sent(card: &Arc<Card>, words: usize, writes: impl Fn(&Lent)) -> Result<Arc<Words>, Error> {
    let bytes = 4 * words as u64;
    let words = card.ask(|| {
        let usage = BufferUsages::STORAGE | BufferUsages::COPY_SRC | BufferUsages::COPY_DST;
        let there = card.lend_to_fill(Wish::default(), usage, bytes)?;
        writes(&there);
        let said = card.add_a_pass(0, Wish::default(), |_, _, _| ())?;
        card.is_filled(bytes)?;
        Ok(Words::new((there, said)))
    });
    Ok(Arc::new(words?))
}

/// Adds for each texel of a raster in one direction where the first texel of the picture lies that it shows, and where its
/// shares begin, and then these.
fn adds(shares: &Shares, words: &mut Vec<u32>) {
    let mut begin = words.len() + 2 * (shares.len() + 1);
    for of in shares {
        let first = of.first().map_or(0, |share| share.0);
        words.extend([first, begin].map(|word| word as u32));
        begin += of.len();
    }
    words.extend([0, begin as u32]);
    words.extend(shares.iter().flatten().map(|share| share.1.to_bits()));
}
