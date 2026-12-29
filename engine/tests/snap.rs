//! Relations between where a hand moves a part of a score and what stands beside it there. Which times a score has comes from
//! its text, and nowhere stands here what a program gives.

use std::collections::BTreeSet;

use fugator::graph::drawing::Mark;
use fugator::graph::put::New;
use fugator::graph::score::Score;
use fugator::graph::slide::{Goal, Part};
use fugator::graph::snap::Sight;
use fugator::graph::timeline::{Stretch, Timeline};
use fugator::graph::{Graph, Inside, Layout, Point, of_text};
use fugator::play::Head;

/// All that a score can have, and nothing of it at a time at which something else stands.
const SCORE: &str = "\
(Timeline stueck
  (Track wind (Key 0:02 0.0) (Key 0:41.3 1.0) (Key 2:00.07 0.5))
  (Track mond (Key 0:23.7 0.0) (Key 1:41.77 1.0))
  (Track film (Clip nacht 0:10 :until 0:30.25 :fade-in 2.5 :fade-out 3.0) (Clip tag 0:50 :fade-in 4.0)
    (Clip wal 1:35 :until 1:50))
  (Loop 1:00 1:30)
  (Loop 2:10 2:20)
  (Marker sturm 1:03.123)
  (Marker ende 2:29.87))";

/// How near a hand has to come, in points of the window.
const NEAR: f64 = 5.0;

/// A score that is open, with its text.
struct Open {
    text: String,
    graph: Graph,
    layout: Layout,
    node: usize,
}

impl Open {
    fn new(text: &str) -> Open {
        let graph = of_text(text).expect("a text");
        let is_a_score = |of: &fugator::graph::Node| matches!(of.opens, Some(Inside::Timeline(_)));
        let node = graph.nodes.iter().position(is_a_score);
        Open {
            text: text.to_string(),
            layout: Layout::of(&graph),
            node: node.expect("a score"),
            graph,
        }
    }

    fn timeline(&self) -> &Timeline {
        self.graph.timeline(self.node).expect("a score")
    }

    fn score(&self) -> &Score {
        self.layout.score(self.node).expect("it is open").1
    }

    fn time(&self, part: Part) -> f64 {
        self.timeline().stands(part).expect("it is there").time
    }

    /// Where a part goes that a hand moves so many points along the scale.
    fn goes(&self, part: Part, by: f64, sight: Sight) -> f64 {
        let from = Point { x: 300.0, y: 40.0 };
        let to = Point {
            x: from.x + by,
            ..from
        };
        let goal = self.score().goal(self.timeline(), part, (from, to), sight);
        goal.expect("it can be moved").time
    }

    /// How many points it is from a part to a time.
    fn far(&self, part: Part, time: f64) -> f64 {
        self.score().x_of(time) - self.score().x_of(self.time(part))
    }

    /// The score after a part has gone there.
    fn moved(&self, part: Part, time: f64) -> Open {
        let value = self.timeline().stands(part).expect("it is there").value;
        let goal = Goal { time, value };
        let change = self.graph.slide(&self.text, self.node, part, goal);
        Open::new(&change.expect("it can stand there").text)
    }
}

/// The hand sees the sheet so large, and what it holds snaps.
fn snaps(fine: f64) -> Sight<'static> {
    let snaps = Some(&[][..]);
    Sight { fine, snaps }
}

/// The parts whose time goes with this one, and those that are of the same form.
fn is_of(part: Part, other: Part) -> bool {
    let form = |of: Part| match of {
        Part::Clip(track, k)
        | Part::ClipBegin(track, k)
        | Part::ClipEnd(track, k)
        | Part::FadeIn(track, k)
        | Part::FadeOut(track, k) => (0, track, k),
        Part::Loop(k) | Part::LoopBegin(k) | Part::LoopEnd(k) => (1, 0, k),
        Part::Marker(k) => (2, 0, k),
        Part::Key(track, k) => (3, track, k),
        Part::Track(k) => (4, 0, k),
    };
    form(part) == form(other)
}

/// The times that stand in it beside those of this part, as numbers that one can compare: the millionth of a second.
fn others(of: &Open, part: Part) -> BTreeSet<i64> {
    let timeline = of.timeline();
    let others = timeline.parts().into_iter().filter(|k| !is_of(part, *k));
    let times = others.map(|k| of.time(k)).chain([0.0]);
    times.map(told).collect()
}

fn told(time: f64) -> i64 {
    (time * 1e6).round() as i64
}

