//! What a shader has to know of a picture as a brightness for each texel and two differences of colour ([`fugator::planes`]), as
//! those of a film in H.264 are.

use std::sync::{Arc, LazyLock};

use fugator::planes::{Lie, Planes};

use crate::unpacked::{Told, shader};
use crate::wgsl::Shader;

static SHADER: LazyLock<Shader> = LazyLock::new(|| shader(include_str!("planes.wgsl"), true));

pub(crate) fn told(picture: &Planes) -> Told {
    let Lie {
        shares_rows,
        is_wide,
    } = picture.lie();
    let of = picture.of();
    let mut given = vec![picture.size()[0]];
    given.extend(picture.of_differences());
    given.extend([shares_rows, is_wide, of.matrix.is_some()].map(u32::from));
    let mut first = 0;
    for plane in picture.planes() {
        given.push(first);
        first += plane.len().div_ceil(4) as u32;
    }
    let numbers = [&of.brightness[..], &of.difference, &of.parts];
    let matrix = of.matrix.unwrap_or_default();
    let numbers = numbers.into_iter().chain(matrix.iter().map(|row| &row[..]));
    given.extend(numbers.flatten().copied().map(f32::to_bits));
    Told {
        shader: SHADER.clone(),
        given,
        curve: Some(Arc::clone(&of.curve)),
    }
}
