//! The shapes of a drawing as numbers for a device that covers and mixes them in the place of the CPU (ADR-0184): in
//! which tiles of the target each can cover something, and what a texel there needs to know of it.
//!
//! The CPU says of a whole tile what is certain of it, with the bounds that it takes for its own texels (`edge.rs`,
//! `bound.rs`), so that the device asks for single probes only near an edge.

use std::borrow::Cow;
use std::iter::repeat_n;
use std::ops::Range;
use std::sync::atomic::{AtomicUsize, Ordering};

use super::bound::Certain;
use super::changes::{Changes, in_tiles};
use super::letters::Letters;
use super::paint::{Blend, MANY, ONE, Shape, shared, work_of_the_signs};
use super::stroke::Stroke;
use super::triangle::Triangle;
use super::tube::Tube;
use super::turns::{self, each};
use super::vector;
use super::view::{MIDDLE, PROBES, Rays};

/// How many texels a tile has to each side.
pub const TILE: usize = 8;

/// How many words lie before all others. The first two are 0 (`gpu/src/wgsl.rs`). Then come width and height, how many
/// tiles stand side by side, the number of the way to mix, the eye, `near` and `far`, where the tiles begin, and where the
/// table of what the target holds before. The last two are for the device ([`FOR_THE_DEVICE`]).
const BEFORE_ALL: usize = 15;

/// The word that says where the table of what the target holds before begins.
pub const HOLDS_BEFORE: usize = 12;

/// The first of two words that say nothing here: the device lays out what the kernel of `:fragment` takes from outside, and
/// keeps there where it lies.
pub const FOR_THE_DEVICE: usize = 13;

/// Numbers for a device. Behind the first words ([`BEFORE_ALL`]) come
///
/// - for each column of texels and then for each row the four places of its probes and its middle, with the parts of the
///   rays there: four numbers each;
/// - the parts of all shapes, of which a tile says where they begin. A triangle: 1, how many edges it has, what its plane
///   gives for its depth, the normal, the square of its length, its three corners, twelve words for its value, and each edge
///   with its normal, two places with what lies between each and the edge, and in one word whether it is turned and whether
///   it holds. Its value are the colours of the corners, or for `:fragment` the numbers of the first vertex and of the
///   instance. A stroke whose value is the same everywhere: 0, its colour and the number of its element. Any other one: 2,
///   where its pieces begin, the number of the element, the length of its whole curve, and for each of its points the colour
///   there and the length up to it. Of a text those rows in which one thread has looked for its signs: 3, 0, the numbers of
///   its plane as a triangle has them, and its colour;
/// - the pieces of a stroke, of which a tile says where they begin: eleven numbers each ([`super::tube::Tube::numbers`]). A
///   text has in their place, for each tile that it covers only a part of, the probes that it covers in each texel;
/// - for each tile the word where its list begins, with [`STAYS`], and one where the last one ends;
/// - these lists. For each part that can cover something in a tile, one shape after the other and of one shape the last part
///   first: where it lies, with [`BEGINS`] and [`WHOLE`], then of how many pieces it needs to know, then where these lie;
/// - a table with two words for each part of what the target holds before, that of the depths last: where it begins, and 1, or
///   0 where it is the same for all texels. Where some tiles keep the last picture, the same follows for the parts of that;
/// - these parts that are the same for all.
///
/// Of triangles whose corners lie on the device ([`crate::drawing::Corners`]) that makes the parts, the word for each tile and
/// the lists itself. They come behind the words then, one after the other: of each part as many words as one with five edges takes
/// ([`OF_A_TRIANGLE`]), and lists for so many entries as it said.
#[derive(Clone)]
pub struct Sheet {
    pub words: Vec<u32>,
    /// How many words come behind these that the device makes itself.
    pub made: usize,
    /// How many tiles the target has.
    pub tiles: usize,
    /// In how many of them nothing changes, so that they keep the last picture.
    pub stay: usize,
    /// How many parts of shapes the lists of all tiles name.
    pub entries: usize,
}

/// In the word of a part: it is the first one of its shape in this tile; and it covers all of the tile.
const BEGINS: u32 = 1 << 31;
const WHOLE: u32 = 1 << 30;

/// In the word where the list of a tile begins: nothing changes there, and it keeps the last picture.
const STAYS: u32 = 1 << 31;

/// The first word of a stroke that says something of each of its points. In the second one it names its pieces.
const WITH_POINTS: u32 = 2;

