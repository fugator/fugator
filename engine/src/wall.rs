//! What an output for a picture shows on the wall: the last picture, and once nothing new has come for so long, what
//! stands behind its `:fallback` (FALLBACK-01 to FALLBACK-09). Whoever has a window asks here what is to be seen. That
//! goes on while the program does not compute, and after it has ended.

use std::sync::Arc;
use std::time::{Duration, Instant};

use crate::device::Shows;
use crate::disk::still;
use crate::fallback::{self, Of, Shown, Step};
use crate::mode::Mode;
use crate::picture::Picture;
use crate::project::Project;
use crate::read::apart;
use crate::{Finding, Size, module, read_as_far, version};

/// How long it fades from one step to the next, and at most back to the pictures of the program (FALLBACK-07,
/// FALLBACK-08).
const FADE: Duration = Duration::from_millis(500);
/// How long a tick of `main` lasts, and so how long a picture stands before the output is without one (FALLBACK-08).
const TICK: Duration = Duration::from_nanos(1_000_000_000 / 60);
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

/// The outputs for a picture that a program has, each with its chain if it has one, and the pictures of the files in it.
#[derive(Clone, Debug)]
pub struct Outputs(Vec<(String, Option<Vec<Step<Seen>>>)>);

impl Outputs {
    /// Those of this program, whose picture has this size; none where it has an error or the engine stops at it. It checks
    /// the program and reads the files, so it takes a while.
    pub fn of(project: &Project, size: Size) -> Option<Outputs> {
        let text = project.text();
        let read = read_as_far(text).ok()?.ok()?;
        let pairs = apart::Names::of(&read);
        let read = read.with_pairs_apart(&pairs);
        let written = module::read(text, &read, None).ok()?;
        let version = version(text, &read, &written, size, None).ok()?;
        let has_an_error = version.checked.findings.iter().any(Finding::is_error);
        if has_an_error {
            return None;
        }
        let shows = |shown: Shown| match shown {
            Shown::Still(file) => Seen::Still(still(project, &file, size).map(Arc::new)),
            Shown::Black => Seen::Black,
            Shown::Last | Shown::Value(_) => Seen::Last,
        };
        let sinks = version.scoped.outside.sinks.iter();
        let pictures = sinks.filter(|sink| sink.shows == Shows::Picture);
        let outputs = pictures.map(|sink| {
            let written = sink.fallback;
            let chain = written.and_then(|of| fallback::chain(&version.tree, of, Of::Picture));
            let steps = chain.map(|chain| {
                let steps = chain.into_iter().map(|step| Step {
                    shows: shows(step.shows),
                    lasts: step.lasts,
                });
                steps.collect()
            });
            (sink.name.clone(), steps)
        });
        Some(Outputs(outputs.collect()))
    }
}