/// The times of a part that go with the hand.
fn edges(of: &Open, part: Part) -> Vec<f64> {
    let end = match part {
        Part::Clip(track, k) if of.timeline().tracks[track].clips[k].has_an_end => {
            Some(Part::ClipEnd(track, k))
        }
        Part::Loop(k) => Some(Part::LoopEnd(k)),
        _ => None,
    };
    [Some(part), end]
        .into_iter()
        .flatten()
        .map(|k| of.time(k))
        .collect()
}

/// Wherever the hand moves a part: it stands where something else does that is near one of its ends, to the last digit that
/// the text has, or where it stood without that. All else stays, and nothing passes what it must not (LINE-06, LINE-25).
#[test]
fn a_part_stands_where_something_else_does() {
    let open = Open::new(SCORE);
    let parts = open.timeline().parts();
    let mut snapped = BTreeSet::new();
    for &part in &parts {
        let others = others(&open, part);
        for fine in [1.0, 0.2] {
            for by in (-500..=500).step_by(7).map(f64::from) {
                let goal = open.goes(part, by * fine, snaps(fine));
                let then = open.moved(part, goal);
                assert_eq!(then.timeline().others, [""; 0], "{}", then.text);
                assert_eq!(then.timeline().parts().len(), parts.len());
                if goal == open.goes(part, by * fine, Sight::from(fine)) {
                    continue;
                }
                let stands = edges(&then, part).into_iter().map(told);
                assert!(
                    stands.into_iter().any(|time| others.contains(&time)),
                    "{part:?} by {by} to {goal}: {}",
                    then.text
                );
                let far = edges(&then, part).into_iter().zip(edges(&open, part));
                let hand = by * fine * (open.timeline().end - open.timeline().begin) / 560.0;
                let near = NEAR * fine * (open.timeline().end - open.timeline().begin) / 560.0;
                for (is, was) in far {
                    assert!((is - was - hand).abs() <= near + 1e-5, "{part:?} by {by}");
                }
                for track in &then.timeline().tracks {
                    assert!(track.keys.is_sorted_by_key(|key| key.at));
                    assert!(track.clips.is_sorted_by_key(|clip| clip.from));
                }
                let loops = then.timeline().loops.windows(2);
                assert!(loops.into_iter().all(|of| of[0].to <= of[1].from));
                snapped.insert(format!("{part:?}"));
            }
        }
    }
    // Each of them has done so somewhere.
    assert_eq!(snapped.len(), parts.len(), "{snapped:?}");
}

/// A hand that is right at another time gets that, where the part can stand there, and one that is far from all others moves
/// in steps.
#[test]
fn a_time_near_the_hand_counts() {
    let open = Open::new(SCORE);
    let key = Part::Key(0, 1);
    let marker = open.time(Part::Marker(0));
    for (beside, is_there) in [(0.0, true), (4.0, true), (-4.0, true), (6.0, false)] {
        let by = open.far(key, marker) + beside;
        let goal = open.goes(key, by, snaps(1.0));
        assert_eq!(goal == marker, is_there, "{beside}: {goal}");
    }
    // Without that it is a whole step, which this marker is not.
    let by = open.far(key, marker);
    assert_ne!(open.goes(key, by, Sight::from(1.0)), marker);
    // The larger one sees it, the nearer it has to be: at this one 4 points of the sheet are 40 of the window.
    assert_ne!(open.goes(key, by + 4.0, snaps(0.1)), marker);
    // A hand that has not moved yet leaves it where it is, however near something else stands.
    let text = SCORE.replace("(Marker sturm 1:03.123)", "(Marker sturm 0:42)");
    let open = Open::new(&text);
    let far = open.far(key, 42.0);
    assert!(far > 1.0 && far < NEAR, "{far}");
    assert_eq!(open.goes(key, 1.0, snaps(1.0)), open.time(key));
    assert_eq!(open.goes(key, 4.5, snaps(1.0)), 42.0);
}

