//! Pictures over NDI: what an `NdiIn` takes in from a source of the network, and what an `NdiOut` sends (`99-ndi`).
//!
//! NDI® is a registered trademark of Vizrt NDI AB, <https://ndi.video>. The library of NDI lies on the computer and is no
//! part of the engine (ADR-0203): grafton-ndi looks for it when a program needs it first.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::time::{Duration, Instant};

use fugator::media::{Camera, NDI, Outlet, Sending, Sight};
use fugator::medium::{self, Fit, Onto, Placed, in_order};
use fugator::named::Named;
use fugator::picture;
use grafton_ndi::{
    Error, Finder, FinderOptions, FrameRate, Ndi, PixelFormat, Receiver as Receives,
    ReceiverColorFormat, ReceiverOptions, Sender as Sends, SenderOptions, Source, VideoFrame,
};

use crate::colours::{EIGHT, srgb};
use crate::held::{Held, Problem};
use crate::{guarded, locked, threads};

/// How long the sources of a network take to make themselves known, once somebody looks for them.
const FOUND: Duration = Duration::from_millis(1500);
/// How long one waits for a picture before one looks whether the program still wants any.
const WAIT: Duration = Duration::from_millis(100);
/// How long a source has for its first picture. Before that it is not there, and after that it is looked for again, sooner
/// than a device that is opened has to answer.
const FIRST: Duration = Duration::from_secs(2);
/// How long a source may deliver nothing until it counts as gone, once nothing holds the connection any more, or nothing that
/// can be read. One that is there and has nothing new shows its last picture.
const SILENT: Duration = Duration::from_secs(5);

/// How long the name of an outlet that is closed stays the program's own: a network does not forget it at once.
const FORGOTTEN: Duration = Duration::from_secs(10);

/// NDI as this computer has it, for all devices of the program.
struct Network {
    ndi: Ndi,
    finder: Finder,
    since: Instant,
    own: Mutex<Own>,
}

/// The names of what the program sends itself.
#[derive(Default)]
struct Own {
    /// Of each `NdiOut` that is about to open the name without that of the computer, which is not known yet.
    opening: Vec<String>,
    open: Vec<String>,
    /// Those that were closed, and when.
    closed: Vec<(String, Instant)>,
}

impl Own {
    /// Whether a source of this name is one that the program sends itself, or did until a moment ago (NDI-05).
    fn has(&self, source: &str) -> bool {
        let is_closed = |(name, at): &(String, Instant)| name == source && at.elapsed() < FORGOTTEN;
        let opens = |name: &String| source.ends_with(&format!(" ({name})"));
        self.sends(source) || self.closed.iter().any(is_closed) || self.opening.iter().any(opens)
    }

    /// Whether the program sends it now.
    fn sends(&self, source: &str) -> bool {
        self.open.iter().any(|name| name == source)
    }
}

/// Takes the first one of this name out.
fn without(names: &mut Vec<String>, name: &str) {
    if let Some(k) = names.iter().position(|of| of == name) {
        names.swap_remove(k);
    }
}

/// Once it is there it stays: whoever looks for the sources anew each time finds none at first.
static NETWORK: Mutex<Option<Arc<Network>>> = Mutex::new(None);

fn network() -> Result<Arc<Network>, String> {
    let mut network = locked(&NETWORK);
    if let Some(network) = &*network {
        return Ok(Arc::clone(network));
    }
    let ndi = Ndi::new().map_err(|problem| is_missing(&problem))?;
    let finder = Finder::new(&ndi, &FinderOptions::new()).map_err(says)?;
    let of = Arc::new(Network {
        ndi,
        finder,
        since: Instant::now(),
        own: Mutex::default(),
    });
    *network = Some(Arc::clone(&of));
    Ok(of)
}

fn says(problem: Error) -> String {
    problem.to_string()
}

