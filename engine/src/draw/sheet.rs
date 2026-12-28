//! The shapes of a drawing as numbers for a device that covers and mixes them in the place of the CPU (ADR-0184): in
//! which tiles of the target each can cover something, and what a texel there needs to know of it.
//!
//! The CPU says of a whole tile what is certain of it, with the bounds that it takes for its own texels (`edge.rs`,
//! `bound.rs`), so that the device asks for single probes only near an edge.

use std::borrow::Cow;
use std::ops::Range;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, PoisonError};

use super::bound::Certain;
use super::paint::{Blend, Shape};
use super::stroke::Stroke;
use super::triangle::Triangle;
use super::tube::Tube;
use super::view::{MIDDLE, Rays};

/// How many texels a tile has to each side.
pub const TILE: usize = 8;

/// How many words lie before all others. The first two are 0 (`gpu/src/wgsl.rs`). Then come width and height, how many
/// tiles stand side by side, the number of the way to mix, the eye, `near` and `far`, and where these begin: the tiles, and
/// the texels as they are before; last whether that is one colour for all of them.
const BEFORE_ALL: usize = 16;

/// Numbers for a device. Behind the first words ([`BEFORE_ALL`]) come
///
/// - for each column of texels and then for each row the four places of its probes and its middle, with the parts of the
///   rays there: four numbers each;
/// - the parts of all shapes, of which a tile says where they begin. A triangle: 1, how many edges it has, a point of its
///   plane, the normal, the square of its length, its three corners, their three colours, and each edge with its normal, two
///   places with what lies between each and the edge, and in one word whether it is turned and whether it holds. A stroke:
///   0 and its colour;
/// - its straight pieces, of which a tile says where they begin: eleven numbers each ([`super::tube::Tube::numbers`]);
/// - for each tile the word where its list begins, and one where the last one ends;
/// - these lists. For each part that can cover something in a tile, one shape after the other and of one shape the last part
///   first: where it lies, with [`BEGINS`] and [`WHOLE`], then of how many pieces it needs to know, then where these lie;
/// - the one colour of all texels before, if there is one.
pub struct Sheet {
    pub words: Vec<u32>,
    /// How many tiles the target has.
    pub tiles: usize,
}

/// In the word of a part: it is the first one of its shape in this tile; and it covers all of the tile.
const BEGINS: u32 = 1 << 31;
const WHOLE: u32 = 1 << 30;

/// How many words the lists may take. Each texel of a tile goes through the list of its tile, and a system may take a device
/// away that computes for seconds at once: what is more the CPU draws, which counts its steps.
const MOST: usize = 1 << 23;

/// How many words a list takes for a part beside those for its pieces.
const OF_AN_ENTRY: usize = 2;

/// Beyond this a place in the space of the target has no digits left for a texel.
const FARTHEST: f32 = 16777216.0;

/// Sixteen times what a number of binary32 is off by when it is rounded: more than a piece moves whose ends come to lie in
/// one place ([`Tube::or_a_point`]).
const OFF: f64 = 1.0 / 1048576.0;

/// What is drawn, and onto what.
#[derive(Clone, Copy)]
pub(crate) struct Drawn<'a> {
    pub(crate) rays: &'a Rays,
    pub(crate) shapes: &'a [Shape],
    /// For each triangle the colours of its corners.
    pub(crate) corners: &'a [[[f32; 4]; 3]],
    pub(crate) blend: Blend,
    /// The colour of all texels before, if they have one.
    pub(crate) before: Option<[f32; 4]>,
}

/// What is left of the words that the lists may take, for all threads together.
struct Room(AtomicUsize);

impl Room {
    /// Takes so many of them; none where they are not there.
    fn take(&self, words: usize) -> Option<()> {
        let rest = |left: usize| left.checked_sub(words);
        let all = Ordering::Relaxed;
        self.0.try_update(all, all, rest).ok().map(|_| ())
    }
}

/// The tiles that a part of a shape can cover something in.
#[derive(Default)]
struct Reached {
    /// Each with how many of its pieces can do so there, or none where the part covers all of it.
    tiles: Vec<(u32, Option<u32>)>,
    /// The pieces in the first of these tiles, then those in the next one.
    pieces: Vec<u32>,
}

