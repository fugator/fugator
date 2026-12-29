//! Surfaces that take a part of a picture somewhere else (projection mapping): relations between where one puts their
//! points and where the picture lies then. No program is computed here.

use std::path::PathBuf;

use fugator::mapping::{Beam, CELLS, Mapping, Point, Side, Surface, beside};

const NEAR: f64 = 1e-5;

fn is_near(a: Point, b: Point) -> bool {
    (a[0] - b[0]).abs() < NEAR && (a[1] - b[1]).abs() < NEAR
}

fn surface() -> Surface {
    Surface::whole("a wall".to_string())
}

/// One whose corners lie on the wall as if one saw it from the side.
fn slanted() -> Surface {
    let mut surface = surface();
    let corners = [[0.1, 0.2], [0.8, 0.05], [0.7, 0.9], [0.15, 0.6]];
    for (k, at) in [
        (0, corners[0]),
        (1, corners[1]),
        (3, corners[2]),
        (2, corners[3]),
    ] {
        assert!(surface.puts(Side::Wall, k, at));
    }
    assert_eq!(surface.corners(Side::Wall), corners);
    surface
}

fn places() -> impl Iterator<Item = Point> {
    (0..=10).flat_map(|j| (0..=10).map(move |i| [f64::from(i) / 10.0, f64::from(j) / 10.0]))
}

/// A surface that nobody has moved shows the picture where it lies by itself, and needs two triangles for it.
#[test]
fn a_surface_that_was_not_moved_changes_nothing() {
    let tiles = surface().tiles();
    assert_eq!(tiles.triangles().count(), 2);
    assert!(tiles.points.iter().all(|[to, from]| to == from));
    for at in places() {
        assert!(is_near(tiles.back(at).unwrap(), at));
    }
    assert_eq!(tiles.back([1.1, 0.5]), None);
}

/// The corners of the picture lie where one has put them, and what lies on a line there lies on one on the wall, as on a
/// plane that a projector hits from the side.
#[test]
fn a_plane_stays_one() {
    let surface = slanted();
    let square = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
    for (at, corner) in square.into_iter().zip(surface.corners(Side::Wall)) {
        assert!(is_near(surface.on_the_wall(at), corner));
    }
    let middle = surface.on_the_wall([0.5, 0.5]);
    for ends in [[[0.0, 0.0], [1.0, 1.0]], [[1.0, 0.0], [0.0, 1.0]]] {
        let [a, b] = ends.map(|at| surface.on_the_wall(at));
        let off = (b[0] - a[0]) * (middle[1] - a[1]) - (b[1] - a[1]) * (middle[0] - a[0]);
        assert!(off.abs() < NEAR, "{off}");
    }
}

/// The triangles say the same as the surface, also far from the points at which they were cut: nowhere they are off by
/// what one would see.
#[test]
fn the_triangles_are_near_enough() {
    let mut bent = slanted();
    bent.is_divided([3, 2]);
    let [x, y] = bent.points(Side::Wall)[5];
    assert!(bent.puts(Side::Wall, 5, [x + 0.03, y - 0.04]));
    for (surface, off) in [(slanted(), 2e-4), (bent, 3e-4)] {
        let tiles = surface.tiles();
        for at in places() {
            let at = at.map(|of| 0.013 + 0.96 * of);
            let back = tiles.back(surface.on_the_wall(at)).unwrap();
            let far = (back[0] - at[0]).hypot(back[1] - at[1]);
            assert!(far < off, "{at:?} is {far} off");
        }
    }
}

/// A grid changes nothing until one moves a point of it, then that point lies where one has put it and the others stay.
/// A finer grid goes through the points of the one before.
#[test]
fn a_grid_bends_only_what_one_moves() {
    let flat = slanted();
    let mut surface = flat.clone();
    surface.is_divided([4, 2]);
    assert!(!surface.is_bent());
    for at in places() {
        assert!(is_near(surface.on_the_wall(at), flat.on_the_wall(at)));
    }
    let before = surface.points(Side::Wall);
    assert_eq!(before.len(), 15);
    let to = [before[7][0] + 0.05, before[7][1] - 0.08];
    assert!(surface.puts(Side::Wall, 7, to));
    let after = surface.points(Side::Wall);
    for (k, (before, after)) in before.iter().zip(&after).enumerate() {
        assert!(is_near(if k == 7 { to } else { *before }, *after), "{k}");
    }
    // The face has no kink, so what lies between them moves, too.
    assert!(!is_near(
        surface.on_the_wall([0.4, 0.4]),
        flat.on_the_wall([0.4, 0.4])
    ));
    let mut finer = surface.clone();
    finer.is_divided([8, 4]);
    for (k, there) in after.iter().enumerate() {
        let (row, column) = (k / 5, k % 5);
        let of = finer.points(Side::Wall)[2 * row * 9 + 2 * column];
        assert!(is_near(of, *there), "{k}");
    }
    surface.is_flat_again();
    assert_eq!(surface.points(Side::Wall), before);
}

