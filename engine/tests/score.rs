//! Relations between the text of a `Timeline` and its score, and between the score and its places. Nowhere stands here
//! what a program gives: a score is what the text says, whether or not it runs.

use fugator::graph::drawing::{Mark, Piece, Step, Way, drawing};
use fugator::graph::put::New;
use fugator::graph::score::{Score, told};
use fugator::graph::slide::{Goal, Part};
use fugator::graph::timeline::{Ease, Goes, Stretch, Timeline, Track};
use fugator::graph::{Graph, Inside, Layout, Point, Rect, of_text};

/// How many scores the tests are held against.
const SCORES: usize = 500;

/// How far two places may lie from one another that are the same.
const NEAR: f64 = 0.001;

struct Chance(u64);

impl Chance {
    fn below(&mut self, n: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        (self.0 >> 33) as usize % n
    }
}

/// What is written in a track: the time of each Key with its value, or of each Clip with where it ends, if the text says
/// that, and how long it takes to come.
enum Written {
    Keys(Vec<(f64, f64)>),
    Clips(Vec<(f64, Option<f64>, f64)>),
}

/// A time by chance as one writes it, and its seconds.
fn time(chance: &mut Chance, seconds: usize) -> (String, f64) {
    let part = [0, 0, 0, 5][chance.below(4)];
    let of = seconds as f64 + f64::from(part) / 10.0;
    let text = match chance.below(3) {
        0 => format!("{seconds}.{part}"),
        1 if seconds >= 3600 => told(of),
        _ => format!("{}:{:02}.{part}", seconds / 60, seconds % 60),
    };
    (text, of)
}

/// Times that do not grow less, as a track has them (LINE-06).
fn times(chance: &mut Chance, long: usize) -> Vec<(String, f64)> {
    let some = 0..=chance.below(5);
    let times = some.map(|_| {
        let seconds = chance.below(long);
        time(chance, seconds)
    });
    let mut times: Vec<(String, f64)> = times.collect();
    times.sort_by(|(_, a), (_, b)| a.total_cmp(b));
    times
}

/// The sources of the Clips by chance. A character of some scripts is as wide as two others.
const SOURCES: [&str; 4] = ["film", "film", "ein-langer-name", "漢字漢字"];

/// A `Timeline` by chance, with what is written in its tracks, its loops and its markers.
fn timeline(chance: &mut Chance) -> (String, Vec<Written>, Vec<[f64; 2]>, Vec<f64>) {
    let long = [4, 90, 400, 9000][chance.below(4)];
    let mut text = "(Timeline stueck".to_string();
    let mut tracks = Vec::new();
    for number in 0..=chance.below(4) {
        text += &format!("\n  (Track t{number}");
        let times = times(chance, long);
        if chance.below(2) == 0 {
            let mut keys = Vec::new();
            for (at, of) in times {
                let value = chance.below(40) as f64 / 8.0 - 1.0;
                // Beside a `Float` one without a point is one, too (LINE-07).
                let is_short = value.fract() == 0.0 && chance.below(2) == 0;
                let written = if is_short {
                    format!("{value}")
                } else {
                    format!("{value:?}")
                };
                let ease = ["", " :ease :in", " :ease :out", " :ease :in-out"][chance.below(4)];
                text += &format!(" (Key {at} {written}{ease})");
                keys.push((of, value));
            }
            tracks.push(Written::Keys(keys));
        } else {
            let mut clips = Vec::new();
            for (at, of) in times {
                let source = SOURCES[chance.below(SOURCES.len())];
                text += &format!(" (Clip {source} {at}");
                let mut until = None;
                if chance.below(2) == 0 {
                    let later = of as usize + 1 + chance.below(long);
                    let (at, of) = time(chance, later);
                    text += &format!(" :until {at}");
                    until = Some(of);
                }
                let fade = chance.below(3) as f64 / 2.0;
                if fade > 0.0 {
                    text += &format!(" :fade-in {fade:?}");
                }
                if chance.below(3) == 0 {
                    text += &format!(" :from {}", ["0:00.04", "90", "1:02:03"][chance.below(3)]);
                }
                text += ")";
                clips.push((of, until, fade));
            }
            tracks.push(Written::Clips(clips));
        }
        text += ")";
    }
    let mut loops = Vec::new();
    for _ in 0..chance.below(3) {
        let from = chance.below(long);
        let to = from + 1 + chance.below(long);
        let ((a, from), (b, to)) = (time(chance, from), time(chance, to));
        text += &format!("\n  (Loop {a} {b})");
        loops.push([from, to]);
    }
    let mut markers = Vec::new();
    for number in 0..chance.below(4) {
        let at = chance.below(long);
        let (at, of) = time(chance, at);
        text += &format!("\n  (Marker m{number} {at})");
        markers.push(of);
    }
    (text + ")", tracks, loops, markers)
}

fn score(graph: &Graph) -> (usize, &Timeline) {
    let nodes = graph.nodes.iter().enumerate();
    let mut found = nodes.filter_map(|(k, node)| match &node.opens {
        Some(Inside::Timeline(timeline)) => Some((k, timeline)),
        _ => None,
    });
    let one = found.next().expect("a score");
    assert!(found.next().is_none());
    one
}

/// Each part of a `Timeline` stands in its score once, in the order of the text and at its time (LINE-01, LINE-03), and
/// nothing is left beside it.
#[test]
fn each_part_is_there_once() {
    let mut chance = Chance(3);
    for _ in 0..SCORES {
        let (text, tracks, loops, markers) = timeline(&mut chance);
        let graph = of_text(&text).expect("a text");
        let (_, timeline) = score(&graph);
        assert_eq!(timeline.others, [""; 0], "{text}");
        assert_eq!(timeline.tracks.len(), tracks.len(), "{text}");
        let is_at = |a: f64, b: f64| (a - b).abs() < NEAR;
        for (number, (track, written)) in timeline.tracks.iter().zip(&tracks).enumerate() {
            assert_eq!(track.name, format!("t{number}"));
            assert!(text[track.range.clone()].starts_with(&format!("(Track t{number} ")));
            match written {
                Written::Keys(keys) => {
                    assert!(track.clips.is_empty() && track.keys.len() == keys.len());
                    for (key, &(at, value)) in track.keys.iter().zip(keys) {
                        assert!(is_at(key.at, at), "{at} in {text}");
                        assert_eq!(key.number, Some(value), "{text}");
                        assert!(text[key.range.clone()].starts_with("(Key "));
                    }
                }
                Written::Clips(clips) => {
                    assert!(track.keys.is_empty() && track.clips.len() == clips.len());
                    // LINE-15: without an end of its own until the next one has come, and the last without end.
                    let nexts = clips.iter().skip(1).map(|(at, _, fade)| Some(at + fade));
                    let nexts = nexts.chain([None]);
                    for ((clip, &(at, until, fade)), next) in
                        track.clips.iter().zip(clips).zip(nexts)
                    {
                        assert!(is_at(clip.from, at), "{at} in {text}");
                        assert!(is_at(clip.fade_in, fade));
                        match (clip.until, until.or(next)) {
                            (Some(is), Some(ought)) => assert!(is_at(is, ought), "{text}"),
                            (is, ought) => assert_eq!(is, ought, "{text}"),
                        }
                    }
                }
            }
        }
        let is: Vec<[f64; 2]> = timeline.loops.iter().map(|of| [of.from, of.to]).collect();
        assert_eq!(is, loops, "{text}");
        let is: Vec<f64> = timeline.markers.iter().map(|of| of.at).collect();
        assert_eq!(is, markers, "{text}");
    }
}

fn is_in(of: &Rect, at: &Rect) -> bool {
    let beside = at.x - NEAR <= of.x && of.x + of.width <= at.x + at.width + NEAR;
    beside && at.y - NEAR <= of.y && of.y + of.height <= at.y + at.height + NEAR
}

fn lie_on(a: &Rect, b: &Rect) -> bool {
    let beside = a.x + NEAR < b.x + b.width && b.x + NEAR < a.x + a.width;
    beside && a.y + NEAR < b.y + b.height && b.y + NEAR < a.y + a.height
}