/// A part of a shape, once it is laid out.
struct Part {
    /// Where it lies among the words, and its first piece.
    at: u32,
    pieces: u32,
    shape: u32,
    /// Whether nothing shows through it of what was there before.
    hides: bool,
    reached: Reached,
}

impl Drawn<'_> {
    /// All of it in words; none where a number is so large that something does not fit into binary32, where a stroke has
    /// more than one colour, or where it is too much.
    pub(crate) fn sheet(&self, threads: usize) -> Option<Sheet> {
        let sides = [self.rays.width, self.rays.height];
        let [across, down] = sides.map(|side| side.div_ceil(TILE));
        let mut words = vec![0; BEFORE_ALL];
        words.extend(self.rays.numbers().flatten().map(f32::to_bits));
        let mut parts = Vec::with_capacity(self.shapes.len());
        for (number, reached) in self.reached(threads)?.into_iter().enumerate() {
            self.lay_out(number, reached, &mut words, &mut parts)?;
        }
        let tiles = words.len();
        lists(&parts, across * down, &mut words)?;
        let before = words.len();
        words.extend(self.before.into_iter().flatten().map(f32::to_bits));
        let sides = [sides[0], sides[1], across].map(|side| side as u32);
        let blend = match self.blend {
            Blend::Over => 0,
            Blend::Add => 1,
            Blend::Max => 2,
            Blend::Replace => 3,
        };
        let view = &self.rays.view;
        let [x, y, z] = view.eye;
        let numbers = [x, y, z, view.near, view.far].map(f32::to_bits);
        let places = [tiles as u32, before as u32, self.before.is_some().into()];
        let first = [&[0, 0], &sides[..], &[blend], &numbers, &places].concat();
        words[..first.len()].copy_from_slice(&first);
        Some(Sheet {
            words,
            tiles: across * down,
        })
    }

    /// For each part of each shape the tiles that it reaches.
    fn reached(&self, threads: usize) -> Option<Vec<Vec<Reached>>> {
        let threads = threads.min(self.shapes.len()).max(1);
        let waiting = Mutex::new(self.shapes.iter().enumerate());
        let next = || {
            let mut waiting = waiting.lock().unwrap_or_else(PoisonError::into_inner);
            waiting.next()
        };
        let room = Room(AtomicUsize::new(MOST));
        let work = || -> Option<Vec<(usize, Vec<Reached>)>> {
            let mut all = Vec::new();
            while let Some((number, shape)) = next() {
                let reached = match shape {
                    Shape::Triangle(triangle) => vec![self.by_a_triangle(triangle, &room)?],
                    Shape::Strokes(strokes) => {
                        let reached = strokes.iter().map(|of| self.by_a_stroke(of, &room));
                        reached.collect::<Option<_>>()?
                    }
                    Shape::Letters(_) => return None,
                };
                all.push((number, reached));
            }
            Some(all)
        };
        let mut all = std::thread::scope(|scope| {
            let others =
                (1..threads).map(|_| std::thread::Builder::new().spawn_scoped(scope, work));
            let others: Vec<_> = others.collect();
            let mut all = work()?;
            // Without one of these threads the others do its work.
            for other in others.into_iter().flatten() {
                all.extend(other.join().ok()??);
            }
            Some(all)
        })?;
        all.sort_unstable_by_key(|&(number, _)| number);
        Some(all.into_iter().map(|(_, reached)| reached).collect())
    }

    /// Whether some probe of a texel lies so near an edge of a shape that the steps in binary32 may put it on the other
    /// side of it.
    pub(crate) fn is_near_an_edge(&self, texel: [usize; 2]) -> bool {
        let rays = self.rays;
        let mut probes =
            (0..MIDDLE).map(|probe| (rays.place(texel, probe), rays.ray(texel, probe)));
        probes.any(|(place, ray)| {
            self.shapes.iter().any(|shape| match shape {
                Shape::Triangle(triangle) => triangle.seen.is_near_an_edge(place),
                Shape::Strokes(strokes) => {
                    let mut tubes = strokes.iter().flat_map(|stroke| &stroke.tubes);
                    let is_here = |of: Range<usize>, n: usize| of.contains(&texel[n]);
                    // With any other piece the device takes the steps of the CPU.
                    tubes.any(|tube| {
                        !tube.is_certain()
                            && is_here(tube.columns(), 0)
                            && is_here(tube.rows(), 1)
                            && tube.is_near_the_edge(&rays.view, ray, OFF)
                    })
                }
                Shape::Letters(_) => false,
            })
        })
    }

    fn by_a_triangle(&self, triangle: &Triangle, room: &Room) -> Option<Reached> {
        let mut reached = Reached::default();
        let seen = &triangle.seen;
        if !seen.lies_within(FARTHEST) {
            return None;
        }
        for (tile, texels) in self.tiles(seen.reach(self.rays)) {
            match seen.covers_all_in_binary32(self.rays.between(texels)) {
                Some(false) => {}
                Some(true) => reached.tiles.push((tile, None)),
                None => reached.tiles.push((tile, Some(0))),
            }
        }
        room.take(OF_AN_ENTRY * reached.tiles.len())?;
        Some(reached)
    }

    /// The tiles with one of these texels, each with its first texel and its last one.
    fn tiles(
        &self,
        [columns, rows]: [Range<usize>; 2],
    ) -> impl Iterator<Item = (u32, [[usize; 2]; 2])> {
        let sides = [self.rays.width, self.rays.height];
        let across = sides[0].div_ceil(TILE);
        let [columns, rows] = [columns, rows].map(in_tiles);
        rows.flat_map(move |row| {
            columns.clone().map(move |column| {
                let first = [column * TILE, row * TILE];
                let last = [0, 1].map(|n| (first[n] + TILE).min(sides[n]) - 1);
                ((row * across + column) as u32, [first, last])
            })
        })
    }

    /// The pieces of a stroke, whose every step gives a number also in binary32; none where one has none.
    fn tubes<'a>(&self, stroke: &'a Stroke) -> Option<Cow<'a, [Tube]>> {
        if stroke.tubes.iter().all(Tube::is_certain) {
            return Some(Cow::Borrowed(&stroke.tubes));
        }
        let tubes = stroke.tubes.iter().map(|tube| tube.or_a_point(self.rays));
        tubes.collect::<Option<_>>().map(Cow::Owned)
    }

    fn by_a_stroke(&self, stroke: &Stroke, room: &Room) -> Option<Reached> {
        let mut reached = Reached::default();
        let all = self.tubes(stroke)?;
        let tubes = || {
            all.iter()
                .filter(|tube| !tube.columns().is_empty() && !tube.rows().is_empty())
        };
        let both = |a: Range<usize>, b: Range<usize>| a.start.min(b.start)..a.end.max(b.end);
        let reaches = tubes().map(|tube| [tube.columns(), tube.rows()]);
        let Some([columns, rows]) = reaches.reduce(|[a, b], [c, d]| [both(a, c), both(b, d)])
        else {
            return Some(reached);
        };
        let [columns, rows] = [columns, rows].map(in_tiles);
        let across = columns.len();
        // For each of these tiles how many pieces can cover something there; none where one covers all of it.
        let mut counts = vec![Some(0u32); across * rows.len()];
        let mut found: Vec<(u32, u32)> = Vec::new();
        for (piece, tube) in all.iter().enumerate() {
            let [of_columns, of_rows] = [tube.columns(), tube.rows()].map(in_tiles);
            if of_columns.is_empty() || of_rows.is_empty() {
                continue;
            }
            let certain = tube.of_a_tile(self.rays, TILE);
            let before = found.len();
            for row in of_rows {
                for column in of_columns.clone() {
                    let tile = (row - rows.start) * across + column - columns.start;
                    let Some(count) = &mut counts[tile] else {
                        continue;
                    };
                    match certain(self.rays.through_a_tile([column, row], TILE)) {
                        Some(Certain::Outside) => {}
                        Some(Certain::Inside) => counts[tile] = None,
                        None => {
                            *count += 1;
                            found.push((tile as u32, piece as u32));
                        }
                    }
                }
            }
            room.take(found.len() - before)?;
        }
        // Where the pieces of each tile begin.
        let mut next = vec![0; counts.len()];
        let mut sum = 0;
        let tiles_across = self.rays.width.div_ceil(TILE);
        for (tile, count) in counts.iter().enumerate() {
            next[tile] = sum;
            sum += count.unwrap_or(0);
            if *count != Some(0) {
                let (column, row) = (columns.start + tile % across, rows.start + tile / across);
                let tile = row * tiles_across + column;
                reached.tiles.push((tile as u32, *count));
            }
        }
        room.take(OF_AN_ENTRY * reached.tiles.len())?;
        reached.pieces = vec![0; sum as usize];
        for (tile, piece) in found {
            if counts[tile as usize].is_some() {
                let place = &mut next[tile as usize];
                reached.pieces[*place as usize] = piece;
                *place += 1;
            }
        }
        Some(reached)
    }

    /// Lays out what the tiles say of a shape, the last of its parts first.
    fn lay_out(
        &self,
        number: usize,
        reached: Vec<Reached>,
        words: &mut Vec<u32>,
        parts: &mut Vec<Part>,
    ) -> Option<()> {
        let hides = |alphas: &[f32]| match self.blend {
            Blend::Over => alphas.iter().all(|&alpha| alpha == 1.0),
            Blend::Replace => true,
            Blend::Add | Blend::Max => false,
        };
        let part = |at: usize, pieces: usize, hides, reached| Part {
            at: at as u32,
            pieces: pieces as u32,
            shape: number as u32,
            hides,
            reached,
        };
        match &self.shapes[number] {
            Shape::Triangle(triangle) => {
                let colors = &self.corners[number];
                if !colors.iter().flatten().all(|x| x.is_finite()) {
                    return None;
                }
                for reached in reached {
                    let Some(halves) = triangle.seen.halves() else {
                        continue;
                    };
                    let at = words.len();
                    words.extend([1, halves.len() as u32]);
                    let numbers = triangle.numbers();
                    let numbers = numbers.iter().chain(colors.iter().flatten());
                    words.extend(numbers.map(|x| x.to_bits()));
                    for half in halves {
                        let [a, b] = half.places;
                        let numbers = [&half.normal[..], &a, &b].concat();
                        words.extend(numbers.into_iter().map(f32::to_bits));
                        words.push(u32::from(half.is_turned) | u32::from(half.holds) << 1);
                    }
                    // Three shares of an opacity of 1 are not always 1.
                    parts.push(part(at, 0, hides(&[0.0]), reached));
                }
            }
            Shape::Strokes(strokes) => {
                for (stroke, reached) in strokes.iter().zip(reached).rev() {
                    if reached.tiles.is_empty() {
                        continue;
                    }
                    let color = stroke.one_color()?;
                    let at = words.len();
                    words.push(0);
                    words.extend(color.map(f32::to_bits));
                    let pieces = words.len();
                    let tubes = self.tubes(stroke)?;
                    let numbers = tubes.iter().flat_map(|tube| tube.numbers(&self.rays.view));
                    words.extend(numbers.map(f32::to_bits));
                    parts.push(part(at, pieces, hides(&color[3..]), reached));
                }
            }
            Shape::Letters(_) => return None,
        }
        Some(())
    }
}

