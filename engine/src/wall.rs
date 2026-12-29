//! What an output for a picture shows on the wall: the last picture, and once nothing new has come for so long, what
//! stands behind its `:fallback` (FALLBACK-01 to FALLBACK-09). Whoever has a window asks here what is to be seen. That
//! goes on while the program does not compute, and after it has ended.

use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use crate::device::Shows;
use crate::disk::Still;
use crate::fallback::{self, MISSING, Of, Shown, Step};
use crate::mode::Mode;
use crate::picture::Picture;
use crate::project::Project;
use crate::read::apart;
use crate::{Finding, Given, Program, Size, module, read_as_far, version};

/// How long it fades from one step to the next, and at most back to the pictures of the program (FALLBACK-07,
/// FALLBACK-08).
const FADE: Duration = Duration::from_millis(500);
/// How long a tick of `main` lasts, and so how long a picture stands that is seen.
const TICK: Duration = Duration::from_nanos(1_000_000_000 / 60);
/// Of pictures that lie on a GPU the CPU takes one as often as this, so that a wall still has one where that GPU goes.
const SAVES: Duration = Duration::from_secs(1);
/// How long an installation without a chain stays at the last picture (FALLBACK-09).
const STAYS: Duration = Duration::from_secs(30);

/// What the wall shows.
#[derive(Clone, Debug)]
enum Seen {
    /// The last picture, or black before the first (FALLBACK-05).
    Last,
    /// This picture of a file; none where it cannot be shown.
    Still(Option<Arc<Picture>>),
    Black,
}

impl Seen {
    fn is_the_same(&self, other: &Seen) -> bool {
        match (self, other) {
            (Seen::Last, Seen::Last) | (Seen::Black, Seen::Black) => true,
            (Seen::Still(Some(a)), Seen::Still(Some(b))) => Arc::ptr_eq(a, b),
            _ => false,
        }
    }
}

/// An output for a picture by its name, with its chain if it has one.
type Chain = (String, Option<Vec<Step<Seen>>>);

/// The outputs for a picture that a program has, and the pictures of the files that they fall back to.
#[derive(Debug)]
pub struct Outputs {
    chains: Vec<Chain>,
    /// Each file, with the output and the step at which it stands.
    stills: Vec<(usize, usize, Still)>,
}

impl Outputs {
    /// Those of this program, whose picture has this size; none where it has an error or the engine stops at it. It checks
    /// the program and reads the files, so it takes a while.
    pub fn of(project: &Project, size: Size) -> Option<Outputs> {
        let text = project.text();
        let read = read_as_far(text).ok()?.ok()?;
        let pairs = apart::Names::of(&read);
        let read = read.with_pairs_apart(&pairs);
        let written = module::read(text, &read, None).ok()?;
        let given = Given::new(Program { text, size });
        let version = version(given, &read, &written, None).ok()?;
        let has_an_error = version.checked.findings.iter().any(Finding::is_error);
        if has_an_error {
            return None;
        }
        let mut stills = Vec::new();
        let sinks = version.scoped.outside.sinks.iter();
        let pictures = sinks.filter(|sink| sink.shows == Shows::Picture);
        let outputs = pictures.enumerate().map(|(output, sink)| {
            let written = sink.fallback;
            let chain = written.and_then(|of| fallback::chain(&version.tree, of, Of::Picture));
            let steps = chain.map(|chain| {
                let steps = chain.into_iter().enumerate().map(|(k, step)| Step {
                    shows: match step.shows {
                        Shown::Still(file) => {
                            let (picture, still) = Still::of(project, &file, size);
                            stills.push((output, k, still));
                            Seen::Still(picture.map(Arc::new))
                        }
                        Shown::Black => Seen::Black,
                        Shown::Last | Shown::Value(_) => Seen::Last,
                    },
                    lasts: step.lasts,
                });
                steps.collect()
            });
            (sink.name.clone(), steps)
        });
        let chains = outputs.collect();
        Some(Outputs { chains, stills })
    }

    /// Whether a file of theirs is read anew when it changes (FILE-66, FILE-67).
    pub fn may_change(&self) -> bool {
        self.stills.iter().any(|(_, _, still)| still.is_watched())
    }

    /// Takes the files that have changed as they are now; says whether there are any.
    pub fn change(&mut self) -> bool {
        let mut has_changed = false;
        for (output, k, still) in &self.stills {
            let Some(picture) = still.changes() else {
                continue;
            };
            if let Some(steps) = &mut self.chains[*output].1 {
                steps[*k].shows = Seen::Still(picture.map(Arc::new));
                has_changed = true;
            }
        }
        has_changed
    }
}

