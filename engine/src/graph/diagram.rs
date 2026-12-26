//! Where the boxes and the arrows of a `states` lie in its node: the boxes one below the other in one column, one that
//! holds others around them, and in each the lines that lead away from it, a row each. An arrow leaves at the end of
//! its row, runs beside the boxes and comes in at the head of its goal. All that lead to one goal share a lane there, and
//! those that lead back to it another one, so that no arrow runs over a box or a word, however many there are. One whose
//! goal the text does not say ends beside the boxes.

use super::drawing::{Mark, Piece, Way, Word};
use super::face::{LINE, SMALL_LINE, headline, short, small};
use super::layout::{Point, Rect};
use super::look::{self, SMALL};
use super::machine::Machine;

/// From the edge of a box to its words, and from one box to the next.
const EDGE: f64 = 8.0;
const APART: f64 = 8.0;
/// Below the last row of a box.
const BELOW: f64 = 5.0;
/// Between two lanes, and from the boxes to the first of them.
const LANE: f64 = 9.0;
/// How far a corner of an arrow is rounded, and how long its head is.
const CORNER: f64 = 5.0;
const HEAD: f64 = 5.0;
/// How far below the others an arrow comes in that leads back.
const ASIDE: f64 = 4.0;
/// How far a box is rounded, and the point where it begins.
const BOX: f64 = 5.0;
const START: f64 = 3.5;

/// A diagram with its places, from its own upper left corner.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Diagram {
    pub width: f64,
    pub height: f64,
    /// For each state its box.
    pub boxes: Vec<Rect>,
    /// For each line of the text where its row ends, and the way of its arrow from there.
    pub arrows: Vec<Way>,
    /// For each line the place of its words.
    rows: Vec<Point>,
}

/// The room for how long a state has held, at the end of the line of its title.
const TIME: f64 = 60.0;

/// An arrow, before it has a lane.
struct Lane {
    goal: usize,
    is_back: bool,
    /// How far up and down it reaches.
    from: f64,
    to: f64,
}

impl Diagram {
    pub(super) fn of(machine: &Machine) -> Diagram {
        let states = &machine.states;
        let mut rows = vec![Vec::new(); states.len() + 1];
        for (k, line) in machine.lines.iter().enumerate() {
            rows[line.from.map_or(0, |from| from + 1)].push(k);
        }
        let mut out = Diagram {
            boxes: vec![Rect::default(); states.len()],
            rows: vec![Point::default(); machine.lines.len()],
            ..Diagram::default()
        };
        // Those rows come first that lead away from every state.
        let mut y = 0.0;
        for &k in &rows[0] {
            y += SMALL_LINE;
            out.rows[k] = Point { x: 0.0, y: y - 4.0 };
        }
        if !rows[0].is_empty() {
            y += BELOW;
        }
        // The boxes that are still open, the innermost last.
        let mut open: Vec<usize> = Vec::new();
        let mut depths = vec![0; states.len()];
        for (k, state) in states.iter().enumerate() {
            y = out.closes(&mut open, state.around, y);
            depths[k] = open.len();
            if y > 0.0 {
                y += APART;
            }
            let x = EDGE * open.len() as f64;
            out.boxes[k] = Rect {
                x,
                y,
                ..Rect::default()
            };
            y += LINE;
            for &row in &rows[k + 1] {
                y += SMALL_LINE;
                out.rows[row] = Point {
                    x: x + EDGE,
                    y: y - 4.0,
                };
            }
            open.push(k);
        }
        y = out.closes(&mut open, None, y);
        out.height = y;
        // Each box is as wide as the widest needs it, and one in another ends before that does.
        let title = |k: usize| headline(&states[k].title) + 2.0 * EDGE + 2.0 * START + TIME;
        let titles = (0..states.len()).map(|k| title(k) + 2.0 * EDGE * depths[k] as f64);
        let words = machine.lines.iter().map(|line| {
            let depth = line.from.map_or(0, |from| depths[from]) as f64;
            small(&line.text()) + 2.0 * EDGE + 2.0 * EDGE * depth
        });
        let wide = titles.chain(words).fold(0.0, f64::max);
        for at in &mut out.boxes {
            at.width = wide - 2.0 * at.x;
        }
        out.leads(machine, wide);
        out
    }

    /// Closes the boxes in which the next one does not lie, and gives the height below them.
    fn closes(&mut self, open: &mut Vec<usize>, around: Option<usize>, mut y: f64) -> f64 {
        while open.last().copied() != around
            && let Some(last) = open.pop()
        {
            y += BELOW;
            self.boxes[last].height = y - self.boxes[last].y;
        }
        y
    }