/// All of a Clip or a loop goes to what is near its beginning or its end, whichever is nearer.
#[test]
fn a_whole_one_has_two_ends() {
    let open = Open::new(SCORE);
    let marker = open.time(Part::Marker(1));
    let clip = Part::Clip(2, 2);
    for (edge, other) in [
        (Part::ClipBegin(2, 2), Part::ClipEnd(2, 2)),
        (Part::ClipEnd(2, 2), Part::ClipBegin(2, 2)),
    ] {
        let goal = open.goes(clip, open.far(edge, marker) - 2.0, snaps(0.5));
        let then = open.moved(clip, goal);
        assert_eq!(told(then.time(edge)), told(marker));
        let long = open.time(other) - open.time(edge);
        assert_eq!(told(then.time(other) - then.time(edge)), told(long));
    }
    // One that goes on until the next one comes has no end of its own that could snap.
    let text =
        "(Timeline s (Track v (Clip a 0:10) (Clip b 0:20)) (Marker m 0:23.337) (Marker n 1:00))";
    let open = Open::new(text);
    let a = Part::Clip(0, 0);
    let by = open.far(a, 13.337);
    let goal = open.goes(a, by, snaps(0.1));
    assert_eq!(goal, open.goes(a, by, Sight::from(0.1)));
    let text = text.replace("0:10)", "0:10 :until 0:20)");
    let goal = Open::new(&text).goes(a, by, snaps(0.1));
    assert_eq!(told(goal), 13_337_000);
}

/// What would hide another one, or leave it no time, does not snap to that: a Key to another Key of its track, the beginning
/// of a Clip to that of the next one, a marker to another one.
#[test]
fn like_things_stay_apart() {
    let open = Open::new(SCORE);
    for (part, other, does) in [
        (Part::Key(0, 1), Part::Key(0, 2), false),
        (Part::Key(0, 1), Part::Key(1, 1), true),
        (Part::Marker(0), Part::Marker(1), false),
        (Part::Marker(0), Part::Key(0, 2), true),
        (Part::Clip(2, 1), Part::ClipEnd(2, 0), true),
        (Part::Clip(2, 1), Part::ClipBegin(2, 2), false),
        (Part::ClipEnd(2, 0), Part::ClipBegin(2, 1), true),
    ] {
        let far = open.far(part, open.time(other));
        let by = far - 1.0 * far.signum();
        let goal = open.goes(part, by, snaps(0.3));
        assert_eq!(
            goal == open.time(other),
            does,
            "{part:?} to {other:?}: {goal}"
        );
    }
}

/// That holds also where something else stands at the same time, such as the beginning or a marker, for what one moves and for
/// what two clicks put in.
#[test]
fn like_things_stay_apart_at_a_marker() {
    let keys = "(Timeline s (Track v (Key 0:00 0.0) (Key 0:20 1.0) (Key 1:05.3 1.0) (Key 2:00 0.0))
  (Marker m 1:05.3))";
    let clips = "(Timeline s (Track v (Clip a 0:00) (Clip b 0:20 :from 1:00) (Clip c 1:05.3) (Clip d 2:00 :until 2:30))
  (Marker m 1:05.3))";
    let markers =
        "(Timeline s (Track v (Key 1:05.3 0.0)) (Loop 1:05.3 2:00) (Marker a 0:00) (Marker b 0:20)
  (Marker c 1:05.3))";
    for (text, part) in [
        (keys, Part::Key(0, 1)),
        (clips, Part::Clip(0, 1)),
        (clips, Part::ClipBegin(0, 1)),
        (markers, Part::Marker(1)),
    ] {
        let open = Open::new(text);
        for (time, beside) in [(0.0, 4.5), (65.3, -4.5), (65.3, -0.5)] {
            let by = open.far(part, time) + beside;
            let goal = open.goes(part, by, snaps(1.0));
            assert_ne!(goal, time, "{part:?} in {text}");
            assert_eq!(goal, open.goes(part, by, Sight::from(1.0)));
        }
    }
    for (text, time) in [(keys, 0.0), (keys, 65.3), (clips, 65.3), (markers, 65.3)] {
        let open = Open::new(text);
        let row = open.score().rows[0];
        let y = if text == markers { 5.0 } else { row.y + 2.0 };
        for beside in [-4.0, 4.0] {
            let x = open.score().x_of(time) + beside;
            let at = Point { x, y };
            let put = |sight| open.score().free_at(open.timeline(), at, sight);
            assert_eq!(put(snaps(1.0)), put(Sight::from(1.0)), "{text}");
        }
    }
}

/// Beside a loop whose times are written more exactly than one that a hand draws, there is room for another one all the same,
/// and none of the two reaches into the other (LINE-25).
#[test]
fn a_loop_begins_beside_an_exact_one() {
    let text = "(Timeline s (Loop 0:30 1:00.0000004) (Loop 1:20.0000006 1:40) (Marker m 2:00))";
    let open = Open::new(text);
    let at = |time: f64, by: f64| Point {
        x: open.score().x_of(time) + by,
        y: 5.0,
    };
    for beside in [0.0, 1.0, 3.0, 5.5] {
        for way in [
            (at(60.0, beside), at(75.0, 0.0)),
            (at(80.0, -beside), at(62.0, 0.0)),
        ] {
            for sight in [snaps(1.0), Sight::from(1.0)] {
                let new = open.score().spans(open.timeline(), way, sight);
                let new = new.unwrap_or_else(|| panic!("no room {beside}"));
                assert!(new.from >= 60.0000004 && new.to <= 80.0000006, "{new:?}");
            }
        }
    }
}