/// The wall in front of an output.
#[derive(Debug)]
pub struct Wall {
    mode: Mode,
    /// How large the picture of the program is.
    size: Size,
    outputs: Vec<Chain>,
    /// How often it was said that the program has other outputs.
    versions: u64,
    /// The output that it stands in front of, whatever others are given; none where it is the one that is given something
    /// first.
    is_of: Option<String>,
    /// The output that it shows, once one was given something.
    output: Option<String>,
    last: Option<Picture>,
    /// Of pictures that lie on a GPU the last one that the CPU has or takes, and the one before it.
    saved: [Option<Picture>; 2],
    /// When it began to take that.
    saves: Option<Instant>,
    /// When the show began.
    begun: Instant,
    /// When the last picture came, or when the show began: from then on its chain counts.
    since: Instant,
    /// When the last picture came, also from the program before.
    came: Instant,
    shows: Seen,
    /// What it showed when it was looked at last.
    seen: Option<Picture>,
    fade: Option<Fade>,
    /// Whether `Panic` is on: then it is black, whatever it would show (CUE-49).
    is_dark: bool,
    /// Whether it shows something else since it was looked at last.
    is_new: bool,
}

/// From this picture to what the wall shows.
#[derive(Clone, Debug)]
struct Fade {
    from: Picture,
    begun: Instant,
    lasts: Duration,
}

/// What is to be seen now. To make the picture of it takes longer than to say it.
#[derive(Clone, Debug)]
pub struct Look {
    to: Picture,
    /// What fades, and how much of the other one is there already.
    from: Option<(Picture, f32)>,
}

impl Look {
    pub fn picture(self) -> Picture {
        match self.from {
            Some((from, share)) => from.faded(&self.to, share),
            None => self.to,
        }
    }
}

impl Wall {
    /// A wall for programs that perform so, with a picture of this size, before the first of them begins.
    pub fn new(mode: Mode, size: Size, now: Instant) -> Wall {
        Wall {
            mode,
            size,
            outputs: Vec::new(),
            versions: 0,
            is_of: None,
            output: None,
            last: None,
            saved: [None, None],
            saves: None,
            begun: now,
            since: now,
            came: now,
            shows: Seen::Last,
            seen: None,
            fade: None,
            is_dark: false,
            is_new: false,
        }
    }

    /// The wall in front of this output, for the same program, that was given nothing yet.
    pub fn beside(&self, output: &str) -> Wall {
        Wall {
            is_of: Some(output.to_string()),
            outputs: self.outputs.clone(),
            versions: self.versions,
            is_dark: self.is_dark,
            ..Wall::new(self.mode, self.size, self.begun)
        }
    }

    /// The show of a program begins now. It has given no picture yet, so its wall is black (FALLBACK-05), to which it
    /// fades from what is still to be seen of the program before.
    pub fn begins(&mut self, now: Instant) {
        self.outputs.clear();
        (self.output, self.last, self.shows) = (None, None, Seen::Last);
        (self.begun, self.since, self.is_new) = (now, now, self.seen.is_some());
        self.is_dark = false;
        self.fade = self.seen.clone().map(|from| Fade {
            from,
            begun: now,
            lasts: FADE,
        });
    }

    /// Another program or another version performs. Gives the number under which its [`Outputs`] are to come, or none
    /// where nothing hangs on them.
    pub fn is_for_another(&mut self) -> Option<u64> {
        self.versions += 1;
        (self.mode != Mode::Develop).then_some(self.versions)
    }

    /// Whether this is the version that performs.
    pub fn is_at(&self, version: u64) -> bool {
        version == self.versions
    }

    /// The program has these outputs, unless there is a later version of it.
    pub fn has(&mut self, version: u64, outputs: &Outputs) {
        if self.is_at(version) {
            self.outputs.clone_from(&outputs.chains);
        }
    }