/// A corner takes along what was bent before, and stays bent as it was.
#[test]
fn a_corner_takes_the_grid_along() {
    let mut surface = surface();
    surface.is_divided([2, 2]);
    assert!(surface.puts(Side::Wall, 4, [0.6, 0.6]));
    for (k, at) in [
        (0, [0.0, 0.0]),
        (2, [0.5, 0.0]),
        (8, [0.5, 0.5]),
        (6, [0.0, 0.5]),
    ] {
        assert!(surface.puts(Side::Wall, k, at));
    }
    assert!(is_near(surface.points(Side::Wall)[4], [0.3, 0.3]));
}

/// A corner that would dent the surface stays where it is, as no plane lies in such corners; and so does one that is
/// nowhere.
#[test]
fn a_corner_does_not_go_through_the_surface() {
    for side in [Side::Picture, Side::Wall] {
        let mut surface = surface();
        let before = surface.clone();
        for at in [
            [0.7, 0.7],
            [1.0, 1.0],
            [0.5, 0.5],
            [f64::NAN, 0.0],
            [f64::INFINITY, 0.0],
        ] {
            assert!(!surface.puts(side, 0, at), "{at:?}");
        }
        assert!(!surface.puts(side, 4, [0.5, 0.5]));
        assert!(!surface.moves(side, [f64::NAN, 0.0]));
        assert_eq!(surface, before);
        assert!(surface.puts(side, 0, [0.4, 0.4]));
    }
}

/// In the picture a surface goes as far as its edge and keeps its form there; on the wall it goes beyond.
#[test]
fn a_surface_is_moved_as_a_whole() {
    let mut surface = Surface::middle("a".to_string());
    assert!(surface.moves(Side::Picture, [0.9, -0.1]));
    let corners = surface.corners(Side::Picture);
    assert!(is_near(corners[0], [0.6, 0.2]) && is_near(corners[2], [1.0, 0.6]));
    assert!(surface.moves(Side::Wall, [0.9, -0.1]));
    assert!(is_near(surface.corners(Side::Wall)[2], [1.6, 0.6]));
}

/// Turning it four times, or mirroring it twice, shows it as before.
#[test]
fn turns_and_mirrors() {
    let before = slanted();
    let mut surface = before.clone();
    surface.turns();
    // What was at the upper left is at the upper right.
    let tiles = surface.tiles();
    let right = tiles.points[tiles.pieces[0]];
    assert!(is_near(right[0], before.corners(Side::Wall)[1]) && is_near(right[1], [0.0, 0.0]));
    (0..3).for_each(|_| surface.turns());
    assert_eq!(surface, before);
    surface.mirrors();
    let seen = surface.tiles().points[0][1];
    assert!(is_near(seen, [1.0, 0.0]));
    surface.mirrors();
    assert_eq!(surface, before);
}

/// The edge goes once around, over points that lie beside each other.
#[test]
fn the_edge_goes_around() {
    let mut surface = slanted();
    surface.is_divided([3, 2]);
    surface.puts(Side::Wall, 5, [0.3, 0.3]);
    let tiles = surface.tiles();
    let edge = tiles.edge();
    let [across, down] = tiles.pieces;
    assert_eq!(edge.len(), 2 * (across + down));
    for k in 0..edge.len() {
        let step = edge[k].abs_diff(edge[(k + 1) % edge.len()]);
        assert!(step == 1 || step == across + 1, "{step}");
    }
}

fn mapping() -> Mapping {
    let mut mapping = Mapping::default();
    let mut bent = slanted();
    bent.is_divided([2, 3]);
    bent.puts(Side::Wall, 4, [1.0 / 3.0, 0.3]);
    mapping.change("main", |of| of.extend([surface(), bent]));
    let mut quoted = Surface::middle("\"links\"\nä".to_string());
    quoted.is_soft([0.0, 0.15, 0.0, 1.0 / 3.0]);
    quoted.is_curved(1.8);
    mapping.change("wand", |of| of.push(quoted));
    mapping
}

fn folder(name: &str) -> PathBuf {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    folder
}