/// A later time stands farther to the right, the same time at the same place in each track, and a larger number higher.
/// Two Clips lie on one another in no row, and no row on another.
#[test]
fn everything_stands_at_its_time() {
    let mut chance = Chance(11);
    for _ in 0..SCORES {
        let (text, ..) = timeline(&mut chance);
        let graph = of_text(&text).expect("a text");
        let (node, timeline) = score(&graph);
        let layout = Layout::of(&graph);
        let (at, of) = layout.score(node).expect("it is open");
        let whole = Rect {
            x: at.x,
            y: at.y,
            width: of.width,
            height: of.height,
        };
        assert!(is_in(&whole, &layout.boxes[node]), "{text}");
        assert_eq!(of.rows.len(), timeline.tracks.len());
        for (k, row) in of.rows.iter().enumerate() {
            assert!(row.x + row.width <= of.width && row.y + row.height <= of.height);
            assert!(
                of.rows[..k].iter().all(|other| !lie_on(row, other)),
                "{text}"
            );
        }
        for (k, track) in timeline.tracks.iter().enumerate() {
            stand_right(&text, of, track, k, timeline.end);
        }
        let is_there = |x: f64, time: f64| (x - of.x_of(time)).abs() < NEAR;
        for (marker, at) in timeline.markers.iter().zip(&of.markers) {
            assert!(is_there(at.x, marker.at), "{text}");
        }
        for (stretch, bar) in timeline.loops.iter().zip(&of.loops) {
            assert!(is_there(bar.x, stretch.from), "{text}");
            assert!(bar.width >= 1.0 && bar.y < of.rows[0].y);
        }
        let mut times: Vec<f64> = timeline.markers.iter().map(|of| of.at).collect();
        times.sort_by(f64::total_cmp);
        assert!(
            times
                .windows(2)
                .all(|t| t[0] == t[1] || of.x_of(t[0]) < of.x_of(t[1]))
        );
        let head = of.head(timeline.end);
        assert!(is_there(head.from.x, timeline.end));
    }
}

fn stand_right(text: &str, of: &Score, track: &Track, k: usize, end: f64) {
    let is_there = |x: f64, time: f64| (x - of.x_of(time)).abs() < NEAR;
    let row = &of.rows[k];
    for (n, (key, at)) in track.keys.iter().zip(&of.keys[k]).enumerate() {
        assert!(is_there(at.x, key.at), "{text}");
        assert!(row.y < at.y && at.y < row.y + row.height, "{text}");
        for (other, there) in track.keys[..n].iter().zip(&of.keys[k]) {
            assert_eq!(other.number < key.number, at.y + NEAR < there.y, "{text}");
        }
    }
    for (n, (clip, bar)) in track.clips.iter().zip(&of.clips[k]).enumerate() {
        assert!(is_there(bar.x, clip.from), "{text}");
        let right = bar.x + bar.width;
        match clip.until {
            Some(until) if until > clip.from => assert!(is_there(right, until) || bar.width == 1.0),
            Some(_) => assert!(bar.width == 1.0),
            None => assert!(right > of.x_of(end), "{text}"),
        }
        assert!(row.y <= bar.y && bar.y + bar.height <= row.y + row.height + NEAR);
        // A Clip that takes no time is as wide as a line all the same.
        let has_time = |clip: &fugator::graph::timeline::Clip| {
            clip.until
                .is_none_or(|until| of.x_of(until) - of.x_of(clip.from) > 1.0)
        };
        for (other, there) in track.clips[..n].iter().zip(&of.clips[k]) {
            let count = has_time(clip) && has_time(other);
            assert!(!count || !lie_on(bar, there), "{text}");
        }
    }
}

/// What is written in another way than the rules say has no place in time and is seen all the same, and what stands
/// beside it is where it was (LINE-04, LINE-05, LINE-29).
#[test]
fn nothing_is_lost() {
    let good = "(Track wind (Key 0:10 0.5))";
    let others = [
        "(Track licht (Key lost 1.0))",
        "(Track licht (Key 1:2 lost))",
        "(Track licht (Key 0:10 0.0 :ease :lost))",
        "(Track licht (Key 0:10 0.0 :ease))",
        "(Track licht (Clip film 0:10 :until lost))",
        "(Track licht (Clip film 90:61 lost))",
        "(Track licht lost)",
        "(Track (lost) (Key 0:10 0.0))",
        "(Track licht (Key 0:10 0.0 :curve lost))",
        "(Track licht (Key 0:10 0.0 :ease :in :ease :out lost))",
        "(Track licht (Key 0:10 0.0 :ease :in :ease :lost))",
        "(Track licht (Clip film 0:10 :volume lost))",
        "(Track licht (Clip film 0:10 :from lost))",
        "(Track licht (Clip film 0:10 :until 0:20 :until lost))",
        "(Track licht (Clip lost 0:10 :until 0:20 :fade-in -1.0))",
        "(Track licht (Clip lost 0:10 :until 0:20 :fade-out -1.0))",
        "(Track licht (Clip lost 0:10 :fade-out 1.0))",
        "(Track licht (Clip lost 0:10 :fade-out 0.0))",
        "(Track licht (Clip film 0:10 :until 0:20 :from 0:30 :fade-in 1.0 :fade-out lost))",
        "(Track licht (Clip \"lost.mp4\" 0:10))",
        // LINE-05: a track has either of them.
        "(Track licht (Key 0:10 0.0) (Clip lost 0:20))",
        "(Track licht (Clip film 0:10) (Key 0:20 lost))",
        // LINE-06: a later one stands behind an earlier one.
        "(Track licht (Clip film 0:10) (Clip lost 0:05))",
        "(Track licht (Key 0:10 0.0) (Key 0:05 lost) (Key 0:10 1.0))",
        "(Track 7 (Key 0:10 lost))",
        "(Track lost)",
        "(Marker 7 lost)",
        "(Loop 0:10 lost)",
        "(Loop lost)",
        "(Marker 0:10 lost)",
        "(Marker lost)",
        "(lost 1 2)",
        "lost",
    ];
    for other in others {
        let text = format!("(Timeline stueck {other} {good})");
        let graph = of_text(&text).expect("a text");
        let (node, timeline) = score(&graph);
        let is_one = timeline.others.len() == 1;
        assert!(is_one, "{:?} in {text}", timeline.others);
        assert!(other.contains(":ease)") || timeline.others[0].contains("lost"));
        let wind = timeline.tracks.last().expect("the track beside it");
        assert_eq!((wind.name.as_str(), wind.keys.len()), ("wind", 1));
        assert!(Layout::of(&graph).score(node).is_some());
    }
    // A time that is too long for any scale, and one of which only the digits are many.
    for time in [
        "9".repeat(400),
        format!("0:{}", "0".repeat(400)),
        "0".repeat(400),
    ] {
        let text = format!("(Timeline stueck {good} (Marker weit {time}))");
        let graph = of_text(&text).expect("a text");
        let (node, _) = score(&graph);
        let layout = Layout::of(&graph);
        let (_, of) = layout.score(node).expect("it is open");
        assert!(of.width.is_finite() && of.height.is_finite());
    }
}

/// What one has not written to its end takes nothing with it that stands beside it (LINE-04): before it lies a Clip of
/// which nobody knows yet where it ends, and so not where it goes out.
#[test]
fn an_unfinished_one_goes_alone() {
    let track = |rest: &str| {
        let text = format!("(Timeline s (Track v (Clip a 0:00 :fade-out 2.0){rest}))");
        let graph = of_text(&text).expect("a text");
        let (of, marks) = marks(&graph);
        let (_, timeline) = score(&graph);
        let clips = timeline.tracks[0].clips.len();
        let slopes = lines(&of, &marks, 0).len();
        (clips, timeline.others.clone(), slopes)
    };
    assert_eq!(track(" (Clip b 0:04)"), (2, Vec::new(), 1));
    assert_eq!(
        track(" (Clip b 0:4)"),
        (1, vec!["v: (Clip b 0:4)".into()], 0)
    );
    // LINE-20: behind the last one nothing comes at which it could end.
    assert_eq!(
        track(""),
        (0, vec!["v: (Clip a 0:00 :fade-out 2.0)".into()], 0)
    );
}