    /// A tick has given this output a picture.
    pub fn takes(&mut self, output: &str, picture: Picture, now: Instant) {
        // Whether the tick was late, those before it gave none or no program performed makes no difference (FALLBACK-04).
        let without = now.saturating_duration_since(self.came);
        let is_back = without >= MISSING;
        let lasts = if is_back {
            without.min(FADE)
        } else {
            Duration::ZERO
        };
        // A fade that leads back to the pictures already goes on, so that one more that is late does not cut it short.
        // Any other leads away from them, and what is to be seen of it now is where the way back begins.
        let leads_back = matches!(self.shows, Seen::Last) && self.last.is_some();
        let left = |fade: &Fade| (fade.begun + fade.lasts).saturating_duration_since(now);
        if !leads_back || self.fade.as_ref().is_none_or(|fade| left(fade) < lasts) {
            let from = self.seen.clone().filter(|_| !lasts.is_zero());
            self.fade = from.map(|from| Fade {
                from,
                begun: now,
                lasts,
            });
        }
        if self.output.as_deref() != Some(output) {
            self.output = Some(output.to_string());
            (self.saved, self.saves) = ([None, None], None);
        }
        let saved = self.saved.iter().flatten();
        let picture = picture.behind(saved.clone().find(|of| of.is_here()));
        saved.for_each(Picture::leaves_its_device);
        (self.last, self.shows) = (Some(picture), Seen::Last);
        (self.since, self.came, self.is_new) = (now, now, true);
        // All walls that hear of the same pictures take the same one, so that the GPU gives one of each output.
        if self
            .saves
            .is_none_or(|saves| now.saturating_duration_since(saves) >= SAVES)
        {
            self.saves(now);
        }
    }

    /// Lets the CPU take the last picture. No tick waits for it.
    fn saves(&mut self, now: Instant) {
        let Some(last) = self.last.as_ref().filter(|of| of.there().is_some()) else {
            return;
        };
        if !last.is_here() {
            let of = last.clone();
            let _ = thread::Builder::new().spawn(move || {
                of.light();
            });
        }
        self.saves = Some(now);
        self.saved.swap(0, 1);
        self.saved[0] = Some(last.clone());
    }

    /// After how long the CPU is to take the last picture, if none follows; none where it has or takes it.
    fn saves_after(&self, now: Instant) -> Option<Duration> {
        let last = self.last.as_ref().filter(|of| of.there().is_some())?;
        let is_taken = self.saved[0].as_ref().is_some_and(|of| of.is(last));
        let since = now.saturating_duration_since(self.came);
        (!is_taken).then(|| SAVES.saturating_sub(since))
    }

    /// A tick says whether `Panic` is on. What comes meanwhile it keeps, so that behind it the wall shows what it would
    /// show without.
    pub fn is_put_out(&mut self, is_dark: bool) {
        self.is_new |= self.is_dark != is_dark;
        self.is_dark = is_dark;
    }

    /// The name of the output that it shows; none before the first picture.
    pub fn output(&self) -> Option<&str> {
        self.output.as_deref()
    }

    /// The name of the first output, whose chain stands before one was given something (FALLBACK-09), or of the one that
    /// it stands in front of. Only where such chains count one knows the first.
    pub fn first(&self) -> Option<&str> {
        let first = self.outputs.first().map(|(name, _)| name.as_str());
        self.is_of.as_deref().or(first)
    }

    /// How large the picture is that is to be seen; none as long as nothing is but the black before the first one.
    pub fn sees(&self) -> Option<(u32, u32)> {
        match (&self.shows, &self.last) {
            (Seen::Still(Some(still)), _) if !self.is_dark => Some(still.size()),
            (Seen::Last, None) => None,
            _ => Some(self.sides()),
        }
    }

    /// What is to be seen now, if that is something else than at the last look; [`Wall::is_seen`] is to hear of it.
    pub fn looks(&mut self, now: Instant) -> Option<Look> {
        if self.saves_after(now) == Some(Duration::ZERO) {
            self.saves(now);
        }
        let (shows, held, _) = self.step(now);
        if !shows.is_the_same(&self.shows) {
            let black = || Picture::black(self.sides());
            self.fade = Some(Fade {
                from: self.seen.clone().unwrap_or_else(black),
                begun: now.checked_sub(held).unwrap_or(now),
                lasts: FADE,
            });
            (self.shows, self.is_new) = (shows, true);
        }
        let from = self.fade.take().and_then(|fade| {
            self.is_new = true;
            // What is seen from now on stands for a tick, so after so long as it was without a picture it is all there.
            let since = now.saturating_duration_since(fade.begun) + TICK;
            let share = since.as_secs_f32() / fade.lasts.as_secs_f32();
            let from = fade.from.clone();
            (share < 1.0).then(|| {
                self.fade = Some(fade);
                (from, share)
            })
        });
        std::mem::take(&mut self.is_new).then(|| {
            if self.is_dark {
                let to = Picture::black(self.sides());
                return Look { to, from: None };
            }
            let to = match &self.shows {
                Seen::Last => self.last.clone(),
                Seen::Still(still) => still.as_deref().cloned(),
                Seen::Black => None,
            };
            let to = to.unwrap_or_else(|| Picture::black(self.sides()));
            Look { to, from }
        })
    }

