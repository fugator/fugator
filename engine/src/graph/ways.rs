//! The ways of the wires between nodes that lie where someone has put them: a wire goes down to what it leads
//! to, around what lies between, and one that leads up runs beside it.
//!
//! As in `layout`, only sums, differences, products and quotients are taken here.

use super::layout::{Path, Point, Rect};

/// Between a wire and a box it goes around, and between two wires that lead up.
const BESIDE: f64 = 11.0;
const LANE: f64 = 9.0;
/// How near a wire comes to a box at least.
const NEAR: f64 = 4.0;
/// How far down a wire needs to swing over.
const SWING: f64 = 14.0;
/// In how many pieces a curve is looked at.
const PIECES: usize = 12;
/// How often a wire looks for another way at most.
const TRIES: usize = 24;

/// What the wires of a region go around.
pub(super) struct Ways {
    boxes: Vec<Rect>,
    /// The straight pieces of the wires that lead up so far: those that go down and those that go over, each
    /// with its place and from where to where it goes.
    down: Vec<[f64; 3]>,
    over: Vec<[f64; 3]>,
    /// Where the other wires run beside a box, in the same way, each with where it comes from.
    beside: Vec<([f64; 3], Point)>,
    /// Left of this no wire runs.
    left: f64,
}

impl Ways {
    pub(super) fn new(boxes: Vec<Rect>, left: f64) -> Ways {
        Ways {
            boxes,
            down: Vec::new(),
            over: Vec::new(),
            beside: Vec::new(),
            left,
        }
    }

    /// The way of a wire from one point to another. Boxes that touch an end hold nothing up.
    pub(super) fn way(&mut self, from: Point, to: Point) -> Path {
        match leads_up(from, to) {
            true => self.up(from, to),
            false => Path {
                points: self.around(from, to),
                back: false,
            },
        }
    }

    /// Down, and around each box on the way at the side that is nearer.
    fn around(&mut self, from: Point, to: Point) -> Vec<Point> {
        let mut points = vec![from];
        let mut at = from;
        for _ in 0..TRIES.max(self.boxes.len()) {
            let Some((x, [top, bottom])) = self.next(from, at, to) else {
                break;
            };
            self.beside.push(([x, top, bottom], from));
            points.extend([top, bottom].map(|y| Point { x, y }));
            at = Point { x, y: bottom };
            if bottom >= to.y - SWING {
                break;
            }
        }
        points.push(to);
        points
    }

    /// Beside the box that a wire from `from` goes around next, where it has come to `at`: the place, and from
    /// where to where the wire runs there.
    fn next(&self, from: Point, at: Point, to: Point) -> Option<(f64, [f64; 2])> {
        let (mut next, mut aim, mut above) = (None, to, f64::INFINITY);
        loop {
            let ahead = self.boxes.iter();
            let ahead =
                ahead.filter(|b| b.bottom() > at.y + NEAR && b.y < aim.y - NEAR && b.y < above);
            let met = ahead.filter_map(|b| Some((b, crosses(at, aim, b)?)));
            // On the way to the place beside a box there may be another one above it.
            let Some((first, x)) = met.min_by(|(a, _), (b, _)| a.y.total_cmp(&b.y)) else {
                return next;
            };
            // Between two boxes it may need to swing over in less than it would like to.
            let room = SWING.min((first.bottom().min(aim.y) - at.y) / 3.0);
            let top = first.y.max(at.y + room);
            let bottom = first.bottom().min(aim.y - SWING.min((aim.y - top) / 2.0));
            // Where another box follows without room to swing over, the place is beside both.
            let below = (bottom + SWING).min(to.y - NEAR).max(bottom);
            let free = self.beside(from, x, [top, below]);
            let free = free.or_else(|| self.beside(from, x, [top, bottom]));
            let x = free.unwrap_or(x);
            (next, aim, above) = (Some((x, [top, bottom])), Point { x, y: top }, first.y);
        }
    }

