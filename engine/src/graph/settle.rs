//! Where the nodes of a region lie of which someone has put one somewhere: those that have a place lie there,
//! and a new one finds its own beside what it belongs to. What someone has put there stays. The others make
//! room where something else needs it, by going as little away as they can.

use super::layout::{Point, Rect};
use super::places::Spot;

/// What lies in a region, or on the sheet.
pub(super) struct Lot<'g> {
    /// The nodes in the order of the text, each with how wide and high it is.
    pub nodes: Vec<(usize, [f64; 2])>,
    /// For each of them the one it lies with, by its number in this list.
    pub with: Vec<Option<usize>>,
    pub spots: Vec<Option<Spot>>,
    /// The wires that lead down between two of them, by their numbers in this list.
    pub links: Vec<[usize; 2]>,
    /// How far apart two of them lie beside one another, and one below the other.
    pub apart: [f64; 2],
    /// Where each would lie if nobody had put anything anywhere.
    pub by_itself: &'g dyn Fn() -> Vec<Point>,
}

/// A node with its place, before the others make room.
struct Settler {
    at: Rect,
    comes: Comes,
    /// How far down it stands in the order in which they make room.
    height: f64,
}

/// How a node comes to its place.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Comes {
    /// Someone has put it there.
    Moved,
    /// It is new and stands between two others, so that what comes behind it goes down.
    Between,
    Laid,
    /// It is new.
    Beside,
}