/// How many words a piece takes ([`super::tube::Tube::numbers`]).
const OF_A_PIECE: u32 = 11;

/// The rows or columns of tiles in which these texels lie.
fn in_tiles(texels: Range<usize>) -> Range<usize> {
    match texels.is_empty() {
        true => 0..0,
        false => texels.start / TILE..(texels.end - 1) / TILE + 1,
    }
}

impl Reached {
    /// Each tile with its pieces, or none where the part covers all of it.
    fn each(&self) -> impl Iterator<Item = (usize, Option<&[u32]>)> {
        let mut pieces = &self.pieces[..];
        self.tiles.iter().map(move |&(tile, count)| {
            let here = count.map(|count| {
                let (here, rest) = pieces.split_at(count as usize);
                pieces = rest;
                here
            });
            (tile as usize, here)
        })
    }
}

/// The list of a tile as it grows.
#[derive(Clone, Copy)]
struct List {
    /// The shape whose parts come now, and where they begin in it.
    shape: u32,
    begins: usize,
    /// Whether something shows through one of its parts so far.
    shows: bool,
    /// Where the last shape begins that hides all before it, and where the list ends.
    from: usize,
    to: usize,
}

/// What the list of a tile says of one part.
struct Entry<'a> {
    tile: usize,
    /// Where it stands in the list.
    at: usize,
    part: &'a Part,
    /// Whether it is the first one of its shape there.
    is_first: bool,
    /// Its pieces there; none where it covers the whole tile.
    pieces: Option<&'a [u32]>,
}