    /// Beside what lies between, and in from above.
    fn up(&mut self, from: Point, to: Point) -> Path {
        let (mut low, mut high) = (from.y + LANE, to.y - LANE);
        let mut x = from.x;
        for _ in 0..TRIES {
            x = self.lane([from.x, to.x], [high, low]);
            let before = (low, high);
            let over = |y: f64, end: f64| self.is_over_one(y, [x.min(end), x.max(end)]);
            for _ in 0..TRIES {
                let Some([_, bottom]) = over(low, from.x) else {
                    break;
                };
                low = bottom + LANE;
            }
            for _ in 0..TRIES {
                let Some([top, _]) = over(high, to.x) else {
                    break;
                };
                high = top - LANE;
            }
            if (low, high) == before {
                break;
            }
        }
        self.down.push([x, high, low]);
        self.over.push([low, x.min(from.x), x.max(from.x)]);
        self.over.push([high, x.min(to.x), x.max(to.x)]);
        let points = [
            (from.x, from.y),
            (from.x, low),
            (x, low),
            (x, high),
            (to.x, high),
            (to.x, to.y),
        ];
        Path {
            points: points.map(|(x, y)| Point { x, y }).to_vec(),
            back: true,
        }
    }

    /// The place nearest to `x` where a wire that comes from there runs down from one height to another and meets
    /// neither a box, nor a wire that leads up or comes from elsewhere.
    fn beside(&self, from: Point, x: f64, [top, bottom]: [f64; 2]) -> Option<f64> {
        let there = |b: &&Rect| b.y < bottom && b.bottom() > top;
        let boxes = self.boxes.iter().filter(there);
        let boxes: Vec<[f64; 2]> = boxes.map(|b| [b.x, b.right()]).collect();
        let wires = self.beside.iter();
        let wires =
            wires.filter(|([_, high, low], of)| *of != from && *high < bottom && *low > top);
        let wires = wires.map(|(wire, _)| wire).chain(self.meets([top, bottom]));
        let wires: Vec<f64> = wires.map(|[x, ..]| *x).collect();
        let taken = Taken::by(self.left, &boxes, (&wires, NEAR));
        let sides = boxes
            .iter()
            .flat_map(|[left, right]| [left - BESIDE, right + BESIDE]);
        let lanes = wires.iter().flat_map(|x| [x - LANE, x + LANE]);
        let free = sides.chain(lanes).filter(|at| taken.is_free(at));
        nearest(free, |at| (at - x).abs())
    }

    /// The wires that lead up and run between these heights.
    fn meets(&self, [high, low]: [f64; 2]) -> impl Iterator<Item = &[f64; 3]> {
        let wires = self.down.iter();
        wires.filter(move |[_, top, bottom]| *top < low && *bottom > high)
    }

    /// The place nearest to both ends where a wire leads up and meets neither a box nor another wire.
    fn lane(&self, ends: [f64; 2], [high, low]: [f64; 2]) -> f64 {
        let boxes = self.boxes.iter();
        let boxes = boxes.filter(|b| b.y < low && b.bottom() > high);
        let boxes: Vec<[f64; 2]> = boxes.map(|b| [b.x, b.right()]).collect();
        let wires = self.beside.iter().map(|(wire, _)| wire);
        let wires = wires.filter(|[_, top, bottom]| *top < low && *bottom > high);
        let wires = wires.chain(self.meets([high, low]));
        let wires: Vec<f64> = wires.map(|[x, ..]| *x).collect();
        let taken = Taken::by(self.left, &boxes, (&wires, LANE - 0.5));
        let sides = boxes
            .iter()
            .flat_map(|[left, right]| [left - LANE, right + LANE]);
        let lanes = wires.iter().flat_map(|x| [x - LANE, x + LANE]);
        let all = ends.into_iter().chain(sides).chain(lanes);
        let far = |at: f64| ends.iter().map(|end| (at - end).abs()).sum();
        let right = boxes
            .iter()
            .map(|[_, right]| *right)
            .chain(wires.iter().copied());
        // Right of everything there is always room.
        let last = right.fold(ends[0].max(ends[1]), f64::max) + LANE;
        nearest(all.filter(|at| taken.is_free(at)), far).unwrap_or(last)
    }

    /// The upper and the lower edge of what lies in the way of a wire that goes over at this height.
    fn is_over_one(&self, y: f64, [left, right]: [f64; 2]) -> Option<[f64; 2]> {
        let boxes = self.boxes.iter();
        let mut boxes = boxes.filter(|b| b.x < right && b.right() > left);
        let met = boxes.find(|b| y > b.y - NEAR && y < b.bottom() + NEAR);
        let wire = || {
            let mut wires = self.over.iter();
            wires.find(|[at, from, to]| (at - y).abs() < NEAR && *from < right && *to > left)
        };
        met.map(|b| [b.y, b.bottom()])
            .or_else(|| wire().map(|[at, ..]| [*at, *at]))
    }

