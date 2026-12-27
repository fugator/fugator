//! The cameras of this computer. One thread takes what a camera delivers, and another one lays the newest of it on the
//! raster of the program, so that no picture waits for one before it.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use fugator::media::{Camera, Sight};
use fugator::medium::{Fit, Onto, Picture, Placed};
use nokhwa::utils::{
    ApiBackend, CameraFormat, CameraIndex, CameraInfo, FrameFormat, RequestedFormat,
    RequestedFormatType,
};
use nokhwa::{Camera as Device, NokhwaError};
use rust_h264::decoder::{ChromaFormat, Frame};

use crate::colours::Coded;
use crate::h264::Planes;
use crate::held::{Held, Problem};
use crate::{guarded, locked, still, threads};

/// The ways in which a camera may deliver its pictures that are read, the one with the best pictures first.
const READ: [FrameFormat; 3] = [FrameFormat::YUYV, FrameFormat::NV12, FrameFormat::MJPEG];
/// How many pictures come in a second where the program does not say it.
const RATE: u32 = 30;
/// How long a camera may deliver nothing until it counts as gone. Some take a while for their first picture.
const SILENT: Duration = Duration::from_secs(5);
/// How long the next camera waits for the first picture of the one before.
const BEGINS: Duration = Duration::from_secs(2);
/// How long one waits for a person who is asked whether the program may see. It is asked again a second later.
const ASKS: Duration = Duration::from_secs(2);
/// What a camera for a computer says of its colours where it says nothing: the primaries of BT.709, and the differences of
/// BT.601 (USB Device Class Definition for Video Devices 1.5, section 3.9.2.6).
const COLOURS: Coded = Coded {
    primaries: 1,
    transfer: 1,
    matrix: 6,
    is_full: false,
};

const NONE: &str = "this computer has no camera";

/// What a program wants of a camera.
#[derive(Clone, Copy, Debug)]
struct Wish {
    size: [u32; 2],
    rate: u32,
}

/// What a camera has delivered.
struct Packed {
    format: FrameFormat,
    size: [u32; 2],
    bytes: Vec<u8>,
}

/// What the thread that unpacks has last.
struct Last {
    /// None once the program has taken it.
    picture: Option<Arc<Placed>>,
    /// When a picture came that could be read.
    came: Instant,
    /// Why the last one could not be.
    broken: Option<String>,
}

/// A camera that is open.
struct Seeing {
    says: String,
    last: Arc<Mutex<Last>>,
    problem: Problem,
    /// The thread that has the camera ends when this is true.
    ends: Arc<AtomicBool>,
    held: Held,
}

/// Whoever opens a camera on Linux has this until its first picture has come. Two that open the same one there have it from
/// nokhwa 0.10.11 in common, and until it delivers, the second one would take from the first the memory for its pictures.
static OPENS: Mutex<()> = Mutex::new(());

/// Opens the camera that the program means.
pub(crate) fn looks(of: &Sight<'_>) -> Result<Box<dyn Camera>, String> {
    let named = of.device.map(str::to_string);
    let rate = of.rate.map_or(RATE, |rate| rate.round().max(1.0) as u32);
    let (size, wish) = (
        of.size,
        Wish {
            size: of.size,
            rate,
        },
    );
    let (problem, ends) = (Problem::default(), Arc::new(AtomicBool::new(false)));
    let (gives, given) = channel();
    let (begins, begun) = channel();
    let is_over = Arc::clone(&ends);
    let goes_on = move |mut device: Device| {
        let mut begins = Some(begins);
        while !is_over.load(Ordering::Relaxed) {
            let packed = taken(&mut device);
            // Whoever waits for the first one hears that this is gone.
            drop(begins.take());
            let _ = gives.send(packed?);
        }
        Ok(())
    };
    let alone = cfg!(target_os = "linux").then(|| locked(&OPENS));
    let opens = move || opened(named.as_deref(), wish);
    let (held, says) = Held::opens(opens, goes_on, &problem)?;
    if alone.is_some() {
        let _: Result<(), _> = begun.recv_timeout(BEGINS);
    }
    drop(alone);
    let last = Arc::new(Mutex::new(Last {
        picture: None,
        came: Instant::now(),
        broken: None,
    }));
    let unpacks = Arc::clone(&last);
    std::thread::spawn(move || unpacked(&given, size, &unpacks));
    Ok(Box::new(Seeing {
        says,
        last,
        problem,
        ends,
        held,
    }))
}

