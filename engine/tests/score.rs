//! Relations between the text of a `Timeline` and its score, and between the score and its places. Nowhere stands here
//! what a program gives: a score is what the text says, whether or not it runs.

use fugator::graph::score::{Score, told};
use fugator::graph::timeline::{Timeline, Track};
use fugator::graph::{Graph, Inside, Layout, Rect, of_text};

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
fn times(chance: &mut Chance, long: usize) -> Vec<usize> {
    let mut times: Vec<usize> = (0..=chance.below(5)).map(|_| chance.below(long)).collect();
    times.sort_unstable();
    times
}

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
            for seconds in times {
                let (at, of) = time(chance, seconds);
                let value = chance.below(40) as f64 / 8.0 - 1.0;
                let ease = ["", " :ease :in", " :ease :out", " :ease :in-out"][chance.below(4)];
                text += &format!(" (Key {at} {value:?}{ease})");
                keys.push((of, value));
            }
            tracks.push(Written::Keys(keys));
        } else {
            let mut clips = Vec::new();
            for seconds in times {
                let (at, of) = time(chance, seconds);
                text += &format!(" (Clip film {at}");
                let mut until = None;
                if chance.below(2) == 0 {
                    let later = seconds + 1 + chance.below(long);
                    let (at, of) = time(chance, later);
                    text += &format!(" :until {at}");
                    until = Some(of);
                }
                let fade = chance.below(3) as f64 / 2.0;
                if fade > 0.0 {
                    text += &format!(" :fade-in {fade:?}");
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