    /// How far up and down the wires reach that lead up, if there are some.
    pub(super) fn reach(&self) -> Option<[f64; 2]> {
        let tops = self.down.iter().map(|[_, high, _]| *high);
        let bottoms = self.down.iter().map(|[.., low]| *low);
        (!self.down.is_empty()).then(|| {
            [
                tops.fold(f64::INFINITY, f64::min),
                bottoms.fold(f64::NEG_INFINITY, f64::max),
            ]
        })
    }
}

/// Where on its way over no wire can run down: from where to where each, from left to right, and none meets the next.
struct Taken(Vec<[f64; 2]>);

impl Taken {
    /// By boxes, each from its left to its right, by wires that another one keeps so far away from, and by all that is
    /// left of the place where no wire runs.
    fn by(left: f64, boxes: &[[f64; 2]], (wires, apart): (&[f64], f64)) -> Taken {
        let boxes = boxes
            .iter()
            .map(|[left, right]| [left - NEAR, right + NEAR]);
        let wires = wires.iter().map(|x| [x - apart, x + apart]);
        let mut all: Vec<[f64; 2]> = boxes.chain(wires).collect();
        all.push([f64::NEG_INFINITY, left]);
        all.sort_by(|a, b| a[0].total_cmp(&b[0]));
        all.dedup_by(|next, last| {
            let is_met = next[0] < last[1];
            if is_met {
                last[1] = last[1].max(next[1]);
            }
            is_met
        });
        Taken(all)
    }

    fn is_free(&self, at: &f64) -> bool {
        let before = self.0.partition_point(|[left, _]| left < at);
        before == 0 || self.0[before - 1][1] <= *at
    }
}

/// Whether a wire between these points leads up, beside all that lies between.
pub(super) fn leads_up(from: Point, to: Point) -> bool {
    to.y < from.y + NEAR
}

/// Where a wire that swings over from one point to another meets a box; none where it does not.
fn crosses(from: Point, to: Point, of: &Rect) -> Option<f64> {
    let middle = (from.y + to.y) / 2.0;
    let at = |k: usize| {
        let t = k as f64 / PIECES as f64;
        let s = 1.0 - t;
        let (a, b, c, d) = (s * s * s, 3.0 * s * s * t, 3.0 * s * t * t, t * t * t);
        Point {
            x: (a + b) * from.x + (c + d) * to.x,
            y: a * from.y + (b + c) * middle + d * to.y,
        }
    };
    (0..PIECES).find_map(|k| {
        let (a, b) = (at(k), at(k + 1));
        let is_met = a.y < of.bottom()
            && b.y > of.y
            && a.x.min(b.x) < of.right() + NEAR
            && a.x.max(b.x) > of.x - NEAR;
        is_met.then_some((a.x + b.x) / 2.0)
    })
}

/// The one of these places that is the least far; of several the first.
fn nearest(places: impl Iterator<Item = f64>, far: impl Fn(f64) -> f64) -> Option<f64> {
    places.min_by(|a, b| far(*a).total_cmp(&far(*b)))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What is taken is what one of the boxes and wires takes, looked at one by one.
    #[test]
    fn a_place_is_taken_by_what_stands_there() {
        let mut chance = 7_u64;
        let mut below = |n: u64| {
            chance = chance
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1);
            ((chance >> 33) % n) as f64
        };
        for count in 0..60 {
            let mut boxes = Vec::new();
            let mut wires = Vec::new();
            for _ in 0..count / 6 {
                let left = below(400);
                boxes.push([left, left + 5.0 + below(60)]);
                wires.push(below(400));
            }
            let left = below(30);
            let taken = Taken::by(left, &boxes, (&wires, LANE - 0.5));
            for at in 0..1000 {
                let at = f64::from(at) / 2.0;
                let is_met = |of: &[f64; 2]| at > of[0] - NEAR && at < of[1] + NEAR;
                let is_near = |x: &f64| (at - x).abs() < LANE - 0.5;
                let is_free = at >= left && !boxes.iter().any(is_met) && !wires.iter().any(is_near);
                assert_eq!(taken.is_free(&at), is_free, "{at}: {boxes:?} {wires:?}");
            }
        }
    }
}
