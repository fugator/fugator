//! What a `Font` names (`96-lettering`): a file in the formats TrueType or OpenType.

use std::io::Read;

use fugator::media::{Opened, Opening};
use fugator::medium::Medium;

/// How such a file begins: with outlines as TrueType has them, the same as Apple writes it, or with those of PostScript.
const BEGINS: [&[u8; 4]; 3] = [&[0, 1, 0, 0], b"true", b"OTTO"];

/// Whether there is a font. The engine sets no text with it yet, and so reads nothing else of it.
pub(crate) fn font(of: &Opening<'_>) -> Result<Opened, String> {
    let file = of.lies.opens(None).map_err(|problem| problem.to_string())?;
    match is_a_font(file) {
        true => Ok(Opened {
            medium: Medium::font(),
            unreadable: Vec::new(),
        }),
        false => Err("this is no font in the format TrueType or OpenType".to_string()),
    }
}

fn is_a_font(mut file: impl Read) -> bool {
    let mut begin = [0; 4];
    file.read_exact(&mut begin).is_ok() && BEGINS.contains(&&begin)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_font_is_known_by_how_it_begins() {
        for begin in BEGINS {
            let file = [&begin[..], b" and more"].concat();
            assert!(is_a_font(&file[..]));
            // One that breaks off there is none.
            assert!(!is_a_font(&file[..3]));
        }
        assert!(!is_a_font(&b"wOFF and more"[..]));
        assert!(!is_a_font(&b""[..]));
    }
}
