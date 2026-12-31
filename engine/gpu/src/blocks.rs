//! What a shader has to know of a picture in blocks of four by four texels ([`fugator::blocks`]), as those of a film in HAP are.

use std::sync::LazyLock;

use fugator::blocks::{InBlocks, Kind};

use crate::unpacked::{Told, shader};
use crate::wgsl::Shader;

/// How many textures make a picture at most. No film has more.
const MOST_TEXTURES: usize = 2;

static SHADER: LazyLock<Shader> = LazyLock::new(|| shader(include_str!("blocks.wgsl"), false));

/// None where the CPU has to unpack it.
pub(crate) fn told(blocks: &InBlocks) -> Option<Told> {
    let textures = blocks.textures();
    if textures.len() > MOST_TEXTURES {
        return None;
    }
    let mut given = vec![blocks.size()[0].div_ceil(4), textures.len() as u32];
    given.extend(blocks.curve().iter().copied().map(f32::to_bits));
    given.extend((0..=255).map(InBlocks::share).map(f32::to_bits));
    let mut first = 0;
    for texture in textures {
        let kind = match texture.kind {
            Kind::Colours => 0,
            Kind::WithOpacity => 1,
            Kind::Differences => 2,
            Kind::Opacity => 3,
        };
        given.extend([kind, first]);
        first += texture.words.len() as u32;
    }
    Some(Told {
        shader: SHADER.clone(),
        given,
        curve: None,
    })
}
