//! The cameras of this computer. One thread takes what a camera delivers, and another one lays the newest of it on the
//! raster of the program, so that no picture waits for one before it.

use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use fugator::media::{Camera, Sight};
use fugator::medium::{Fit, Onto, Placed};
use fugator::named::Named;
use fugator::readers::Readers;
use nokhwa::utils::{
    ApiBackend, CameraFormat, CameraIndex, CameraInfo, FrameFormat, RequestedFormat,
    RequestedFormatType,
};
use nokhwa::{Camera as Device, NokhwaError};
use rust_h264::decoder::{ChromaFormat, Frame};

use crate::colours::Coded;
use crate::h264::in_planes;
use crate::held::{Held, Problem};
use crate::{first, guarded, locked, still, threads};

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

impl Last {
    fn new() -> Last {
        Last {
            picture: None,
            came: Instant::now(),
            broken: None,
        }
    }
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
    let named = of.device.cloned();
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
    let opens = move || opened(named.as_ref(), wish);
    let (held, says) = Held::opens(opens, goes_on, &problem)?;
    if alone.is_some() {
        let _: Result<(), _> = begun.recv_timeout(BEGINS);
    }
    drop(alone);
    let last = Arc::new(Mutex::new(Last::new()));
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
/// with one. Its texels are made here where someone reads them, so that no tick has to, and else a device makes them.
fn unpacked(given: &Receiver<Packed>, size: [u32; 2], last: &Mutex<Last>) {
    let readers = Arc::<Readers>::default();
    while let Ok(packed) = given.recv() {
        let newest = given.try_iter().last().unwrap_or(packed);
        let picture = guarded(|| {
            let placed = newest.placed(size)?.among(&readers);
            if readers.are_here() {
                placed.unpacks();
            }
            Ok(placed)
        });
        let mut last = locked(last);
        match picture {
            Ok(picture) => {
                last.picture = Some(Arc::new(picture));
                (last.came, last.broken) = (Instant::now(), None);
            }
            Err(problem) => last.broken = Some(problem),
        }
    }
}

fn says(problem: NokhwaError) -> String {
    problem.to_string()
}

/// Opens the first camera that the program means and that can be opened.
fn opened(named: Option<&Named>, wish: Wish) -> Result<(Device, String), String> {
    is_allowed()?;
    let mut there = nokhwa::query(ApiBackend::Auto).map_err(says)?;
    if cfg!(target_os = "linux") {
        there.retain(|camera| match camera.index() {
            CameraIndex::Index(k) => gives_pictures(&format!("video{k}"), CLASS, KNOWN),
            CameraIndex::String(_) => true,
        });
    }
    first(&meant(there, named)?, |camera| opens(camera, wish))
}

/// Where Linux lists its devices for video, and where `udev` writes down what it knows of each.
const CLASS: &str = "/sys/class/video4linux";
const KNOWN: &str = "/run/udev/data";

/// Whether this device for video may give pictures: on Linux a camera has a second one that only says when it took them, and
/// what packs or turns pictures is one, too. `udev` says of these that they can do nothing, `:`, and of one that gives or
/// takes pictures `:capture:` or `:video_output:`; a camera that a program makes can be of both kinds. Where nobody says it,
/// it counts.
fn gives_pictures(name: &str, class: &str, known: &str) -> bool {
    let number = std::fs::read_to_string(Path::new(class).join(name).join("dev"));
    let says = number.and_then(|number| {
        std::fs::read_to_string(Path::new(known).join(format!("c{}", number.trim())))
    });
    let says = says.unwrap_or_default();
    let does = says
        .lines()
        .find_map(|line| line.strip_prefix("E:ID_V4L_CAPABILITIES="));
    does.is_none_or(|does| does.split(':').any(|of| !of.is_empty()))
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

/// Those that a program means, or all of them, in the order of the system; the error says that there is none.
fn meant(mut there: Vec<CameraInfo>, named: Option<&Named>) -> Result<Vec<CameraInfo>, String> {
    there.sort_by_key(|camera| match camera.index() {
        CameraIndex::Index(k) => *k,
        CameraIndex::String(_) => u32::MAX,
    });
    let names: Vec<String> = there.iter().map(CameraInfo::human_name).collect();
    match (names.is_empty(), named) {
        (true, _) => Err(NONE.to_string()),
        (false, None) => Ok(there),
        (false, Some(named)) => match named.among(&names) {
            meant if meant.is_empty() => Err(named.is_none_of(names)),
            meant => Ok(meant.into_iter().map(|k| there[k].clone()).collect()),
        },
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
        Ok(match self.format {
            FrameFormat::MJPEG => Placed::of(
                &still::unpacked(&with_tables(&self.bytes))?,
                onto,
                threads(),
            ),
            _ => {
                let planes = in_planes(self.planes()?, COLOURS)?;
                // Many can wait until each island has read them, and each counts as much as its texels take there.
                let texels: usize = size.iter().map(|&side| side as usize).product();
                match planes.bytes() <= 8 * texels {
                    true => Placed::as_it_came(planes, onto, threads()),
                    false => Placed::of(&planes, onto, threads()),
                }
            }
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

    /// PLUG-04: on Linux the second device that a camera has there is no camera.
    #[test]
    fn a_number_counts_what_gives_pictures() {
        let folder = std::env::temp_dir().join(format!("fugator-{}-cameras", std::process::id()));
        let [class, known] = ["class", "known"].map(|of| folder.join(of));
        std::fs::create_dir_all(&known).unwrap();
        let there = [
            ("video0", Some(":capture:")),
            ("video1", Some(":")),
            ("video2", Some(":video_output:")),
            ("video3", None),
        ];
        for (k, (name, does)) in there.into_iter().enumerate() {
            std::fs::create_dir_all(class.join(name)).unwrap();
            std::fs::write(class.join(name).join("dev"), format!("81:{k}\n")).unwrap();
            if let Some(does) = does {
                let says =
                    format!("I:12\nE:ID_V4L_VERSION=2\nE:ID_V4L_CAPABILITIES={does}\nG:uaccess\n");
                std::fs::write(known.join(format!("c81:{k}")), says).unwrap();
            }
        }
        let [class, known] = [&class, &known].map(|of| of.to_str().unwrap());
        let gives = ["video0", "video1", "video2", "video3", "video4"];
        let gives = gives.map(|name| gives_pictures(name, class, known));
        assert_eq!(gives, [true, false, true, true, true]);
        std::fs::remove_dir_all(folder).unwrap();
    }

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

    /// A picture stays as it came only where it takes no more room so than on the raster.
    #[test]
    fn a_picture_far_larger_than_its_raster_does_not_stay_as_it_came() {
        for format in [FrameFormat::YUYV, FrameFormat::NV12] {
            for (size, stays) in [([4, 8], true), ([4, 4], true), ([2, 1], false)] {
                let placed = halves(format, 8, 0).placed(size).unwrap();
                assert_eq!(placed.packed().is_some(), stays, "{format:?} {size:?}");
            }
        }
    }

    /// The thread of a camera makes the texels of its pictures as long as someone reads them here, or no device makes them, and
    /// else it leaves that to the device that shows them. It does not matter when someone reads one: the next one may have come
    /// long before.
    #[test]
    fn a_camera_makes_texels_only_for_whoever_reads_them_here() {
        for late in [0, 1, 3] {
            let last = Arc::new(Mutex::new(Last::new()));
            let (gives, given) = channel();
            let unpacks = Arc::clone(&last);
            std::thread::spawn(move || unpacked(&given, [4, 2], &unpacks));
            // Another picture comes, and this happens to one that came so many before it. Were its texels there by then?
            let mut all: Vec<Arc<Placed>> = Vec::new();
            let mut comes = |happens: fn(&Arc<Placed>)| {
                gives.send(halves(FrameFormat::YUYV, 2, 0)).unwrap();
                let begun = Instant::now();
                all.push(loop {
                    if let Some(placed) = locked(&last).picture.take() {
                        break placed;
                    }
                    assert!(begun.elapsed() < Duration::from_secs(60));
                    std::thread::yield_now();
                });
                let placed = &all[all.len().saturating_sub(1 + late)];
                let was_there = placed.is_unpacked();
                happens(placed);
                was_there
            };
            let [few, many] = Readers::ALONE;
            let goes = |placed: &Arc<Placed>| _ = placed.for_a_device();
            let both = |placed: &Arc<Placed>| {
                placed.for_a_device();
                placed.texel(0, 0);
            };
            // What nobody shows says nothing.
            assert!((0..3 * few).all(|_| comes(|_| ())));
            // A device and someone here show each one, and no one waits.
            assert!((0..3 * few).all(|_| comes(both)));
            assert!((0..many).all(|_| comes(goes)));
            (0..=late).for_each(|_| _ = comes(goes));
            assert!(!(0..20).any(|_| comes(goes)));
            // The first ones that are read here have to be made then, and those behind them are there.
            assert!(!comes(both));
            (0..late).for_each(|_| _ = comes(both));
            assert!((0..20).all(|_| comes(both)));
        }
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
        let found = |named: Option<&str>| {
            let named = named.map(|name| Named::By(name.to_string()));
            let found = meant(there(), named.as_ref());
            found.map(|all| all.iter().map(|of| of.index().clone()).collect::<Vec<_>>())
        };
        let index = |all: &[u32]| Ok(all.iter().map(|k| CameraIndex::Index(*k)).collect());
        assert_eq!(found(None), index(&[0, 1, 2]));
        assert_eq!(found(Some("A")), index(&[0, 1]));
        let problem = found(Some("C")).unwrap_err();
        assert!(problem.ends_with("\"A\", \"B\""), "{problem}");
        let by_number = |k| meant(there(), Some(&Named::Number(Some(k)))).unwrap();
        assert_eq!(by_number(2)[0].human_name(), "B");
        let named = Some(&Named::Number(Some(0)));
        assert_eq!(meant(Vec::new(), named).unwrap_err(), NONE);
    }
}
