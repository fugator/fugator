//! A picture from a file: PNG, JPEG or WebP, upright (FILE-39), with its colours as the program computes with them
//! (FILE-38).

use std::fs::File;
use std::io::{BufRead, BufReader, Cursor, Read, Seek, SeekFrom};
use std::path::Path;

use fugator::medium::Picture;
use image::metadata::Orientation;
use image::{DynamicImage, ImageDecoder, ImageError, ImageFormat, ImageReader, Limits};

use crate::colours::{Colours, EIGHT, SIXTEEN};

/// So much of a JPEG holds everything that stands before its texels, in most files.
const HEAD: u64 = 1 << 18;
/// How many texels a picture has at most: more than any camera gives, and what a computer still has memory for.
const MOST: u64 = 1 << 27;
/// How many bytes are unpacked at most.
const MOST_BYTES: u64 = 1 << 30;

/// The numbers of a file as it has them.
enum Numbers {
    Eight(Vec<u8>),
    Sixteen(Vec<u16>),
}

/// A picture that is unpacked.
pub(crate) struct Still {
    /// Its width and its height as it lies in the file.
    lies: [u32; 2],
    turned: Orientation,
    /// How many numbers a texel has: one or three for its colours, and one more for its opacity.
    channels: usize,
    numbers: Numbers,
    colours: Colours,
}

/// How large the picture in a file is when it is upright. Of the file only its beginning is read, where that is enough.
pub(crate) fn size(path: &Path) -> Result<[u32; 2], String> {
    let mut file = File::open(path).map_err(|problem| problem.to_string())?;
    let mut head = Vec::new();
    let read = file.by_ref().take(HEAD).read_to_end(&mut head);
    read.map_err(|problem| problem.to_string())?;
    if image::guess_format(&head).ok() == Some(ImageFormat::Jpeg) {
        // Whoever reads a JPEG takes in all of it.
        if let Ok((_, size, _)) = opened(Cursor::new(&head)) {
            return Ok(size);
        }
    }
    let begin = file.seek(SeekFrom::Start(0));
    begin.map_err(|problem| problem.to_string())?;
    opened(BufReader::new(file)).map(|(_, size, _)| size)
}

/// Unpacks a file.
pub(crate) fn unpacked(bytes: &[u8]) -> Result<Still, String> {
    let (mut decoder, _, turned) = opened(Cursor::new(bytes))?;
    let (width, height) = decoder.dimensions();
    let profile = decoder.icc_profile().ok().flatten();
    // What unpacks a JPEG makes grey of what is missing.
    if image::guess_format(bytes).ok() == Some(ImageFormat::Jpeg) && !is_whole(bytes) {
        return Err("the file breaks off".to_string());
    }
    let (channels, numbers) = match DynamicImage::from_decoder(decoder).map_err(says)? {
        DynamicImage::ImageLuma8(of) => (1, Numbers::Eight(of.into_raw())),
        DynamicImage::ImageLumaA8(of) => (2, Numbers::Eight(of.into_raw())),
        DynamicImage::ImageRgb8(of) => (3, Numbers::Eight(of.into_raw())),
        DynamicImage::ImageRgba8(of) => (4, Numbers::Eight(of.into_raw())),
        DynamicImage::ImageLuma16(of) => (1, Numbers::Sixteen(of.into_raw())),
        DynamicImage::ImageLumaA16(of) => (2, Numbers::Sixteen(of.into_raw())),
        DynamicImage::ImageRgb16(of) => (3, Numbers::Sixteen(of.into_raw())),
        DynamicImage::ImageRgba16(of) => (4, Numbers::Sixteen(of.into_raw())),
        _ => return Err("its colours are of a kind that is not read".to_string()),
    };
    let count = match &numbers {
        Numbers::Eight(_) => EIGHT,
        Numbers::Sixteen(_) => SIXTEEN,
    };
    let of_colours = if channels < 3 { 1 } else { 3 };
    Ok(Still {
        lies: [width, height],
        turned,
        channels,
        numbers,
        colours: Colours::of(of_colours, count, profile.as_deref()),
    })
}

/// What reads a file, how large its picture is when it is upright, and how it is to be turned for that.
fn opened<'r>(
    file: impl BufRead + Seek + 'r,
) -> Result<(impl ImageDecoder + 'r, [u32; 2], Orientation), String> {
    let mut reader = ImageReader::new(file)
        .with_guessed_format()
        .map_err(|problem| problem.to_string())?;
    match reader.format() {
        Some(ImageFormat::Png | ImageFormat::Jpeg | ImageFormat::WebP) => {}
        _ => return Err("it is no PNG, no JPEG and no WebP".to_string()),
    }
    let mut limits = Limits::default();
    limits.max_alloc = Some(MOST_BYTES);
    reader.limits(limits);
    let mut decoder = reader.into_decoder().map_err(says)?;
    let turned = decoder.orientation().unwrap_or(Orientation::NoTransforms);
    let (width, height) = decoder.dimensions();
    if width == 0 || height == 0 {
        return Err("it holds no texel".to_string());
    }
    if u64::from(width) * u64::from(height) > MOST {
        return Err(format!("{width} x {height} texels are too many"));
    }
    let size = match lies_across(turned) {
        true => [height, width],
        false => [width, height],
    };
    Ok((decoder, size, turned))
}