/// One thread looks at once at as many shapes as make so much work together. One that makes more it looks at alone.
const AT_ONCE: usize = 4096;

/// How much work a triangle or a piece of a stroke makes beside the tiles in the box around it, each of which counts as 1.
const OF_A_PIECE_ALONE: usize = 8;

/// How many words a triangle takes with so many edges, and with the most that it has once `near` and `far` cut it.
const fn of_a_triangle(edges: usize) -> usize {
    28 + 9 * edges
}
pub const OF_A_TRIANGLE: usize = of_a_triangle(5);

/// So many words of the lists are worth a thread.
const FOR_A_THREAD: usize = 1 << 17;

/// How many words the lists may take. Each texel of a tile goes through the list of its tile, and a system may take a device
/// away that computes for seconds at once: what is more the CPU draws, which counts its steps.
const MOST: usize = 1 << 23;

/// For so many words counts one that names a piece of a stroke whose place on the centre line or whose depth a texel needs:
/// for these it takes every step with it, for the depth in each of its probes. So much longer took the driver of Mesa.
const WITH_PLACES: usize = 3;
const WITH_DEPTHS: usize = 16;

/// How many rows of texels of a text one looks at at once. No tile lies in two such parts of it.
const ROWS_OF_A_TEXT: usize = 8 * TILE;

/// How many words a list takes for a part beside those for its pieces.
const OF_AN_ENTRY: usize = 2;

/// For how many of them there is room at most.
pub const MOST_ENTRIES: usize = MOST / OF_AN_ENTRY;

/// Beyond this a place in the space of the target has no digits left for a texel.
const FARTHEST: f32 = 16777216.0;

/// What is drawn, and onto what.
#[derive(Clone, Copy)]
pub(crate) struct Drawn<'a> {
    pub(crate) rays: &'a Rays,
    pub(crate) shapes: &'a [Shape],
    pub(crate) values: Values<'a>,
    pub(crate) blend: Blend,
    /// For each part of what the target holds before its bits, if they are the same for all texels: first the parts of its
    /// fields, then the depths, where it has some.
    pub(crate) before: &'a [Option<u32>],
    pub(crate) has_depths: bool,
    /// Whether the middle of a texel counts for itself (DRAW-44).
    pub(crate) asks_the_middle: bool,
    /// Where something changes, if all other tiles keep the last picture. Only strokes are drawn so.
    pub(crate) changes: Option<&'a Changes>,
    /// Whether a stroke of the drawing has more than one colour, also if it stands and is not among the shapes. A device
    /// has one shader for the whole drawing then and for each part of it.
    pub(crate) has_colors: bool,
    /// How many triangles there are whose corners lie on the device. They are not among the shapes, and then no other is.
    pub(crate) there: usize,
}

/// Where the value of a shape in a texel comes from.
#[derive(Clone, Copy)]
pub(crate) enum Values<'a> {
    /// For each triangle the colours of its corners.
    OfTheCorners(&'a [[[f32; 4]; 3]]),
    /// The colours of the strokes themselves.
    OfTheStrokes,
    /// For each text its colour.
    OfTheTexts(&'a [[f32; 4]]),
    /// From `:fragment`: of triangles, each instance of which has so many vertices.
    FromVertices(usize),
    /// From `:fragment`: of strokes, for the parts of each shape the numbers of their elements, and whether it reads the
    /// colour of the point and where that lies.
    FromPoints {
        elements: &'a [Vec<usize>],
        reads_the_color: bool,
        reads_the_place: bool,
    },
}

/// What the shapes of a drawing are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Are {
    Triangles,
    Strokes,
    Texts,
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
    /// Each with whether the part covers all of it, and with where those of its pieces end that a device needs to know there.
    /// The tiles stand in their order.
    tiles: Vec<(u32, bool, u32)>,
    /// These pieces in the first of the tiles, then those in the next one.
    pieces: Vec<u32>,
    /// Of a text the pieces themselves: for each texel of a tile the probes that it covers.
    probes: Vec<[u32; TILE * TILE]>,
}

/// What one thread lays out at once: some words, and the parts that lie in them, with places that count from the first of
/// these words.
#[derive(Default)]
struct Laid {
    words: Vec<u32>,
    parts: Vec<Part>,
}

/// A part of a shape, once it is laid out.
struct Part {
    /// Where it lies among the words, and its first piece, and how many words each of these takes.
    at: u32,
    pieces: u32,
    of_a_piece: u32,
    shape: u32,
    /// Whether nothing shows through it of what was there before.
    hides: bool,
    reached: Reached,
}

