//! What moves points in space: with three scales and shears, as a file has them, and without, as a `Pose` does.

use fugator::figure::Lie;

pub(super) type Point = [f64; 3];

/// The rows of a matrix that moves points: what turns and stretches them, and behind it where it brings them.
pub(super) type Matrix = [[f64; 4]; 3];

pub(super) const UNMOVED: Matrix = [
    [1.0, 0.0, 0.0, 0.0],
    [0.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0],
];

/// Where a node stands in the one above it, as the file says it: first the scales, then the rotation, then the place.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Stands {
    pub(super) pos: Point,
    /// `w`, `x`, `y` and `z`.
    pub(super) rot: [f64; 4],
    pub(super) scales: Point,
}

impl Stands {
    pub(super) const STILL: Stands = Stands {
        pos: [0.0; 3],
        rot: [1.0, 0.0, 0.0, 0.0],
        scales: [1.0; 3],
    };

    /// With one scale for all axes (MODEL-19).
    pub(super) fn lie(&self) -> Lie {
        let [x, y, z] = self.scales;
        let is_even = x == y && y == z && x > 0.0;
        let scale = if is_even { x } else { (x * y * z).abs().cbrt() };
        Lie {
            pos: self.pos.map(|of| of as f32),
            rot: of_length_one(self.rot).map(|of| of as f32),
            scale: scale as f32,
        }
    }

    /// The nearest that has the same points; the shear of a matrix goes.
    pub(super) fn of(matrix: &Matrix) -> Stands {
        let column = |k: usize| [matrix[0][k], matrix[1][k], matrix[2][k]];
        let [x, y, z] = [column(0), column(1), column(2)];
        let scales = [length(x), length(y), length(z)];
        let across = unit(x).unwrap_or([1.0, 0.0, 0.0]);
        let along = dot(across, y);
        let up = unit([0, 1, 2].map(|k| y[k] - along * across[k]));
        let up = up.unwrap_or_else(|| beside(across));
        let front = cross(across, up);
        // A mirror image: one axis goes the other way.
        let depth = if dot(front, z) < 0.0 {
            -scales[2]
        } else {
            scales[2]
        };
        Stands {
            pos: column(3),
            rot: rotation([across, up, front]),
            scales: [scales[0], scales[1], depth],
        }
    }
}

/// What a matrix does as a `Pose` does it: its volume stays.
pub(super) fn lie_of(matrix: &Matrix) -> Lie {
    let stands = Stands::of(matrix);
    let column = |k: usize| [matrix[0][k], matrix[1][k], matrix[2][k]];
    let volume = dot(cross(column(0), column(1)), column(2)).abs().cbrt();
    Lie {
        scale: volume as f32,
        ..stands.lie()
    }
}

/// First `b`, then `a`.
pub(super) fn after(a: &Matrix, b: &Matrix) -> Matrix {
    let of = |row: usize, k: usize| {
        let sum: f64 = (0..3).map(|n| a[row][n] * b[n][k]).sum();
        sum + if k == 3 { a[row][3] } else { 0.0 }
    };
    [0, 1, 2].map(|row| [0, 1, 2, 3].map(|k| of(row, k)))
}

/// What undoes it; none where it presses the space flat.
pub(super) fn undone(of: &Matrix) -> Option<Matrix> {
    let rows = of.map(|[x, y, z, _]| [x, y, z]);
    let columns = [
        cross(rows[1], rows[2]),
        cross(rows[2], rows[0]),
        cross(rows[0], rows[1]),
    ];
    let volume = dot(rows[0], columns[0]);
    let is_flat = volume == 0.0 || !volume.is_finite();
    (!is_flat).then(|| {
        [0, 1, 2].map(|k| {
            let row = [0, 1, 2].map(|n| columns[n][k] / volume);
            let back = -(0..3).map(|n| row[n] * of[n][3]).sum::<f64>();
            [row[0], row[1], row[2], back]
        })
    })
}

pub(super) fn placed(of: &Matrix, p: Point) -> Point {
    of.map(|[x, y, z, w]| x * p[0] + y * p[1] + z * p[2] + w)
}

/// Where the normal of what this matrix moves points, of any length: also of one that is stretched, or pressed flat.
pub(super) fn turned(of: &Matrix, normal: Point) -> Point {
    let rows = of.map(|[x, y, z, _]| [x, y, z]);
    let way = if volume(of) < 0.0 { -1.0 } else { 1.0 };
    let across = [
        cross(rows[1], rows[2]),
        cross(rows[2], rows[0]),
        cross(rows[0], rows[1]),
    ];
    across.map(|row| way * dot(row, normal))
}

/// How large the space becomes; below 0 for a mirror image.
pub(super) fn volume(of: &Matrix) -> f64 {
    let rows = of.map(|[x, y, z, _]| [x, y, z]);
    dot(rows[0], cross(rows[1], rows[2]))
}