/// The marks of the score that is the first node of this graph, and the places in it as they lie on the sheet.
fn marks(graph: &Graph) -> (Score, Vec<Mark>) {
    let layout = Layout::of(graph);
    let (node, _) = score(graph);
    let (at, of) = layout.score(node).expect("it is open");
    let whole = layout.boxes[node];
    let steps = drawing(graph, &layout).into_iter();
    let marks = steps.filter_map(|step| match step {
        Step::Mark(mark) => Some(mark),
        _ => None,
    });
    let is_there = |x: f64, y: f64| {
        let is_below = at.y <= y && y <= whole.y + whole.height;
        is_below && whole.x <= x && x <= whole.x + whole.width
    };
    let marks = marks.filter(|mark| match mark {
        Mark::Word(word) => is_there(word.at.x, word.at.y),
        Mark::Line(way, _) => is_there(way.from.x, way.from.y),
        _ => false,
    });
    let marks = marks.collect();
    let mut of = of.clone();
    of.width += at.x;
    let bars = of.clips.iter_mut().flatten();
    for of in bars.chain(&mut of.rows).chain(&mut of.loops) {
        (of.x, of.y) = (of.x + at.x, of.y + at.y);
    }
    for of in of.keys.iter_mut().flatten().chain(&mut of.markers) {
        (of.x, of.y) = (of.x + at.x, of.y + at.y);
    }
    (of, marks)
}

/// The words among them, each with the place it takes.
fn words(marks: &[Mark]) -> Vec<(Rect, &str)> {
    let words = marks.iter().filter_map(|mark| match mark {
        Mark::Word(word) => Some(word),
        _ => None,
    });
    let words = words.map(|word| {
        let columns = word
            .text
            .chars()
            .map(|c| if c < '\u{2E80}' { 1.0 } else { 2.0 });
        let width = columns.sum::<f64>() * word.letters.wide;
        let x = word.at.x - if word.is_the_end { width } else { 0.0 };
        let (y, height) = (word.at.y - 7.0, 8.0);
        let at = Rect {
            x,
            y,
            width,
            height,
        };
        (at, word.text.as_str())
    });
    words.collect()
}

/// None of these words goes over the edge or lies on another one.
fn stand_apart(text: &str, of: &Score, words: &[(Rect, &str)]) {
    for (k, (at, word)) in words.iter().enumerate() {
        assert!(at.x + at.width <= of.width + NEAR, "{word} in {text}");
        let mut others = words[..k].iter();
        let other = others.find(|(other, _)| lie_on(at, other));
        assert!(other.is_none(), "{word} on {other:?} in {text}");
    }
}

/// No word lies on another one or goes over the edge, and the line of no marker goes through a name above the tracks. A
/// Clip has its name with the time from which it plays as the text says it, or the beginning of that, where the next one
/// leaves room for it.
#[test]
fn each_word_can_be_read() {
    let mut chance = Chance(29);
    let (mut named, mut whole) = (0, 0);
    for _ in 0..SCORES {
        let (text, ..) = timeline(&mut chance);
        let graph = of_text(&text).expect("a text");
        let (_, timeline) = score(&graph);
        let (of, marks) = marks(&graph);
        let words = words(&marks);
        stand_apart(&text, &of, &words);
        let above = of.rows[0].y;
        for marker in &of.markers {
            let is_through = |at: &Rect| {
                let is_below = at.y > marker.y && at.y < above;
                is_below && at.x + NEAR < marker.x && marker.x + NEAR < at.x + at.width
            };
            let through = words.iter().find(|(at, _)| is_through(at));
            assert!(through.is_none(), "{through:?} in {text}");
        }
        for (track, bars) in timeline.tracks.iter().zip(&of.clips) {
            for (k, (clip, bar)) in track.clips.iter().zip(bars).enumerate() {
                let nexts = bars[k + 1..].iter().filter(|next| next.y == bar.y);
                let end = nexts.map(|next| next.x).fold(f64::INFINITY, f64::min);
                let written = &text[clip.range.clone()];
                let starts = written.split_once(":from ").map(|(_, of)| of);
                let starts = starts.map(|of| of.split([' ', ')']).next().unwrap());
                let name = match starts {
                    Some(starts) => format!("{} :from {starts}", clip.source),
                    None => clip.source.clone(),
                };
                let is_its = |(at, word): &&(Rect, &str)| {
                    let begin = word.trim_end_matches('…');
                    let is_there = at.x > bar.x && at.x < bar.x + 5.0;
                    let is_there = is_there && at.y > bar.y && at.y < bar.y + bar.height;
                    let is_all = *word == name || word.ends_with('…');
                    is_there && is_all && name.starts_with(begin)
                };
                let found = words.iter().find(is_its);
                assert!(found.is_some() || end - bar.x < 20.0, "{clip:?} in {text}");
                named += usize::from(found.is_some());
                whole += usize::from(found.is_some_and(|(_, word)| *word == name));
            }
        }
    }
    assert!(named > SCORES && whole * 10 > named * 9, "{named} {whole}");
}

/// The value of a Key stands beside its point, or the beginning of it where there is not more room, and that of the last
/// one is always whole.
#[test]
fn each_value_is_seen_where_it_has_room() {
    let values = [
        "0.5",
        "(Strophe :hell 0.5)",
        "(* 2.0 k)",
        "(漢字漢字 :hell 0.5)",
        "(Aus)",
    ];
    let mut chance = Chance(41);
    let (mut whole, mut cut) = (0, 0);
    for _ in 0..SCORES {
        let mut times: Vec<usize> = (0..=chance.below(7)).map(|_| chance.below(60)).collect();
        times.sort_unstable();
        let keys = times.iter().map(|at| {
            let value = values[chance.below(values.len())];
            format!(" (Key {at} {value})")
        });
        let text = format!("(Timeline s (Track t{}))", keys.collect::<String>());
        let graph = of_text(&text).expect("a text");
        let (_, timeline) = score(&graph);
        let (of, marks) = marks(&graph);
        let words = words(&marks);
        stand_apart(&text, &of, &words);
        let (row, points) = (&of.rows[0], &of.keys[0]);
        for (k, (key, at)) in timeline.tracks[0].keys.iter().zip(points).enumerate() {
            let is_its = |(of, word): &&(Rect, &str)| {
                let begin = word.trim_end_matches('…');
                let is_there = (of.x - at.x).abs() < 8.0 || (of.x + of.width - at.x).abs() < 8.0;
                let is_all = *word == key.value || word.ends_with('…');
                of.y > row.y && is_there && is_all && key.value.starts_with(begin)
            };
            // That of the one before may end here, too.
            let found = words.iter().filter(is_its);
            let found = found.max_by_key(|(_, word)| *word == key.value);
            let Some(next) = points.get(k + 1) else {
                assert!(found.is_some_and(|(_, word)| *word == key.value), "{text}");
                continue;
            };
            assert!(found.is_some() || next.x - at.x < 32.0, "{key:?} in {text}");
            whole += usize::from(found.is_some_and(|(_, word)| *word == key.value));
            cut += usize::from(found.is_some_and(|(_, word)| *word != key.value));
        }
    }
    assert!(whole > SCORES && cut > SCORES / 2, "{whole} {cut}");
}

/// Times and values that no program has, or not for long while one writes it, have a place all the same.
#[test]
fn a_place_is_always_a_number() {
    let small = format!("0.{}1", "0".repeat(320));
    let large = format!("{}.0", "9".repeat(400));
    for part in [
        "(Track t (Key 0 0.0) (Key 600000000 1.0))".to_string(),
        "(Track t (Key -600000000 0.0) (Key 600000000 1.0))".to_string(),
        format!("(Track t (Key 0 0.0) (Key {small} 1.0))"),
        format!("(Track t (Key 0 {large}) (Key 0:10 0.5) (Key 0:20 -{large}))"),
        "(Track t (Clip film 0 :until 0.0000001))".to_string(),
        "(Marker m 0)".to_string(),
    ] {
        let text = format!("(Timeline s {part})");
        let graph = of_text(&text).expect("a text");
        let (_, timeline) = score(&graph);
        let (of, marks) = marks(&graph);
        assert!(of.width.is_finite() && of.height.is_finite());
        for time in [timeline.begin, 0.0, timeline.end] {
            assert!(of.x_of(time).is_finite(), "{text}");
        }
        for at in of.keys.iter().flatten() {
            assert!(at.x.is_finite() && at.y.is_finite(), "{text}");
        }
        stand_apart(&text, &of, &words(&marks));
        assert!(timeline.others.is_empty(), "{text}");
    }
}