impl Camera for Seeing {
    fn says(&self) -> String {
        self.says.clone()
    }

    fn sees(&mut self) -> Option<Arc<Placed>> {
        locked(&self.last).picture.take()
    }

    fn problem(&mut self) -> Option<String> {
        let problem = locked(&self.problem).take();
        problem.or_else(|| {
            let last = locked(&self.last);
            let is_silent = last.came.elapsed() > SILENT;
            let broken = last.broken.as_deref();
            is_silent.then(|| broken.unwrap_or("it delivers no picture").to_string())
        })
    }
}

impl Drop for Seeing {
    fn drop(&mut self) {
        self.ends.store(true, Ordering::Relaxed);
        self.held.waits();
    }
}

/// Lays the newest picture on the raster until none comes any more. One that is broken is left out, as many a camera begins
/// with one.
fn unpacked(given: &Receiver<Packed>, size: [u32; 2], last: &Mutex<Last>) {
    while let Ok(packed) = given.recv() {
        let newest = given.try_iter().last().unwrap_or(packed);
        let picture = guarded(|| newest.placed(size));
        let mut last = locked(last);
        match picture {
            Ok(picture) => {
                *last = Last {
                    picture: Some(Arc::new(picture)),
                    came: Instant::now(),
                    broken: None,
                }
            }
            Err(problem) => last.broken = Some(problem),
        }
    }
}

fn says(problem: NokhwaError) -> String {
    problem.to_string()
}

/// Opens the first camera of this name that can be opened, or the first of all.
fn opened(named: Option<&str>, wish: Wish) -> Result<(Device, String), String> {
    is_allowed()?;
    let there = nokhwa::query(ApiBackend::Auto).map_err(says)?;
    let mut problem = None;
    for camera in meant(there, named)? {
        match opens(&camera, wish) {
            Ok(opened) => return Ok(opened),
            // On Linux a camera has a second entry, which gives no pictures.
            Err(why) => problem = problem.or(Some(why)),
        }
    }
    Err(problem.unwrap_or_else(|| NONE.to_string()))
}

/// Whether the program may see: on macOS the system asks a person that.
fn is_allowed() -> Result<(), String> {
    if nokhwa::nokhwa_check() {
        return Ok(());
    }
    let (answers, answer) = channel();
    nokhwa::nokhwa_initialize(move |is_allowed| _ = answers.send(is_allowed));
    match answer.recv_timeout(ASKS) {
        Ok(true) => Ok(()),
        Ok(false) => Err("the computer does not let this program use a camera".to_string()),
        Err(_) => Err("nobody has allowed yet that this program uses a camera".to_string()),
    }
}

/// Those that a program means, by this name or all of them, in the order of the system; the error says that there is none.
fn meant(mut there: Vec<CameraInfo>, named: Option<&str>) -> Result<Vec<CameraInfo>, String> {
    there.sort_by_key(|camera| match camera.index() {
        CameraIndex::Index(k) => *k,
        CameraIndex::String(_) => u32::MAX,
    });
    let mut names: Vec<String> = there
        .iter()
        .map(|camera| format!("{:?}", camera.human_name()))
        .collect();
    names.dedup();
    there.retain(|camera| named.is_none_or(|name| camera.human_name() == name));
    match (there.is_empty(), names.is_empty()) {
        (false, _) => Ok(there),
        (true, true) => Err(NONE.to_string()),
        (true, false) => Err(format!(
            "there is none of this name, but {}",
            names.join(", ")
        )),
    }
}

fn opens(camera: &CameraInfo, wish: Wish) -> Result<(Device, String), String> {
    let any = RequestedFormat::with_formats(RequestedFormatType::None, &READ);
    let mut device = Device::new(camera.index().clone(), any).map_err(says)?;
    let mut offers = offers(&mut device);
    offers.sort_by_key(|offer| misses(*offer, wish));
    // Where it takes none of them, it stays as it is.
    let _ = offers.into_iter().find(|offer| {
        let exact = RequestedFormatType::Exact(*offer);
        let format = [offer.format()];
        let asked = RequestedFormat::with_formats(exact, &format);
        device.set_camera_requset(asked).is_ok()
    });
    device.open_stream().map_err(says)?;
    let is = device.camera_format();
    let says = format!(
        "{}, {} x {}, {} pictures in a second",
        camera.human_name(),
        is.width(),
        is.height(),
        is.frame_rate()
    );
    Ok((device, says))
}

