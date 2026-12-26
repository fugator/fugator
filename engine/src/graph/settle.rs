//! Where the nodes of a region lie of which someone has put one somewhere: those that have a place lie there,
//! and a new one finds its own beside what it belongs to, where nothing lies. What someone has put there stays. The
//! others make room only where something else needs it, by going as little away as they can.

use std::collections::BTreeMap;

use super::layout::{Point, Rect};
use super::places::{By, Spot};
use super::room;

/// How near two nodes lie to one another at least, where one finds its place between two others.
const TIGHT: f64 = 5.0;
/// How far aside a new one goes at most before others make room for it between them.
const ASIDE: f64 = 260.0;

/// What lies in a region, or on the sheet.
pub(super) struct Lot<'g> {
    /// The nodes in the order of the text, each with how wide and high it is.
    pub nodes: Vec<(usize, [f64; 2])>,
    /// How wide and high each is where all have their places from a layout in which none was open, and none is to find
    /// another but by making room for one that is.
    pub closed: Option<Vec<[f64; 2]>>,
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
    /// It is new and stands between two others that have no room for it, so that what comes behind it goes down.
    Between,
    Laid,
    /// It was missing for a while.
    Back,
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
        let mut there = self.known();
        if let Some(closed) = &self.closed {
            let places = there.into_iter().flatten().zip(closed);
            let small = places.map(|(at, &[width, height])| Rect {
                width,
                height,
                ..at
            });
            let sizes: Vec<[f64; 2]> = self.nodes.iter().map(|(_, size)| *size).collect();
            return room::made(&small.collect::<Vec<_>>(), &sizes);
        }
        self.come_back(&mut there);
        let new: Vec<usize> = (0..there.len()).filter(|&k| there[k].is_none()).collect();
        let mut settlers: Vec<Option<Settler>> = there
            .iter()
            .zip(&self.spots)
            .map(|(place, spot)| {
                let (at, by) = ((*place)?, spot.as_ref()?.by);
                let comes = match by {
                    By::Hand => Comes::Moved,
                    By::Itself => Comes::Laid,
                    By::Before => Comes::Back,
                };
                let height = at.y;
                Some(Settler { at, comes, height })
            })
            .collect();
        if !new.is_empty() {
            for (k, settler) in self.in_order(new, &there, &(self.by_itself)()) {
                settlers[k] = Some(settler);
            }
        }
        self.make_room(&settlers.into_iter().flatten().collect::<Vec<_>>())
    }

    /// Those that were missing for a while have their places again, or where something else lies there by now, places
    /// near them. What lies with one of them goes with it.
    fn come_back(&self, there: &mut [Option<Rect>]) {
        let is_back = |k: usize| self.spots[k].is_some_and(|spot| spot.by == By::Before);
        let mut back: BTreeMap<usize, Vec<(usize, Rect)>> = BTreeMap::new();
        for (k, place) in there.iter_mut().enumerate() {
            let way = std::iter::successors(Some(k), |&k| self.with[k]);
            // The one farthest up the way that comes back takes all with it.
            if let Some(first) = way.filter(|&k| is_back(k)).last()
                && let Some(at) = place.take()
            {
                back.entry(first).or_default().push((k, at));
            }
        }
        for group in back.into_values() {
            let others: Vec<&Rect> = there.iter().flatten().collect();
            let lies = |(_, at): &(usize, Rect)| others.iter().any(|of| lie_on(at, of));
            let around = group.iter().map(|(_, at)| *at).reduce(around);
            let (true, Some(was)) = (group.iter().any(lies), around) else {
                group.into_iter().for_each(|(k, at)| there[k] = Some(at));
                continue;
            };
            let now = self.free(was, &others, true);
            for (k, at) in group {
                there[k] = Some(Rect {
                    x: at.x + now.x - was.x,
                    y: at.y + now.y - was.y,
                    ..at
                });
            }
        }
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
        // Where the last of those with a place ends that lead to it, through new ones, too.
        let ends = known.iter().map(|of| Some(of.as_ref()?.bottom()));
        let mut ends: Vec<Option<f64>> = ends.collect();
        for &k in &new {
            ends[k] = self.from(k).filter_map(|from| ends[from]).reduce(f64::max);
        }
        // Where the first of those with a place begins to which it leads, and above what it has to end so that the new
        // ones on the way there find room, too.
        let begins = known.iter().map(|of| Some([of.as_ref()?.y; 2]));
        let mut begins: Vec<Option<[f64; 2]>> = begins.collect();
        for &k in new.iter().rev() {
            let to = self.to(k).filter_map(|to| {
                let [first, end] = begins[to]?;
                let [_, height] = self.nodes[to].1;
                let needs = if known[to].is_none() {
                    height + TIGHT
                } else {
                    0.0
                };
                Some([first, end - needs])
            });
            begins[k] = to.reduce(|a, b| [a[0].min(b[0]), a[1].min(b[1])]);
        }
        let (fed, others): (Vec<usize>, Vec<usize>) = new.iter().partition(|&&k| ends[k].is_some());
        let mut out = Vec::new();
        for k in fed.into_iter().chain(others.into_iter().rev()) {
            let wanted = self.wanted(k, &there, by_itself);
            let settler = match (ends[k], begins[k]) {
                // Where the first lies below the last, there is nothing between them.
                (Some(height), Some([first, end])) if height <= first => {
                    self.between(k, wanted, &there, (height, end))
                }
                _ => {
                    let others: Vec<&Rect> = there.iter().flatten().collect();
                    // Below others only if nothing waits for it there.
                    let at = self.free(wanted, &others, self.to(k).next().is_none());
                    let (comes, height) = (Comes::Beside, at.y);
                    Settler { at, comes, height }
                }
            };
            there[k] = Some(settler.at);
            out.push((k, settler));
        }
        out
    }

    /// Where a new one would lie: as by itself beside the one in whose text it stands, or else beside one that it
    /// takes something from, or gives it to, or that is near.
    fn wanted(&self, k: usize, there: &[Option<Rect>], by_itself: &[Point]) -> Rect {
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
        self.rect(k, at)
    }

    /// A new one between others: where it has room above `end`, or else right below those that lead to it, so that
    /// what follows makes room. The last of these that was there before ends at `height`.
    fn between(
        &self,
        k: usize,
        wanted: Rect,
        there: &[Option<Rect>],
        (height, end): (f64, f64),
    ) -> Settler {
        let above = self.from(k).filter_map(|from| there[from]);
        let above = above.map(|of| of.bottom()).fold(height, f64::max);
        let below = (above + self.apart[1]).ceil();
        let (first, last) = (above + TIGHT, end - TIGHT - wanted.height);
        // As far below them as always, or in the middle where that is too far, or at one edge.
        let heights = [
            below.min(((first + last) / 2.0).floor()),
            first.ceil(),
            last.floor(),
        ];
        let heights = heights.into_iter().filter(|y| (first..=last).contains(y));
        let others = || there.iter().flatten();
        let places = heights.flat_map(|y| {
            let sides = others().flat_map(|of| self.sides(of, wanted.width));
            let x = std::iter::once(wanted.x).chain(sides);
            x.map(move |x| Rect { x, y, ..wanted })
        });
        let is_free = |at: &Rect| {
            let apart = [self.apart[0] / 2.0, TIGHT];
            !others().any(|of| is_too_near(at, of, apart))
        };
        let aside = |at: &Rect| (at.x - wanted.x).abs();
        let far = |at: &Rect| aside(at) + (at.y - below).abs();
        let places = places.filter(|at| aside(at) <= ASIDE && is_free(at));
        match places.min_by(|a, b| far(a).total_cmp(&far(b))) {
            Some(at) => Settler {
                at,
                comes: Comes::Beside,
                height: at.y,
            },
            None => Settler {
                at: Rect { y: below, ..wanted },
                comes: Comes::Between,
                height,
            },
        }
    }

    fn below(&self, of: &Rect) -> f64 {
        (of.bottom() + self.apart[1]).ceil()
    }

    /// Right and left of one, for one as wide as this.
    fn sides(&self, of: &Rect, width: f64) -> [f64; 2] {
        let [beside, _] = self.apart;
        [
            (of.right() + beside).ceil(),
            (of.x - beside - width).floor(),
        ]
    }

    /// The nearest place to this one that is free: left or right of others, or below one if that may be.
    fn free(&self, at: Rect, others: &[&Rect], may_go_down: bool) -> Rect {
        // Not quite as far as they are put apart, so that a place beside another one is free.
        let apart = self.apart.map(|of| of / 2.0);
        let is_free = |at: &Rect| !others.iter().any(|of| is_too_near(at, of, apart));
        let beside = others.iter().flat_map(|of| self.sides(of, at.width));
        let beside = beside.map(|x| Rect { x, ..at });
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
    is_too_near(a, b, [0.0; 2])
}

/// The box around two of them.
fn around(a: Rect, b: Rect) -> Rect {
    let (x, y) = (a.x.min(b.x), a.y.min(b.y));
    Rect {
        x,
        y,
        width: a.right().max(b.right()) - x,
        height: a.bottom().max(b.bottom()) - y,
    }
}

/// Whether two boxes lie less far apart than that, beside one another and one below the other.
fn is_too_near(a: &Rect, b: &Rect, [beside, below]: [f64; 2]) -> bool {
    a.x < b.right() + beside
        && b.x < a.right() + beside
        && a.y < b.bottom() + below
        && b.y < a.bottom() + below
}