/// The lines in the row of a track that are no line of a time or a marker, which go through all rows.
fn lines<'m>(of: &Score, marks: &'m [Mark], k: usize) -> Vec<&'m Way> {
    let row = of.rows[k];
    let is_in = |y: f64| row.y <= y && y <= row.y + row.height;
    let lines = marks.iter().filter_map(|mark| match mark {
        Mark::Line(way, _) => Some(way),
        _ => None,
    });
    lines.filter(|way| is_in(way.from.y)).collect()
}

fn end_of(way: &Way) -> [f64; 2] {
    let last = way.pieces.last().expect("a piece");
    let (Piece::To(at) | Piece::Around(_, at) | Piece::Curve(_, _, at)) = last;
    [at.x, at.y]
}

/// LINE-07, LINE-12: one `Float` among the numbers of a track says that its value goes in lines, and without one it stays
/// until the next Key. Where a value is computed or is no number the text says no height, so none is drawn: a line over
/// the whole row says when it comes.
#[test]
fn a_height_is_a_number_of_the_text() {
    let text = "(Timeline stueck
        (Track geht (Key 0:00 0.0) (Key 0:10 1) (Key 0:20 0.5))
        (Track springt (Key 0:00 0) (Key 0:10 2) (Key 0:20 1))
        (Track rechnet (Key 0:00 0.0) (Key 0:10 (f 2.0)) (Key 0:20 1.0))
        (Track offen (Key 0:00 0) (Key 0:10 (f 2.0)) (Key 0:20 1) (Key 0:30 2))
        (Track farbe (Key 0:00 (rgb 0.0 0.0 0.0)) (Key 0:10 (rgb 1.0 1.0 1.0))))";
    let graph = of_text(text).expect("a text");
    let (_, timeline) = score(&graph);
    let goes: Vec<Goes> = timeline.tracks.iter().map(Track::goes).collect();
    let all = [
        Goes::Along,
        Goes::Jumps,
        Goes::Along,
        Goes::Unknown,
        Goes::Unknown,
    ];
    assert_eq!(goes, all);
    let (of, marks) = marks(&graph);
    // Those from one Key to the next: how many pieces each has.
    let ways = |k: usize| -> Vec<usize> {
        let keys = &of.keys[k];
        let is_between = |way: &&&Way| {
            let mut pairs = keys.windows(2);
            pairs.any(|pair| way.from == pair[0] && end_of(way) == [pair[1].x, pair[1].y])
        };
        let lines = lines(&of, &marks, k);
        let ways = lines.iter().filter(is_between);
        ways.map(|way| way.pieces.len()).collect()
    };
    assert_eq!(ways(0), [1, 1]);
    assert_eq!(ways(1), [2, 2]);
    assert_eq!([ways(2), ways(3), ways(4)], [[0; 0]; 3]);
    let over = |k: usize| {
        let row = of.rows[k];
        let is_over = |way: &&&Way| {
            let [x, y] = end_of(way);
            x == way.from.x && (y - way.from.y) > row.height * 0.8
        };
        lines(&of, &marks, k).iter().filter(is_over).count()
    };
    assert_eq!([0, 1, 2, 3, 4].map(over), [0, 0, 1, 1, 2]);
}

/// A Key from before the beginning has its place before 0, so that the way from it goes through 0 where it is there.
#[test]
fn the_scale_begins_with_the_first_time() {
    let text = "(Timeline stueck (Track licht (Key -10 0.0) (Key 10 1.0)) (Marker m 0:00))";
    let graph = of_text(text).expect("a text");
    let (_, timeline) = score(&graph);
    assert!(timeline.begin <= -10.0 && timeline.end >= 10.0);
    let (of, _) = marks(&graph);
    let [first, last] = [of.keys[0][0], of.keys[0][1]];
    assert!(first.x < of.markers[0].x && of.markers[0].x < last.x);
    assert!((of.markers[0].x - f64::midpoint(first.x, last.x)).abs() < NEAR);
    assert_eq!(told(-10.0), format!("-{}", told(10.0)));
}

/// LINE-19, LINE-34: a fade that takes longer than its Clip comes only as far as its share of that.
#[test]
fn a_long_fade_does_not_come_to_its_end() {
    for (takes, option) in [
        (2.5, ":fade-in"),
        (10.0, ":fade-in"),
        (40.0, ":fade-in"),
        (2.5, ":fade-out"),
        (40.0, ":fade-out"),
    ] {
        let text =
            format!("(Timeline s (Track b (Clip film 0:10 :until 0:20 {option} {takes:?})))");
        let graph = of_text(&text).expect("a text");
        let (of, marks) = marks(&graph);
        let bar = of.clips[0][0];
        let lines = lines(&of, &marks, 0);
        let [slope] = lines[..] else {
            panic!("{lines:?} in {text}");
        };
        let ends = [[slope.from.x, slope.from.y], end_of(slope)];
        let share = |[_, y]: [f64; 2]| (bar.y + bar.height - y) / bar.height;
        let most = (10.0_f64 / takes).min(1.0);
        let wanted = match option {
            ":fade-in" => [0.0, most],
            _ => [most, 0.0],
        };
        for (is, ought) in ends.map(share).into_iter().zip(wanted) {
            assert!((is - ought).abs() < NEAR, "{is} {ought} in {text}");
        }
        let long = (ends[1][0] - ends[0][0]) / bar.width;
        assert!((long - (takes / 10.0).min(1.0)).abs() < NEAR, "{text}");
    }
}

/// Closed it is its text, as any other declaration.
#[test]
fn a_closed_one_is_its_text() {
    let text = "(Timeline stueck\n  (Track wind (Key 0:10 0.5)))";
    let mut graph = of_text(text).expect("a text");
    let (node, _) = score(&graph);
    assert_eq!(graph.nodes[node].lines.join("\n"), text);
    let open = Layout::of(&graph);
    graph.nodes[node].is_open = false;
    let shut = Layout::of(&graph);
    assert!(open.score(node).is_some() && shut.score(node).is_none());
    assert!(shut.opener(&graph, node).is_some());
}

/// The numbers of a score that stand in its text: the time of each part, and the value of each Key.
fn numbers(timeline: &Timeline) -> Vec<(Part, f64, Option<f64>)> {
    let numbers = timeline.parts().into_iter().map(|part| {
        let Goal { time, value } = timeline.stands(part).expect("it is one of them");
        (part, time, value)
    });
    numbers.collect()
}

/// How the score is once a part of it stands there, and all else is as before: what goes along is what the rules say. A Clip
/// without an end of its own ends where the next one has come (LINE-15).
fn moved_to(timeline: &Timeline, part: Part, goal: Goal) -> Timeline {
    let mut then = timeline.clone();
    let by = goal.time - timeline.stands(part).expect("it is one of them").time;
    match part {
        Part::Key(track, k) => {
            let key = &mut then.tracks[track].keys[k];
            (key.at, key.number) = (goal.time, goal.value);
        }
        Part::Clip(track, k) => {
            let clip = &mut then.tracks[track].clips[k];
            clip.from = goal.time;
            clip.until = clip.until.map(|until| until + by);
        }
        Part::ClipBegin(track, k) => {
            let clip = &mut then.tracks[track].clips[k];
            (clip.from, clip.starts) = (goal.time, clip.starts + by);
        }
        Part::ClipEnd(track, k) => then.tracks[track].clips[k].until = Some(goal.time),
        Part::FadeIn(track, k) => then.tracks[track].clips[k].fade_in += by,
        Part::FadeOut(track, k) => then.tracks[track].clips[k].fade_out -= by,
        Part::Loop(k) => {
            then.loops[k].from += by;
            then.loops[k].to += by;
        }
        Part::LoopBegin(k) => then.loops[k].from = goal.time,
        Part::LoopEnd(k) => then.loops[k].to = goal.time,
        Part::Marker(k) => then.markers[k].at = goal.time,
        Part::Track(_) => panic!("it has no time"),
    }
    ends(&mut then);
    then
}