/// In which ways a camera can deliver that are read.
fn offers(device: &mut Device) -> Vec<CameraFormat> {
    let mut offers = Vec::new();
    for format in READ {
        // On macOS the system makes the first of them of whatever a camera delivers, and nokhwa 0.10.11 answers there with
        // what the camera has in the other ways than the one that it is asked for.
        let asked = match (cfg!(target_os = "macos"), format) {
            (false, format) => format,
            (true, FrameFormat::YUYV) => FrameFormat::MJPEG,
            (true, _) => continue,
        };
        let Ok(offered) = device.compatible_list_by_resolution(asked) else {
            continue;
        };
        for (size, rates) in offered {
            let of = |rate| CameraFormat::new(size, format, rate);
            offers.extend(rates.into_iter().map(of));
        }
    }
    offers
}

/// How far this is from what the program wants, the first being worth most: how much a picture would be enlarged, in
/// thousandths; how many pictures of a second are missing; how many texels there are, and how many pictures are too many;
/// and in which way it comes.
fn misses(offer: CameraFormat, wish: Wish) -> (u64, u32, u64, u32, usize) {
    let size = [offer.width(), offer.height()].map(|side| u64::from(side.max(1)));
    let enlarged = wish.size.iter().zip(size);
    let enlarged = enlarged.map(|(&to, from)| (u64::from(to) * 1000).div_ceil(from));
    let rate = offer.frame_rate();
    (
        enlarged.max().unwrap_or(0).max(1000),
        wish.rate.saturating_sub(rate),
        size[0] * size[1],
        rate.saturating_sub(wish.rate),
        READ.iter()
            .position(|format| *format == offer.format())
            .unwrap_or(READ.len()),
    )
}

/// The next picture that a camera delivers.
fn taken(device: &mut Device) -> Result<Packed, String> {
    let of = device.frame().map_err(says)?;
    let size = of.resolution();
    Ok(Packed {
        format: of.source_frame_format(),
        size: [size.width(), size.height()],
        bytes: of.buffer().to_vec(),
    })
}

impl Packed {
    /// It fills a raster of this size, and what stands over is cut off (DEVICE-36).
    fn placed(&self, size: [u32; 2]) -> Result<Placed, String> {
        let onto = Onto {
            size,
            fit: Fit::Cover,
        };
        let placed = |picture: &dyn Picture| Placed::of(picture, onto, threads());
        Ok(match self.format {
            FrameFormat::MJPEG => placed(&still::unpacked(&with_tables(&self.bytes))?),
            _ => placed(&Planes::of(self.planes()?, COLOURS)?),
        })
    }

    /// The brightness and the two differences of its colours, each in a plane of its own.
    fn planes(&self) -> Result<Frame, String> {
        let [width, height] = self.size.map(|side| side as usize);
        let halves = width.div_ceil(2);
        // How many bytes a row has, and how many rows there are of the brightness and the differences.
        let (least, rows, chroma_format) = match self.format {
            FrameFormat::YUYV => (4 * halves, height, ChromaFormat::Yuv422),
            FrameFormat::NV12 => (
                2 * halves,
                height + height.div_ceil(2),
                ChromaFormat::Yuv420,
            ),
            _ => return Err("its pictures come in a way that is not read".to_string()),
        };
        // Some rows are longer than their texels, all of them alike. Bytes that do not come out even stand behind the last
        // one: some cameras round up the memory for a picture.
        let length = match self.bytes.len().checked_rem(rows) {
            Some(0) => self.bytes.len() / rows,
            _ => least,
        };
        if width == 0 || height == 0 || length < least || self.bytes.len() < least * rows {
            return Err("a picture breaks off".to_string());
        }
        let mut rows = self.bytes.chunks_exact(length).take(rows);
        let (mut y, mut u, mut v) = (Vec::new(), Vec::new(), Vec::new());
        for row in rows.by_ref().take(height) {
            match self.format {
                FrameFormat::YUYV => {
                    y.extend(row.iter().step_by(2).take(width));
                    u.extend(row.iter().skip(1).step_by(4).take(halves));
                    v.extend(row.iter().skip(3).step_by(4).take(halves));
                }
                _ => y.extend(&row[..width]),
            }
        }
        // Where it has them in a plane of their own.
        for row in rows {
            u.extend(row.iter().step_by(2).take(halves));
            v.extend(row.iter().skip(1).step_by(2).take(halves));
        }
        Ok(Frame {
            width: self.size[0],
            height: self.size[1],
            y,
            u,
            v,
            pic_order_cnt: 0,
            chroma_format,
            bit_depth: 8,
        })
    }
}