    /// Someone has seen this there.
    pub fn is_seen(&mut self, picture: Picture) {
        self.seen = Some(picture);
    }

    /// When it is to be looked at again where the program gives nothing new; none where it stays as it is.
    pub fn next(&self, now: Instant) -> Option<Duration> {
        if self.fade.is_some() {
            return Some(Duration::ZERO);
        }
        let step = self.step(now).2;
        step.into_iter().chain(self.saves_after(now)).min()
    }

    /// How large black is.
    fn sides(&self) -> (u32, u32) {
        match (&self.last, self.size) {
            (Some(last), _) => last.size(),
            (None, Size::Of(width, height)) => (width, height),
            (None, _) => (1, 1),
        }
    }

    /// What it is to show now, how long that has been so, and how long it will be, if it ends.
    fn step(&self, now: Instant) -> (Seen, Duration, Option<Duration>) {
        let chain = self.chain();
        let since = now.saturating_duration_since(self.since);
        let (step, held) = fallback::now(&chain, since, |of| !matches!(of, Seen::Still(None)));
        let shows = step.map_or(Seen::Black, |k| chain[k].shows.clone());
        let step = step.filter(|&k| k + 1 < chain.len());
        let lasts = step.and_then(|k| chain[k].lasts);
        let lasts = lasts.map(|lasts| lasts.saturating_sub(held));
        (shows, held, lasts)
    }

    /// The chain of its output, or of the first one before one was given something (FALLBACK-09).
    fn chain(&self) -> Vec<Step<Seen>> {
        let stays = |lasts| Step {
            shows: Seen::Last,
            lasts,
        };
        let mut outputs = self.outputs.iter();
        let output = self.is_of.as_ref().or(self.output.as_ref());
        let is_it = |(name, _): &&Chain| output.is_none_or(|of| of == name);
        let written = outputs.find(is_it).and_then(|(_, chain)| chain.as_ref());
        match (self.mode, written) {
            (Mode::Develop, _) => vec![stays(None)],
            (_, Some(chain)) => chain.clone(),
            (Mode::Installation, None) => vec![
                stays(Some(STAYS)),
                Step {
                    shows: Seen::Black,
                    lasts: None,
                },
            ],
            (_, None) => vec![stays(None)],
        }
    }
}

#[cfg(test)]
mod tests {
    use std::any::Any;
    use std::sync::atomic::{AtomicBool, Ordering};

    use super::*;
    use crate::picture::Lies;
    use crate::{Texels, Value};

    /// A grey picture, twice as wide as high.
    fn grey(light: f32) -> Picture {
        let texels = Texels::Float(vec![light; 8]);
        let size = vec![4, 2];
        Picture::try_from(Value::Raster { size, texels }).unwrap()
    }

    /// How bright the first texel is that is to be seen now, if that is something else than the last time.
    fn seen(wall: &mut Wall, now: Instant) -> Option<f32> {
        let picture = wall.looks(now)?.picture();
        wall.is_seen(picture.clone());
        Some(picture.light()[0][0])
    }

    fn seconds(seconds: f64) -> Duration {
        Duration::from_secs_f64(seconds)
    }

    fn step(shows: Seen, lasts: Option<f64>) -> Step<Seen> {
        let lasts = lasts.map(seconds);
        Step { shows, lasts }
    }

    fn still(light: f32) -> Seen {
        Seen::Still(Some(Arc::new(grey(light))))
    }

    fn outputs<const N: usize>(chains: [(&str, Option<Vec<Step<Seen>>>); N]) -> Outputs {
        let chains = chains.map(|(name, chain)| (name.to_string(), chain));
        Outputs {
            chains: chains.into(),
            stills: Vec::new(),
        }
    }

    /// A wall in this mode whose output `a` has this chain, and when its show began.
    fn wall(mode: Mode, chain: Option<Vec<Step<Seen>>>) -> (Wall, Instant) {
        let begun = Instant::now();
        let mut wall = Wall::new(mode, Size::Of(4, 2), begun);
        if let Some(version) = wall.is_for_another() {
            wall.has(version, &outputs([("a", chain), ("b", None)]));
        }
        (wall, begun)
    }