fn ends(timeline: &mut Timeline) {
    for track in &mut timeline.tracks {
        let nexts = track.clips.iter().skip(1);
        let nexts: Vec<f64> = nexts.map(|next| next.from + next.fade_in).collect();
        for (k, clip) in track.clips.iter_mut().enumerate() {
            if !clip.has_an_end {
                clip.until = nexts.get(k).copied();
            }
        }
    }
}

/// The two scores say the same times, values and ways.
fn are_the_same(is: &Timeline, ought: &Timeline, text: &str) {
    let (is_there, wanted) = (numbers(is), numbers(ought));
    assert_eq!(is_there.len(), wanted.len(), "{text}");
    let near = |a: f64, b: f64| (a - b).abs() < 1e-5;
    for ((part, time, value), (of, at, number)) in is_there.into_iter().zip(wanted) {
        assert_eq!(part, of, "{text}");
        assert!(near(time, at), "{part:?} {time} {at} in {text}");
        assert_eq!(value.is_some(), number.is_some(), "{text}");
        assert!(value.zip(number).is_none_or(|(a, b)| near(a, b)), "{text}");
    }
    for (is, ought) in is.tracks.iter().zip(&ought.tracks) {
        assert_eq!(is.name, ought.name);
        let eases = |of: &Track| of.keys.iter().map(|key| key.ease).collect::<Vec<_>>();
        assert_eq!(eases(is), eases(ought), "{text}");
        for (is, ought) in is.clips.iter().zip(&ought.clips) {
            assert!(
                is.source == ought.source && near(is.starts, ought.starts),
                "{text}"
            );
        }
    }
    let names = |of: &Timeline| {
        of.markers
            .iter()
            .map(|of| of.name.clone())
            .collect::<Vec<_>>()
    };
    assert_eq!(names(is), names(ought));
}

/// A hand moves only what it holds, to where it holds it, and what goes along with that; it leaves no other place than one
/// that the text can say (LINE-06, LINE-25).
#[test]
fn a_hand_moves_what_it_holds() {
    let mut chance = Chance(23);
    let mut moved = 0;
    for _ in 0..SCORES {
        let (text, ..) = timeline(&mut chance);
        let graph = of_text(&text).expect("a text");
        let (node, timeline) = score(&graph);
        let layout = Layout::of(&graph);
        let (_, of) = layout.score(node).expect("it is open");
        let before = numbers(timeline);
        let (part, ..) = before[chance.below(before.len())];
        let by = |chance: &mut Chance, wide: usize| chance.below(2 * wide) as f64 - wide as f64;
        let from = Point { x: 300.0, y: 40.0 };
        let to = Point {
            x: from.x + by(&mut chance, 300),
            y: from.y + by(&mut chance, 30),
        };
        let fine = [1.0, 0.25][chance.below(2)];
        let goal = of.goal(timeline, part, (from, to), fine);
        let goal = goal.expect("it can be moved");
        let change = graph.slide(&text, node, part, goal);
        let change = change.unwrap_or_else(|why| panic!("{part:?} to {goal:?}: {why} in {text}"));
        let then = of_text(&change.text).expect("a text");
        let (_, then) = score(&then);
        assert_eq!(then.others, [""; 0], "{}", change.text);
        for part in timeline.parts() {
            assert_eq!(timeline.follows(part, &change, then), Some(part), "{text}");
        }
        are_the_same(then, &moved_to(timeline, part, goal), &change.text);
        for track in &then.tracks {
            assert!(track.keys.is_sorted_by_key(|key| key.at));
            assert!(track.clips.is_sorted_by_key(|clip| clip.from));
            assert!(track.clips.iter().all(|clip| clip.starts >= 0.0));
        }
        moved += usize::from(change.text != text);
    }
    assert!(moved > SCORES / 2, "{moved}");
}

/// However exactly the times beside it are written, such as those of beats, a part does not pass them (LINE-06, LINE-25).
#[test]
fn a_hand_passes_nothing() {
    let text = "\
(Timeline stueck (Track wind (Key 0 0.0) (Key 0.4615384 1.0) (Key 13.8461538 0.5) (Key 13.8461538 1.0))
  (Track film (Clip a 0.4615384 :from 0.3333333) (Clip b 1.2307692 :until 5.5384615) (Clip c 5.5384615))
  (Loop 0 5.0) (Loop 5.5384615 11.0769231) (Loop 12 13))";
    let graph = of_text(text).expect("a text");
    let (node, timeline) = score(&graph);
    for part in timeline.parts() {
        for by in [-20.0, -0.5, 0.25, 0.5, 6.0, 20.0] {
            for step in [0.001, 0.1, 1.0] {
                let time = timeline.moved(part, by, step).expect("it is there");
                let value = timeline.stands(part).expect("it is there").value;
                let change = graph.slide(text, node, part, Goal { time, value });
                let then = change
                    .unwrap_or_else(|why| panic!("{part:?} by {by}: {why}"))
                    .text;
                let after = of_text(&then).expect("a text");
                let (_, after) = score(&after);
                assert!(after.others.is_empty(), "{then}");
                let ends = after.loops.windows(2).map(|of| of[1].from - of[0].to);
                assert!(
                    ends.into_iter().all(|apart| apart >= 0.0),
                    "{part:?} by {by}: {then}"
                );
                assert!(after.loops.iter().all(|of| of.from < of.to), "{then}");
                let mut clips = after.tracks.iter().flat_map(|of| &of.clips);
                let is_one = clips.all(|of| {
                    let takes = of.until.map_or(f64::INFINITY, |until| until - of.from);
                    takes > 0.0 && of.starts >= 0.0 && of.fade_in.max(of.fade_out) <= takes
                });
                assert!(is_one, "{part:?} by {by}: {then}");
            }
        }
    }
}

/// A value stays one that the type of its track has: a whole one where nothing says that it is a `Float` (LINE-07), and
/// none beyond its range (NUM-12).
#[test]
fn a_value_stays_in_its_type() {
    for (keys, is_whole, most) in [
        ("(Key 0 1) (Key 10 5) (Key 20 (drei))", true, 2147483647.0),
        ("(Key 0 2100000000) (Key 10 5)", true, 2147483647.0),
        ("(Key 0 1.5) (Key 10 5)", false, 3.41e38),
        (&*format!("(Key 0 {}.0) (Key 10 5)", 3.0e38), false, 3.41e38),
        ("(Key 0 0.0000001) (Key 10 0.0000003)", false, 1.0),
    ] {
        let text = format!("(Timeline stueck (Track wind {keys}))");
        let graph = of_text(&text).expect("a text");
        let (node, timeline) = score(&graph);
        let layout = Layout::of(&graph);
        let (_, of) = layout.score(node).expect("it is open");
        let from = Point { x: 0.0, y: 0.0 };
        for up in [17.0, 400.0] {
            let to = Point { y: -up, ..from };
            let goal = of.goal(timeline, Part::Key(0, 0), (from, to), 1.0);
            let goal = goal.expect("it can be moved");
            let change = graph.slide(&text, node, Part::Key(0, 0), goal);
            let then = of_text(&change.expect("it can be moved").text).expect("a text");
            let key = &score(&then).1.tracks[0].keys[0];
            let value = key.number.expect("a number");
            let before = timeline.tracks[0].keys[0].number.expect("a number");
            assert!(value > before && value <= most, "{keys}: {}", key.value);
            assert!(
                !is_whole || !key.value.contains('.'),
                "{keys}: {}",
                key.value
            );
        }
    }
}