/// It snaps to the playheads that somebody names, of this `Timeline` and no other one.
#[test]
fn a_playhead_counts_where_it_stands() {
    let text = format!("(Timeline other (Track v (Key 0 0.0)))\n{SCORE}");
    let graph = of_text(&text).expect("a text");
    let scores = (0..graph.nodes.len()).filter(|&node| graph.timeline(node).is_some());
    let [other, node] = scores.collect::<Vec<_>>()[..] else {
        panic!("two scores")
    };
    let layout = Layout::of(&graph);
    let key = (node, Part::Key(0, 1));
    let from = graph.place_of_part(&layout, key).expect("it is seen");
    let there = |time: f64| {
        let (_, score) = layout.score(node).expect("it is open");
        let (is, was) = (score.x_of(time), score.x_of(41.3));
        Point {
            x: from.x + is - was,
            ..from
        }
    };
    let head = |node: usize| Head {
        at: graph.nodes[node].range.start,
        time: 71.234567,
    };
    let goes = |heads: Option<&[Head]>| {
        let goal = graph.slides_to(&layout, key, (from, there(71.0)), (0.5, heads));
        goal.expect("it can be moved").time
    };
    assert_eq!(goes(Some(&[head(node)])), 71.234567);
    let without = goes(None);
    assert_eq!(goes(Some(&[head(other)])), without);
    assert_ne!(without, 71.234567);
    let row = graph.free_at(&layout, there(71.0), (0.5, Some(&[head(node)])));
    let Some((_, New::Key(_, Goal { time, .. }))) = row else {
        panic!("{row:?}")
    };
    assert_eq!(time, 71.234567);
}

/// What two clicks put in, and both ends of a loop that one draws, stand where something else does, too.
#[test]
fn what_is_new_snaps() {
    let open = Open::new(SCORE);
    let (score, timeline) = (open.score(), open.timeline());
    let row = |track: usize| score.rows[track].y + score.rows[track].height / 2.0;
    let at = |time: f64, y: f64| Point {
        x: score.x_of(time) + 1.5,
        y,
    };
    let marker = open.time(Part::Marker(0));
    let new = score.free_at(timeline, at(marker, row(1)), snaps(1.0));
    assert!(matches!(new, Some(New::Key(1, goal)) if goal.time == marker));
    let new = score.free_at(timeline, at(marker, row(2)), snaps(1.0));
    assert_eq!(new, Some(New::Clip(2, marker)));
    let begin = open.time(Part::LoopBegin(1));
    let new = score.free_at(timeline, at(begin, 5.0), snaps(1.0));
    assert_eq!(new, Some(New::Marker(begin)));
    // A second marker at the same time would hide the first one.
    let new = score.free_at(timeline, at(marker, 5.0), snaps(1.0));
    assert!(matches!(new, Some(New::Marker(time)) if time != marker));
    let (from, to) = (
        open.time(Part::ClipEnd(2, 0)),
        open.time(Part::ClipBegin(2, 1)),
    );
    for (a, b) in [(from, to), (to, from)] {
        let new = score.spans(timeline, (at(a, 5.0), at(b, 5.0)), snaps(0.5));
        let new = new.expect("there is room");
        assert_eq!((new.from, new.to), (from, to));
    }
}

/// While a hand holds a part, one sees with what it stands at the same time: a line more for each end that does, and the name
/// of the marker.
#[test]
fn one_sees_what_it_meets() {
    let open = Open::new(SCORE);
    let head = 111.11;
    let told = |marks: Vec<Mark>| {
        let lines = marks.iter().filter(|mark| matches!(mark, Mark::Line(..)));
        let words = marks.iter().filter_map(|mark| match mark {
            Mark::Word(word) => Some(word.text.clone()),
            _ => None,
        });
        (lines.count(), words.collect::<String>())
    };
    let seen = |part: Part, time: f64| {
        let goal = Goal { time, value: None };
        told(open.score().held(open.timeline(), part, goal, &[head]))
    };
    let marker = open.time(Part::Marker(0));
    let clip = Part::Clip(2, 2);
    let long = open.time(Part::ClipEnd(2, 2)) - open.time(clip);
    let (alone, words) = seen(clip, 100.0);
    assert!(
        !words.contains("sturm") && !words.contains(" to "),
        "{words}"
    );
    for (time, names) in [
        (marker, vec!["sturm"]),
        (marker - long, vec![" to ", "sturm"]),
        (0.0, vec![]),
        (head, vec![]),
    ] {
        let (lines, words) = seen(clip, time);
        assert_eq!(lines, alone + 1, "{time}");
        assert!(names.iter().all(|name| words.contains(name)), "{words}");
    }
    // What is of the same form is not something else.
    let (alone, _) = seen(Part::LoopEnd(0), 80.0);
    assert_eq!(seen(Part::LoopEnd(0), open.time(Part::LoopEnd(0))).0, alone);
}