    /// Finds the way of each arrow beside boxes that are so wide.
    fn leads(&mut self, machine: &Machine, wide: f64) {
        // Where an arrow comes in, at the head of its goal.
        let head = |goal: usize, is_back: bool| {
            let at = &self.boxes[goal];
            let down = if is_back { ASIDE } else { 0.0 };
            (at.right(), at.y + LINE / 2.0 + down)
        };
        let row = |k: usize| {
            let right = machine.lines[k]
                .from
                .map_or(wide, |from| self.boxes[from].right());
            (right, self.rows[k].y - 3.0)
        };
        let mut lanes: Vec<Lane> = Vec::new();
        for (k, line) in machine.lines.iter().enumerate() {
            let Some(goal) = line.to else { continue };
            let (_, at) = row(k);
            let is_back = line.is_back;
            let found = (lanes.iter()).position(|of| (of.goal, of.is_back) == (goal, is_back));
            let found = found.unwrap_or_else(|| {
                let (_, y) = head(goal, is_back);
                let (from, to) = (y, y);
                lanes.push(Lane {
                    goal,
                    is_back,
                    from,
                    to,
                });
                lanes.len() - 1
            });
            let lane = &mut lanes[found];
            (lane.from, lane.to) = (lane.from.min(at), lane.to.max(at));
        }
        // The short ones lie next to the boxes, and two that are not beside one another share a place.
        let mut order: Vec<usize> = (0..lanes.len()).collect();
        let long = |k: usize| lanes[k].to - lanes[k].from;
        order.sort_by(|&a, &b| long(a).total_cmp(&long(b)));
        let mut taken: Vec<Vec<(f64, f64)>> = Vec::new();
        let mut places = vec![0; lanes.len()];
        for k in order {
            let (from, to) = (lanes[k].from - 2.0 * CORNER, lanes[k].to + 2.0 * CORNER);
            let is_free = |of: &Vec<(f64, f64)>| of.iter().all(|&(a, b)| to < a || b < from);
            let place = taken.iter().position(is_free).unwrap_or(taken.len());
            if place == taken.len() {
                taken.push(Vec::new());
            }
            taken[place].push((from, to));
            places[k] = place;
        }
        let arrows = machine.lines.iter().enumerate().map(|(k, line)| {
            let (left, from) = row(k);
            let is_its = |of: &Lane| (Some(of.goal), of.is_back) == (line.to, line.is_back);
            let lane = line.to.zip(lanes.iter().position(is_its));
            let Some((goal, lane)) = lane else {
                return Way {
                    from: Point { x: left, y: from },
                    pieces: vec![Piece::To(Point {
                        x: wide + LANE,
                        y: from,
                    })],
                };
            };
            let x = wide + LANE * (places[lane] + 1) as f64 + HEAD;
            let (goal, to) = head(goal, line.is_back);
            let (up, corner) = (to < from, CORNER.min((to - from).abs() / 2.0));
            let step = if up { -corner } else { corner };
            let point = |x, y| Point { x, y };
            Way {
                from: point(left, from),
                pieces: vec![
                    Piece::To(point(x - corner, from)),
                    Piece::Around(point(x, from), point(x, from + step)),
                    Piece::To(point(x, to - step)),
                    Piece::Around(point(x, to), point(x - corner, to)),
                    Piece::To(point(goal + 1.0, to)),
                ],
            }
        });
        self.arrows = arrows.collect();
        self.width = match machine.lines.is_empty() {
            true => wide,
            false => wide + LANE * (taken.len() + 1) as f64 + HEAD,
        };
    }

    /// What is drawn of it.
    pub(super) fn marks(&self, machine: &Machine) -> Vec<Mark> {
        let mut out = Vec::new();
        for (k, at) in self.boxes.iter().enumerate() {
            let is_around = machine
                .states
                .get(k + 1)
                .is_some_and(|next| next.around == Some(k));
            out.push(Mark::Plate(*at, BOX, look::of_a_state(is_around)));
        }
        for (line, way) in machine.lines.iter().zip(&self.arrows) {
            out.push(Mark::Line(way.clone(), look::of_an_arrow(line.is_back)));
            out.push(Mark::Line(
                point_of(way, line.to.is_none()),
                look::of_an_arrow(false),
            ));
        }
        for (k, (at, state)) in self.boxes.iter().zip(&machine.states).enumerate() {
            let mut x = at.x + EDGE;
            if machine.start == Some(k) {
                let middle = Point {
                    x: x + START,
                    y: at.y + LINE / 2.0,
                };
                out.push(Mark::Dot(middle, START, look::of_a_start()));
                x += 2.0 * START + 4.0;
            }
            out.push(Mark::Word(Word {
                at: Point {
                    x,
                    y: at.y + LINE - 5.0,
                },
                is_the_end: false,
                letters: look::of_a_title(),
                text: state.title.clone(),
            }));
        }
        for (line, at) in machine.lines.iter().zip(&self.rows) {
            out.push(Mark::Word(Word {
                at: *at,
                is_the_end: false,
                letters: look::of_a_condition(),
                text: line.text(),
            }));
        }
        out
    }
}

impl Diagram {
    /// What lies over the box of a state while that holds, with how long it does.
    pub(super) fn lit(&self, state: usize, time: &str) -> [Mark; 2] {
        let at = self.boxes[state];
        let word = Word {
            at: Point {
                x: at.right() - EDGE,
                y: at.y + LINE - 5.0,
            },
            is_the_end: true,
            letters: look::of_what_holds(),
            text: short(time, (TIME / SMALL) as usize),
        };
        let edge = Mark::Plate(at, BOX, look::of_a_state_that_holds());
        [edge, Mark::Word(word)]
    }
}

/// The point of an arrow, which comes in to the left, or leads away to the right.
fn point_of(way: &Way, is_away: bool) -> Way {
    let end = match way.pieces.last() {
        Some(Piece::To(end)) => *end,
        _ => way.from,
    };
    let side = |down: f64| Point {
        x: if is_away { end.x - HEAD } else { end.x + HEAD },
        y: end.y + down,
    };
    Way {
        from: side(-HEAD * 0.6),
        pieces: vec![Piece::To(end), Piece::To(side(HEAD * 0.6))],
    }
}