fn says(problem: ImageError) -> String {
    problem.to_string()
}

/// Whether the rows of the upright picture are columns in the file.
fn lies_across(turned: Orientation) -> bool {
    matches!(
        turned,
        Orientation::Rotate90
            | Orientation::Rotate270
            | Orientation::Rotate90FlipH
            | Orientation::Rotate270FlipH
    )
}

/// Whether a JPEG goes on to its end (ITU-T T.81, B.1.1): a sequence of parts, each of which begins with a mark of two
/// bytes, and says how long it is where it has a content. Behind the begin of a scan stand its texels.
fn is_whole(bytes: &[u8]) -> bool {
    let mut at = 2;
    loop {
        // The next mark: 0xff, and then neither the filling 0xff nor 0, which stands behind a 0xff of the texels.
        let Some(here) = bytes.get(at..).and_then(|rest| {
            let is_a_mark = |two: &[u8]| two[0] == 0xff && !matches!(two[1], 0 | 0xff);
            rest.windows(2).position(is_a_mark)
        }) else {
            return false;
        };
        at += here + 2;
        match bytes[at - 1] {
            0xd9 => return true,
            // The marks in the texels, and those without a content.
            0xd0..=0xd8 | 0x01 => {}
            _ => match bytes.get(at..at + 2) {
                Some(&[high, low]) => at += usize::from(u16::from_be_bytes([high, low])),
                _ => return false,
            },
        }
    }
}

impl Picture for Still {
    fn size(&self) -> [u32; 2] {
        let [width, height] = self.lies;
        match lies_across(self.turned) {
            true => [height, width],
            false => [width, height],
        }
    }

    fn row(&self, y: u32, texels: &mut [[f32; 4]]) {
        let [width, height] = self.lies.map(|side| side as usize);
        let y = y as usize;
        // Where in the file the first texel of the row lies, its row and its column, and how it goes on from there.
        let (row, column, step) = match self.turned {
            Orientation::NoTransforms => (y, 0, 1),
            Orientation::FlipHorizontal => (y, width - 1, -1),
            Orientation::Rotate180 => (height - 1 - y, width - 1, -1),
            Orientation::FlipVertical => (height - 1 - y, 0, 1),
            Orientation::Rotate90FlipH => (0, y, width as isize),
            Orientation::Rotate90 => (height - 1, y, -(width as isize)),
            Orientation::Rotate270FlipH => (height - 1, width - 1 - y, -(width as isize)),
            Orientation::Rotate270 => (0, width - 1 - y, width as isize),
        };
        let first = row * width + column;
        let count = match &self.numbers {
            Numbers::Eight(numbers) => {
                gather(numbers, self.channels, first, step, texels);
                EIGHT
            }
            Numbers::Sixteen(numbers) => {
                gather(numbers, self.channels, first, step, texels);
                SIXTEEN
            }
        };
        self.colours.linear(texels, count);
        if matches!(self.channels, 2 | 4) {
            let largest = (count - 1) as f32;
            for texel in texels {
                let opacity = texel[3] / largest;
                *texel = [texel[0], texel[1], texel[2], 1.0].map(|x| x * opacity);
            }
        } else {
            texels.iter_mut().for_each(|texel| texel[3] = 1.0);
        }
    }
}

/// The numbers of texels in the file, from the first one on in steps; a grey counts for all three colours.
fn gather<T: Copy + Into<f32>>(
    numbers: &[T],
    channels: usize,
    first: usize,
    step: isize,
    texels: &mut [[f32; 4]],
) {
    let mut at = first;
    for texel in texels {
        let of = &numbers[at * channels..][..channels];
        let last = of[channels - 1].into();
        *texel = match channels < 3 {
            true => [of[0].into(), of[0].into(), of[0].into(), last],
            false => [of[0].into(), of[1].into(), of[2].into(), last],
        };
        at = at.wrapping_add_signed(step);
    }
}

#[cfg(test)]
mod tests {
    use fugator::medium::{Fit, Onto, Placed};
    use image::codecs::jpeg::JpegEncoder;
    use image::codecs::png::PngEncoder;
    use image::{ExtendedColorType, ImageEncoder};

    use super::*;
    use crate::colours::srgb;

    /// Six greys in two rows of three.
    const GREYS: [u8; 6] = [10, 20, 30, 40, 50, 60];

    fn png(texels: &[u8], [width, height]: [u32; 2], kind: ExtendedColorType) -> Vec<u8> {
        let mut file = Vec::new();
        let png = PngEncoder::new(&mut file);
        png.write_image(texels, width, height, kind).unwrap();
        file
    }

    fn rows(still: &Still) -> Vec<Vec<[f32; 4]>> {
        let [width, height] = still.size();
        let row = |y| {
            let mut texels = vec![[0.0; 4]; width as usize];
            still.row(y, &mut texels);
            texels
        };
        (0..height).map(row).collect()
    }