/// The wall in front of an output.
#[derive(Debug)]
pub struct Wall {
    mode: Mode,
    /// How large the picture of the program is.
    size: Size,
    outputs: Outputs,
    /// How often it was said that the program has other outputs.
    versions: u64,
    /// The output that it shows, once one was given something.
    output: Option<String>,
    last: Option<Picture>,
    /// When the last picture came, or when the show began.
    since: Instant,
    shows: Seen,
    /// What it showed when it was looked at last.
    seen: Option<Picture>,
    fade: Option<Fade>,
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
            outputs: Outputs(Vec::new()),
            versions: 0,
            output: None,
            last: None,
            since: now,
            shows: Seen::Last,
            seen: None,
            fade: None,
            is_new: false,
        }
    }

    /// The show of a program begins now. It has given no picture yet, so its wall is black (FALLBACK-05), to which it
    /// fades from what is still to be seen of the program before.
    pub fn begins(&mut self, now: Instant) {
        self.outputs = Outputs(Vec::new());
        (self.output, self.last, self.shows) = (None, None, Seen::Last);
        (self.since, self.is_new) = (now, self.seen.is_some());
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

    /// The program has these outputs, unless there is a later version of it.
    pub fn has(&mut self, version: u64, outputs: Outputs) {
        if version == self.versions {
            self.outputs = outputs;
        }
    }

    /// A tick has given this output a picture.
    pub fn takes(&mut self, output: &str, picture: Picture, now: Instant) {
        // Whether the tick was late or those before it gave none makes no difference (FALLBACK-04).
        let since = now.saturating_duration_since(self.since);
        let lasts = since.saturating_sub(TICK).min(FADE);
        let fading = self.fade.as_ref();
        let left = fading.map(|fade| (fade.begun + fade.lasts).saturating_duration_since(now));
        if let Some(from) = self
            .seen
            .clone()
            .filter(|_| lasts > left.unwrap_or_default())
        {
            let begun = now;
            self.fade = Some(Fade { from, begun, lasts });
        }
        if self.output.as_deref() != Some(output) {
            self.output = Some(output.to_string());
        }
        (self.last, self.shows) = (Some(picture), Seen::Last);
        (self.since, self.is_new) = (now, true);
    }

    /// How large the picture is that is to be seen; none as long as nothing is but the black before the first one.
    pub fn sees(&self) -> Option<(u32, u32)> {
        match (&self.shows, &self.last) {
            (Seen::Still(Some(still)), _) => Some(still.size()),
            (Seen::Last, None) => None,
            _ => Some(self.sides()),
        }
    }

    /// What is to be seen now, if that is something else than at the last look; [`Wall::is_seen`] is to hear of it.
    pub fn looks(&mut self, now: Instant) -> Option<Look> {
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
        self.step(now).2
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
        // Also where the chain begins with something else, a picture is seen as long as the output is not without one.
        if self.last.is_some() && since < TICK && !matches!(shows, Seen::Last) {
            return (Seen::Last, since, Some(TICK - since));
        }
        let step = step.filter(|&k| k + 1 < chain.len());
        let lasts = step.and_then(|k| chain[k].lasts);
        (shows, held, lasts.map(|lasts| lasts.saturating_sub(held)))
    }

    /// The chain of its output, or of the first one before one was given something (FALLBACK-09).
    fn chain(&self) -> Vec<Step<Seen>> {
        let stays = |lasts| Step {
            shows: Seen::Last,
            lasts,
        };
        let mut outputs = self.outputs.0.iter();
        let is_it = |(name, _): &&(String, _)| self.output.as_ref().is_none_or(|of| of == name);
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
    use super::*;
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

    /// A wall in this mode whose output `a` has this chain, and when its show began.
    fn wall(mode: Mode, chain: Option<Vec<Step<Seen>>>) -> (Wall, Instant) {
        let begun = Instant::now();
        let mut wall = Wall::new(mode, Size::Of(4, 2), begun);
        if let Some(version) = wall.is_for_another() {
            let outputs = Outputs(vec![("a".to_string(), chain), ("b".to_string(), None)]);
            wall.has(version, outputs);
        }
        (wall, begun)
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

    /// FALLBACK-04, FALLBACK-08: it fades back as long as it was without a picture, at most half a second, whatever the
    /// reason. After one tick without that is not to be seen.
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
        assert_eq!((of(tick), of(1.5 * tick), of(2.0 * tick)), (1, 1, 1));
        assert!((5..=7).contains(&of(7.0 * tick)));
        assert!((29..=31).contains(&of(10.0)));
    }

    /// FALLBACK-08: where a chain does not begin with the last picture, the pictures that come in time are seen all the
    /// same, and once none comes it fades to what the chain begins with.
    #[test]
    fn a_picture_is_seen_for_its_tick() {
        for missing in [None, Some(Seen::Still(None))] {
            let chain = missing.into_iter().chain([Seen::Black]);
            let chain = chain.map(|shows| step(shows, None)).collect();
            let (mut wall, begun) = wall(Mode::Show, Some(chain));
            let mut now = begun;
            for _ in 0..10 {
                now += TICK;
                wall.takes("a", grey(0.75), now);
                assert_eq!(seen(&mut wall, now), Some(0.75));
                let half = now + TICK / 2;
                assert_eq!(seen(&mut wall, half), None);
                assert_eq!(wall.next(half), Some(TICK - TICK / 2));
            }
            let light = seen(&mut wall, now + seconds(0.25)).unwrap();
            assert!(0.0 < light && light < 0.75, "{light}");
            assert_eq!(seen(&mut wall, now + seconds(0.5)), Some(0.0));
            wall.takes("a", grey(0.75), now + seconds(5.0));
            let light = seen(&mut wall, now + seconds(5.0)).unwrap();
            assert!(0.0 < light && light < 0.375, "{light}");
        }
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
        wall.has(version, Outputs(vec![("b".to_string(), Some(chain()))]));
        assert_eq!(wall.sees(), None);
        let light = seen(&mut wall, at(1.25)).unwrap();
        assert!(0.0 < light && light < 1.0, "{light}");
        assert_eq!(seen(&mut wall, at(1.5)), Some(0.0));
        assert_eq!(seen(&mut wall, at(2.9)), None);
        assert_eq!(seen(&mut wall, at(3.5)), Some(0.5));
        assert_eq!(wall.sees(), Some((4, 2)));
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

    /// Reading the files of a version can take longer than reading those of the next one.
    #[test]
    fn the_last_version_counts() {
        let (mut wall, begun) = wall(Mode::Show, None);
        wall.takes("a", grey(1.0), begun);
        let outputs = |shows| {
            let chain = Some(vec![step(shows, None)]);
            Outputs(vec![("a".to_string(), chain)])
        };
        let [first, second] = [(); 2].map(|()| wall.is_for_another().unwrap());
        wall.has(second, outputs(still(0.5)));
        wall.has(first, outputs(Seen::Black));
        assert_eq!(seen(&mut wall, begun + seconds(1.0)), Some(0.5));
    }
}