/// The same of both ends of a loop that a hand draws.
#[test]
fn one_sees_with_what_a_loop_begins() {
    let open = Open::new(SCORE);
    let [first, last] = [0, 1].map(|k| open.time(Part::Marker(k)));
    let head = Head {
        at: open.graph.nodes[open.node].range.start,
        time: 145.5,
    };
    let seen = |from: f64, to: f64| {
        let range = 0..0;
        let of = Stretch { from, to, range };
        let heads = std::slice::from_ref(&head);
        let marks = (open.graph).span_held(&open.layout, open.node, of, heads);
        let lines = marks.iter().filter(|mark| matches!(mark, Mark::Line(..)));
        let words = marks.iter().filter_map(|mark| match mark {
            Mark::Word(word) => Some(word.text.clone()),
            _ => None,
        });
        (lines.count(), words.collect::<String>())
    };
    let (alone, words) = seen(143.0, 144.0);
    assert!(!words.contains("sturm") && !words.contains("ende"));
    let (lines, words) = seen(first, last);
    assert_eq!(lines, alone + 2);
    assert!(words.contains("sturm") && words.contains("ende"), "{words}");
    assert_eq!(seen(143.0, head.time).0, alone + 1);
}

/// How a Clip comes or goes can take all of it, however late that stands, also in steps; where its times are written more
/// exactly than a hand writes one, it takes a little less and no more (LINE-19).
#[test]
fn a_fade_takes_all_of_a_clip() {
    for from in [0.1, 60.1, 600.1, 3600.7] {
        for long in (1..60).map(|k| f64::from(k) + 0.2) {
            let text = |more: &str| {
                let until = format!("{:.1}{more}", from + long);
                let until: &str = &until;
                format!(
                    "(Timeline s (Track v (Clip a {from} :until {until} :fade-in 0.5 :fade-out 0.5))
  (Marker m {from}) (Marker n {until}))"
                )
            };
            let open = Open::new(&text(""));
            for (part, other) in [
                (Part::FadeIn(0, 0), Part::ClipEnd(0, 0)),
                (Part::FadeOut(0, 0), Part::ClipBegin(0, 0)),
            ] {
                let by = open.far(part, open.time(other));
                let goal = open.goes(part, by, snaps(0.001));
                assert_eq!(told(goal), told(open.time(other)), "{}", open.text);
                let then = open.moved(part, goal);
                assert_eq!(told(then.time(part)), told(open.time(other)));
                // The same with a hand that goes far beyond the end, in steps.
                let goal = open.goes(part, 3.0 * by, Sight::from(0.001));
                assert_eq!(told(goal), told(open.time(other)), "{}", open.text);
            }
            let open = Open::new(&text("0000049"));
            let part = Part::FadeIn(0, 0);
            let by = open.far(part, open.time(Part::ClipEnd(0, 0)));
            for sight in [snaps(0.001), Sight::from(0.001)] {
                let then = open.moved(part, open.goes(part, 3.0 * by, sight));
                assert!(then.time(part) <= then.time(Part::ClipEnd(0, 0)));
            }
        }
    }
}

/// Its end comes to stand where the next one begins, although the times between them are none that a computer has exactly.
#[test]
fn a_loop_goes_up_to_the_next() {
    let open = Open::new("(Timeline s (Loop 0.0 83.4) (Loop 93.3 285.0) (Marker m 300))");
    let by = open.far(Part::LoopEnd(0), 93.3);
    for sight in [snaps(1.0), Sight::from(1.0)] {
        let then = open.moved(Part::Loop(0), open.goes(Part::Loop(0), by + 1.0, sight));
        let next = then.time(Part::LoopBegin(1));
        assert_eq!(told(then.time(Part::LoopEnd(0))), told(next));
    }
}