/// What a person has to do who has no library of NDI, or one that is of no use here (ADR-0203).
fn is_missing(problem: &Error) -> String {
    const GET: &str = "install NDI Tools or the NDI Runtime, version 6, from https://ndi.video (NDI® is a registered \
                       trademark of Vizrt NDI AB)";
    match problem {
        Error::RuntimeLoadFailed(failure) if !failure.loaded_any() => {
            format!("this computer has no NDI: {GET}")
        }
        _ => format!("the NDI of this computer cannot be used: {GET}; {problem}"),
    }
}

impl Network {
    /// The first source that the program means, without those that it sends itself (NDI-04 to NDI-06).
    fn source(&self, named: Option<&Named>) -> Result<Source, String> {
        std::thread::sleep(FOUND.saturating_sub(self.since.elapsed()));
        let there = self.finder.current_sources().map_err(says)?;
        let names = there.iter().map(|source| source.name().to_string());
        let name = meant(names.collect(), &locked(&self.own), named)?;
        let source = there.into_iter().find(|source| source.name() == name);
        source.ok_or_else(none)
    }
}

fn none() -> String {
    format!("the network has no source of {NDI}")
}

/// The first of these sources that a program means, which sends `own` itself; the error says which there are.
fn meant(mut there: Vec<String>, own: &Own, named: Option<&Named>) -> Result<String, String> {
    there.retain(|name| !own.has(name));
    let mut there = in_order(there);
    there.dedup();
    if there.is_empty() {
        return Err(none());
    }
    let first = match named {
        None => Some(0),
        Some(named) => named.among(&there).first().copied(),
    };
    match first {
        Some(first) => Ok(there.swap_remove(first)),
        None => Err(named.map_or_else(String::new, |named| named.is_none_of(there))),
    }
}

/// A source whose pictures come in.
struct Seeing {
    says: Arc<Mutex<String>>,
    picture: Arc<Mutex<Option<Arc<Placed>>>>,
    problem: Problem,
    /// The thread that receives ends when this is true.
    ends: Arc<AtomicBool>,
    held: Held,
}

/// Receives the source that the program means.
pub(crate) fn receives(of: &Sight<'_>) -> Result<Box<dyn Camera>, String> {
    let (named, size) = (of.device.cloned(), of.size);
    let (problem, ends) = (Problem::default(), Arc::new(AtomicBool::new(false)));
    let opens = move || {
        let network = network()?;
        let source = network.source(named.as_ref())?;
        let name = source.name().to_string();
        let options = ReceiverOptions::new(source)
            .color_format(ReceiverColorFormat::RgbxRgba)
            .allow_video_fields(false)
            .name("Fugator");
        let receives = Receives::new(&network.ndi, &options).map_err(says)?;
        // One that is only known by its name is not there yet.
        let begun = Instant::now();
        let first = loop {
            match receives.capture_video(WAIT).map_err(says)? {
                Some(frame) => break frame,
                None if begun.elapsed() > FIRST => {
                    return Err(format!("{name} delivers no picture"));
                }
                None => {}
            }
        };
        Straight::of(&first)?;
        Ok(((network, receives, name.clone(), first), name))
    };
    let (gives, given) = channel();
    let is_over = Arc::clone(&ends);
    type Opened = (Arc<Network>, Receives, String, VideoFrame);
    let goes_on = move |(network, receives, name, first): Opened| {
        let mut came = Instant::now();
        let _ = gives.send(first);
        while !is_over.load(Ordering::Relaxed) {
            if let Some(frame) = receives.capture_video(WAIT).map_err(says)? {
                came = Instant::now();
                let _ = gives.send(frame);
            } else if receives.is_connected() {
                came = Instant::now();
            } else if came.elapsed() > SILENT {
                return Err("it delivers no picture".to_string());
            }
            if locked(&network.own).sends(&name) {
                return Err("the program sends it itself".to_string());
            }
        }
        Ok(())
    };
    let (held, name) = Held::opens(opens, goes_on, &problem)?;
    let (picture, says) = (Arc::default(), Arc::new(Mutex::new(name.clone())));
    let (lays, tells) = (Arc::clone(&picture), Arc::clone(&says));
    let broken = Arc::clone(&problem);
    std::thread::spawn(move || laid(&given, size, &lays, (&name, &tells), &broken));
    Ok(Box::new(Seeing {
        says,
        picture,
        problem,
        ends,
        held,
    }))
}