    /// A grey that a GPU has until it is gone.
    #[derive(Debug)]
    struct OnAGpu(f32, Arc<AtomicBool>);

    impl Lies for OnAGpu {
        fn read(&self) -> Option<Vec<Vec<f32>>> {
            (!self.1.load(Ordering::Relaxed)).then(|| vec![vec![self.0; 8]])
        }

        fn as_any(&self) -> &dyn Any {
            self
        }
    }

    /// A GPU goes with the pictures that lie on it: then the wall shows the last one that the CPU has taken, if it is as
    /// large and of the same program. It takes one each second, and the last one where none follows.
    #[test]
    fn a_wall_outlives_its_gpu() {
        let (mut wall, begun) = wall(Mode::Show, None);
        let at = |time: f64| begun + seconds(time);
        let is_gone = Arc::new(AtomicBool::new(false));
        let grey = |light, size| {
            let there = OnAGpu(light, Arc::clone(&is_gone));
            Picture::lying(Arc::new(there), size)
        };
        let gives = |wall: &mut Wall, light, time| {
            wall.takes("a", grey(light, (4, 2)), at(time));
            wall.last.clone().unwrap()
        };
        let comes = |picture: &Picture| {
            let ends = Instant::now() + Duration::from_secs(20);
            while !picture.is_here() {
                assert!(Instant::now() < ends, "the CPU does not take it");
                thread::yield_now();
            }
        };
        let first = gives(&mut wall, 0.25, 1.0);
        comes(&first);
        let second = gives(&mut wall, 0.5, 2.0);
        comes(&second);
        assert!(first.there().is_none() && second.there().is_some());
        // The next one comes too early for the CPU, which takes it only when none follows for as long.
        let third = gives(&mut wall, 0.75, 2.5);
        assert!(second.there().is_none());
        assert_eq!(wall.next(at(3.25)), Some(seconds(0.25)));
        assert!(wall.looks(at(3.25)).is_some() && !third.is_here());
        assert!(wall.looks(at(3.5)).is_none());
        comes(&third);
        assert!(wall.next(at(3.5)).is_none());

        is_gone.store(true, Ordering::Relaxed);
        // The CPU is to take this one, but it is gone.
        gives(&mut wall, 1.0, 5.0);
        assert_eq!(seen(&mut wall, at(5.0)), Some(0.75));
        wall.takes("a", grey(1.0, (2, 4)), at(5.1));
        assert_eq!(seen(&mut wall, at(5.1)), Some(0.0));
        gives(&mut wall, 1.0, 5.2);
        assert_eq!(seen(&mut wall, at(5.2)), Some(0.75));
        // Neither another output nor another program has it.
        wall.takes("b", grey(1.0, (4, 2)), at(5.3));
        assert_eq!(seen(&mut wall, at(5.3)), Some(0.0));
        // The CPU is to take the first one of it at once.
        let [saved, last] = [&wall.saved[0], &wall.last].map(|of| of.as_ref().unwrap());
        assert!(saved.is(last));
        is_gone.store(false, Ordering::Relaxed);
        comes(&gives(&mut wall, 0.25, 7.0));
        wall.begins(at(7.1));
        is_gone.store(true, Ordering::Relaxed);
        assert_eq!(gives(&mut wall, 0.5, 7.2).light()[0][0], 0.0);
    }

    /// Two walls that hear of the same pictures let the CPU take the same ones, also where someone looks only at one of them.
    #[test]
    fn two_walls_take_one_picture() {
        let (mut seen, begun) = wall(Mode::Show, None);
        let (mut alone, _) = wall(Mode::Show, None);
        let mut taken = 0;
        for k in 0..150 {
            let now = begun + k * TICK;
            let there = OnAGpu(0.5, Arc::default());
            let picture = Picture::lying(Arc::new(there), (4, 2));
            for wall in [&mut seen, &mut alone] {
                wall.takes("a", picture.clone(), now);
                let saved = wall.saved[0].as_ref().unwrap();
                taken += usize::from(saved.is(&picture));
            }
            seen.looks(now + TICK / 2);
            let [seen, alone] = [&seen, &alone].map(|wall| wall.saved[0].as_ref().unwrap());
            assert!(seen.is(alone));
        }
        // At the beginning, and after each second.
        assert_eq!(taken, 2 * 3);
    }

