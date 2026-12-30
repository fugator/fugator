//! Surfaces that take a part of a picture somewhere else (projection mapping): relations between where one puts their
//! points and where the picture lies then. No program is computed here.

use std::path::PathBuf;

use fugator::mapping::{CELLS, Mapping, Point, Side, Surface, beside};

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
    let quoted = Surface::middle("\"links\"\nä".to_string());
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