impl Camera for Seeing {
    fn says(&self) -> String {
        locked(&self.says).clone()
    }

    fn sees(&mut self) -> Option<Arc<Placed>> {
        locked(&self.picture).take()
    }

    fn problem(&mut self) -> Option<String> {
        locked(&self.problem).take()
    }
}

impl Drop for Seeing {
    fn drop(&mut self) {
        self.ends.store(true, Ordering::Relaxed);
        self.held.waits();
    }
}

/// Lays the newest picture on the raster until none comes any more, and says how large it comes. One that cannot be read is
/// left out, and where only such ones come, that is the problem of the source.
fn laid(
    given: &Receiver<VideoFrame>,
    size: [u32; 2],
    picture: &Mutex<Option<Arc<Placed>>>,
    (name, says): (&str, &Mutex<String>),
    problem: &Problem,
) {
    let (mut before, mut came) = ([0; 2], Instant::now());
    while let Ok(frame) = given.recv() {
        let frame = given.try_iter().last().unwrap_or(frame);
        let placed = guarded(|| {
            let of = Straight::of(&frame)?;
            Ok((medium::Picture::size(&of), of.placed(size)))
        });
        let (comes, placed) = match placed {
            Ok(placed) => placed,
            Err(why) => {
                if came.elapsed() > SILENT {
                    *locked(problem) = Some(why);
                }
                continue;
            }
        };
        came = Instant::now();
        *locked(picture) = Some(Arc::new(placed));
        if comes != before {
            before = comes;
            *locked(says) = format!("{name}, {} x {}", comes[0], comes[1]);
        }
    }
}

/// A picture of four bytes for each texel, red, green and blue in sRGB as they are without their opacity, and that.
struct Straight<'b> {
    size: [u32; 2],
    bytes: &'b [u8],
    /// How many bytes it is from one row to the next.
    row: usize,
    /// Whether the fourth byte says something.
    has_opacity: bool,
    curve: Arc<[f32]>,
}

impl<'b> Straight<'b> {
    fn of(frame: &'b VideoFrame) -> Result<Straight<'b>, String> {
        let has_opacity = match frame.pixel_format() {
            PixelFormat::Rgba => true,
            PixelFormat::Rgbx => false,
            _ => return Err("its pictures come in a way that is not read".to_string()),
        };
        let size = [frame.width(), frame.height()];
        Straight::new(size, frame.data(), frame.line_stride_bytes(), has_opacity)
    }

    fn new(
        size: [u32; 2],
        bytes: &'b [u8],
        row: usize,
        has_opacity: bool,
    ) -> Result<Straight<'b>, String> {
        let [width, height] = size.map(|side| side as usize);
        let is_whole = row >= 4 * width && bytes.len() >= row * (height.max(1) - 1) + 4 * width;
        if width == 0 || height == 0 || !is_whole {
            return Err("a picture breaks off".to_string());
        }
        Ok(Straight {
            size,
            bytes,
            row,
            has_opacity,
            curve: srgb(EIGHT),
        })
    }

    /// It fills a raster of this size, and what stands over is cut off (NDI-03).
    fn placed(&self, size: [u32; 2]) -> Placed {
        let onto = Onto {
            size,
            fit: Fit::Cover,
        };
        Placed::of(self, onto, threads())
    }
}