/// Goes over the entries of all lists, and gives where each list begins and ends.
fn entries(parts: &[Part], tiles: usize, mut put: impl FnMut(Entry<'_>)) -> Vec<List> {
    let empty = List {
        shape: u32::MAX,
        begins: 0,
        shows: false,
        from: 0,
        to: 0,
    };
    let mut lists = vec![empty; tiles];
    for part in parts {
        for (tile, pieces) in part.reached.each() {
            let list = &mut lists[tile];
            let is_first = list.shape != part.shape;
            if is_first {
                (list.shape, list.begins) = (part.shape, list.to);
                list.shows = false;
            }
            // Where a part behind this one in the shape shows something through, that lies before the shape (DRAW-58).
            if pieces.is_none() && part.hides && !list.shows {
                list.from = list.begins;
            }
            list.shows |= !part.hides;
            put(Entry {
                tile,
                at: list.to,
                part,
                is_first,
                pieces,
            });
            list.to += OF_AN_ENTRY + pieces.map_or(0, <[u32]>::len);
        }
    }
    lists
}

/// Adds for each tile where its list lies, and the lists: of each only what is not hidden by a part that covers the
/// whole tile.
fn lists(parts: &[Part], tiles: usize, words: &mut Vec<u32>) -> Option<()> {
    // The same twice: first how long the lists are, then what stands in them.
    let lists = entries(parts, tiles, |_| {});
    let mut end = words.len() + tiles + 1;
    let begins = lists.iter().map(|list| {
        let begins = end;
        end += list.to - list.from;
        begins
    });
    let begins: Vec<usize> = begins.collect();
    if end - words.len() > MOST {
        return None;
    }
    words.extend(begins.iter().chain([&end]).map(|&begins| begins as u32));
    words.resize(end, 0);
    entries(parts, tiles, |entry| {
        let Some(behind) = entry.at.checked_sub(lists[entry.tile].from) else {
            return;
        };
        let is_first = if entry.is_first { BEGINS } else { 0 };
        let whole = if entry.pieces.is_none() { WHOLE } else { 0 };
        let pieces = entry.pieces.unwrap_or_default();
        let here = &mut words[begins[entry.tile] + behind..][..OF_AN_ENTRY + pieces.len()];
        here[0] = entry.part.at | is_first | whole;
        here[1] = pieces.len() as u32;
        for (word, piece) in here[OF_AN_ENTRY..].iter_mut().zip(pieces) {
            *word = entry.part.pieces + OF_A_PIECE * piece;
        }
    });
    Some(())
}

#[cfg(test)]
mod tests {
    use super::super::view::View;
    use super::*;

    /// What a device is asked for has an end, and what the CPU holds until it knows that, too: many triangles that each
    /// fill the target are left to the CPU, which counts its steps.
    #[test]
    fn too_much_is_left_to_the_cpu() {
        let rays = Rays::new(View::CANVAS, 1920, 1080);
        let corners = [[-9.0, -9.0, 0.0], [9.0, -9.0, 0.0], [0.0, 9.0, 0.0]];
        let sheet = |many: usize, threads: usize| {
            let shapes = vec![Shape::Triangle(Triangle::new(corners, &rays)); many];
            let colors = vec![[[0.5; 4]; 3]; many];
            let drawn = Drawn {
                rays: &rays,
                shapes: &shapes,
                corners: &colors,
                blend: Blend::Over,
                before: Some([0.0; 4]),
            };
            drawn.sheet(threads)
        };
        assert!(sheet(20, 1).is_some());
        for threads in [1, 3] {
            assert!(sheet(20_000, threads).is_none());
        }
    }
}