    /// The greys of a picture as numbers of its file, whose curve is that of sRGB.
    fn greys(still: &Still) -> Vec<Vec<usize>> {
        let curve = srgb(EIGHT);
        let number = |texel: &[f32; 4]| curve.iter().position(|x| *x == texel[1]).unwrap();
        let rows = rows(still);
        rows.iter()
            .map(|row| row.iter().map(number).collect())
            .collect()
    }

    #[test]
    fn a_picture_stands_upright() {
        // What EXIF says of a picture (TIFF, tag 274): on which side its first row lies, and on which its first column.
        let upright: [&[&[usize]]; 8] = [
            &[&[10, 20, 30], &[40, 50, 60]],
            &[&[30, 20, 10], &[60, 50, 40]],
            &[&[60, 50, 40], &[30, 20, 10]],
            &[&[40, 50, 60], &[10, 20, 30]],
            &[&[10, 40], &[20, 50], &[30, 60]],
            &[&[40, 10], &[50, 20], &[60, 30]],
            &[&[60, 30], &[50, 20], &[40, 10]],
            &[&[30, 60], &[20, 50], &[10, 40]],
        ];
        let file = png(&GREYS, [3, 2], ExtendedColorType::L8);
        for (turned, upright) in (1..).zip(upright) {
            let mut still = unpacked(&file).unwrap();
            still.turned = Orientation::from_exif(turned).unwrap();
            assert_eq!(greys(&still), upright, "{turned}");
            let size = [upright[0].len() as u32, upright.len() as u32];
            assert_eq!(still.size(), size);
        }
    }

    #[test]
    fn a_jpeg_says_how_it_is_turned() {
        let mut file = Vec::new();
        let mut jpeg = JpegEncoder::new_with_quality(&mut file, 100);
        // An EXIF with one entry: tag 274, one number of 16 bits, which is 6.
        let mut exif = b"MM\0\x2a\0\0\0\x08\0\x01".to_vec();
        exif.extend(b"\x01\x12\0\x03\0\0\0\x01\0\x06\0\0\0\0\0\0");
        jpeg.set_exif_metadata(exif).unwrap();
        // The left half is dark.
        let texels: Vec<u8> = (0..32 * 16)
            .map(|k| if k % 32 < 16 { 0 } else { 255 })
            .collect();
        jpeg.write_image(&texels, 32, 16, ExtendedColorType::L8)
            .unwrap();
        let still = unpacked(&file).unwrap();
        assert_eq!(still.size(), [16, 32]);
        let rows = rows(&still);
        assert!(rows[0].iter().all(|texel| texel[1] < 0.01));
        assert!(rows[31].iter().all(|texel| texel[1] > 0.99));
        // Where a file breaks off, there is no grey in its place.
        assert!(unpacked(&file[..file.len() - 2]).is_err());
        assert!(unpacked(&file[..file.len() / 2]).is_err());
    }

    #[test]
    fn the_opacity_counts_in_every_colour() {
        let file = png(
            &[255, 188, 0, 51, 255, 255, 255, 0],
            [2, 1],
            ExtendedColorType::Rgba8,
        );
        let rows = rows(&unpacked(&file).unwrap());
        let green = srgb(EIGHT)[188] * 0.2;
        assert_eq!(rows, [[[0.2, green, 0.0, 0.2], [0.0; 4]]]);
    }

    #[test]
    fn sixteen_bits_are_finer_than_eight() {
        let numbers: Vec<u8> = [32896u16, 32897]
            .iter()
            .flat_map(|x| x.to_be_bytes())
            .collect();
        let native: Vec<u8> = numbers.chunks(2).flat_map(|x| [x[1], x[0]]).collect();
        let is_little = cfg!(target_endian = "little");
        let file = png(
            if is_little { &native } else { &numbers },
            [2, 1],
            ExtendedColorType::L16,
        );
        let rows = rows(&unpacked(&file).unwrap());
        let [a, b] = [rows[0][0][1], rows[0][1][1]];
        assert!((a - srgb(EIGHT)[128]).abs() < 1e-6 && a < b, "{a} {b}");
    }

    #[test]
    fn a_picture_lies_on_a_raster() {
        let file = png(&GREYS, [3, 2], ExtendedColorType::L8);
        let still = unpacked(&file).unwrap();
        // As large as it is, it lies there as it is, whatever number of threads lays it.
        let onto = Onto {
            size: [3, 2],
            fit: Fit::Contain,
        };
        for threads in 1..4 {
            let placed = Placed::of(&still, onto, threads).packed().placed();
            for (y, row) in rows(&still).iter().enumerate() {
                for (x, texel) in row.iter().enumerate() {
                    let there = placed.texel(x as u32, y as u32);
                    let is_near = |(a, b): (&f32, &f32)| (a - b).abs() < 1e-4;
                    assert!(there.iter().zip(texel).all(is_near), "{there:?} {texel:?}");
                }
            }
        }
    }
}