impl medium::Picture for Straight<'_> {
    fn size(&self) -> [u32; 2] {
        self.size
    }

    /// NDI-07, NDI-20: a `Color` holds its light multiplied with its opacity.
    fn row(&self, y: u32, texels: &mut [[f32; 4]]) {
        let bytes = &self.bytes[y as usize * self.row..];
        for (texel, bytes) in texels.iter_mut().zip(bytes.as_chunks::<4>().0) {
            let opacity = match self.has_opacity {
                true => f32::from(bytes[3]) / 255.0,
                false => 1.0,
            };
            let light = |k: usize| self.curve[usize::from(bytes[k])] * opacity;
            *texel = [light(0), light(1), light(2), opacity];
        }
    }
}

/// What an outlet sends when its next picture is due.
#[derive(Default)]
struct Next {
    /// The newest picture of the program that nobody has made bytes of yet.
    given: Option<picture::Picture>,
    /// The one that it shows. None before the first one.
    frame: Option<Arc<VideoFrame>>,
    /// Whether that went out. Until then nobody makes bytes of a newer one, as they would be made for nothing where the
    /// program gives more pictures than go out.
    is_sent: bool,
    is_dark: bool,
    is_over: bool,
}

/// It, and who waits until something changes there.
#[derive(Default)]
struct Shared(Mutex<Next>, Condvar);

impl Shared {
    fn changes(&self, does: impl FnOnce(&mut Next)) {
        does(&mut locked(&self.0));
        self.1.notify_all();
    }

    /// Waits for a picture of which bytes are to be made. None comes any more once the outlet is closed.
    fn waits(&self) -> Option<picture::Picture> {
        let is_idle = |next: &mut Next| {
            let is_wanted = next.is_sent || next.frame.is_none();
            !next.is_over && !(is_wanted && next.given.is_some())
        };
        let next = self.1.wait_while(locked(&self.0), is_idle);
        let mut next = next.unwrap_or_else(PoisonError::into_inner);
        match next.is_over {
            true => None,
            false => next.given.take(),
        }
    }
}

/// An `NdiOut` that is open. One thread makes bytes of the newest picture that the program gave, and another one sends what
/// is there when a picture is due, so that no picture waits for one before it.
struct Transmits {
    says: String,
    next: Arc<Shared>,
    problem: Problem,
    ends: Arc<AtomicBool>,
    held: Held,
}

/// A sender. Its name is the program's own for longer than it is there, so it goes first.
struct Known {
    sends: Sends,
    _name: Name,
}

/// The name of a sender, which is the program's own from before it opens until the network has forgotten it (NDI-05).
struct Name {
    network: Arc<Network>,
    /// As the program gives it, until it is known how others see it.
    name: String,
    is_open: bool,
}

/// Begins to send.
pub(crate) fn transmits(of: &Sending<'_>) -> Result<Box<dyn Outlet>, String> {
    let (name, size, rate) = (of.name.to_string(), of.size, of.rate);
    let next = Arc::new(Shared::default());
    let [width, height] = size.map(|side| side as usize);
    let dark = frame(size, rate, vec![0; 4 * width * height])?;
    let (problem, ends) = (Problem::default(), Arc::new(AtomicBool::new(false)));
    let opens = move || Known::opens(&name);
    let (sent, is_over) = (Arc::clone(&next), Arc::clone(&ends));
    let goes_on = move |of: Known| {
        let mut due = Due::from(Instant::now(), rate);
        while due.waits(&is_over) {
            let mut newest = None;
            sent.changes(|next| {
                next.is_sent = true;
                newest = next.frame.clone().filter(|_| !next.is_dark);
            });
            let sent = of.sends.send_video(newest.as_deref().unwrap_or(&dark));
            sent.map_err(says)?;
        }
        Ok(())
    };
    let (held, name) = Held::opens(opens, goes_on, &problem)?;
    let made = Arc::clone(&next);
    std::thread::spawn(move || bytes(size, rate, &made));
    let says = format!("{name}, {width} x {height}, {rate} pictures in a second");
    Ok(Box::new(Transmits {
        says,
        next,
        problem,
        ends,
        held,
    }))
}

