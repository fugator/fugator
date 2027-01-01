//! Triangles whose corners lie on the device: what the shader that draws needs to know of each, and in which tiles of the
//! target each can cover something ([`fugator::drawing::Sheet`]). Several shaders make that, one after the other, and all of it
//! stays there: `corners.wgsl` looks at each triangle, and `order.wgsl` puts what it says of the tiles into their lists.

use std::sync::{Arc, LazyLock};

use fugator::drawing::{Corners, FOR_THE_DEVICE, OF_A_TRIANGLE, Sheet};
use fugator::kernel::{Kind, Refusal, Slice};

use crate::brought::Pairs;
use crate::card::{Card, Lay, OnTheCard, Said, Words};
use crate::gpu::Error;
use crate::own::Put;
use crate::pass::{Stage, refused, slice_of};
use crate::wgsl::{self, Shader};

/// How many numbers a lane goes through that adds up or sorts: `SOME` in `order.wgsl`.
const SOME: usize = 256;

/// The stages in the order in which they are first needed.
const STAGES: [&str; 8] = [
    "look",
    "add_up",
    "put_sums",
    "spread",
    "count_digits",
    "move_there",
    "begin_lists",
    "write_lists",
];

/// All shaders that it needs, in the order of the stages.
pub(crate) fn shaders() -> &'static [Shader] {
    static ALL: LazyLock<[Shader; STAGES.len()]> = LazyLock::new(|| STAGES.map(wgsl::stage));
    &ALL[..]
}

fn shader(name: &str) -> Shader {
    let place = STAGES.iter().position(|stage| *stage == name);
    shaders()[place.expect("it is a stage")].clone()
}

/// What the device says of the lists of all tiles.
pub(crate) struct Says {
    /// Whether a number of a triangle is lost, so that the CPU has to draw.
    pub(crate) is_lost: bool,
    /// For how many parts of shapes they need room: each triangle has one in every tile of the rectangle around it.
    pub(crate) needs: usize,
    /// How many they name in the end, where the room was enough.
    pub(crate) entries: usize,
}

/// What the device makes for a drawing.
pub(crate) struct Made(Arc<Words>);

impl Made {
    /// The words that say it, once the device has done its work.
    pub(crate) fn said(&self) -> Result<Arc<Said>, Error> {
        self.0.said().cloned()
    }

    /// None before anyone has waited for the device.
    pub(crate) fn says(&self) -> Option<Says> {
        let said = self.0.said().ok()?.words.get()?;
        Some(Says {
            is_lost: said[0] != 0,
            needs: said[1] as usize,
            entries: said[2] as usize,
        })
    }

    /// What of it lies behind the words of the sheet.
    pub(crate) fn of(&self, card: &Arc<Card>, sheet: &Sheet) -> OnTheCard {
        OnTheCard::new(card, &self.0, 0, sheet.made, (Kind::Int, Lay::Whole))
    }
}

/// Makes what comes behind the words of this sheet, with room for so many entries in the lists as it says.
pub(crate) fn made(
    card: &Arc<Card>,
    sheet: &Sheet,
    corners: &Corners<'_>,
) -> Result<Made, Refusal> {
    let word = |of: usize| u32::try_from(of).map_err(|_| Refusal::TooLarge);
    let (triangles, vertices) = (corners.triangles(), corners.of_each * corners.count);
    let (tiles, room) = (sheet.tiles, sheet.entries);
    // Where all of it lies: first what the shader that draws is given, then what only these need.
    let mut end = 0usize;
    let mut next = |words: usize| {
        let begin = end;
        end = end.saturating_add(words);
        word(begin)
    };
    let blocks = room.div_ceil(SOME);
    let _parts = next(triangles * OF_A_TRIANGLE)?;
    let of_tiles = next(tiles + 1)?;
    let lists = next(2 * room)?;
    let counts = next(triangles + 1)?;
    let boxes = next(2 * triangles)?;
    let mut entries = [next(room)?, next(room)?];
    let mut others = [next(room)?, next(room)?];
    let digits = next(16 * blocks)?;
    let sums = next((triangles + 1).max(16 * blocks).div_ceil(SOME))?;

    let own = sheet.words.len();
    let mut given = sheet.words.clone();
    given[FOR_THE_DEVICE] = word(own)?;
    let begin = own + 14 + corners.view.len();
    let columns = corners.places.iter().chain(&corners.colors);
    let mut columns: Vec<Slice<'_>> = columns.copied().collect();
    let colors = match corners.colors.is_empty() {
        true => 0,
        false => begin + corners.places.len() * vertices,
    };
    for of in [
        triangles,
        corners.of_each / 3,
        corners.of_each,
        vertices,
        corners.places.len(),
        begin,
        colors,
        tiles,
    ] {
        given.push(word(of)?);
    }
    given.extend([
        counts,
        boxes,
        entries[0],
        entries[1],
        word(room)?,
        word(own)?,
    ]);
    given.extend(&corners.view);

    let of_all = |name, lanes| Stage {
        shader: shader(name),
        given: None,
        lanes,
    };
    let lists_there = word(own + triangles * OF_A_TRIANGLE + tiles + 1)?;
    let [all, room_for] = [word(counts as usize + triangles)?, word(room)?];
    let [many_blocks, all_tiles] = [word(blocks)?, word(tiles)?];
    // Of the words that such a stage is given only some differ from one to the other.
    let alone = |name, lanes, (shift, from, to): (u32, [u32; 2], [u32; 2]), sums_of: [u32; 2]| {
        let [keys, values] = from;
        let [to_keys, to_values] = to;
        let [these, many] = sums_of;
        let given = [
            [0, 0, all, room_for, shift, keys, values, to_keys],
            [
                to_values,
                digits,
                many_blocks,
                sums,
                these,
                many,
                of_tiles,
                all_tiles,
            ],
        ];
        let mut given = given.concat();
        given.extend([lists, lists_there]);
        Stage {
            shader: shader(name),
            given: Some(given),
            lanes,
        }
    };
    let here = (0, entries, others);
    let of_counts = [counts, word(triangles + 1)?];
    let of_digits = [digits, word(16 * blocks)?];
    let mut stages = vec![of_all("look", triangles + 1)];
    let adds = |stages: &mut Vec<Stage>, of: [u32; 2]| {
        let lanes = (of[1] as usize).div_ceil(SOME);
        stages.extend(["add_up", "put_sums"].map(|name| alone(name, lanes, here, of)));
    };
    adds(&mut stages, of_counts);
    stages.push(of_all("spread", room));
    // The greatest number that is sorted is that of the tiles.
    let bits = usize::BITS - tiles.leading_zeros();
    for shift in (0..bits).step_by(4) {
        let way = (shift, entries, others);
        stages.push(alone("count_digits", blocks, way, of_digits));
        adds(&mut stages, of_digits);
        stages.push(alone("move_there", blocks, way, of_digits));
        std::mem::swap(&mut entries, &mut others);
    }
    let sorted = (0, entries, others);
    stages.push(alone("begin_lists", tiles + 1, sorted, of_digits));
    stages.push(alone("write_lists", room, sorted, of_digits));

    let brought = card.brought(&columns, &Pairs::default())?;
    for (place, texels) in &brought {
        columns[*place] = slice_of(texels);
    }
    let rasters = columns.into_iter().enumerate();
    let rasters: Vec<_> = rasters
        .map(|(k, of)| (Put::One(of), begin + k * vertices))
        .collect();
    let made = card.run_all(&given, &rasters, &stages, end);
    Ok(Made(made.map_err(refused)?))
}