/// Where a part is drawn a hand finds it, or another one that lies there, too, and beside all of them none.
#[test]
fn a_hand_finds_what_is_drawn() {
    let mut chance = Chance(31);
    for _ in 0..SCORES {
        let (text, ..) = timeline(&mut chance);
        let graph = of_text(&text).expect("a text");
        let (node, timeline) = score(&graph);
        let layout = Layout::of(&graph);
        let (_, of) = layout.score(node).expect("it is open");
        let finds = |x: f64, y: f64| of.part_at(timeline, Point { x, y }, 2.0);
        for part in timeline.parts() {
            let at = of.place_of(timeline, part).expect("it is drawn");
            let found = finds(at.x, at.y);
            assert!(found.is_some(), "{part:?} in {text}");
            // The corners and the edges of a Clip that is wide enough are its own.
            if let Part::ClipBegin(track, k) | Part::FadeIn(track, k) | Part::FadeOut(track, k) =
                part
                && of.clips[track][k].width > 24.0
            {
                let bars = of.clips[track].iter().enumerate();
                let others = bars.filter(|(other, _)| *other != k);
                let is_there = |bar: &Rect| {
                    let is_beside = bar.x < at.x && at.x < bar.x + bar.width;
                    is_beside && bar.y <= at.y && at.y <= bar.y + bar.height
                };
                assert!(!others.map(|(_, bar)| bar).any(is_there), "{text}");
                let clip = &timeline.tracks[track].clips[k];
                let (comes, goes) = (Part::FadeIn(track, k), Part::FadeOut(track, k));
                // Where it goes as soon as it has come there is one corner.
                let is_one = clip.fade_in > 0.0 && found == Some(comes) && part == goes;
                assert!(
                    found == Some(part) || is_one,
                    "{part:?} {found:?} in {text}"
                );
            }
        }
        for (track, row) in of.rows.iter().enumerate() {
            let found = finds(3.0, row.y + 3.0);
            assert_eq!(found, Some(Part::Track(track)), "{text}");
        }
        for (track, points) in of.keys.iter().enumerate() {
            for at in points {
                let found = finds(at.x, at.y);
                assert!(
                    matches!(found, Some(Part::Key(there, _)) if there == track),
                    "{text}"
                );
            }
        }
        for (track, bars) in of.clips.iter().enumerate() {
            for (k, bar) in bars.iter().enumerate() {
                let found = finds(bar.x + bar.width / 2.0, bar.y + bar.height / 2.0);
                let is_it =
                    |found| found == Part::Clip(track, k) || found == Part::ClipEnd(track, k);
                assert!(found.is_some_and(is_it) || bar.width < 8.0, "{text}");
            }
        }
        for at in &of.markers {
            assert!(
                matches!(finds(at.x, at.y + 2.0), Some(Part::Marker(_))),
                "{text}"
            );
        }
        assert_eq!(finds(-10.0, 5.0), None);
        assert_eq!(finds(300.0, of.height + 5.0), None);
    }
}

/// What one puts in is one more at its time, all else is as before, and so is the score without it.
#[test]
fn a_part_comes_and_goes() {
    let mut chance = Chance(41);
    let mut put = [0; 5];
    for _ in 0..2 * SCORES {
        let (text, ..) = timeline(&mut chance);
        let graph = of_text(&text).expect("a text");
        let (node, timeline) = score(&graph);
        let layout = Layout::of(&graph);
        let (_, of) = layout.score(node).expect("it is open");
        let row = of.rows[chance.below(of.rows.len())];
        let along = |chance: &mut Chance, y: f64| Point {
            x: row.x + chance.below(row.width as usize) as f64,
            y,
        };
        let new = match chance.below(4) {
            0 => {
                let way = (along(&mut chance, 5.0), along(&mut chance, 5.0));
                of.spans(timeline, way, 1.0).map(New::Loop)
            }
            1 => of.free_at(timeline, along(&mut chance, 5.0), 1.0),
            2 => {
                let middle = row.y + row.height / 2.0;
                of.free_at(timeline, along(&mut chance, middle), 1.0)
            }
            _ => of.adds_at(Point { x: 3.0, y: 5.0 }).then_some(New::Track),
        };
        let Some(new) = new else {
            // Where a loop is there is no room for another one, and none is without an end.
            continue;
        };
        let change = graph.put_in(&text, node, &new);
        let (change, part) = change.unwrap_or_else(|why| panic!("{new:?}: {why} in {text}"));
        let then = of_text(&change.text).expect("a text");
        let (there, with) = score(&then);
        assert_eq!(with.others, [""; 0], "{}", change.text);
        let stands = with.stands(part);
        let near = |a: f64, b: f64| (a - b).abs() < 1e-6;
        let (kind, is_there) = match (&new, part) {
            (New::Key(track, goal), Part::Key(of, _)) => {
                let Goal { time, value } = stands.expect("it is there");
                let is_near = value.zip(goal.value).is_none_or(|(a, b)| near(a, b));
                let is_one = value.is_some() == goal.value.is_some();
                (
                    0,
                    *track == of && near(time, goal.time) && is_near && is_one,
                )
            }
            (New::Clip(track, time), Part::Clip(of, _)) => (
                1,
                *track == of && near(stands.expect("it is there").time, *time),
            ),
            (New::Marker(time), Part::Marker(k)) => {
                let name = &with.markers[k].name;
                let markers = with.markers.iter().map(|of| &of.name);
                let names = markers.chain(with.tracks.iter().map(|of| &of.name));
                let is_free = names.filter(|of| *of == name).count() == 1;
                (2, is_free && near(with.markers[k].at, *time))
            }
            (New::Loop(of), Part::Loop(k)) => {
                let is = &with.loops[k];
                let others = with.loops.iter().enumerate().filter(|(of, _)| *of != k);
                let is_apart = others
                    .map(|(_, of)| of)
                    .all(|of| of.to <= is.from || is.to <= of.from);
                (3, near(is.from, of.from) && near(is.to, of.to) && is_apart)
            }
            (New::Track, Part::Track(k)) => (4, with.tracks[k].keys.len() == 1),
            (new, part) => panic!("{new:?} is {part:?}"),
        };
        assert!(is_there, "{new:?} in {}", change.text);
        for track in &with.tracks {
            assert!(track.keys.is_sorted_by_key(|key| key.at));
            assert!(track.clips.is_sorted_by_key(|clip| clip.from));
        }
        // All others are still there, only one place further where they stand behind it.
        let before = timeline.parts().into_iter();
        let stay = before.filter(|part| with_the_next(part).is_none());
        for part in stay {
            let now = timeline.follows(part, &change, with).expect("it stays");
            let (was, is) = (timeline.stands(part), with.stands(now));
            assert_eq!(was, is, "{part:?} in {}", change.text);
        }
        let change = then.drop_part(&change.text, there, part);
        let change = change.expect("it can go again");
        let back = of_text(&change.text).expect("a text");
        are_the_same(score(&back).1, timeline, &text);
        put[kind] += 1;
    }
    assert!(put.iter().all(|count| *count > SCORES / 8), "{put:?}");
}

/// Beside a Clip or a Key that nobody has finished yet a gesture leaves all of them in their order, as one sees once it is
/// finished (LINE-06).
#[test]
fn an_unfinished_one_keeps_its_place() {
    let mut chance = Chance(61);
    let (mut put, mut moved) = (0, 0);
    let words = [("(Clip film ", "(Clip _ "), (" :ease :in)", " :ease _)")];
    for _ in 0..4 * SCORES {
        let (text, ..) = timeline(&mut chance);
        let (whole, part) = words[chance.below(2)];
        let places: Vec<usize> = text.match_indices(whole).map(|(at, _)| at).collect();
        if places.is_empty() {
            continue;
        }
        let at = places[chance.below(places.len())];
        let begun = format!("{}{part}{}", &text[..at], &text[at + whole.len()..]);
        let graph = of_text(&begun).expect("a text");
        let (node, timeline) = score(&graph);
        assert!(!timeline.others.is_empty(), "{begun}");
        let layout = Layout::of(&graph);
        let (_, of) = layout.score(node).expect("it is open");
        let along = |chance: &mut Chance| of.rows[0].x + chance.below(560) as f64;
        let parts = timeline.parts();
        let change = if chance.below(2) == 0 {
            let row = of.rows[chance.below(of.rows.len())];
            let (x, y) = (along(&mut chance), row.y + row.height / 2.0);
            let Some(new) = of.free_at(timeline, Point { x, y }, 1.0) else {
                continue;
            };
            put += 1;
            graph.put_in(&begun, node, &new).map(|(change, _)| change)
        } else if parts.is_empty() {
            continue;
        } else {
            let part = parts[chance.below(parts.len())];
            let from = Point { x: 300.0, y: 40.0 };
            let to = Point {
                x: along(&mut chance),
                y: 40.0,
            };
            let goal = of.goal(timeline, part, (from, to), 1.0);
            moved += 1;
            graph.slide(&begun, node, part, goal.expect("it can be moved"))
        };
        // Where one before it is the last by now, it cannot go out any more.
        let change = change.unwrap_or_else(|why| panic!("{why} in {begun}"));
        let then = change.text.replace(part, whole);
        let graph = of_text(&then).expect("a text");
        assert_eq!(score(&graph).1.others, [""; 0], "{then} from {begun}");
    }
    assert!(put > SCORES / 4 && moved > SCORES / 4, "{put} {moved}");
}