impl Known {
    fn opens(name: &str) -> Result<(Known, String), String> {
        let network = network()?;
        // The pictures go out when they are due, and nobody waits for the clock of NDI.
        let options = SenderOptions::new(name).clock_video(false);
        let mut known = Name::opens(network, name);
        let sends = Sends::new(&known.network.ndi, &options).map_err(says)?;
        let name = sends.source().map_err(says)?.name().to_string();
        known.is(&name);
        Ok((
            Known {
                sends,
                _name: known,
            },
            name,
        ))
    }
}

impl Name {
    fn opens(network: Arc<Network>, name: &str) -> Name {
        locked(&network.own).opening.push(name.to_string());
        Name {
            network,
            name: name.to_string(),
            is_open: false,
        }
    }

    /// The sender is there, and others see it under this name.
    fn is(&mut self, name: &str) {
        let mut own = locked(&self.network.own);
        without(&mut own.opening, &self.name);
        own.open.push(name.to_string());
        (self.name, self.is_open) = (name.to_string(), true);
    }
}

impl Drop for Name {
    fn drop(&mut self) {
        let mut own = locked(&self.network.own);
        if !self.is_open {
            return without(&mut own.opening, &self.name);
        }
        without(&mut own.open, &self.name);
        own.closed.retain(|(_, at)| at.elapsed() < FORGOTTEN);
        own.closed
            .push((std::mem::take(&mut self.name), Instant::now()));
    }
}

impl Outlet for Transmits {
    fn says(&self) -> String {
        self.says.clone()
    }

    fn shows(&mut self, picture: picture::Picture) {
        self.next.changes(|next| next.given = Some(picture));
    }

    fn is_put_out(&mut self, is_dark: bool) {
        self.next.changes(|next| next.is_dark = is_dark);
    }

    fn problem(&mut self) -> Option<String> {
        locked(&self.problem).take()
    }
}

impl Drop for Transmits {
    fn drop(&mut self) {
        self.next.changes(|next| next.is_over = true);
        self.ends.store(true, Ordering::Relaxed);
        self.held.waits();
    }
}

/// Makes bytes of the newest picture until none comes any more.
fn bytes(size: [u32; 2], rate: f64, next: &Shared) {
    while let Some(picture) = next.waits() {
        if let Ok(made) = guarded(|| frame(size, rate, picture.straight(size, threads()))) {
            next.changes(|next| (next.frame, next.is_sent) = (Some(Arc::new(made)), false));
        }
    }
}

fn frame(size: [u32; 2], rate: f64, bytes: Vec<u8>) -> Result<VideoFrame, String> {
    // NDI holds two texels beside each other together.
    if size[0] % 2 == 1 {
        return Err(format!(
            "no picture with an odd width, as {} is, goes over {NDI}",
            size[0]
        ));
    }
    let (whole, part) = ratio(rate);
    VideoFrame::builder()
        .resolution(size[0], size[1])
        .pixel_format(PixelFormat::Rgba)
        .frame_rate(FrameRate::new(whole, part).map_err(says)?)
        .data(bytes)
        .build()
        .map_err(|problem| format!("{problem:?}"))
}

/// So many pictures in a second as a fraction, as devices for video name it: 29.97 is 30000/1001 there.
fn ratio(rate: f64) -> (u32, u32) {
    let rate = rate.clamp(0.001, 1_000_000.0);
    let whole = rate.round();
    let ntsc = rate * 1.001;
    if (rate - whole).abs() < 1e-9 {
        (whole as u32, 1)
    } else if (ntsc - ntsc.round()).abs() < 0.001 {
        (ntsc.round() as u32 * 1000, 1001)
    } else {
        ((rate * 1000.0).round() as u32, 1000)
    }
}