impl Lot<'_> {
    /// Whether one of them has a place.
    pub(super) fn is_arranged(&self) -> bool {
        self.spots.iter().any(Option::is_some)
    }

    /// Where each lies, from the point that all share.
    pub(super) fn settled(&self) -> Vec<Rect> {
        let mut known = self.known();
        let new: Vec<usize> = (0..known.len()).filter(|&k| known[k].is_none()).collect();
        let mut settlers: Vec<Option<Settler>> = known
            .iter()
            .zip(&self.spots)
            .map(|(place, spot)| {
                let is_moved = spot.is_some_and(|spot| spot.is_moved);
                place.map(|at| Settler {
                    at,
                    comes: if is_moved { Comes::Moved } else { Comes::Laid },
                    height: at.y,
                })
            })
            .collect();
        if !new.is_empty() {
            for (k, comes) in self.in_order(new, &known, &(self.by_itself)()) {
                known[k] = Some(comes.at);
                settlers[k] = Some(comes);
            }
        }
        self.make_room(&settlers.into_iter().flatten().collect::<Vec<_>>())
    }

    fn rect(&self, k: usize, at: Point) -> Rect {
        let [width, height] = self.nodes[k].1;
        let Point { x, y } = at;
        Rect {
            x,
            y,
            width,
            height,
        }
    }

    /// Where those lie that have a place. One that lies with another has one only where that has.
    fn known(&self) -> Vec<Option<Rect>> {
        let mut known: Vec<Option<Rect>> = vec![None; self.nodes.len()];
        for k in 0..self.nodes.len() {
            // From the first that lies with no other down to this one.
            let mut way = vec![k];
            while let Some(with) = self.with[way[way.len() - 1]] {
                way.push(with);
            }
            let mut from = Some(Point::default());
            for k in way.into_iter().rev() {
                let at = from.zip(self.spots[k]).map(|(from, spot)| Point {
                    x: from.x + spot.at.x,
                    y: from.y + spot.at.y,
                });
                known[k] = at.map(|at| self.rect(k, at));
                from = at;
            }
        }
        known
    }

    /// Those that a node takes something from.
    fn from(&self, k: usize) -> impl Iterator<Item = usize> {
        let links = self.links.iter().filter(move |[_, to]| *to == k);
        links.map(|[from, _]| *from)
    }

    /// Those that a node gives something to.
    fn to(&self, k: usize) -> impl Iterator<Item = usize> {
        let links = self.links.iter().filter(move |[from, _]| *from == k);
        links.map(|[_, to]| *to)
    }

    /// Finds the places of the new ones: first of those that take something from one that has a place, from top to
    /// bottom, and then of the others from bottom to top, so that each finds the one there to which it belongs.
    fn in_order(
        &self,
        mut new: Vec<usize>,
        known: &[Option<Rect>],
        by_itself: &[Point],
    ) -> Vec<(usize, Settler)> {
        let mut there = known.to_vec();
        new.sort_by(|&a, &b| by_itself[a].y.total_cmp(&by_itself[b].y));
        let mut is_fed: Vec<bool> = known.iter().map(Option::is_some).collect();
        for &k in &new {
            is_fed[k] = self.from(k).any(|from| is_fed[from]);
        }
        let mut leads_on: Vec<bool> = known.iter().map(Option::is_some).collect();
        for &k in new.iter().rev() {
            leads_on[k] = self.to(k).any(|to| leads_on[to]);
        }
        let fed = new.iter().filter(|&&k| is_fed[k]);
        let others = new.iter().rev().filter(|&&k| !is_fed[k]);
        let mut out = Vec::new();
        // Where the last of those ends that have a place, before the new ones that hang on it.
        let mut ends: Vec<f64> = known
            .iter()
            .map(|of| of.map_or(0.0, |of| of.bottom()))
            .collect();
        for &k in fed.chain(others) {
            let is_between = is_fed[k] && leads_on[k];
            let mut settler = self.new_one(k, &there, by_itself, is_between);
            if is_between {
                let from = self.from(k).filter(|&from| is_fed[from]);
                settler.height = from
                    .map(|from| ends[from])
                    .fold(f64::NEG_INFINITY, f64::max);
                ends[k] = settler.height;
            }
            there[k] = Some(settler.at);
            out.push((k, settler));
        }
        out
    }

    /// Where a new one lies: as it would lie by itself beside the one in whose text it stands, or else beside one that
    /// it takes something from, or gives it to, or that is near.
    fn new_one(
        &self,
        k: usize,
        there: &[Option<Rect>],
        by_itself: &[Point],
        is_between: bool,
    ) -> Settler {
        let far = |&other: &usize| {
            let (a, b) = (by_itself[k], by_itself[other]);
            (a.x - b.x).abs() + (a.y - b.y).abs()
        };
        let near = |of: &mut dyn Iterator<Item = usize>| {
            let of = of.filter(|&k| there[k].is_some());
            of.min_by(|a, b| far(a).total_cmp(&far(b)))
        };
        let beside = near(&mut self.with[k].into_iter())
            .or_else(|| near(&mut self.from(k)))
            .or_else(|| near(&mut self.to(k)))
            .or_else(|| near(&mut (0..there.len())));
        let mut at = by_itself[k];
        if let Some((other, place)) = beside.and_then(|other| Some((other, there[other]?))) {
            at.x = place.x + at.x - by_itself[other].x;
            at.y = place.y + at.y - by_itself[other].y;
        }
        let at = Point {
            x: at.x.round(),
            y: at.y.round(),
        };
        let mut at = self.rect(k, at);
        let above = self.from(k).filter_map(|from| there[from]);
        let above = above.max_by(|a, b| a.bottom().total_cmp(&b.bottom()));
        if let (true, Some(above)) = (is_between, above) {
            at.y = self.below(&above);
            return Settler {
                at,
                comes: Comes::Between,
                height: at.y,
            };
        }
        // Below others only if nothing waits for it there.
        let there: Vec<&Rect> = there.iter().flatten().collect();
        let at = self.free(at, &there, self.to(k).next().is_none());
        Settler {
            at,
            comes: Comes::Beside,
            height: at.y,
        }
    }

    fn below(&self, of: &Rect) -> f64 {
        (of.bottom() + self.apart[1]).ceil()
    }

    /// The nearest place to this one that is free: left or right of others, or below one if that may be.
    fn free(&self, at: Rect, others: &[&Rect], may_go_down: bool) -> Rect {
        let is_free = |at: &Rect| !others.iter().any(|of| self.is_too_near(at, of));
        let beside = others.iter().flat_map(|of| {
            let right = of.right() + self.apart[0];
            let left = of.x - self.apart[0] - at.width;
            [right.ceil(), left.floor()].map(|x| Rect { x, ..at })
        });
        let below = others.iter().filter(|_| may_go_down);
        let below = below.map(|of| Rect {
            y: self.below(of),
            ..at
        });
        let below = below.filter(|of| of.y > at.y);
        let far = |of: &Rect| (of.x - at.x).abs() + (of.y - at.y).abs();
        let mut places: Vec<Rect> = std::iter::once(at).chain(beside).chain(below).collect();
        places.sort_by(|a, b| far(a).total_cmp(&far(b)));
        places.into_iter().find(is_free).unwrap_or(at)
    }

    fn is_too_near(&self, a: &Rect, b: &Rect) -> bool {
        // Not quite as far as they are put apart, so that a place beside another one is free.
        let [beside, below] = self.apart.map(|of| of / 2.0);
        a.x < b.right() + beside
            && b.x < a.right() + beside
            && a.y < b.bottom() + below
            && b.y < a.bottom() + below
    }

    /// Moves those away that lie on others, from top to bottom, and with one that goes down those that it leads to.
    fn make_room(&self, settlers: &[Settler]) -> Vec<Rect> {
        let mut at: Vec<Rect> = settlers.iter().map(|of| of.at).collect();
        let stays = |k: usize| settlers[k].comes == Comes::Moved;
        let mut placed: Vec<usize> = (0..at.len()).filter(|&k| stays(k)).collect();
        let mut others: Vec<usize> = (0..at.len()).filter(|&k| !stays(k)).collect();
        others.sort_by(|&a, &b| {
            let (a, b) = (&settlers[a], &settlers[b]);
            let by_height = a.height.total_cmp(&b.height);
            let by_kind = by_height.then(a.comes.cmp(&b.comes));
            by_kind
                .then(a.at.y.total_cmp(&b.at.y))
                .then(a.at.x.total_cmp(&b.at.x))
        });
        for k in others {
            let mut place = at[k];
            for from in self.from(k) {
                let (before, now) = (&settlers[from], at[from]);
                let was_above = match before.comes {
                    Comes::Between => before.height <= settlers[k].height,
                    _ => now.y > before.at.y && before.at.bottom() <= settlers[k].at.y,
                };
                if was_above && now.bottom() > place.y {
                    place.y = self.below(&now);
                }
            }
            let there: Vec<&Rect> = placed.iter().map(|&k| &at[k]).collect();
            if there.iter().any(|of| lie_on(&place, of)) {
                place = self.free(place, &there, true);
            }
            at[k] = place;
            placed.push(k);
        }
        at
    }
}

/// Whether two boxes lie on one another.
fn lie_on(a: &Rect, b: &Rect) -> bool {
    a.x < b.right() && b.x < a.right() && a.y < b.bottom() && b.y < a.bottom()
}