/// A picture that stands still has no beginning of its own: one can draw that of its Clip to either side, and `:from` says
/// nothing of it (LINE-16).
#[test]
fn a_picture_begins_anywhere() {
    let text = "(Image titel \"titel.png\")
(Timeline s (Track v (Clip titel 0:10 :until 0:20) (Clip film 0:30 :until 0:40)))";
    let graph = of_text(text).expect("a text");
    let (node, timeline) = score(&graph);
    let slid = |k: usize, by: f64| {
        let part = Part::ClipBegin(0, k);
        let time = timeline.moved(part, by, 0.5).expect("it can be moved");
        let change = graph.slide(text, node, part, Goal { time, value: None });
        change.expect("it can be moved").text
    };
    assert_eq!(slid(0, -4.0), text.replace("0:10", "0:06"));
    assert_eq!(slid(0, 4.0), text.replace("0:10", "0:14"));
    assert_eq!(slid(1, -4.0), text);
    let later = text.replace("0:30 :until 0:40", "0:34 :until 0:40 :from 0:04");
    assert_eq!(slid(1, 4.0), later);
}

/// To either side of a place on the scale one draws the same loop, also up to the edge of another one (LINE-25).
#[test]
fn a_loop_ends_at_the_next() {
    for (begin, end) in [(0.7, 1.2), (1.4, 2.0), (3.0, 4.0), (0.3, 0.9)] {
        let text = format!("(Timeline s (Loop {begin} {end}) (Marker m 10))");
        let graph = of_text(&text).expect("a text");
        let (node, timeline) = score(&graph);
        let layout = Layout::of(&graph);
        let (_, of) = layout.score(node).expect("it is open");
        let at = |time: f64| Point {
            x: of.x_of(time),
            y: 5.0,
        };
        for (edge, other) in [(begin, 0.1), (end, 5.0)] {
            let there = of.spans(timeline, (at(edge), at(other)), 1.0);
            let back = of.spans(timeline, (at(other), at(edge)), 1.0);
            assert!(
                there.is_some() && there == back,
                "{there:?} {back:?} in {text}"
            );
        }
    }
}

/// Beside what is out of order already a part goes to where one draws it, or stays, and never to the other side.
#[test]
fn a_part_goes_the_way_of_the_hand() {
    for text in [
        "(Timeline s (Track v (Key 10 0.0) (Key 5 1.0)))",
        "(Timeline s (Track v (Clip a 0:10) (Clip _ 0:05)))",
        "(Timeline s (Track v (Clip a 10 :until 20 :from 2) (Clip _ 3)))",
        "(Timeline s (Track v (Clip _ 30) (Clip a 10 :until 20 :from 2)))",
        "(Timeline s (Loop 5 10) (Loop 8 12) (Marker m 20))",
    ] {
        let graph = of_text(text).expect("a text");
        let (_, timeline) = score(&graph);
        for part in timeline.parts() {
            let time = timeline.stands(part).expect("it is there").time;
            for by in [-40.0, -1.0, 1.0, 40.0] {
                let goal = timeline.moved(part, by, 0.5).expect("it can be moved");
                assert!(
                    (goal - time) * by >= 0.0,
                    "{part:?} by {by} to {goal} in {text}"
                );
            }
        }
    }
}

/// A loop that has only one time yet is one all the same: none goes over that time (LINE-25).
#[test]
fn no_loop_goes_over_an_unfinished_one() {
    for lone in ["(Loop 10 _)", "(Loop _ 10)", "(Loop 10)"] {
        let text = format!("(Timeline s (Loop 0 5) {lone} (Marker m 60))");
        let graph = of_text(&text).expect("a text");
        let (node, timeline) = score(&graph);
        let layout = Layout::of(&graph);
        let (_, of) = layout.score(node).expect("it is open");
        let at = |time: f64| Point {
            x: of.x_of(time),
            y: 5.0,
        };
        for (from, to) in [(6.0, 15.0), (15.0, 6.0)] {
            let new = of.spans(timeline, (at(from), at(to)), 1.0);
            let new = new.expect("there is room beside it");
            assert!(new.to <= 10.0 || new.from >= 10.0, "{new:?} in {text}");
        }
        assert_eq!(timeline.moved(Part::LoopEnd(0), 20.0, 0.5), Some(10.0));
        assert_eq!(timeline.moved(Part::Loop(0), 20.0, 0.5), Some(5.0));
    }
}

/// What the program reads stays, and so does a comment within what goes, and a word never comes close to another one.
#[test]
fn nothing_else_goes() {
    let drops = |text: &str, part: Part| {
        let graph = of_text(text).expect("a text");
        let node = graph.nodes.iter().position(|of| of.opens.is_some());
        let change = graph.drop_part(text, node.expect("a score"), part);
        change
            .map(|change| change.text)
            .map_err(|why| why.to_string())
    };
    let text = "(Timeline s (Track w (Key 0 0.0)) (Track v (Key 0 0.0)) (Marker m 4) (Marker n 5))
(if (passed? s.m (playhead s)) 1.0 (track s.w (playhead s)))";
    for (part, name) in [(Part::Track(0), "s.w"), (Part::Marker(0), "s.m")] {
        let why = drops(text, part).expect_err("it is read");
        assert!(why.ends_with(name), "{why}");
    }
    assert!(drops(text, Part::Track(1)).is_ok() && drops(text, Part::Marker(1)).is_ok());
    let text = "(Timeline s (Loop 0 1)_ (Marker m 4))";
    assert_eq!(
        drops(text, Part::Loop(0)).as_deref(),
        Ok("(Timeline s _ (Marker m 4))")
    );
    let text = "(Timeline s(Loop 0 1)_ (Track v(Key 0 0.0)_ (Key 1 1.0)))";
    let without = text.replace("s(Loop 0 1)_", "s _");
    assert_eq!(drops(text, Part::Loop(0)), Ok(without));
    let without = text.replace("v(Key 0 0.0)_", "v _");
    assert_eq!(drops(text, Part::Key(0, 0)), Ok(without));
    // Without the last one the one before it would go out nowhere, also where that is not finished yet (LINE-20).
    let text = "(Timeline s (Track v (Clip a 0) (Clip _ 5 :fade-out 2.0) (Clip b 9)))";
    assert!(drops(text, Part::Clip(0, 1)).is_err() && drops(text, Part::Clip(0, 0)).is_ok());
    // An unfinished one is another one, and what a comment names nobody reads.
    let text = "(Timeline s (Track v (Clip a 0) (Clip _ 9)) (Track w (Key 0 0.0))) ; siehe s.w";
    assert!(drops(text, Part::Clip(0, 0)).is_ok() && drops(text, Part::Track(1)).is_ok());
    let text = "(Timeline s (Track v (Clip a 0 :fade-in ; wie\n 2.0) (Clip b 9)))";
    let without = "(Timeline s (Track v (Clip a 0 ; wie\n ) (Clip b 9)))";
    assert_eq!(drops(text, Part::FadeIn(0, 0)).as_deref(), Ok(without));
    assert!(drops(text, Part::FadeIn(0, 1)).is_err());
    let text = "(Timeline s (Track w (Key 0 0.0) (Key 1 1.0 :ease ; wort\n :in-out)))";
    let graph = of_text(text).expect("a text");
    let turned = graph.turn(text, score(&graph).0, Part::Key(0, 1));
    let without = "(Timeline s (Track w (Key 0 0.0) (Key 1 1.0 ; wort\n )))";
    assert_eq!(turned.expect("it has a way").text, without);
    // Two versions would come of this comment, if it stood alone.
    let text = "(Timeline s ; eins\n(Loop 0 1) ;; ---\n(Marker m 4))";
    let why = drops(text, Part::Loop(0)).expect_err("it would stand alone");
    assert!(why.contains("divide"), "{why}");
}

