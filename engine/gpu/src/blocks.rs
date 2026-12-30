//! A picture that came from outside in blocks of four by four texels ([`fugator::blocks`]) on its way to the card: the blocks go
//! up as they came, and a shader makes the words of its four channels, those that the CPU would find.

use std::rc::Rc;
use std::sync::Arc;

use fugator::blocks::{InBlocks, Kind as Blocks};
use fugator::kernel::Slice;
use fugator::medium::{Packed, Shares};

use crate::card::{Card, Words};
use crate::gpu::Error;
use crate::lanes::Kind;
use crate::pass::{Pass, Results};
use crate::wgsl::{BUFFERS, HALF, WORKGROUP};

/// How many texels of a picture one of the raster shows at most: where the picture is much larger than the raster, one group
/// of the shader would take long. All groups together read each texel of a picture that is larger than the raster about four
/// times, and a film has 2^27 at most.
const MOST_SHOWN: usize = 1 << 12;

/// How many textures make a picture at most. No film has more.
const MOST_TEXTURES: usize = 2;

/// The four channels of the picture one after the other, on the card. It is too large where the CPU has to do it.
pub(crate) fn unpacked(card: &Arc<Card>, picture: &Packed) -> Result<Rc<Words>, Error> {
    let Packed {
        blocks,
        across,
        down,
        ..
    } = picture;
    let texels = across.len() * down.len();
    let longest = |shares: &Shares| shares.iter().map(Vec::len).max().unwrap_or(0);
    let is_too_large = card.is_too_large(16 * texels as u64)
        || longest(across) * longest(down) > MOST_SHOWN
        || blocks.textures().len() > MOST_TEXTURES;
    if is_too_large {
        return Err(Error::TooLarge);
    }
    let textures = blocks.textures();
    let mut given = vec![0, 0, across.len() as u32, down.len() as u32];
    given.extend([blocks.size()[0].div_ceil(4), 0, 0, textures.len() as u32]);
    given.extend(blocks.curve().iter().copied().map(f32::to_bits));
    given.extend((0..=255).map(InBlocks::share).map(f32::to_bits));
    let of_the_textures = given.len();
    given.resize(of_the_textures + 2 * textures.len(), 0);
    for (place, shares) in [(COLUMNS, across), (ROWS, down)] {
        given[place] = given.len() as u32;
        adds(shares, &mut given);
    }
    let mut first = given.len();
    let mut rasters = Vec::new();
    for (k, texture) in textures.iter().enumerate() {
        let kind = match texture.kind {
            Blocks::Colours => 0,
            Blocks::WithOpacity => 1,
            Blocks::Differences => 2,
            Blocks::Opacity => 3,
        };
        given[of_the_textures + 2 * k] = kind;
        given[of_the_textures + 2 * k + 1] = first as u32;
        rasters.push((Slice::Int(&texture.words), first));
        first += texture.words.len();
    }
    let shader = include_str!("blocks.wgsl").replace("WORKGROUP", &WORKGROUP.to_string());
    let (results, _) = card.run(Pass {
        shader: format!("{BUFFERS}{HALF}{shader}").into(),
        given: &given,
        rasters: &rasters,
        own: &[],
        groups: texels.div_ceil(WORKGROUP),
        lanes: texels,
        results: &[Kind::Float; 4],
        // It never says that a number is not finite.
        together: 1,
        asks: false,
        stay: true,
    })?;
    match &results {
        Results::There(channels) => Ok(Rc::clone(&channels[0].result)),
        Results::Here(_) => unreachable!("they were to stay there"),
    }
}

/// Where the shader finds where these begin.
const COLUMNS: usize = 5;
const ROWS: usize = 6;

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