/// A picture of a camera as a file has it. Many a camera leaves out the tables that every one of its pictures would have; with
/// this mark, which stands in films of such pictures, what unpacks it takes those of ITU-T T.81, annex K.
fn with_tables(bytes: &[u8]) -> Vec<u8> {
    const MARK: [u8; 18] = *b"\xff\xe0\x00\x10AVI1\0\0\0\0\0\0\0\0\0\0";
    let mut at = 2;
    let has_tables = loop {
        match bytes.get(at..at + 4) {
            Some(&[0xff, 0xc4, ..]) => break true,
            // Behind this stand its texels.
            Some(&[0xff, 0xda, ..]) | None => break false,
            Some(&[0xff, _, high, low]) => at += 2 + usize::from(u16::from_be_bytes([high, low])),
            Some(_) => break true,
        }
    };
    match has_tables || bytes.len() < 2 {
        true => bytes.to_vec(),
        false => [&bytes[..2], &MARK, &bytes[2..]].concat(),
    }
}

#[cfg(test)]
mod tests {
    use image::codecs::jpeg::JpegEncoder;
    use image::{ExtendedColorType, ImageEncoder};
    use nokhwa::utils::Resolution;

    use super::*;

    /// Red in the numbers of BT.601, with the room that a film leaves at both ends: its brightness and two differences.
    const RED: [u8; 3] = [81, 90, 240];
    const BLACK: [u8; 3] = [16, 128, 128];

    fn is_near(texel: [f32; 4], to: [f32; 3]) -> bool {
        texel[3] == 1.0 && texel.iter().zip(to).all(|(a, b)| (a - b).abs() < 0.02)
    }

    /// The left half of this many rows is red and the right one black, four texels wide; behind each row lie so many bytes
    /// that belong to none.
    fn halves(format: FrameFormat, height: usize, behind: usize) -> Packed {
        let mut bytes = Vec::new();
        let mut row = |texels: Vec<u8>| {
            bytes.extend(texels);
            bytes.extend(std::iter::repeat_n(77, behind));
        };
        let of = [RED, BLACK];
        match format {
            FrameFormat::YUYV => (0..height).for_each(|_| {
                row(of.iter().flat_map(|[y, u, v]| [*y, *u, *y, *v]).collect());
            }),
            _ => {
                (0..height).for_each(|_| row(of.iter().flat_map(|of| [of[0]; 2]).collect()));
                let both = || of.iter().flat_map(|of| [of[1], of[2]]).collect();
                (0..height.div_ceil(2)).for_each(|_| row(both()));
            }
        }
        Packed {
            format,
            size: [4, height as u32],
            bytes,
        }
    }

    /// Each way in which a camera delivers gives the colours, also where its rows are longer than the picture is wide.
    #[test]
    fn what_a_camera_delivers_has_its_colours() {
        for format in [FrameFormat::YUYV, FrameFormat::NV12] {
            for (height, behind) in [(2, 0), (2, 4), (4, 0), (4, 60)] {
                let placed = halves(format, height, behind);
                let placed = placed.placed([4, height as u32]).unwrap();
                for y in 0..height as u32 {
                    let is_red = is_near(placed.texel(0, y), [1.0, 0.0, 0.0]);
                    let is_black = is_near(placed.texel(3, y), [0.0; 3]);
                    assert!(is_red && is_black, "{format:?} {height} {behind}");
                }
            }
        }
    }

    /// The memory for a picture is rounded up to whole pages by some, and what stands behind the last row is no part of it.
    #[test]
    fn what_stands_behind_a_picture_is_left_out() {
        for format in [FrameFormat::YUYV, FrameFormat::NV12] {
            for height in [2, 6] {
                let is = halves(format, height, 0);
                let size = is.size;
                let whole = is.placed(size).unwrap();
                for more in 1..50 {
                    let mut packed = halves(format, height, 0);
                    let rows = match format {
                        FrameFormat::YUYV => height,
                        _ => height + height.div_ceil(2),
                    };
                    // As many bytes more for each row are longer rows.
                    if more % rows != 0 {
                        packed.bytes.extend(std::iter::repeat_n(77, more));
                        let placed = packed.placed(size).unwrap();
                        assert!(placed == whole, "{format:?} {height} {more}");
                    }
                }
            }
        }
    }