/// The file beside the program gives back what was kept, each output by itself, and is gone with the last surface.
#[test]
fn a_file_keeps_it() {
    let file = beside(&folder("mapping").join("show.fuga"));
    assert!(file.ends_with("show.mapping.json"));
    assert_eq!(Mapping::of(&file), Ok(Mapping::default()));
    let mut kept = mapping();
    kept.keep(&file).unwrap();
    assert_eq!(Mapping::of(&file), Ok(kept.clone()));
    assert_eq!(kept.surfaces("main").len(), 2);
    assert_eq!(kept.surfaces("another"), []);
    kept.change("main", Vec::clear);
    kept.change("wand", |of| of.pop());
    assert_eq!(kept, Mapping::default());
    kept.keep(&file).unwrap();
    assert!(!file.exists());
    kept.keep(&file).unwrap();
}

/// A text that does not say a mapping is none: one that is cut off anywhere, and one with a surface that cannot be.
#[test]
fn nobody_reads_what_is_none() {
    let text = mapping().text();
    let whole = text.trim_end();
    for end in (0..whole.len()).filter(|end| whole.is_char_boundary(*end)) {
        assert_eq!(Mapping::read(&whole[..end]), None, "{end}");
    }
    let of = |name: &str, from: &str, to: &str, cells: &str, bends: &str| {
        format!(
            r#"{{"outputs": {{"main": [{{"name": {name}, "from": {from}, "to": {to}, "cells": {cells}, "bends": {bends}}}]}}}}"#
        )
    };
    let (square, none) = (
        "[[0, 0], [1, 0], [1, 1], [0, 1]]",
        "[[0, 0], [0, 0], [0, 0], [0, 0]]",
    );
    let good = of("\"a\"", square, square, "[1, 1]", none);
    assert_eq!(
        Mapping::read(&good).unwrap().surfaces("main"),
        [Surface::whole("a".to_string())]
    );
    // What a file says besides may be missing, as in one from before there was a soft edge, but not be wrong.
    let with = |more: &str| {
        let last = format!("{none}}}");
        good.replace(&last, &format!("{none}, {more}}}"))
    };
    let mut soft = Surface::whole("a".to_string());
    soft.is_soft([0.0, 0.25, 0.0, 0.0]);
    soft.is_curved(2.4);
    let says = with(r#""soft": [0, 0.25, 0, 0], "curve": 2.4"#);
    assert_eq!(Mapping::read(&says).unwrap().surfaces("main"), [soft]);
    for bad in [
        r#""soft": [0, 0.25, 0]"#,
        r#""soft": [0, 2, 0, 0]"#,
        r#""soft": 0.25"#,
        r#""curve": 0"#,
        r#""curve": "2.2""#,
    ] {
        assert_eq!(Mapping::read(&with(bad)), None, "{bad}");
    }
    let too_many = format!("[{}, 1]", CELLS + 1);
    for bad in [
        of("1", square, square, "[1, 1]", none),
        of(
            "\"a\"",
            "[[0, 0], [2, 0], [1, 1], [0, 1]]",
            square,
            "[1, 1]",
            none,
        ),
        of(
            "\"a\"",
            square,
            "[[0, 0], [1, 1], [1, 0], [0, 1]]",
            "[1, 1]",
            none,
        ),
        of("\"a\"", square, "[[0, 0], [1, 0], [1, 1]]", "[1, 1]", none),
        of(
            "\"a\"",
            square,
            "[[0, 0], [1e9, 0], [1, 1], [0, 1]]",
            "[1, 1]",
            none,
        ),
        of("\"a\"", square, square, "[0, 1]", none),
        of("\"a\"", square, square, &too_many, none),
        of("\"a\"", square, square, "[2, 1]", none),
        of(
            "\"a\"",
            square,
            square,
            "[1, 1]",
            "[[0.1, 0], [0, 0], [0, 0], [0, 0]]",
        ),
        of(
            "\"a\"",
            square,
            square,
            "[1, 1]",
            "[[0], [0, 0], [0, 0], [0, 0]]",
        ),
        "[]".to_string(),
        "{}".to_string(),
    ] {
        assert_eq!(Mapping::read(&bad), None, "{bad}");
    }
}

/// What bulges out over an edge cannot be drawn so near that a part of it would lie behind the one who looks: the corner
/// stays where it was, and no place goes out to nowhere.
#[test]
fn a_bulge_stays_before_the_one_who_looks() {
    let mut surface = Surface::whole("a".to_string());
    surface.is_divided([4, 4]);
    for k in [5, 10, 15] {
        let [_, y] = surface.points(Side::Wall)[k];
        assert!(surface.puts(Side::Wall, k, [-0.25, y]));
    }
    let mut is_refused = false;
    for step in 1..50 {
        let y = f64::from(step) / 100.0;
        for (k, at) in [(4, [1.0, y]), (24, [1.0, 1.0 - y])] {
            let before = surface.clone();
            if !surface.puts(Side::Wall, k, at) {
                is_refused = true;
                assert_eq!(surface, before);
            }
            let tiles = surface.tiles();
            let far = tiles.points.iter().flat_map(|[to, _]| *to);
            assert!(far.fold(0.0, |most: f64, of| most.max(of.abs())) < 100.0);
        }
    }
    assert!(is_refused);
}

/// Two who change different outputs do not take anything from each other.
#[test]
fn what_others_changed_is_taken_over() {
    let of = |outputs: &[(&str, &str)]| {
        let mut mapping = Mapping::default();
        for (output, name) in outputs {
            mapping.change(output, |of| of.push(Surface::whole(name.to_string())));
        }
        mapping
    };
    let kept = of(&[("a", "1"), ("b", "1"), ("d", "1")]);
    let mut mine = of(&[("a", "2"), ("b", "1"), ("d", "1")]);
    mine.takes_over(&kept, &of(&[("a", "3"), ("b", "4"), ("c", "5")]));
    assert_eq!(mine, of(&[("a", "2"), ("b", "4"), ("c", "5")]));
}

/// How much light of the picture lies at this place of it, with the surfaces of these projectors.
fn light(mapping: &Mapping, beams: &[String], at: Point) -> f64 {
    let surfaces = beams.iter().flat_map(|of| mapping.surfaces(of));
    let there = surfaces.filter_map(|surface| {
        let [first, _, last, _] = surface.corners(Side::Picture);
        let within = [0, 1].map(|k| (at[k] - first[k]) / (last[k] - first[k]));
        let is_there = within.iter().all(|of| (0.0..=1.0).contains(of));
        is_there.then(|| surface.light(within))
    });
    there.sum()
}

/// Where the parts of two projectors overlap, both together are as bright as one, and beside that each is by itself.
#[test]
fn soft_edges_add_up_to_the_whole() {
    let screens = [[1920, 1080], [1280, 800], [1920, 1200]];
    for count in 1..=3 {
        for overlap in [0.0, 0.15, 0.5] {
            let parts = Surface::side_by_side([3840, 1080], &screens[..count], overlap);
            assert_eq!(parts.len(), count);
            let mut mapping = Mapping::default();
            let beams: Vec<String> = (1..=count)
                .map(|number| {
                    let output = "wand".to_string();
                    Beam { output, number }.to_string()
                })
                .collect();
            for (beam, part) in beams.iter().zip(&parts) {
                mapping.change(beam, |of| of.push(part.clone()));
            }
            for k in 0..200 {
                // Beside the places where one ends, which count for both or for none.
                let at = [(f64::from(k) + 0.37) / 200.0, 0.4];
                let light = light(&mapping, &beams, at);
                assert!(
                    (light - 1.0).abs() < 1e-4,
                    "{count} {overlap} {at:?} {light}"
                );
            }
            // Working out the edges from how the parts lie gives the same again.
            let before = mapping.clone();
            mapping.softens(&beams);
            for beam in &beams {
                let soft = |of: &Mapping| of.surfaces(beam)[0].soft();
                let (a, b) = (soft(&before), soft(&mapping));
                assert!((0..4).all(|k| (a[k] - b[k]).abs() < 1e-5), "{a:?} {b:?}");
            }
            // An edge goes along with its part of the picture, as for a projector that hangs upside down or stands behind
            // the wall.
            let turns = |of: &mut Surface| (0..2).for_each(|_| of.turns());
            let changes: [fn(&mut Surface); 2] = [turns, Surface::mirrors];
            for changes in changes {
                let mut mapping = before.clone();
                for beam in &beams {
                    mapping.change(beam, |of| changes(&mut of[0]));
                }
                for k in 0..200 {
                    let light = light(&mapping, &beams, [(f64::from(k) + 0.37) / 200.0, 0.4]);
                    assert!((light - 1.0).abs() < 1e-4, "{count} {overlap} {light}");
                }
            }
        }
    }
}

/// An edge is soft where a surface of another projector goes on, also above and below and on one that is turned or
/// mirrored, and hard everywhere else.
#[test]
fn only_what_goes_on_elsewhere_is_soft() {
    let lies = |x: [f64; 2], y: [f64; 2]| {
        let mut surface = Surface::whole("a".to_string());
        for (k, at) in [[x[0], y[0]], [x[1], y[0]], [x[1], y[1]], [x[0], y[1]]]
            .into_iter()
            .enumerate()
        {
            assert!(surface.puts(Side::Picture, k, at));
        }
        surface
    };
    let beams = ["a", "a 2"].map(str::to_string);
    let soft = |first: &Surface, second: &Surface| {
        let mut mapping = Mapping::default();
        mapping.change("a", |of| of.push(first.clone()));
        mapping.change("a 2", |of| of.push(second.clone()));
        mapping.softens(&beams);
        beams.each_ref().map(|of| mapping.surfaces(of)[0].soft())
    };
    let above = lies([0.0, 1.0], [0.0, 0.6]);
    let below = lies([0.0, 1.0], [0.4, 1.0]);
    let third = 0.333333;
    let expected = [[0.0, 0.0, third, 0.0], [third, 0.0, 0.0, 0.0]];
    assert_eq!(soft(&above, &below), expected);
    let mut turned = below.clone();
    turned.turns();
    // The upper side of the picture stands at its right side now.
    assert_eq!(soft(&above, &turned)[1], [0.0, third, 0.0, 0.0]);
    let (left, mut right) = (lies([0.0, 0.6], [0.0, 1.0]), lies([0.4, 1.0], [0.0, 1.0]));
    right.mirrors();
    assert_eq!(soft(&left, &right)[1], [0.0, third, 0.0, 0.0]);
    // One lies in the other, or elsewhere.
    let middle = lies([0.3, 0.7], [0.0, 1.0]);
    let whole = Surface::whole("a".to_string());
    assert_eq!(soft(&whole, &middle), [[0.0; 4]; 2]);
    let (first, last) = (lies([0.0, 0.4], [0.0, 1.0]), lies([0.6, 1.0], [0.0, 1.0]));
    assert_eq!(soft(&first, &last), [[0.0; 4]; 2]);
}

/// The triangles of a soft edge say how much light goes there, also between their points: nowhere they are off by what
/// one would see. Beside it all of the light does.
#[test]
fn the_triangles_fade_as_the_edge_does() {
    let mut surface = Surface::whole("a".to_string());
    assert!(surface.tiles().signals.iter().all(|of| *of == 1.0));
    surface.is_soft([0.0, 0.2, 0.0, 0.7]);
    let tiles = surface.tiles();
    assert_eq!(tiles.signals.len(), tiles.points.len());
    let light = |signal: f32| f64::from(signal).powf(surface.curve());
    for [a, b, _] in tiles.triangles() {
        let [at, to] = [a, b].map(|k| tiles.points[k][0]);
        if at[1] != to[1] {
            continue;
        }
        for part in [0.25, 0.5, 0.75] {
            let there = surface.light([at[0] + part * (to[0] - at[0]), at[1]]);
            let [a, b] = [a, b].map(|k| tiles.signals[k]);
            let drawn = light(a + part as f32 * (b - a));
            assert!((there - drawn).abs() < 0.004, "{at:?}: {there} {drawn}");
        }
    }
}

/// The parts of the picture stand on their screens without being pulled, as large as they fit.
#[test]
fn parts_keep_their_form() {
    for picture in [[3840, 1080], [1000, 1000]] {
        let screens = [[1920, 1080], [1024, 768]];
        let parts = Surface::side_by_side(picture, &screens, 0.2);
        for (part, screen) in parts.iter().zip(screens) {
            let sides = |side: Side| {
                let [first, _, last, _] = part.corners(side);
                [last[0] - first[0], last[1] - first[1]]
            };
            // How large the picture lies on that screen by itself, in pixels.
            let [w, h] = [0, 1].map(|k| f64::from(screen[k]) / f64::from(picture[k]));
            let lies = picture.map(|of| f64::from(of) * w.min(h));
            let (from, to) = (sides(Side::Picture), sides(Side::Wall));
            let seen = [0, 1].map(|k| to[k] * lies[k]);
            let slim = |of: [f64; 2]| of[0] / of[1];
            let own = slim([0, 1].map(|k| from[k] * f64::from(picture[k])));
            assert!((slim(seen) - own).abs() < 1e-3 * own);
            let fills = [0, 1].map(|k| seen[k] / f64::from(screen[k]));
            let most = fills[0].max(fills[1]);
            assert!((most - 1.0).abs() < 1e-3, "{fills:?}");
        }
    }
}

/// A projector that throws an output once more has a name of its own, which no output has.
#[test]
fn each_projector_has_a_name() {
    for (output, number, name) in [("wand", 1, "wand"), ("wand", 2, "wand 2")] {
        let output = output.to_string();
        let beam = Beam { output, number };
        assert_eq!(beam.to_string(), name);
        assert_eq!(Beam::read(name), beam);
    }
    assert_eq!(Beam::read("wand 1"), Beam::of("wand 1"));
}