    /// FALLBACK-03, FALLBACK-06, FALLBACK-07: each step has its time, a still that is not there has none, and from one to
    /// the next it takes half a second.
    #[test]
    fn a_wall_fades_from_step_to_step() {
        let chain = vec![
            step(Seen::Last, Some(2.0)),
            step(Seen::Still(None), Some(9.0)),
            step(still(0.25), Some(3.0)),
            step(Seen::Black, None),
        ];
        let (mut wall, begun) = wall(Mode::Show, Some(chain));
        let at = |time: f64| begun + seconds(time);
        wall.takes("a", grey(0.75), begun);
        assert_eq!(seen(&mut wall, begun), Some(0.75));
        assert_eq!(seen(&mut wall, at(1.9)), None);
        assert_eq!(wall.next(at(1.9)), Some(seconds(2.0) - seconds(1.9)));
        let mut last = 0.75;
        for (from, to) in [(2.0, 0.25), (5.0, 0.0)] {
            for k in 0..5 {
                let light = seen(&mut wall, at(from + 0.1 * f64::from(k))).unwrap();
                assert!(to < light && light < last, "{light}");
                assert_eq!(wall.next(at(from)), Some(Duration::ZERO));
                last = light;
            }
            assert_eq!(seen(&mut wall, at(from + 0.5)), Some(to));
            assert_eq!(seen(&mut wall, at(from + 0.6)), None);
            last = to;
        }
        assert_eq!(wall.next(at(9.0)), None);
        // Whoever looks only now sees where it has come to.
        wall.takes("a", grey(0.75), at(20.0));
        seen(&mut wall, at(21.0));
        assert_eq!(seen(&mut wall, at(30.0)), Some(0.0));
    }

    /// FALLBACK-04, FALLBACK-08: from a quarter of a second on it fades back as long as it was without a picture, at most half
    /// a second, whatever the reason. A picture that comes sooner is there at once.
    #[test]
    fn a_wall_fades_back_as_long_as_the_picture_was_missing() {
        let of = |comes: f64| {
            let (mut wall, begun) = wall(Mode::Develop, None);
            wall.takes("a", grey(0.0), begun);
            seen(&mut wall, begun);
            let mut now = begun + seconds(comes);
            wall.takes("a", grey(1.0), now);
            let mut ticks = 1;
            while seen(&mut wall, now) != Some(1.0) {
                now += TICK;
                // The program goes on, and its pictures shine through.
                wall.takes("a", grey(1.0), now);
                ticks += 1;
            }
            ticks
        };
        let tick = TICK.as_secs_f64();
        for comes in [tick, 1.5 * tick, 0.1, 0.2, 0.249] {
            assert_eq!(of(comes), 1, "{comes}");
        }
        assert!((14..=16).contains(&of(0.25)));
        assert!((29..=31).contains(&of(10.0)));
    }

    /// FALLBACK-08, FALLBACK-14: where a chain does not begin with the last picture, that one is seen until something is
    /// missing, also of a program that gives only ten in a second. Then the wall fades to what the chain begins with.
    #[test]
    fn a_picture_is_seen_until_something_is_missing() {
        for missing in [None, Some(Seen::Still(None))] {
            let before = step(Seen::Last, Some(MISSING.as_secs_f64()));
            let chain = missing.into_iter().chain([Seen::Black]);
            let chain = chain.map(|shows| step(shows, None));
            let chain = [before].into_iter().chain(chain).collect();
            let (mut wall, begun) = wall(Mode::Show, Some(chain));
            let (mut now, apart) = (begun, seconds(0.1));
            for _ in 0..10 {
                now += apart;
                wall.takes("a", grey(0.75), now);
                assert_eq!(seen(&mut wall, now), Some(0.75));
                let half = now + apart / 2;
                assert_eq!(seen(&mut wall, half), None);
                assert_eq!(wall.next(half), Some(MISSING - apart / 2));
            }
            let light = seen(&mut wall, now + MISSING + seconds(0.25)).unwrap();
            assert!(0.0 < light && light < 0.75, "{light}");
            assert_eq!(seen(&mut wall, now + MISSING + FADE), Some(0.0));
            wall.takes("a", grey(0.75), now + seconds(5.0));
            let light = seen(&mut wall, now + seconds(5.0)).unwrap();
            assert!(0.0 < light && light < 0.375, "{light}");
        }
    }