    /// DEVICE-36: a picture of another shape fills the raster, and what stands over is cut off at both sides alike.
    #[test]
    fn a_picture_of_another_shape_fills_the_raster() {
        let placed = halves(FrameFormat::YUYV, 2, 0).placed([2, 2]).unwrap();
        assert_eq!(placed.size(), [2, 2]);
        assert!(is_near(placed.texel(1, 1), [0.0; 3]));
        // Between the two halves a camera has one mixed colour, so only that this one is not black counts.
        assert!(placed.texel(0, 0)[0] > 0.1);
    }

    #[test]
    fn a_picture_that_breaks_off_is_none() {
        for format in [FrameFormat::YUYV, FrameFormat::NV12, FrameFormat::MJPEG] {
            for length in 0..8 {
                let mut packed = halves(format, 2, 0);
                packed.bytes.truncate(length);
                assert!(packed.placed([4, 2]).is_err(), "{format:?} {length}");
            }
        }
        let mut none = halves(FrameFormat::YUYV, 2, 0);
        none.size = [0, 0];
        assert!(none.placed([4, 2]).is_err());
    }

    /// Many a camera sends a JPEG without the tables with which it was packed, as they are always the same.
    #[test]
    fn a_jpeg_without_its_tables_is_read() {
        let texels: Vec<u8> = (0..16 * 16).flat_map(|k| [k as u8, 40, 200]).collect();
        let mut whole = Vec::new();
        let packs = JpegEncoder::new_with_quality(&mut whole, 95);
        packs
            .write_image(&texels, 16, 16, ExtendedColorType::Rgb8)
            .unwrap();
        let mut without = whole[..2].to_vec();
        let mut at = 2;
        while whole[at + 1] != 0xda {
            let length = 2 + usize::from(u16::from_be_bytes([whole[at + 2], whole[at + 3]]));
            if whole[at + 1] != 0xc4 {
                without.extend(&whole[at..at + length]);
            }
            at += length;
        }
        without.extend(&whole[at..]);
        assert!(without.len() + 400 < whole.len());
        let placed = |bytes: Vec<u8>| {
            let packed = Packed {
                format: FrameFormat::MJPEG,
                size: [16, 16],
                bytes,
            };
            packed.placed([16, 16]).unwrap()
        };
        assert!(placed(whole) == placed(without));
    }

    /// The way that is taken has pictures that are large enough, then as many in a second as the program wants, and then the
    /// better ones.
    #[test]
    fn the_nearest_way_is_taken() {
        let of = |width, height, format, rate| {
            CameraFormat::new(Resolution::new(width, height), format, rate)
        };
        use FrameFormat::{MJPEG, YUYV};
        let offers = [
            of(640, 480, YUYV, 30),
            of(1280, 720, YUYV, 10),
            of(1920, 1080, YUYV, 5),
            of(1920, 1080, MJPEG, 60),
            of(1920, 1080, MJPEG, 30),
            of(3840, 2160, MJPEG, 30),
        ];
        let nearest = |size: [u32; 2], rate| {
            let wish = Wish { size, rate };
            *offers
                .iter()
                .min_by_key(|offer| misses(**offer, wish))
                .unwrap()
        };
        assert_eq!(nearest([1920, 1080], 30), offers[4]);
        assert_eq!(nearest([1920, 1080], 60), offers[3]);
        assert_eq!(nearest([1000, 700], 30), offers[4]);
        assert_eq!(nearest([1000, 700], 10), offers[1]);
        assert_eq!(nearest([320, 240], 30), offers[0]);
        assert_eq!(nearest([1920, 1200], 30), offers[5]);
        assert_eq!(nearest([7680, 4320], 30), offers[5]);
    }

    #[test]
    fn a_camera_is_found_by_its_name() {
        let there = || {
            let names = [("B", 2), ("A", 0), ("A", 1)];
            let info = |(name, k)| CameraInfo::new(name, "", "", CameraIndex::Index(k));
            names.map(info).to_vec()
        };
        let found = |named| {
            let found = meant(there(), named);
            found.map(|all| all.iter().map(|of| of.index().clone()).collect::<Vec<_>>())
        };
        let index = |all: &[u32]| Ok(all.iter().map(|k| CameraIndex::Index(*k)).collect());
        assert_eq!(found(None), index(&[0, 1, 2]));
        assert_eq!(found(Some("A")), index(&[0, 1]));
        let problem = found(Some("C")).unwrap_err();
        assert!(problem.ends_with("\"A\", \"B\""), "{problem}");
        assert_eq!(meant(Vec::new(), Some("A")).unwrap_err(), NONE);
    }
}