/// When the next picture is due: the k-th one k parts of a second after the first. What was missed is left out.
struct Due {
    begun: Instant,
    rate: f64,
    count: u64,
}

impl Due {
    fn from(begun: Instant, rate: f64) -> Due {
        Due {
            begun,
            rate,
            count: 0,
        }
    }

    /// How long it is from `now` until the next one, which is then the one after it.
    fn next(&mut self, now: Instant) -> Duration {
        let passed = now.duration_since(self.begun).as_secs_f64();
        let at = self.count as f64 / self.rate;
        // One that is a little late still goes out.
        if passed - at > 1.0 / self.rate {
            self.count = (passed * self.rate).floor() as u64;
        }
        let at = self.count as f64 / self.rate;
        self.count += 1;
        Duration::try_from_secs_f64((at - passed).max(0.0)).unwrap_or(Duration::MAX)
    }

    /// Waits for the next one. It is false where none is wanted any more.
    fn waits(&mut self, is_over: &AtomicBool) -> bool {
        let mut left = self.next(Instant::now());
        while !is_over.load(Ordering::Relaxed) {
            if left.is_zero() {
                return true;
            }
            let part = left.min(WAIT);
            std::thread::sleep(part);
            left -= part;
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// NDI-04 to NDI-06, PLUG-01, PLUG-04.
    #[test]
    fn a_source_is_found_by_its_name_or_its_number() {
        let there = [
            "REGIE (Kamera 10)",
            "PC (Titel)",
            "regie (Kamera 2)",
            "ATEM (Programm)",
        ];
        let own = Own {
            open: vec!["PC (Titel)".to_string()],
            ..Own::default()
        };
        let found =
            |named: Option<Named>| meant(there.map(String::from).to_vec(), &own, named.as_ref());
        let by = |name: &str| found(Some(Named::By(name.to_string())));
        let number = |k| found(Some(Named::Number(Some(k))));
        assert_eq!(found(None).as_deref(), Ok(there[3]));
        assert_eq!(
            [number(0), number(1), number(2)].map(Result::unwrap),
            [3, 2, 0].map(|k| there[k])
        );
        assert_eq!(by("Kamera").as_deref(), Ok(there[2]));
        assert_eq!(by("REGIE (Kamera 10)").as_deref(), Ok(there[0]));
        for problem in [by("PC (Titel)"), number(3)] {
            let problem = problem.unwrap_err();
            assert!(
                problem.contains("ATEM") && !problem.contains("PC"),
                "{problem}"
            );
        }
        assert_eq!(meant(own.open.clone(), &own, None).unwrap_err(), none());
    }

    /// NDI-05: what the program sends is its own before anybody can see it, and for a while after it has gone.
    #[test]
    fn a_name_is_its_own_for_longer_than_it_is_sent() {
        let is_gone = |ago| Instant::now().checked_sub(ago).unwrap();
        let own = Own {
            opening: vec!["Titel".to_string()],
            open: vec!["PC (Bild)".to_string()],
            closed: vec![
                ("PC (Weg)".to_string(), is_gone(Duration::ZERO)),
                ("PC (Lange weg)".to_string(), is_gone(FORGOTTEN)),
            ],
        };
        let there = [
            "PC (Titel)",
            "PC (Bild)",
            "PC (Weg)",
            "PC (Lange weg)",
            "PC (Untertitel)",
        ];
        assert_eq!(
            there.map(|name| own.has(name)),
            [true, true, true, false, false]
        );
        // A connection to another one ends only where it is sure that the program sends it itself.
        assert_eq!(
            there.map(|name| own.sends(name)),
            [false, true, false, false, false]
        );
    }

    /// NDI-07, NDI-20: what goes out comes in as the same light with the same opacity, but for the 256 steps of both.
    #[test]
    fn bytes_that_go_out_come_in_as_the_same_light() {
        let bytes: Vec<u8> = (0..=255u8)
            .flat_map(|k| [k, 255 - k, 7, k.max(1)])
            .collect();
        let comes = |row: usize, has_opacity| {
            let mut longer = Vec::new();
            for part in bytes.chunks(4 * 64) {
                longer.extend_from_slice(part);
                longer.resize(longer.len().next_multiple_of(row), 99);
            }
            let of = Straight::new([64, 4], &longer, row, has_opacity).unwrap();
            of.placed([64, 4])
        };
        let placed = comes(256, true);
        assert!(placed == comes(300, true));
        let goes = picture::Picture::from(&placed).straight([64, 4], 2);
        for (to, from) in goes.chunks(4).zip(bytes.chunks(4)) {
            assert_eq!(to[3], from[3]);
            // Where hardly anything is seen, 16 bits of light do not hold every step.
            let is_near = |(a, b): (&u8, &u8)| a.abs_diff(*b) <= 1;
            assert!(
                from[3] < 32 || to.iter().zip(from).all(is_near),
                "{from:?} {to:?}"
            );
        }
        assert_eq!(comes(256, false).texel(0, 0)[3], 1.0);
        assert!(Straight::new([64, 4], &bytes[1..], 256, true).is_err());
        assert!(Straight::new([64, 4], &bytes, 255, true).is_err());
        assert!(Straight::new([0, 4], &bytes, 256, true).is_err());
    }

    /// NDI-12: pictures go out in even steps, and after a pause none is made up for.
    #[test]
    fn pictures_are_due_in_even_steps() {
        let begun = Instant::now();
        let mut due = Due::from(begun, 50.0);
        let after = |millis| begun + Duration::from_millis(millis);
        let mut next = |now| due.next(after(now)).as_millis();
        assert_eq!([next(0), next(0), next(25), next(50)], [0, 20, 15, 10]);
        // The one of 80 is a little late, and those until 180 are gone.
        assert_eq!([next(85), next(190), next(190)], [0, 0, 10]);
    }

    /// A program that gives more pictures than go out has bytes made only of those that do.
    #[test]
    fn bytes_are_made_of_what_goes_out() {
        let next = Arc::new(Shared::default());
        let picture = |side| {
            let texels = fugator::Texels::Float(vec![0.5; side as usize]);
            let size = vec![side, 1];
            picture::Picture::of(&fugator::Value::Raster { size, texels }).unwrap()
        };
        let (tells, told) = channel();
        let shared = Arc::clone(&next);
        let waits = std::thread::spawn(move || {
            while let Some(picture) = shared.waits() {
                tells.send(picture.size().0).unwrap();
                let made = frame([2, 1], 60.0, vec![0; 8]).unwrap();
                shared.changes(|next| (next.frame, next.is_sent) = (Some(Arc::new(made)), false));
            }
        });
        let gives = |side| next.changes(|next| next.given = Some(picture(side)));
        gives(1);
        assert_eq!(told.recv(), Ok(1));
        gives(2);
        gives(3);
        assert!(told.recv_timeout(WAIT).is_err());
        next.changes(|next| next.is_sent = true);
        assert_eq!(told.recv(), Ok(3));
        next.changes(|next| (next.given, next.is_over) = (Some(picture(4)), true));
        waits.join().unwrap();
        assert!(told.recv().is_err());
    }

    #[test]
    fn a_picture_of_an_odd_width_is_told() {
        let problem = frame([3, 1], 60.0, vec![0; 12]).map(|_| ()).unwrap_err();
        assert!(problem.contains("odd width"), "{problem}");
    }

    #[test]
    fn a_rate_is_named_as_a_fraction() {
        assert_eq!(ratio(60.0), (60, 1));
        assert_eq!(ratio(29.97), (30000, 1001));
        assert_eq!(ratio(59.94), (60000, 1001));
        assert_eq!(ratio(12.5), (12500, 1000));
        assert_eq!(ratio(1e-9), (1, 1000));
    }
}