impl Drawn<'_> {
    /// All of it in words; none where a number is so large that something does not fit into binary32, or where it is too
    /// much.
    pub(crate) fn sheet(&self, threads: usize) -> Option<Sheet> {
        let [across, down] = self.in_tiles();
        let mut words = self.first_words();
        let parts = self.parts(&mut words, threads)?;
        let tiles = words.len();
        let entries = lists(&parts, across * down, &mut words, threads)?;
        let mut stay = 0;
        if let Some(changes) = self.changes {
            let of_the_tiles = words[tiles..][..across * down].chunks_mut(across);
            for (row, words) in of_the_tiles.enumerate() {
                let changed = changes.tiles(row);
                stay += words.len() - changed.len();
                let kept = (0..).zip(words).filter(|(tile, _)| !changed.contains(tile));
                kept.for_each(|(_, word)| *word |= STAYS);
            }
        }
        let table = self.put_before(&mut words, 0)?;
        self.put_first(&mut words, [tiles, table]);
        Some(Sheet {
            words,
            made: 0,
            tiles: across * down,
            stay,
            entries,
        })
    }

    /// The same without the shapes, whose corners lie on the device: it makes what is missing, with room for so many entries in
    /// the lists.
    pub(crate) fn sheet_without_shapes(&self, entries: usize) -> Option<Sheet> {
        let [across, down] = self.in_tiles();
        let tiles = across * down;
        let parts = self.there.checked_mul(OF_A_TRIANGLE)?;
        let made = parts.checked_add(tiles + 1 + OF_AN_ENTRY * entries)?;
        let mut words = self.first_words();
        let table = self.put_before(&mut words, made)?;
        let begin = words.len() + parts;
        // Two bits of the place of a part say something else.
        if words.len() + made >= WHOLE as usize {
            return None;
        }
        self.put_first(&mut words, [begin, table]);
        Some(Sheet {
            words,
            made,
            tiles,
            stay: 0,
            entries,
        })
    }

    /// How many tiles stand side by side, and how many above one another.
    fn in_tiles(&self) -> [usize; 2] {
        [self.rays.width, self.rays.height].map(|side| side.div_ceil(TILE))
    }

    /// Room for the first words, and what lies behind them of the rays.
    fn first_words(&self) -> Vec<u32> {
        let mut words = vec![0; BEFORE_ALL];
        words.extend(self.rays.numbers().flatten().map(f32::to_bits));
        words
    }

    /// Adds the table of what the target holds before, and what of that is the same for all texels; the rest lies behind all
    /// words, also behind so many that are still to come. Gives where the table begins.
    fn put_before(&self, words: &mut Vec<u32>, to_come: usize) -> Option<usize> {
        let one_depth = self.before.last().copied().flatten();
        let one_depth = one_depth.filter(|_| self.has_depths).map(f32::from_bits);
        if one_depth.is_some_and(|depth| !depth.is_finite()) {
            return None;
        }
        let table = words.len();
        let ones = self.before.iter().flatten();
        // Each texel of the last picture is one of its own.
        let last = self.changes.map_or(0, |_| self.before.len());
        let before = self.before.iter().chain(repeat_n(&None, last));
        let mut at = table + 2 * (self.before.len() + last);
        // What each texel has for itself lies behind all words.
        let mut behind = at + ones.clone().count() + to_come;
        for one in before {
            let (next, texels) = match one {
                Some(_) => (&mut at, 1),
                None => (&mut behind, self.rays.width * self.rays.height),
            };
            words.extend([*next as u32, one.is_none().into()]);
            *next += texels;
        }
        words.extend(ones);
        Some(table)
    }

    /// Puts the first words, once it is known where the tiles and the table of what the target holds before begin.
    fn put_first(&self, words: &mut [u32], places: [usize; 2]) {
        let [across, _] = self.in_tiles();
        let sides = [self.rays.width, self.rays.height, across].map(|side| side as u32);
        let blend = match self.blend {
            Blend::Over => 0,
            Blend::Add => 1,
            Blend::Max => 2,
            Blend::Replace => 3,
        };
        let view = &self.rays.view;
        let [x, y, z] = view.eye;
        let numbers = [x, y, z, view.near, view.far].map(f32::to_bits);
        let places = places.map(|place| place as u32);
        let first = [&[0, 0], &sides[..], &[blend], &numbers, &places].concat();
        words[..first.len()].copy_from_slice(&first);
    }

    /// How many steps of the engine the CPU makes to say what the texts cover: about as many as where it draws them. What other
    /// shapes cover a device asks itself.
    pub(crate) fn steps(&self) -> usize {
        let every_row = 0..self.rays.height;
        let of_a_shape = |shape: &Shape| match shape {
            Shape::Triangle(_) | Shape::Strokes(_) => 0,
            Shape::Letters(text) => {
                let [columns, rows] = text.reach(self.rays, &every_row);
                let of_the_signs = work_of_the_signs(self.rays, text, self.wanted());
                of_the_signs.saturating_add(columns.len() * rows.len())
            }
        };
        let steps = self.shapes.iter().map(of_a_shape);
        steps.fold(0, usize::saturating_add)
    }

    /// The probes that some field of the target uses.
    pub(super) fn wanted(&self) -> u32 {
        MANY | if self.asks_the_middle { ONE } else { 0 }
    }

    pub(crate) fn are(&self) -> Are {
        match self.values {
            Values::OfTheCorners(_) | Values::FromVertices(_) => Are::Triangles,
            Values::OfTheStrokes | Values::FromPoints { .. } => Are::Strokes,
            Values::OfTheTexts(_) => Are::Texts,
        }
    }

    pub(crate) fn needs_places(&self) -> bool {
        let mut shapes = self.shapes.iter();
        self.has_colors
            || shapes.any(|shape| match shape {
                Shape::Strokes(strokes) => strokes.iter().any(|of| self.needs_the_place(of)),
                Shape::Triangle(_) | Shape::Letters(_) => false,
            })
    }

    /// Whether the value of a stroke in a texel hangs on the place of its centre line to which that belongs.
    fn needs_the_place(&self, stroke: &Stroke) -> bool {
        match self.values {
            Values::FromPoints {
                reads_the_color,
                reads_the_place,
                ..
            } => reads_the_place || reads_the_color && stroke.one_color().is_none(),
            _ => stroke.one_color().is_none(),
        }
    }

    /// Adds what the tiles say of the shapes, and gives where the parts of them lie, one shape after the other.
    fn parts(&self, words: &mut Vec<u32>, threads: usize) -> Option<Vec<Part>> {
        let room = Room(AtomicUsize::new(MOST));
        let all = each(self.turns(), threads, |(shapes, rows)| {
            let mut laid = Laid::default();
            for number in shapes {
                let reached = match &self.shapes[number] {
                    Shape::Triangle(triangle) => vec![self.by_a_triangle(triangle, &room)?],
                    Shape::Strokes(strokes) => {
                        let reached = strokes.iter().map(|of| self.by_a_stroke(of, &room));
                        reached.collect::<Option<_>>()?
                    }
                    Shape::Letters(letters) => {
                        vec![self.by_a_text(letters, rows.clone(), &room)?]
                    }
                };
                self.lay_out(number, reached, &mut laid)?;
            }
            Some(laid)
        })?;
        words.reserve(all.iter().map(|laid| laid.words.len()).sum());
        let mut parts = Vec::with_capacity(all.iter().map(|laid| laid.parts.len()).sum());
        for laid in all {
            let begin = words.len();
            words.extend(&laid.words);
            for mut part in laid.parts {
                part.pieces += begin as u32;
                part.at += begin as u32;
                if words[part.at as usize] == WITH_POINTS {
                    words[part.at as usize + 1] = part.pieces;
                }
                parts.push(part);
            }
        }
        Some(parts)
    }

    /// What one thread looks at at once: these shapes, as many as make some work together; or one text, and of that only
    /// these rows.
    fn turns(&self) -> Vec<(Range<usize>, Range<usize>)> {
        let every_row = 0..self.rays.height;
        let in_a_box = |[columns, rows]: [Range<usize>; 2]| {
            OF_A_PIECE_ALONE + in_tiles(columns).len() * in_tiles(rows).len()
        };
        let mut turns: Vec<(Range<usize>, Range<usize>)> = Vec::new();
        let mut work = AT_ONCE;
        for (number, shape) in self.shapes.iter().enumerate() {
            let of_it = match shape {
                Shape::Triangle(triangle) => in_a_box(triangle.seen.reach(self.rays)),
                Shape::Strokes(strokes) => {
                    let tubes = strokes.iter().flat_map(|of| &of.tubes);
                    let boxes = tubes.map(|tube| in_a_box([tube.columns(), tube.rows()]));
                    1 + boxes.sum::<usize>()
                }
                Shape::Letters(letters) => {
                    let [_, rows] = letters.reach(self.rays, &every_row);
                    let parts = rows.start / ROWS_OF_A_TEXT..rows.end.div_ceil(ROWS_OF_A_TEXT);
                    turns.extend(parts.map(|part| {
                        let first = part * ROWS_OF_A_TEXT;
                        (number..number + 1, first..first + ROWS_OF_A_TEXT)
                    }));
                    work = AT_ONCE;
                    continue;
                }
            };
            match turns.last_mut() {
                Some((shapes, _)) if work + of_it <= AT_ONCE => {
                    shapes.end = number + 1;
                    work += of_it;
                }
                _ => {
                    turns.push((number..number + 1, every_row.clone()));
                    work = of_it;
                }
            }
        }
        turns
    }

    /// Whether some probe of a texel lies so near an edge of a triangle that the steps in binary32 may put it on the other
    /// side of it. With the pieces of a stroke the device takes the steps of the CPU.
    pub(crate) fn is_near_an_edge(&self, texel: [usize; 2]) -> bool {
        let probes = if self.asks_the_middle { PROBES } else { MIDDLE };
        let mut places = (0..probes).map(|probe| self.rays.place(texel, probe));
        places.any(|place| {
            self.shapes.iter().any(|shape| match shape {
                Shape::Triangle(triangle) => triangle.seen.is_near_an_edge(place),
                Shape::Strokes(_) | Shape::Letters(_) => false,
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
                held => reached.tiles.push((tile, held.is_some(), 0)),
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

    fn by_a_stroke(&self, stroke: &Stroke, room: &Room) -> Option<Reached> {
        let mut reached = Reached::default();
        let all = &stroke.tubes[..];
        // With any other piece a step may give no number.
        if !all.iter().all(Tube::is_certain) {
            return None;
        }
        let is_colored = self.needs_the_place(stroke);
        // Where the pieces say more than what they cover, a device needs to know them everywhere.
        let needs_all = is_colored || self.has_depths;
        let each_counts = match (self.has_depths, is_colored) {
            (true, _) => WITH_DEPTHS,
            (false, true) => WITH_PLACES,
            (false, false) => 1,
        };
        // To which place of the centre line a texel belongs also those say that cover nothing there but lie as near as the
        // widest piece.
        let around = match is_colored {
            true => Cow::Owned(around(all, self.rays)?),
            false => Cow::Borrowed(all),
        };
        let tubes = || {
            around
                .iter()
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
        // For each of these tiles whether one piece covers all of it, and how many a device needs to know there. Most strokes
        // are thin, and come only to few of them.
        let mut counts = vec![(false, 0u32); across * rows.len()];
        let mut touched: Vec<u32> = Vec::new();
        let mut found: Vec<(u32, u32)> = Vec::new();
        for (piece, (tube, near)) in all.iter().zip(around.iter()).enumerate() {
            let [of_columns, of_rows] = [near.columns(), near.rows()].map(in_tiles);
            let changed = |row| match self.changes {
                Some(changes) => shared(&changes.tiles(row), &of_columns),
                None => of_columns.clone(),
            };
            if of_rows.clone().all(|row| changed(row).is_empty()) {
                continue;
            }
            let certain = tube.of_a_tile(self.rays, TILE);
            let nearly = is_colored.then(|| near.of_a_tile(self.rays, TILE));
            let before = found.len();
            for row in of_rows {
                for column in changed(row) {
                    let tile = (row - rows.start) * across + column - columns.start;
                    let (is_whole, count) = &mut counts[tile];
                    if *is_whole && !needs_all {
                        continue;
                    }
                    let middle = self.rays.through_a_tile([column, row], TILE);
                    let of_the_piece = certain(middle);
                    let is_out = match &nearly {
                        Some(nearly) => nearly(middle) == Some(Certain::Outside),
                        None => of_the_piece == Some(Certain::Outside),
                    };
                    let covers_all = of_the_piece == Some(Certain::Inside);
                    if (*is_whole, *count) == (false, 0) && (covers_all || !is_out) {
                        touched.push(tile as u32);
                    }
                    *is_whole |= covers_all;
                    if !is_out {
                        *count += 1;
                        found.push((tile as u32, piece as u32));
                    }
                }
            }
            room.take(each_counts * (found.len() - before))?;
        }
        // Where they are many, to go over all is faster than to order them.
        if 8 * touched.len() < counts.len() {
            touched.sort_unstable();
        } else {
            touched.clear();
            let all = (0..).zip(&counts).filter(|&(_, &of)| of != (false, 0));
            touched.extend(all.map(|(tile, _)| tile));
        }
        // Where the pieces of each tile begin.
        let mut next = vec![0; counts.len()];
        let mut sum = 0;
        let tiles_across = self.rays.width.div_ceil(TILE);
        for tile in touched {
            let tile = tile as usize;
            let (is_whole, count) = &mut counts[tile];
            if *is_whole && !needs_all {
                *count = 0;
            }
            next[tile] = sum;
            sum += *count;
            let (column, row) = (columns.start + tile % across, rows.start + tile / across);
            let number = row * tiles_across + column;
            reached.tiles.push((number as u32, *is_whole, sum));
        }
        room.take(OF_AN_ENTRY * reached.tiles.len())?;
        reached.pieces = vec![0; sum as usize];
        for (tile, piece) in found {
            if counts[tile as usize].1 > 0 {
                let place = &mut next[tile as usize];
                reached.pieces[*place as usize] = piece;
                *place += 1;
            }
        }
        Some(reached)
    }

    /// What a text covers in these rows. Its signs have more edges than a device could look at in each texel, so it gets what
    /// they cover.
    fn by_a_text(&self, letters: &Letters, rows: Range<usize>, room: &Room) -> Option<Reached> {
        let mut reached = Reached::default();
        let [across, down] = letters.reach(self.rays, &rows);
        let there = letters.cover(self.rays, [&across, &down], self.wanted());
        for (tile, [first, last]) in self.tiles([across.clone(), down.clone()]) {
            let [columns, rows] = [0, 1].map(|n| first[n]..last[n] + 1);
            let texels = columns.len() * rows.len();
            let columns = shared(&columns, &across);
            let mut probes = [0; TILE * TILE];
            for row in shared(&rows, &down) {
                let from = (row - down.start) * across.len() + columns.start - across.start;
                let to = (row - first[1]) * TILE + columns.start - first[0];
                let of_the_row = &there[from..][..columns.len()];
                probes[to..][..columns.len()].copy_from_slice(of_the_row);
            }
            let all = probes.iter().filter(|&&of| of == self.wanted()).count();
            if all == texels {
                let end = reached.pieces.len() as u32;
                reached.tiles.push((tile, true, end));
            } else if probes != [0; TILE * TILE] {
                let piece = reached.pieces.len() as u32;
                reached.tiles.push((tile, false, piece + 1));
                reached.pieces.push(piece);
                reached.probes.push(probes);
            }
        }
        let words = OF_AN_ENTRY * reached.tiles.len() + TILE * TILE * reached.probes.len();
        room.take(words)?;
        Some(reached)
    }

    /// Lays out what the tiles say of a shape, the last of its parts first.
    fn lay_out(&self, number: usize, reached: Vec<Reached>, laid: &mut Laid) -> Option<()> {
        let Laid { words, parts } = laid;
        let has_a_slot = matches!(
            self.values,
            Values::FromVertices(_) | Values::FromPoints { .. }
        );
        let hides = |alphas: &[f32]| match self.blend {
            // What lies before it still shows.
            _ if self.has_depths => false,
            Blend::Over if has_a_slot => false,
            Blend::Over => alphas.iter().all(|&alpha| alpha == 1.0),
            Blend::Replace => true,
            Blend::Add | Blend::Max => false,
        };
        let part = |at: usize, (pieces, of_a_piece): (usize, u32), hides, reached| Part {
            at: at as u32,
            pieces: pieces as u32,
            of_a_piece,
            shape: number as u32,
            hides,
            reached,
        };
        match &self.shapes[number] {
            Shape::Triangle(triangle) => {
                let mut values = [0; 12];
                match self.values {
                    Values::OfTheCorners(colors) => {
                        let colors = colors[number].as_flattened();
                        if !vector::is_finite::<12>(colors.try_into().expect("three of four")) {
                            return None;
                        }
                        let bits = colors.iter().map(|x| x.to_bits());
                        values.iter_mut().zip(bits).for_each(|(to, x)| *to = x);
                    }
                    Values::FromVertices(of_each) => {
                        let (instance, there) = (number / (of_each / 3), number % (of_each / 3));
                        values[0] = u32::try_from(instance * of_each + 3 * there).ok()?;
                        values[1] = instance as u32;
                    }
                    _ => unreachable!("only triangles have corners"),
                }
                for reached in reached {
                    let Some(halves) = triangle.seen.halves() else {
                        continue;
                    };
                    let at = words.len();
                    words.extend([1, halves.len() as u32]);
                    let numbers = triangle.numbers(&self.rays.view);
                    words.extend(numbers.into_iter().map(f32::to_bits));
                    words.extend(values);
                    for half in halves {
                        let [a, b] = half.places;
                        let numbers = [&half.normal[..], &a, &b].concat();
                        words.extend(numbers.into_iter().map(f32::to_bits));
                        words.push(u32::from(half.is_turned) | u32::from(half.holds) << 1);
                    }
                    // Three shares of an opacity of 1 are not always 1.
                    parts.push(part(at, (0, 0), hides(&[0.0]), reached));
                }
            }
            Shape::Strokes(strokes) => {
                for (n, (stroke, reached)) in strokes.iter().zip(reached).enumerate().rev() {
                    if reached.tiles.is_empty() {
                        continue;
                    }
                    let at = words.len();
                    let element = match self.values {
                        Values::FromPoints { elements, .. } => elements[number][n] as u32,
                        _ => 0,
                    };
                    let is_hiding = if self.needs_the_place(stroke) {
                        let points = stroke.colors_and_lengths()?;
                        words.extend([WITH_POINTS, 0, element]);
                        words.push(stroke.whole().to_bits());
                        words.extend(points.as_flattened().iter().map(|x| x.to_bits()));
                        let alphas = points.iter().map(|point| point[3]);
                        hides(&alphas.collect::<Vec<_>>())
                    } else {
                        let color = stroke.one_color().unwrap_or_default();
                        words.push(0);
                        words.extend(color.map(f32::to_bits));
                        words.push(element);
                        hides(&color[3..])
                    };
                    let pieces = words.len();
                    let tubes = stroke.tubes.iter();
                    let numbers = tubes.flat_map(|tube| tube.numbers(&self.rays.view));
                    words.extend(numbers.map(f32::to_bits));
                    parts.push(part(at, (pieces, OF_A_PIECE), is_hiding, reached));
                }
            }
            Shape::Letters(letters) => {
                let Values::OfTheTexts(colors) = self.values else {
                    unreachable!("a text has its colour")
                };
                let color = colors[number];
                if !vector::is_finite(color) {
                    return None;
                }
                let numbers = letters.plane.numbers(&self.rays.view);
                for reached in reached {
                    let at = words.len();
                    words.extend([3, 0]);
                    words.extend(numbers.iter().chain(&color).map(|x| x.to_bits()));
                    let pieces = (words.len(), (TILE * TILE) as u32);
                    words.extend(reached.probes.as_flattened());
                    parts.push(part(at, pieces, hides(&color[3..]), reached));
                }
            }
        }
        Some(())
    }
}

/// These pieces of a stroke, all as wide as the widest of them and wider by what a ray through a probe can lie apart from the
/// one through the middle of its texel. What the middle of a texel with a covered probe is nearest to lies in one of them.
fn around(tubes: &[Tube], rays: &Rays) -> Option<Vec<Tube>> {
    let widest = tubes.iter().map(Tube::widest).fold(0.0, f64::max);
    let apart = tubes.iter().map(Tube::apart).fold(0.0, f64::max);
    let width = (widest + 2.0 * apart) * 1.001;
    let around = tubes.iter().map(|tube| tube.as_wide_as(width, rays));
    around.collect()
}

/// How many words a piece takes ([`super::tube::Tube::numbers`]).
const OF_A_PIECE: u32 = 11;

impl Reached {
    /// Those of these tiles that it reaches, each with whether the part covers all of it, and with its pieces.
    fn within(&self, tiles: &Range<usize>) -> impl Iterator<Item = (usize, bool, &[u32])> {
        let before = |end: usize| move |&(tile, ..): &(u32, bool, u32)| (tile as usize) < end;
        let (others, there) = self
            .tiles
            .split_at(self.tiles.partition_point(before(tiles.start)));
        let there = &there[..there.partition_point(before(tiles.end))];
        let mut begin = others.last().map_or(0, |&(_, _, end)| end as usize);
        there.iter().map(move |&(tile, is_whole, end)| {
            let pieces = &self.pieces[begin..end as usize];
            begin = end as usize;
            (tile as usize, is_whole, pieces)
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
    /// Whether it covers the whole tile.
    is_whole: bool,
    pieces: &'a [u32],
}

/// Goes over the entries of the lists of these tiles, and gives where each list begins and ends.
fn entries(parts: &[Part], tiles: &Range<usize>, mut put: impl FnMut(Entry<'_>)) -> Vec<List> {
    let empty = List {
        shape: u32::MAX,
        begins: 0,
        shows: false,
        from: 0,
        to: 0,
    };
    let mut lists = vec![empty; tiles.len()];
    for part in parts {
        for (tile, is_whole, pieces) in part.reached.within(tiles) {
            let list = &mut lists[tile - tiles.start];
            let is_first = list.shape != part.shape;
            if is_first {
                (list.shape, list.begins) = (part.shape, list.to);
                list.shows = false;
            }
            // Where a part behind this one in the shape shows something through, that lies before the shape (DRAW-58).
            if is_whole && part.hides && !list.shows {
                list.from = list.begins;
            }
            list.shows |= !part.hides;
            put(Entry {
                tile,
                at: list.to,
                part,
                is_first,
                is_whole,
                pieces,
            });
            list.to += OF_AN_ENTRY + pieces.len();
        }
    }
    lists
}

/// Adds for each tile where its list lies, and the lists: of each only what is not hidden by a part that covers the
/// whole tile. Gives how many parts they name.
fn lists(parts: &[Part], tiles: usize, words: &mut Vec<u32>, threads: usize) -> Option<usize> {
    let of_a_part =
        |part: &Part| OF_AN_ENTRY * part.reached.tiles.len() + part.reached.pieces.len();
    let all: usize = parts.iter().map(of_a_part).sum();
    // Each thread writes the lists of some tiles that lie one after the other.
    let threads = threads.min(all / FOR_A_THREAD + 1);
    let turns = || turns::parts(tiles, tiles.div_ceil(threads).max(1));
    // The same twice: first how long the lists are, then what stands in them.
    let of_turns = each(turns().collect(), threads, |tiles| {
        Some(entries(parts, &tiles, |_| {}))
    })?;
    let mut lists: Vec<List> = Vec::new();
    for of_a_turn in of_turns {
        // The first one stays where it is: often there is no other.
        match lists.is_empty() {
            true => lists = of_a_turn,
            false => lists.extend(of_a_turn),
        }
    }
    let first = words.len() + tiles + 1;
    let mut begins = Vec::with_capacity(tiles + 1);
    begins.push(first);
    begins.extend(lists.iter().scan(first, |end, list| {
        *end += list.to - list.from;
        Some(*end)
    }));
    let end = begins[tiles];
    if end - words.len() > MOST {
        return None;
    }
    words.extend(begins.iter().map(|&begins| begins as u32));
    words.resize(end, 0);
    let mut rest = &mut words[first..];
    let turns = turns().map(|tiles| {
        let long = begins[tiles.end] - begins[tiles.start];
        let (here, behind) = std::mem::take(&mut rest).split_at_mut(long);
        rest = behind;
        (tiles, here)
    });
    let named = each(turns.collect(), threads, |(tiles, words)| {
        let mut named = 0;
        entries(parts, &tiles, |entry| {
            let Some(behind) = entry.at.checked_sub(lists[entry.tile].from) else {
                return;
            };
            named += 1;
            let is_first = if entry.is_first { BEGINS } else { 0 };
            let whole = if entry.is_whole { WHOLE } else { 0 };
            let pieces = entry.pieces;
            let at = begins[entry.tile] - begins[tiles.start] + behind;
            let here = &mut words[at..][..OF_AN_ENTRY + pieces.len()];
            here[0] = entry.part.at | is_first | whole;
            here[1] = pieces.len() as u32;
            for (word, piece) in here[OF_AN_ENTRY..].iter_mut().zip(pieces) {
                *word = entry.part.pieces + entry.part.of_a_piece * piece;
            }
        });
        Some(named)
    })?;
    Some(named.iter().sum())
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
                values: Values::OfTheCorners(&colors),
                blend: Blend::Over,
                before: &[Some(0); 4],
                has_depths: false,
                asks_the_middle: false,
                changes: None,
                has_colors: false,
                there: 0,
            };
            drawn.sheet(threads)
        };
        assert!(sheet(20, 1).is_some());
        for threads in [1, 3] {
            assert!(sheet(20_000, threads).is_none());
        }
    }
}