    /// FALLBACK-08: no clock is exact. Where each picture comes a little earlier or later than its tick, the wall shows all of
    /// it whenever someone looks.
    #[test]
    fn a_picture_that_comes_a_little_late_is_seen_whole() {
        let chain = vec![
            step(Seen::Last, Some(MISSING.as_secs_f64())),
            step(Seen::Black, None),
        ];
        let (mut wall, begun) = wall(Mode::Show, Some(chain));
        wall.takes("a", grey(0.0), begun);
        seen(&mut wall, begun);
        for k in 1..60u32 {
            let shifts = [0, 500, 12_000, 3000].map(Duration::from_micros);
            let now = begun + TICK * k + shifts[k as usize % 4];
            wall.takes("a", grey(1.0), now);
            assert_eq!(seen(&mut wall, now), Some(1.0), "{k}");
            let mut looks = now;
            while let Some(after) = wall.next(looks).filter(|_| looks < now + TICK) {
                looks += after.max(Duration::from_millis(1));
                let light = (looks < now + TICK).then(|| seen(&mut wall, looks));
                assert_eq!(light.flatten(), None, "{k}");
            }
        }
    }

    /// FALLBACK-07, FALLBACK-08: a picture that comes while the wall still fades away from the last one begins where the
    /// wall is now, and it takes as long as the wall was without one. One that comes sooner is there at once.
    #[test]
    fn a_wall_turns_back_where_it_is() {
        let chain = || vec![step(Seen::Last, Some(0.1)), step(Seen::Black, None)];
        let (mut soon, begun) = wall(Mode::Show, Some(chain()));
        soon.takes("a", grey(0.5), begun);
        seen(&mut soon, begun);
        let light = seen(&mut soon, begun + seconds(0.2)).unwrap();
        assert!(0.0 < light && light < 0.5, "{light}");
        soon.takes("a", grey(1.0), begun + seconds(0.21));
        assert_eq!(seen(&mut soon, begun + seconds(0.21)), Some(1.0));
        let (mut wall, begun) = wall(Mode::Show, Some(chain()));
        wall.takes("a", grey(0.5), begun);
        seen(&mut wall, begun);
        let mut now = begun;
        let mut last = 0.5;
        while now < begun + seconds(0.28) {
            now += TICK;
            last = seen(&mut wall, now).unwrap_or(last);
        }
        assert!(0.0 < last && last < 0.5, "{last}");
        let came = now;
        while last < 1.0 {
            wall.takes("a", grey(1.0), now);
            let light = seen(&mut wall, now).unwrap();
            assert!(last < light && light < last + 0.1, "{last} {light}");
            (last, now) = (light, now + TICK);
        }
        let took = now - came;
        assert!(seconds(0.2) < took && took < seconds(0.3), "{took:?}");
    }

    /// FALLBACK-05: a program that begins on the wall of another one has given no picture yet, and its chain counts from
    /// then on.
    #[test]
    fn another_program_begins_on_a_black_wall() {
        let chain = || vec![step(Seen::Last, Some(2.0)), step(still(0.5), None)];
        let (mut wall, begun) = wall(Mode::Show, Some(chain()));
        let at = |time: f64| begun + seconds(time);
        assert_eq!(wall.sees(), None);
        wall.takes("a", grey(1.0), begun);
        assert_eq!(seen(&mut wall, begun), Some(1.0));
        assert_eq!(wall.sees(), Some((4, 2)));
        wall.begins(at(1.0));
        let version = wall.is_for_another().unwrap();
        wall.has(version, &outputs([("b", Some(chain()))]));
        assert_eq!(wall.sees(), None);
        let light = seen(&mut wall, at(1.25)).unwrap();
        assert!(0.0 < light && light < 1.0, "{light}");
        assert_eq!(seen(&mut wall, at(1.5)), Some(0.0));
        assert_eq!(seen(&mut wall, at(2.9)), None);
        assert_eq!(seen(&mut wall, at(3.5)), Some(0.5));
        assert_eq!(wall.sees(), Some((4, 2)));

        // The wall was without a picture also before that show began, so it fades to the first one.
        wall.begins(at(5.0));
        wall.takes("b", grey(1.0), at(5.0));
        let light = seen(&mut wall, at(5.0)).unwrap();
        assert!(0.5 < light && light < 0.6, "{light}");
        assert_eq!(seen(&mut wall, at(5.5)), Some(1.0));
    }

