//! The contours of a picture of a font as lines (LETTER-36). How many they are depends on how large one sees the picture:
//! they lie beside the contours by no more than twice what is allowed, once where a line stands for a curve, and once
//! where a corner is left out as the last one is so near.

use crate::typeface::{Contour, Outline, Part};

/// How far a line may lie from its curve, and a corner that is left out from the last one, in texels: a sixteenth, a
/// quarter of the way between two probes, and only where there is no room for that many corners, one of the others.
pub(crate) const BESIDE: [f64; 5] = [1.0 / 16.0, 1.0 / 8.0, 1.0 / 4.0, 1.0 / 2.0, 1.0];

/// How many lines stand for a curve at most: enough for one of some hundred thousand texels.
const LINES_OF_A_CURVE: f64 = 1024.0;

/// What there is room for: corners that are drawn, and points on curves that are computed.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Room {
    pub(crate) corners: usize,
    pub(crate) points: usize,
}

/// A straight line or a curve by its points: two, three or four of these.
struct Curve {
    points: [[f64; 2]; 4],
    grade: usize,
}

/// The corners of each contour, in units of the font, or nothing where there is no room for them. Two that lie nearer than
/// `beside` units are the same.
pub(crate) fn contours(
    outline: &Outline,
    beside: f64,
    room: &mut Room,
) -> Option<Vec<Vec<[f64; 2]>>> {
    let contours = outline.contours.iter().map(|contour| {
        let mut corners = Vec::new();
        // What ends here ends where it began, so that the last of the corners closes it.
        let mut last = contour.begin.map(f64::from);
        for curve in curves(contour) {
            let count = curve.lines(beside);
            for k in 1..=count {
                room.points = room.points.checked_sub(1)?;
                let corner = curve.point(k as f64 / count as f64);
                if length([0, 1].map(|n| corner[n] - last[n])) > beside {
                    room.corners = room.corners.checked_sub(1)?;
                    corners.push(corner);
                    last = corner;
                }
            }
        }
        Some(corners)
    });
    contours.collect()
}

/// The parts of a contour, each from the end of the one before.
fn curves(contour: &Contour) -> impl Iterator<Item = Curve> {
    let parts = contour.parts.iter();
    parts.scan(contour.begin, |begin, part| {
        let begin = std::mem::replace(begin, part.end());
        let (points, grade) = match *part {
            Part::Line(end) => ([begin, end, end, end], 1),
            Part::Quadratic([a, end]) => ([begin, a, end, end], 2),
            Part::Cubic([a, b, end]) => ([begin, a, b, end], 3),
        };
        Some(Curve {
            points: points.map(|point| point.map(f64::from)),
            grade,
        })
    })
}

impl Curve {
    /// How many lines stand for it: from a line of the length 1/n it lies away by at most the greatest second derivative
    /// times 1/8n².
    fn lines(&self, beside: f64) -> usize {
        let bends = self.points[..=self.grade].windows(3).map(|of| {
            let bend = [0, 1].map(|n| of[0][n] - 2.0 * of[1][n] + of[2][n]);
            length(bend)
        });
        let grade = self.grade as f64;
        let bend = grade * (grade - 1.0) * bends.fold(0.0, f64::max);
        let count = (bend / (8.0 * beside)).sqrt().ceil();
        count.clamp(1.0, LINES_OF_A_CURVE) as usize
    }

    /// The point at this share of it: between each two points the one at the share, until one is left.
    fn point(&self, share: f64) -> [f64; 2] {
        let mut points = self.points;
        for left in (0..self.grade).rev() {
            for k in 0..=left {
                let [a, b] = [points[k], points[k + 1]];
                points[k] = [0, 1].map(|n| a[n] + (b[n] - a[n]) * share);
            }
        }
        points[0]
    }
}

/// With roots alone, which have the same bits on every system.
fn length([x, y]: [f64; 2]) -> f64 {
    (x * x + y * y).sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;

    const ROOM: Room = Room {
        corners: 1 << 20,
        points: 1 << 20,
    };

    /// Something like a leaf, with each kind of part, and a dot beside it.
    fn leaf() -> Outline {
        let of = |begin, parts: &[Part]| Contour {
            begin,
            parts: parts.to_vec(),
        };
        let leaf = [
            Part::Cubic([[90.0, 700.0], [-400.0, 900.0], [500.0, 1000.0]]),
            Part::Quadratic([[900.0, 400.0], [600.0, 10.0]]),
            Part::Line([600.0, 0.0]),
            Part::Line([0.0, 0.0]),
        ];
        let dot = [[701.0, 0.0], [701.0, 1.0], [700.0, 0.0]].map(Part::Line);
        Outline {
            contours: vec![of([0.0, 0.0], &leaf), of([700.0, 0.0], &dot)],
        }
    }

    /// How far a point lies from the nearest of the lines between these corners.
    fn away(from: &[[f64; 2]], [x, y]: [f64; 2]) -> f64 {
        let nearest = (0..from.len()).map(|k| {
            let ([ax, ay], [bx, by]) = (from[k], from[(k + 1) % from.len()]);
            let along = [bx - ax, by - ay];
            let share = (x - ax) * along[0] + (y - ay) * along[1];
            let share = (share / (along[0].powi(2) + along[1].powi(2))).clamp(0.0, 1.0);
            length([ax + share * along[0] - x, ay + share * along[1] - y])
        });
        nearest.fold(f64::INFINITY, f64::min)
    }

    /// LETTER-36: nothing of a contour lies farther from its lines than twice what is allowed.
    #[test]
    fn the_lines_lie_beside_the_contours() {
        let leaf = leaf();
        let mut counts = Vec::new();
        for beside in [0.01, 0.1, 1.5, 20.0] {
            let drawn = contours(&leaf, beside, &mut { ROOM }).unwrap();
            for curve in curves(&leaf.contours[0]) {
                for k in 0..=1000 {
                    let away = away(&drawn[0], curve.point(f64::from(k) / 1000.0));
                    assert!(away <= 2.0 * beside, "{away} {beside}");
                }
            }
            // What is smaller than that is gone.
            assert_eq!(drawn[1].is_empty(), beside > 1.0);
            counts.push(drawn[0].len());
        }
        assert!(counts.is_sorted_by(|a, b| a > b), "{counts:?}");
    }

    #[test]
    fn there_are_no_more_corners_than_there_is_room_for() {
        let mut room = ROOM;
        let drawn = contours(&leaf(), 0.1, &mut room).unwrap();
        let corners = drawn.iter().map(Vec::len).sum();
        assert_eq!(ROOM.corners - room.corners, corners);
        let points = ROOM.points - room.points;
        let has_room = |corners, points| {
            let mut room = Room { corners, points };
            contours(&leaf(), 0.1, &mut room).is_some()
        };
        assert!(has_room(corners, points));
        assert!(!has_room(corners - 1, points) && !has_room(corners, points - 1));
    }
}