/// Of a Clip, where it begins to go: for one without an end of its own that lies at the next one.
fn with_the_next(part: &Part) -> Option<usize> {
    match part {
        Part::FadeOut(_, k) => Some(*k),
        _ => None,
    }
}

/// The way to a Key goes through all its curves back to the first one, and nothing else changes (LINE-13). To the first Key
/// of a track no way leads, and between values that jump none has a curve (LINE-12).
#[test]
fn a_way_turns() {
    let mut chance = Chance(53);
    let mut turned = 0;
    for _ in 0..SCORES {
        let (text, ..) = timeline(&mut chance);
        let graph = of_text(&text).expect("a text");
        let (node, timeline) = score(&graph);
        for part in timeline.parts() {
            let has_a_way = match part {
                Part::Key(track, k) => k > 0 && timeline.tracks[track].goes() != Goes::Jumps,
                _ => false,
            };
            let first = graph.turn(&text, node, part);
            assert_eq!(first.is_ok(), has_a_way, "{part:?} in {text}");
            let (Part::Key(track, k), true) = (part, has_a_way) else {
                continue;
            };
            let mut ought = timeline.clone();
            let mut then = first.expect("it has a way").text;
            let mut eases = Vec::new();
            for step in 0..4 {
                let graph = of_text(&then).expect("a text");
                let (node, now) = score(&graph);
                let ease = now.tracks[track].keys[k].ease;
                eases.push(ease);
                ought.tracks[track].keys[k].ease = ease;
                are_the_same(now, &ought, &then);
                if step < 3 {
                    then = graph.turn(&then, node, part).expect("it has a way").text;
                }
            }
            assert_eq!(then, text);
            for ease in [Ease::Straight, Ease::In, Ease::Out, Ease::InOut] {
                assert!(eases.contains(&ease), "{eases:?}");
            }
            turned += 1;
        }
    }
    assert!(turned > SCORES / 2, "{turned}");
    // What one sees to be a text, a truth or a case of an enum jumps, and of what is computed one does not see it.
    for (value, has_a_way) in [
        ("\"text\"", false),
        ("true", false),
        ("(Aus)", false),
        ("(* 2.0 k)", true),
        ("k", true),
    ] {
        let text = format!("(Timeline s (Track w (Key 0 {value}) (Key 1 {value})))");
        let graph = of_text(&text).expect("a text");
        let turned = graph.turn(&text, score(&graph).0, Part::Key(0, 1));
        assert_eq!(turned.is_ok(), has_a_way, "{value}");
    }
}

/// Of the text only the numbers change, each written as it was, and a comment stays where it stands.
#[test]
fn a_number_stays_written_as_it_was() {
    let text = "\
(Timeline stueck ; der Abend
  (Track wind
    (Key 0:00 0.0) ; still
    (Key 2.5 1 :ease :in)) ; laut
  (Track film (Clip nacht 1:00:00 :until 1:00:10.5 :from 0:03)) (Marker sturm 4))";
    let graph = of_text(text).expect("a text");
    let (node, _) = score(&graph);
    let goal = |time: f64, value: Option<f64>| Goal { time, value };
    let slid = |part: Part, time: f64, value: Option<f64>| {
        let change = graph.slide(text, node, part, goal(time, value));
        change.expect("it can be moved").text
    };
    for (part, time, value, was, is) in [
        (Part::Key(0, 0), 1.5, Some(2.0), "0:00 0.0", "0:01.5 2.0"),
        (Part::Key(0, 1), 4.0, Some(0.5), "2.5 1", "4.0 0.5"),
        (Part::Key(0, 1), 2.5, Some(-3.0), "2.5 1", "2.5 -3"),
        (
            Part::Clip(1, 0),
            3661.0,
            None,
            "1:00:00 :until 1:00:10.5",
            "1:01:01 :until 1:01:11.5",
        ),
        (
            Part::ClipEnd(1, 0),
            3700.25,
            None,
            "1:00:10.5",
            "1:01:40.25",
        ),
        (Part::Marker(0), 0.125, None, "sturm 4", "sturm 0.125"),
        (
            Part::ClipBegin(1, 0),
            3601.5,
            None,
            "1:00:00 :until 1:00:10.5 :from 0:03",
            "1:00:01.5 :until 1:00:10.5 :from 0:04.5",
        ),
        // From its own beginning on it needs no word for it.
        (
            Part::ClipBegin(1, 0),
            3597.0,
            None,
            "1:00:00 :until 1:00:10.5 :from 0:03",
            "0:59:57 :until 1:00:10.5",
        ),
        (
            Part::FadeIn(1, 0),
            3601.5,
            None,
            ":from 0:03",
            ":from 0:03 :fade-in 1.5",
        ),
        (
            Part::FadeOut(1, 0),
            3608.5,
            None,
            ":from 0:03",
            ":from 0:03 :fade-out 2.0",
        ),
    ] {
        assert_eq!(slid(part, time, value), text.replace(was, is));
    }
    let put_in = |new: New| {
        let change = graph.put_in(text, node, &new);
        change.expect("it can be put in").0.text
    };
    let stretch = Stretch {
        from: 1.0,
        to: 2.5,
        range: 0..0,
    };
    let track = "\n  (Track track-1 (Key 0 0.0)) (Marker";
    for (new, was, is) in [
        (New::Marker(5.0), "sturm 4)", "sturm 4) (Marker marker-1 5)"),
        (New::Loop(stretch), "sturm 4)", "sturm 4) (Loop 1 2.5)"),
        (New::Track, " (Marker", track),
        (New::Clip(1, 3600.0), "0:03)", "0:03) (Clip nacht 1:00:00)"),
    ] {
        assert_eq!(put_in(new), text.replace(was, is));
    }
    // A new one stands apart as the others do, and behind the comment of the one before it.
    let put = |time: f64| put_in(New::Key(0, goal(time, Some(0.5))));
    let line = "\n    (Key 2.5 1 :ease :in))";
    let middle = text.replace(line, &format!("\n    (Key 0:01 0.5){line}"));
    assert_eq!(put(1.0), middle);
    let last = text.replace(":in))", ":in)\n    (Key 3.0 0.5))");
    assert_eq!(put(3.0), last);
    // Without the first one its comment is still there, and the last one of a track stays.
    let gone = graph.drop_part(text, node, Part::Key(0, 0));
    let gone = gone.expect("there is another one").text;
    assert_eq!(gone, text.replace("\n    (Key 0:00 0.0)", ""));
    assert!(graph.drop_part(text, node, Part::Clip(1, 0)).is_err());
    let gone = graph.drop_part(text, node, Part::Track(0));
    let gone = gone.expect("there are others").text;
    let without = "(Timeline stueck ; der Abend\n  ; laut\n  (Track film ";
    assert!(gone.starts_with(without), "{gone}");
}

/// The last part of all stays, and a `Timeline` without a track gets one.
#[test]
fn a_score_begins_with_little() {
    let text = "(Timeline stueck (Marker sturm 4.0))";
    let graph = of_text(text).expect("a text");
    let (node, _) = score(&graph);
    let layout = Layout::of(&graph);
    let (_, of) = layout.score(node).expect("it is open");
    assert!(of.adds_at(Point { x: 3.0, y: 5.0 }));
    let change = graph.put_in(text, node, &New::Track);
    let (change, part) = change.expect("there is room");
    let with = "(Timeline stueck (Marker sturm 4.0) (Track track-1 (Key 0.0 0.0)))";
    assert_eq!(change.text, with);
    let with = change.text;
    let then = of_text(&with).expect("a text");
    let (node, _) = score(&then);
    let change = then.drop_part(&with, node, part);
    assert_eq!(change.expect("there is another one").text, text);
    let text = "(Timeline stueck (Track wind (Key 0 0.0)))";
    let graph = of_text(text).expect("a text");
    let (node, _) = score(&graph);
    assert!(graph.drop_part(text, node, Part::Track(0)).is_err());
}