    /// FALLBACK-09: how bright it is before and after half a minute without a picture.
    #[test]
    fn a_wall_goes_by_its_mode() {
        for (mode, has_a_chain, lights) in [
            (Mode::Develop, true, [1.0, 1.0]),
            (Mode::Develop, false, [1.0, 1.0]),
            (Mode::Rehearsal, true, [0.5, 0.5]),
            (Mode::Rehearsal, false, [1.0, 1.0]),
            (Mode::Show, true, [0.5, 0.5]),
            (Mode::Show, false, [1.0, 1.0]),
            (Mode::Installation, true, [0.5, 0.5]),
            (Mode::Installation, false, [1.0, 0.0]),
        ] {
            let chain = vec![step(Seen::Last, Some(2.0)), step(still(0.5), None)];
            let (mut wall, begun) = wall(mode, has_a_chain.then_some(chain));
            wall.takes("a", grey(1.0), begun);
            let mut light = seen(&mut wall, begun).unwrap();
            for (after, expected) in [29.9, 60.0].into_iter().zip(lights) {
                light = seen(&mut wall, begun + seconds(after)).unwrap_or(light);
                assert_eq!(light, expected, "{mode:?} {has_a_chain} {after}");
            }
        }
    }

    /// FALLBACK-05: it is black until the first picture comes, and after its time goes on in the chain.
    #[test]
    fn a_wall_is_black_before_the_first_picture() {
        let chain = vec![step(Seen::Last, Some(2.0)), step(still(0.5), None)];
        let (mut wall, begun) = wall(Mode::Show, Some(chain));
        let before = seen(&mut wall, begun + seconds(1.9));
        assert!(before.is_none_or(|light| light == 0.0));
        let light = seen(&mut wall, begun + seconds(2.2)).unwrap();
        assert!(0.0 < light && light < 0.5, "{light}");
        assert_eq!(seen(&mut wall, begun + seconds(3.0)), Some(0.5));
    }

    /// CUE-49: black, whatever the program gives or stands behind its `:fallback`, and behind it what would be there
    /// without.
    #[test]
    fn a_wall_is_black_as_long_as_panic_is_on() {
        let chain = vec![step(Seen::Last, Some(2.0)), step(still(0.5), None)];
        let (mut wall, begun) = wall(Mode::Show, Some(chain));
        wall.takes("a", grey(1.0), begun);
        assert_eq!(seen(&mut wall, begun), Some(1.0));
        wall.is_put_out(true);
        assert_eq!(seen(&mut wall, begun + seconds(0.5)), Some(0.0));
        wall.takes("a", grey(0.75), begun + seconds(1.0));
        for at in [1.0, 2.0, 3.5, 6.0] {
            let light = seen(&mut wall, begun + seconds(at));
            assert!(light.is_none_or(|light| light == 0.0), "{at}: {light:?}");
        }
        wall.is_put_out(false);
        assert_eq!(seen(&mut wall, begun + seconds(6.5)), Some(0.5));
        wall.is_put_out(true);
        wall.begins(begun + seconds(7.0));
        wall.takes("a", grey(1.0), begun + seconds(8.0));
        assert_eq!(seen(&mut wall, begun + seconds(9.0)), Some(1.0));
    }

    /// DEVICE-63, FALLBACK-01: of two outputs each has its own picture and its own chain, and a wall in front of one goes by
    /// that before it was given something.
    #[test]
    fn a_wall_stands_in_front_of_its_output() {
        let begun = Instant::now();
        let mut first = Wall::new(Mode::Show, Size::Of(4, 2), begun);
        let version = first.is_for_another().unwrap();
        let of = |light| Some(vec![step(Seen::Last, Some(1.0)), step(still(light), None)]);
        first.has(version, &outputs([("a", of(0.25)), ("b", of(0.5))]));
        first.takes("a", grey(1.0), begun);
        let mut second = first.beside("b");
        assert_eq!((second.output(), second.first()), (None, Some("b")));
        assert_eq!(seen(&mut second, begun + seconds(2.0)), Some(0.5));
        assert_eq!(seen(&mut first, begun + seconds(2.0)), Some(0.25));
        second.takes("b", grey(0.75), begun + seconds(3.0));
        assert_eq!(seen(&mut second, begun + seconds(3.6)), Some(0.75));
        assert_eq!((second.output(), first.output()), (Some("b"), Some("a")));
    }

    /// Reading the files of a version can take longer than reading those of the next one.
    #[test]
    fn the_last_version_counts() {
        let (mut wall, begun) = wall(Mode::Show, None);
        wall.takes("a", grey(1.0), begun);
        let of = |shows| outputs([("a", Some(vec![step(shows, None)]))]);
        let [first, second] = [(); 2].map(|()| wall.is_for_another().unwrap());
        wall.has(second, &of(still(0.5)));
        wall.has(first, &of(Seen::Black));
        assert_eq!(seen(&mut wall, begun + seconds(1.0)), Some(0.5));
    }
}