pub(super) fn dot(a: Point, b: Point) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub(super) fn cross(a: Point, b: Point) -> Point {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn length(of: Point) -> f64 {
    dot(of, of).sqrt()
}

/// The same way with length 1; none for one without a length.
pub(super) fn unit(of: Point) -> Option<Point> {
    let length = length(of);
    (length > 0.0 && length.is_finite()).then(|| of.map(|k| k / length))
}

/// The normal of the triangle whose corners run against the clock when it is seen from the front (MODEL-38).
pub(super) fn normal([a, b, c]: [Point; 3]) -> Option<Point> {
    let side = |to: Point| [0, 1, 2].map(|k| to[k] - a[k]);
    unit(cross(side(b), side(c)))
}

/// Some direction at a right angle to this one of length 1.
fn beside(of: Point) -> Point {
    let least = if of[0].abs() < 0.9 {
        [1.0, 0.0, 0.0]
    } else {
        [0.0, 1.0, 0.0]
    };
    unit(cross(of, least)).unwrap_or([0.0, 1.0, 0.0])
}

pub(super) fn of_length_one(of: [f64; 4]) -> [f64; 4] {
    let length = of.iter().map(|k| k * k).sum::<f64>().sqrt();
    of.map(|k| k / length)
}

/// The rotation that brings the axes there.
fn rotation([x, y, z]: [Point; 3]) -> [f64; 4] {
    // Of the four numbers the one is computed first that is large, so that nothing is divided by almost 0.
    let whole = [
        1.0 + x[0] + y[1] + z[2],
        1.0 + x[0] - y[1] - z[2],
        1.0 - x[0] + y[1] - z[2],
        1.0 - x[0] - y[1] + z[2],
    ];
    let most = (0..4).max_by(|&a, &b| whole[a].total_cmp(&whole[b]));
    let of = match most.unwrap_or(0) {
        0 => [whole[0], y[2] - z[1], z[0] - x[2], x[1] - y[0]],
        1 => [y[2] - z[1], whole[1], x[1] + y[0], z[0] + x[2]],
        2 => [z[0] - x[2], x[1] + y[0], whole[2], y[2] + z[1]],
        _ => [x[1] - y[0], z[0] + x[2], y[2] + z[1], whole[3]],
    };
    of_length_one(of)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The matrix of what stands so.
    fn matrix(of: &Stands) -> Matrix {
        let [w, x, y, z] = of.rot;
        let turns = [
            [
                1.0 - 2.0 * (y * y + z * z),
                2.0 * (x * y - w * z),
                2.0 * (x * z + w * y),
            ],
            [
                2.0 * (x * y + w * z),
                1.0 - 2.0 * (x * x + z * z),
                2.0 * (y * z - w * x),
            ],
            [
                2.0 * (x * z - w * y),
                2.0 * (y * z + w * x),
                1.0 - 2.0 * (x * x + y * y),
            ],
        ];
        [0, 1, 2].map(|row| {
            let [a, b, c] = [0, 1, 2].map(|k| turns[row][k] * of.scales[k]);
            [a, b, c, of.pos[row]]
        })
    }

    fn is_near(a: &Matrix, b: &Matrix) -> bool {
        let mut pairs = a.iter().flatten().zip(b.iter().flatten());
        pairs.all(|(a, b)| (a - b).abs() < 1e-9)
    }

    /// Rotations of every kind, so that each of the four numbers is the largest once.
    fn some() -> Vec<Stands> {
        let rotations = [
            [1.0, 0.0, 0.0, 0.0],
            [0.1, 0.9, 0.2, -0.3],
            [-0.2, 0.1, 0.8, 0.3],
            [0.1, -0.3, 0.2, 0.9],
            [0.7, 0.2, -0.5, 0.1],
        ];
        let stands = rotations.iter().flat_map(|&rot| {
            [[1.0; 3], [2.0, 0.5, 3.0], [1.5, 1.0, -2.0]].map(|scales| Stands {
                pos: [0.5, -2.0, 7.0],
                rot: of_length_one(rot),
                scales,
            })
        });
        stands.collect()
    }

    #[test]
    fn a_matrix_and_what_is_read_from_it_move_points_alike() {
        for of in some() {
            let there = matrix(&of);
            assert!(is_near(&matrix(&Stands::of(&there)), &there), "{of:?}");
            let back = undone(&there).unwrap();
            assert!(is_near(&after(&back, &there), &UNMOVED), "{of:?}");
            let p = placed(&back, placed(&there, [3.0, 4.0, 5.0]));
            let is_there = p
                .iter()
                .zip([3.0, 4.0, 5.0])
                .all(|(a, b)| (a - b).abs() < 1e-9);
            assert!(is_there, "{of:?}");
        }
    }

    #[test]
    fn a_normal_stays_at_a_right_angle_to_its_triangle() {
        let triangle = [[0.0, 0.0, 1.0], [2.0, 0.0, 0.0], [0.0, 3.0, 0.5]];
        for of in some() {
            let there = matrix(&of);
            let moved = triangle.map(|p| placed(&there, p));
            let own = normal(moved).unwrap();
            let with = unit(turned(&there, normal(triangle).unwrap())).unwrap();
            // In a mirror image the corners run the other way.
            let way = if volume(&there) < 0.0 { -1.0 } else { 1.0 };
            assert!((dot(own, with) - way).abs() < 1e-9, "{of:?}");
        }
    }

    #[test]
    fn what_has_no_length_says_so() {
        assert_eq!(normal([[1.0; 3], [2.0; 3], [3.0; 3]]), None);
        assert_eq!(undone(&[[0.0; 4]; 3]), None);
        // Pressed flat, it still has a rotation.
        let flat = Stands::of(&[[0.0; 4]; 3]);
        assert!(flat.rot.iter().all(|of| of.is_finite()));
        assert_eq!(flat.lie().scale, 0.0);
    }
}
