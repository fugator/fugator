//! What a cell takes of values that are not finite (`98-finite`): each part of a value by itself, a vector, a colour or
//! a texel as a whole, and a part that is not finite not at all: there the cell keeps what it holds (FINITE-05 to
//! FINITE-11).
//!
//! A part that was never finite lies in the cell as a `NaN` with bits of its own ([`NEVER`]), which no computation
//! gives. Whoever reads the cell puts there what the start value has at that place, and the neutral value of the type
//! where that is not finite either (FINITE-13, FINITE-14). So no such part leaves this file and [`super::cells`].

use std::cell::LazyCell;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use super::Walk;
use super::cells::{Cells, Key};
use super::resized::in_size;
use crate::column::{Cases, Column, Data, Lists, Of, Pools, Raster, covered};
use crate::finite::{self, has_a_finite_part};
use crate::kernel::{Beyond, Computed, Goes, Gone, Kind, NEVER, Parts, Slice};
use crate::library::Vector;
use crate::row::Row;
use crate::scope::{Declared, Defined, Dimensions, Role, Scoped};
use crate::score::{self, Score};
use crate::stateful::Stateful;
use crate::{Value, carried};

/// The question what a cell keeps where a message for an `OscOut` comes to it in which a number is not finite.
const A_MESSAGE: &str = "NR-254";

/// Whether such a message can lie in one of these values.
fn may_hold_a_message(data: &Data) -> bool {
    match data {
        Data::OscMessage(_) => true,
        Data::Record(of) => of.fields().iter().any(may_hold_a_message),
        Data::Case(of) => {
            let mut payloads = of.payloads().iter().flat_map(|(_, payload)| payload);
            payloads.any(may_hold_a_message)
        }
        Data::List(of) => may_hold_a_message(&of.of),
        Data::Pool(of) => may_hold_a_message(&of.values.of),
        Data::Score(of) => {
            let mut clips = of.iter().flat_map(|score| score.pieces());
            clips.any(may_hold_a_message)
        }
        _ => false,
    }
}

/// Stops where such a message lies in one of these lanes.
fn holds_no_open_message(
    data: &Data,
    mut lanes: impl Iterator<Item = usize>,
) -> Result<(), &'static str> {
    let is_open = |lane: usize| finite::has_a_message_that_is_not(&data.value(lane));
    match may_hold_a_message(data) && lanes.any(is_open) {
        true => Err(A_MESSAGE),
        false => Ok(()),
    }
}

fn never() -> f32 {
    f32::from_bits(NEVER)
}

fn was_never(x: f32) -> bool {
    x.to_bits() == NEVER
}

/// What becomes of a part, a number or the components of a vector, with what stands at its place in another value.
#[derive(Clone, Copy)]
enum How {
    /// A cell that holds the other value takes it.
    Taken,
    /// The same of texels on a device that has not said whether all of them are finite, and nobody waits for that.
    Unasked,
    /// It was never finite in a cell: then it is the other one.
    Filled,
    /// The same, and where nothing stands there it is the neutral one.
    Settled,
    /// It is a start value beside a guard: where it is not finite, it is the neutral one.
    Begun,
}

impl How {
    fn stays(self, part: &[f32]) -> bool {
        match self {
            How::Taken | How::Unasked | How::Begun => part.iter().all(|x| x.is_finite()),
            How::Filled | How::Settled => !part.iter().copied().any(was_never),
        }
    }

    /// Which of the texels on a device go.
    fn goes(self) -> Goes {
        match self {
            How::Taken | How::Unasked | How::Begun => Goes::NotFinite,
            How::Filled | How::Settled => Goes::Never,
        }
    }

    /// What stands there where neither the part stays nor the other value has one.
    fn else_is(self) -> f32 {
        match self {
            How::Taken | How::Unasked | How::Filled => never(),
            How::Settled | How::Begun => 0.0,
        }
    }
}

/// Entries of a value, and beside each the one at its place in another value, where that has one.
#[derive(Clone, Copy)]
enum Pairs<'p> {
    /// So many, as they lie in both.
    AsTheyLie(usize),
    /// So many, of which none has one there.
    Alone(usize),
    Of(&'p [(usize, Option<usize>)]),
}

impl Pairs<'_> {
    fn len(&self) -> usize {
        match self {
            Pairs::AsTheyLie(many) | Pairs::Alone(many) => *many,
            Pairs::Of(of) => of.len(),
        }
    }

    fn at(&self, k: usize) -> (usize, Option<usize>) {
        match self {
            Pairs::AsTheyLie(_) => (k, Some(k)),
            Pairs::Alone(_) => (k, None),
            Pairs::Of(of) => of[k],
        }
    }

    fn all(&self) -> impl Iterator<Item = (usize, Option<usize>)> {
        (0..self.len()).map(|k| self.at(k))
    }

    /// The entries of the first value, one after the other.
    fn first_of(&self, data: &Data) -> Data {
        match self.len() == data.len() && self.all().enumerate().all(|(k, (of, _))| of == k) {
            true => data.clone(),
            false => data.pick(&self.all().map(|(k, _)| k).collect::<Vec<_>>()),
        }
    }

    /// The other value, where one of these has something there: without an entry its kind of data says nothing.
    fn other<'d>(&self, other: Option<&'d Data>) -> Option<&'d Data> {
        other.filter(|_| self.all().any(|(_, there)| there.is_some()))
    }
}

/// The numbers in these rows, the components of a vector side by side.
fn numbers<'d>(parts: &'d [&'d Data]) -> Option<Vec<&'d Row<f32>>> {
    let rows = parts.iter().map(|part| match part {
        Data::Float(row) => Some(row),
        _ => None,
    });
    rows.collect()
}

/// The same with each part as this says. The walk is as deep as types lie in one another.
fn parted(how: How, data: &Data, other: Option<&Data>, pairs: &Pairs<'_>) -> Data {
    let other = pairs.other(other);
    // What lies in lists is laid out anew only where it is not as before.
    let lies_in_lists = match data {
        Data::List(_) | Data::Pool(_) => true,
        Data::Record(of) => of.names().of == Of::Map,
        _ => false,
    };
    if lies_in_lists {
        let entries: Vec<usize> = pairs.all().map(|(k, _)| k).collect();
        if !has_one(how, data, Some(&entries)) {
            return pairs.first_of(data);
        }
    }
    match data {
        Data::Float(_) | Data::Away(_) => {
            let mut all = whole(how, (&[data], false), other.map(|of| vec![of]), pairs);
            all.pop().expect("there is one")
        }
        Data::Record(of) if of.names().of == Of::Vector => {
            let parts: Vec<&Data> = data.fields().iter().collect();
            let other = other.map(|of| of.fields().iter().collect());
            let are_colors = *of.names() == Vector::COLOR.names();
            let parts = whole(how, (&parts, are_colors), other, pairs);
            Data::record(of.names(), parts, pairs.len())
        }
        Data::Record(of) if of.names().of == Of::Map => {
            let others = other.map(Data::entries_of_maps);
            let entries = of_the_maps(how, data.entries_of_maps(), others, pairs);
            Data::map(Data::List(entries), pairs.len())
        }
        Data::Record(of) => {
            let fields = data.fields().iter().enumerate();
            let fields = fields.map(|(k, field)| {
                let other = other.map(|of| &of.fields()[k]);
                parted(how, field, other, pairs)
            });
            Data::record(of.names(), fields.collect(), pairs.len())
        }
        Data::Case(of) => of_the_cases(how, of, other, pairs),
        Data::List(of) => {
            let other = other.map(|of| match of {
                Data::List(of) => of,
                _ => unreachable!("both are of one type"),
            });
            Data::List(of_the_lists(how, of, other, pairs))
        }
        Data::Pool(of) => {
            let other = other.map(|of| match of {
                Data::Pool(of) => of,
                _ => unreachable!("both are of one type"),
            });
            Data::Pool(of_the_pools(how, of, other, pairs))
        }
        Data::Raster(of) => {
            let other = other.map(|of| match of {
                Data::Raster(of) => &of[..],
                _ => unreachable!("both are of one type"),
            });
            Data::Raster(of_the_rasters(how, of, other, pairs))
        }
        Data::Score(of) => {
            let other = other.map(|of| match of {
                Data::Score(of) => &of[..],
                _ => unreachable!("both are of one type"),
            });
            Data::Score(of_the_scores(how, of, other, pairs))
        }
        _ => pairs.first_of(data),
    }
}

/// Parts that count as a whole: each of the rows has one component of all of them. Beside them stands whether they are colours.
fn whole(
    how: How,
    (parts, are_colors): (&[&Data], bool),
    other: Option<Vec<&Data>>,
    pairs: &Pairs<'_>,
) -> Vec<Data> {
    if parts.iter().any(|part| matches!(part, Data::Away(_))) {
        return on_a_device(how, (parts, are_colors), other.as_deref());
    }
    let Some(rows) = numbers(parts) else {
        // Numbers of another kind are all finite.
        return parts.iter().map(|part| pairs.first_of(part)).collect();
    };
    // What a device has of it is read here.
    if other.iter().flatten().any(|part| part.bring().is_err()) {
        return parts.iter().map(|part| gone(part)).collect();
    }
    let other = other.map(|of| {
        let rows = of.iter().map(|part| match part.here() {
            Data::Float(row) => row,
            _ => unreachable!("both are of one type"),
        });
        rows.collect::<Vec<_>>()
    });
    let row = |_: &&Row<f32>| Row::any(0.0, pairs.len());
    let mut out: Vec<Row<f32>> = rows.iter().map(row).collect();
    let mut part = vec![0.0; rows.len()];
    for (at, (k, there)) in pairs.all().enumerate() {
        for (x, row) in part.iter_mut().zip(&rows) {
            *x = row[k];
        }
        if !how.stays(&part) {
            match other.as_ref().zip(there) {
                Some((other, there)) => {
                    for (x, row) in part.iter_mut().zip(other) {
                        *x = row[there];
                    }
                }
                None => part.fill(how.else_is()),
            }
        }
        for (row, x) in out.iter_mut().zip(&part) {
            row[at] = *x;
        }
    }
    out.into_iter().map(Data::Float).collect()
}

/// Texels of `Float` as a device takes them.
fn slices<'d>(of: &[&'d Data]) -> Vec<Slice<'d>> {
    let of = of.iter().map(|part| match part {
        Data::Away(of) => Slice::There(of.there()),
        Data::Float(row) => Slice::Float(row),
        _ => unreachable!("both are of one type"),
    });
    of.collect()
}

/// The same where some of them are texels on a device, which lie in the other value as they do here. So they stay there.
fn on_a_device(
    how: How,
    (parts, are_colors): (&[&Data], bool),
    other: Option<&[&Data]>,
) -> Vec<Data> {
    if !parts.iter().any(|part| has_one(how, part, None)) {
        return parts.iter().copied().cloned().collect();
    }
    let (of, others) = (slices(parts), other.map(slices));
    let all = Parts {
        of: &of,
        goes: how.goes(),
        others: others.as_deref(),
        instead: how.else_is(),
        are_colors,
    };
    let settled = of.iter().find_map(|part| match part {
        Slice::There(there) => there.settled(all),
        _ => None,
    });
    let given = match settled {
        Some(Ok(given)) => given,
        Some(Err(_)) => return parts.iter().map(|part| gone(part)).collect(),
        None => {
            let mut all = parts.iter().chain(other.unwrap_or_default());
            if all.any(|part| part.bring().is_err()) {
                return parts.iter().map(|part| gone(part)).collect();
            }
            fn here<'d>(of: &[&'d Data]) -> Vec<&'d Data> {
                of.iter().map(|part| part.here()).collect()
            }
            let pairs = match other {
                Some(_) => Pairs::AsTheyLie(of[0].len()),
                None => Pairs::Alone(of[0].len()),
            };
            return whole(how, (&here(parts), are_colors), other.map(here), &pairs);
        }
    };
    let given = given.into_iter().map(Computed::There);
    // In place of what is not finite stands what is.
    let are_finite = matches!(how, How::Taken | How::Unasked)
        && other.is_some_and(|of| of.iter().all(|part| is_known_as_finite(part)));
    match are_finite {
        true => given.map(Data::computed_as_finite).collect(),
        false => given.map(Data::computed).collect(),
    }
}

/// What stands for texels that went with their device: whoever reads them hears of it.
fn gone(texels: &Data) -> Data {
    let gone = Gone::of(texels.len());
    Data::computed(Computed::There(Arc::new(gone)))
}

/// These texels, where what is to take the place of some of them went with its device.
fn without(texels: &Data) -> Data {
    match texels {
        Data::Record(of) => {
            let fields = texels.fields().iter().map(without);
            Data::record(of.names(), fields.collect(), texels.len())
        }
        _ if texels.kind() == Some(Kind::Float) => gone(texels),
        _ => texels.clone(),
    }
}

/// A part of the payload stands at the place of the same one of the same case (FINITE-10, FINITE-11).
fn of_the_cases(how: How, of: &Cases, other: Option<&Data>, pairs: &Pairs<'_>) -> Data {
    let cases = pairs.all().map(|(k, _)| of.numbers()[k]).collect();
    let payloads = of.payloads().iter().map(|(case, payload)| {
        // So it is in every raster (E-TYP-09), and there the cases of the other value can lie on a device.
        if payload.is_empty() {
            return (*case, Vec::new());
        }
        let (others, there) = match other {
            Some(other) => other.payload(*case),
            None => (&[][..], &[][..]),
        };
        let pairs = pairs.all().map(|(k, at)| {
            let is_one = |&at: &usize| of.numbers()[k] == *case && others[at] == *case;
            (k, at.filter(is_one))
        });
        let pairs: Vec<_> = pairs.collect();
        let parts = payload.iter().enumerate();
        let parts = parts.map(|(k, part)| parted(how, part, there.get(k), &Pairs::Of(&pairs)));
        (*case, parts.collect())
    });
    Data::of_cases(of.names(), cases, payloads.collect())
}

/// What lies in rows that lanes share, for each of these lanes: the parts of the rows, once for all lanes that have the
/// same parts of both values.
struct Laid {
    /// Where the part of each lane lies.
    spans: Vec<(usize, usize)>,
    pairs: Vec<(usize, Option<usize>)>,
}

impl Laid {
    /// `each` gives the pairs of a lane, whose parts of the rows the key names.
    fn of<K: Eq + std::hash::Hash>(
        lanes: impl Iterator<Item = K>,
        each: impl Fn(&K, &mut Vec<(usize, Option<usize>)>),
    ) -> Laid {
        let (mut met, mut pairs) = (HashMap::new(), Vec::new());
        let spans = lanes.map(|key| match met.get(&key) {
            Some(&span) => span,
            None => {
                let begin = pairs.len();
                each(&key, &mut pairs);
                let span = (begin, pairs.len() - begin);
                met.insert(key, span);
                span
            }
        });
        Laid {
            spans: spans.collect(),
            pairs,
        }
    }

    fn lists(self, how: How, elements: &Data, other: Option<&Data>) -> Lists {
        Lists {
            of: Arc::new(parted(how, elements, other, &Pairs::Of(&self.pairs))),
            spans: self.spans,
        }
    }
}

/// An element stands at the place of the one with its number.
fn of_the_lists(how: How, lists: &Lists, other: Option<&Lists>, pairs: &Pairs<'_>) -> Lists {
    let spans = pairs.all().map(|(k, there)| {
        let other = other.zip(there).map(|(of, there)| of.spans[there]);
        (lists.spans[k], other)
    });
    let laid = Laid::of(spans, |&((first, length), other), pairs| {
        pairs.extend((0..length).map(|k| {
            let there = other.filter(|&(_, length)| k < length);
            (first + k, there.map(|(first, _)| first + k))
        }));
    });
    laid.lists(how, &lists.of, other.map(|of| &*of.of))
}

/// The value of an entry stands at the place of the one with the same key.
fn of_the_maps(how: How, entries: &Lists, other: Option<&Lists>, pairs: &Pairs<'_>) -> Lists {
    let spans = pairs.all().map(|(k, there)| {
        let other = other.zip(there).map(|(of, there)| of.spans[there]);
        (entries.spans[k], other)
    });
    let keys = |of: &Lists| match &*of.of {
        Data::Record(_) => Some(of.of.fields()[0].clone()),
        // Without an entry.
        _ => None,
    };
    let (here, there) = (keys(entries), other.and_then(keys));
    // Of each key the first one that is equal to it, those of the other value behind these.
    let behind = here.as_ref().map_or(0, Data::len);
    let both = here.iter().chain(&there).map(|of| (of, 0, of.len()));
    let equals = match (&here, &there) {
        (Some(_), Some(_)) => Data::joined(&both.collect::<Vec<_>>()).first_equals(),
        _ => Vec::new(),
    };
    let laid = Laid::of(spans, |&((first, length), other), pairs| {
        let mut places = HashMap::new();
        if let Some((first, length)) = other.filter(|_| !equals.is_empty()) {
            places.extend((first..first + length).map(|k| (equals[behind + k], k)));
        }
        pairs.extend((first..first + length).map(|k| {
            let there = equals.get(k).and_then(|key| places.get(key));
            (k, there.copied())
        }));
    });
    let Laid { spans, pairs } = laid;
    let of = match &*entries.of {
        Data::Record(record) => {
            let [keys, values] = entries.of.fields() else {
                unreachable!("an entry is a pair")
            };
            let other = other.and_then(|of| match &*of.of {
                Data::Record(_) => Some(&of.of.fields()[1]),
                _ => None,
            });
            let pairs = Pairs::Of(&pairs);
            let fields = vec![pairs.first_of(keys), parted(how, values, other, &pairs)];
            Data::record(record.names(), fields, pairs.len())
        }
        of => of.clone(),
    };
    Lists {
        spans,
        of: Arc::new(of),
    }
}

/// The value in a place of a pool stands at the same place, where that has not been filled anew since.
fn of_the_pools(how: How, pools: &Pools, other: Option<&Pools>, pairs: &Pairs<'_>) -> Pools {
    let laid = Laid::of(pairs.all(), |&(k, there), pairs| {
        let (first, _) = pools.values.spans[k];
        let mut others = HashMap::new();
        if let Some((other, there)) = other.zip(there) {
            let (first, _) = other.values.spans[there];
            let filled = other.filled(there).enumerate();
            others.extend(
                filled
                    .map(|(n, place)| ((place, other.places(there)[place].generation), first + n)),
            );
        }
        let filled = pools.filled(k).enumerate();
        pairs.extend(filled.map(|(n, place)| {
            let there = others.get(&(place, pools.places(k)[place].generation));
            (first + n, there.copied())
        }));
    });
    Pools {
        values: laid.lists(how, &pools.values.of, other.map(|of| &*of.values.of)),
        spans: pairs.all().map(|(k, _)| pools.spans[k]).collect(),
        places: Arc::clone(&pools.places),
        kinds: pairs.all().map(|(k, _)| pools.kinds[k]).collect(),
        pasts: pairs.all().map(|(k, _)| pools.pasts[k].clone()).collect(),
    }
}

/// A clip stands at the place of the one with its number (SCORE-41).
fn of_the_scores(
    how: How,
    scores: &[Arc<Score>],
    other: Option<&[Arc<Score>]>,
    pairs: &Pairs<'_>,
) -> Vec<Arc<Score>> {
    let mut met: HashMap<[*const Score; 2], Arc<Score>> = HashMap::new();
    let each = pairs.all().map(|(k, there)| {
        let score = &scores[k];
        let other = other.zip(there).map(|(of, there)| &of[there]);
        let key = [
            Arc::as_ptr(score),
            other.map_or(std::ptr::null(), Arc::as_ptr),
        ];
        let anew = met.entry(key).or_insert_with(|| {
            let mut others = None;
            let anew = score.each(|clips| {
                if !has_one(how, clips, None) {
                    return None;
                }
                let (row, places) = others.get_or_insert_with(|| {
                    let row = other.map(|of| of.clips()).filter(|of| of.len() > 0);
                    let numbers = row.iter().flat_map(score::numbers);
                    let places = numbers.enumerate().map(|(k, &number)| (number, k));
                    let places: HashMap<i32, usize> = places.collect();
                    (row, places)
                });
                let pairs = score::numbers(clips).iter().enumerate();
                let pairs = pairs.map(|(k, number)| (k, places.get(number).copied()));
                let pairs: Vec<_> = pairs.collect();
                Some(parted(how, clips, row.as_ref(), &Pairs::Of(&pairs)))
            });
            anew.map_or_else(|| Arc::clone(score), Arc::new)
        });
        Arc::clone(anew)
    });
    each.collect()
}

/// A texel stands at the place of the one that a `prev` would read there (FINITE-11, RASTER-58).
fn of_the_rasters(
    how: How,
    rasters: &[Raster],
    other: Option<&[Raster]>,
    pairs: &Pairs<'_>,
) -> Vec<Raster> {
    let mut met: HashMap<[*const Data; 2], Raster> = HashMap::new();
    let each = pairs.all().map(|(k, there)| {
        let raster = &rasters[k];
        let texels = raster.texels();
        let other = other.zip(there).map(|(of, there)| &of[there]);
        let how = match how {
            How::Taken if other.is_some_and(|of| goes_unasked(raster, of)) => How::Unasked,
            how => how,
        };
        // Of a raster that comes again and again, as it stands, the cell holds already what it takes.
        if let (How::Unasked, Some(held)) = (how, other)
            && raster.known().gave(held)
        {
            return held.computed_again();
        }
        if !lies_in(how, raster) {
            return raster.clone();
        }
        if let How::Begun = how {
            // A body asks for it for each part of its texels, and always of the same raster.
            let anew = || begun(raster);
            return raster.known().start.get_or_init(anew).clone();
        }
        let key = [
            std::ptr::from_ref(texels),
            other.map_or(std::ptr::null(), |of| std::ptr::from_ref(of.texels())),
        ];
        let anew = met.entry(key).or_insert_with(|| {
            let anew = other.filter(|of| of.size != raster.size);
            // The CPU makes it as large.
            if anew.is_some_and(|of| of.texels().bring().is_err()) {
                return Raster::new(raster.size, Arc::new(without(texels)));
            }
            let anew = anew.map(|of| as_the_first_raster(in_size(of, raster.size)));
            let other = anew.as_ref().or(other).map(Raster::texels);
            let pairs = match other {
                Some(_) => Pairs::AsTheyLie(texels.len()),
                None => Pairs::Alone(texels.len()),
            };
            let anew = Raster::new(raster.size, Arc::new(parted(how, texels, other, &pairs)));
            if let How::Unasked = how {
                raster.known().gives(&anew);
            }
            anew
        });
        anew.clone()
    });
    each.collect()
}

fn begun(raster: &Raster) -> Raster {
    let texels = raster.texels();
    let pairs = Pairs::Alone(texels.len());
    Raster::new(
        raster.size,
        Arc::new(parted(How::Begun, texels, None, &pairs)),
    )
}

/// Whether a part that does not stay as it is lies in these lanes, in all of them where none are named.
fn has_one(how: How, data: &Data, lanes: Option<&[usize]>) -> bool {
    let in_lists = |of: &Lists| {
        let all = 0..of.spans.len();
        let spans = |lane: usize| of.spans[lane];
        // Whether they lie one after the other, without a gap.
        let mut end = 0;
        let is_whole = lanes.is_none()
            && all.clone().map(spans).all(|(first, length)| {
                let follows = first == end || length == 0;
                end += length;
                follows
            })
            && end == of.of.len();
        if is_whole {
            return has_one(how, &of.of, None);
        }
        let elements = match lanes {
            Some(lanes) => covered(lanes.iter().copied().map(spans)),
            None => covered(all.map(spans)),
        };
        !elements.is_empty() && has_one(how, &of.of, Some(&elements))
    };
    match data {
        Data::Float(row) => {
            let any = |part: &[f32]| match how {
                How::Taken | How::Unasked | How::Begun => {
                    part.iter().fold(false, |any, x| any | !x.is_finite())
                }
                How::Filled | How::Settled => part.iter().fold(false, |any, &x| any | was_never(x)),
            };
            match lanes {
                None => row.chunks(AT_ONCE).any(any),
                Some(lanes) => lanes.iter().any(|&lane| any(&row[lane..=lane])),
            }
        }
        Data::Record(of) if of.names().of == Of::Map => {
            let entries = data.entries_of_maps();
            match &*entries.of {
                Data::Record(of) => in_lists(&Lists {
                    spans: entries.spans.clone(),
                    of: Arc::new(of.fields()[1].clone()),
                }),
                _ => false,
            }
        }
        Data::Record(of) => of.fields().iter().any(|part| has_one(how, part, lanes)),
        Data::Case(of) => of.payloads().iter().any(|(case, payload)| {
            let is_one = |&lane: &usize| of.numbers()[lane] == *case;
            let there: Vec<usize> = match lanes {
                Some(lanes) => lanes.iter().copied().filter(is_one).collect(),
                None => (0..of.numbers().len()).filter(is_one).collect(),
            };
            !there.is_empty() && payload.iter().any(|part| has_one(how, part, Some(&there)))
        }),
        Data::List(of) => in_lists(of),
        Data::Pool(of) => in_lists(&of.values),
        Data::Raster(of) => {
            let mut met = HashSet::new();
            let mut is_one = |raster: &Raster| {
                met.insert(std::ptr::from_ref(raster.texels())) && lies_in(how, raster)
            };
            match lanes {
                Some(lanes) => lanes.iter().any(|&lane| is_one(&of[lane])),
                None => of.iter().any(is_one),
            }
        }
        Data::Score(of) => match lanes {
            Some(lanes) => lanes.iter().any(|&lane| lies_in_a_score(how, &of[lane])),
            None => of.iter().any(|score| lies_in_a_score(how, score)),
        },
        Data::Away(of) => {
            !of.are_known_as_finite()
                && match how {
                    How::Unasked => true,
                    How::Taken | How::Begun => !of.are_finite(),
                    How::Filled | How::Settled => of.there().beyond() >= Beyond::Never,
                }
        }
        Data::OscMessage(of) => {
            let is_one = |lane: usize| !of[lane].1.iter().all(finite::is_finite);
            let is_one_of = |lanes: &[usize]| lanes.iter().copied().any(is_one);
            // None comes to a cell ([`holds_no_open_message`]).
            matches!(how, How::Taken | How::Begun)
                && lanes.map_or_else(|| (0..of.len()).any(is_one), is_one_of)
        }
        _ => false,
    }
}

/// Whether it is known that each of these texels is finite, so that nobody has to wait for a device to tell.
fn is_known_as_finite(texels: &Data) -> bool {
    match texels {
        Data::Away(of) => of.are_known_as_finite(),
        Data::Record(of) => of.fields().iter().all(is_known_as_finite),
        texels => !has_one(How::Taken, texels, None),
    }
}

/// Whether only a device can say that of these texels.
fn is_to_tell(texels: &Data) -> bool {
    match texels {
        Data::Away(of) => !of.are_known_as_finite(),
        Data::Record(of) => of.fields().iter().any(is_to_tell),
        _ => false,
    }
}

/// Whether it is known that each number of this raster is finite.
pub(super) fn is_a_finite_raster(raster: &Raster) -> bool {
    !is_to_tell(raster.texels()) && !lies_in(How::Taken, raster)
}

/// Whether a cell that holds the other raster takes this one without a question to the device: what stands there in place of a
/// number that is not finite lies there, too, so that the device does it by itself, in a pass more.
fn goes_unasked(raster: &Raster, held: &Raster) -> bool {
    raster.size == held.size && is_to_tell(raster.texels()) && is_a_finite_raster(held)
}

/// Whether some of these values are such rasters, or records with one, and of no other raster in the lanes that compute only a
/// device can say whether it is finite.
fn go_unasked(new: &Column, held: Option<&Column>) -> bool {
    let is_held = |lane: usize| held.is_some_and(|held| held.active.get(lane) == Some(&true));
    let on = (0..new.active.len()).filter(|&lane| new.active[lane]);
    let lanes: Vec<(usize, bool)> = on.map(|lane| (lane, is_held(lane))).collect();
    held.and_then(|held| some_go_unasked(&new.data, &held.data, &lanes)) == Some(true)
}

/// Whether one of the rasters in these lanes is such a one; none where the device has to tell of one. Beside each lane stands
/// whether something is held there.
fn some_go_unasked(new: &Data, held: &Data, lanes: &[(usize, bool)]) -> Option<bool> {
    match (new, held) {
        (Data::Raster(rasters), Data::Raster(others)) => {
            let mut to_tell = lanes
                .iter()
                .filter(|&&(lane, _)| is_to_tell(rasters[lane].texels()))
                .peekable();
            let is_one = to_tell.peek().is_some();
            let mut goes = to_tell
                .map(|&(lane, is_held)| is_held && goes_unasked(&rasters[lane], &others[lane]));
            goes.all(|goes| goes).then_some(is_one)
        }
        (Data::Record(of), Data::Record(_)) if of.names().of != Of::Map => {
            let fields = new.fields().iter().zip(held.fields());
            let mut each = fields.map(|(new, held)| some_go_unasked(new, held, lanes));
            each.try_fold(false, |any, one| Some(any | one?))
        }
        _ => {
            let mut on = vec![false; new.len()];
            lanes.iter().for_each(|&(lane, _)| on[lane] = true);
            (!new.has_away(&on)).then_some(false)
        }
    }
}

/// Whether one of the rasters in these lanes, also one in a record, is one of which only a device can say whether it is finite.
fn has_one_to_tell(data: &Data, active: &[bool]) -> bool {
    match data {
        Data::Raster(of) => {
            let mut on = of.iter().zip(active).filter(|&(_, &on)| on);
            on.any(|(of, _)| is_to_tell(of.texels()))
        }
        Data::Record(of) if of.names().of != Of::Map => {
            of.fields().iter().any(|part| has_one_to_tell(part, active))
        }
        _ => false,
    }
}

/// Whether these values are rasters or records with some.
fn are_of_rasters(data: &Data) -> bool {
    match data {
        Data::Raster(_) => true,
        Data::Record(of) if of.names().of != Of::Map => of.fields().iter().any(are_of_rasters),
        _ => false,
    }
}

/// Whether one lies in a raster. A body asks this of the same raster for each part of its texels, so that they are looked
/// at once.
fn lies_in(how: How, raster: &Raster) -> bool {
    let known = raster.known();
    let has = |how: How| has_one(how, raster.texels(), None);
    if let How::Unasked = how {
        return has(how);
    }
    if *known.is_finite.get_or_init(|| !has(How::Taken)) {
        // A part that was never finite is none that is finite either.
        return false;
    }
    match how {
        How::Taken | How::Unasked | How::Begun => true,
        How::Filled | How::Settled => *known.has_never.get_or_init(|| has(how)),
    }
}

/// Whether one lies in the clips of a score. Its leaves are the same ones from tick to tick, so that each is looked at once.
fn lies_in_a_score(how: How, score: &Score) -> bool {
    score.known().any(|(clips, known)| {
        let has = |how: How| has_one(how, clips, None);
        if *known.is_finite.get_or_init(|| !has(How::Taken)) {
            return false;
        }
        match how {
            How::Taken | How::Unasked | How::Begun => true,
            How::Filled | How::Settled => *known.has_never.get_or_init(|| has(how)),
        }
    })
}

/// So many numbers are looked at in one go.
const AT_ONCE: usize = 1 << 12;

/// The lanes that are on, where not all are.
fn some_of(active: &[bool]) -> Option<Vec<usize>> {
    let on = || (0..active.len()).filter(|&lane| active[lane]);
    active.contains(&false).then(|| on().collect())
}

/// Whether every number is finite that these values have in the lanes that compute.
pub(super) fn is_finite(data: &Data, active: &[bool]) -> bool {
    !has_one(How::Taken, data, some_of(active).as_deref())
}

/// Whether a number that is not finite can lie in these lanes: it says so, too, where only a device knows it, so that nobody waits
/// for that.
pub(super) fn can_have_others(data: &Data, active: &[bool]) -> bool {
    has_one_to_tell(data, active) || !is_finite(data, active)
}

/// Whether a part lies in the lanes of a cell that was never finite there.
pub(super) fn has_never(data: &Data, active: &[bool]) -> bool {
    has_one(How::Filled, data, some_of(active).as_deref())
}

/// Whether one lies in any of the lanes.
pub(super) fn lies_never(data: &Data) -> bool {
    has_one(How::Filled, data, None)
}

/// In which of these lanes a part lies that was never finite in the cell.
pub(super) fn lanes_with_never(data: &Data, active: &[bool]) -> Vec<bool> {
    let lanes = active.iter().enumerate();
    lanes
        .map(|(lane, &on)| on && has_one(How::Filled, data, Some(&[lane])))
        .collect()
}

/// Which of these events last beyond their tick: not one with a part that is not finite, and without a guard not one
/// with a part that a cell has never taken (STATE-47, FINITE-27).
pub(super) fn last(events: &Data, is_guarded: bool) -> Vec<bool> {
    let how = match is_guarded {
        true => How::Taken,
        false => How::Filled,
    };
    match has_one(how, events, None) {
        true => {
            let each = 0..events.len();
            each.map(|k| !has_one(how, events, Some(&[k]))).collect()
        }
        false => vec![true; events.len()],
    }
}

/// Whether a cell holds nothing in this lane, as before the first time: a single number, a vector or a colour that was
/// never finite (FINITE-12). A value on the GPU is not one ([`Walk::is_one_on_the_gpu`]).
pub(super) fn holds_nothing(data: &Data, lane: usize) -> bool {
    match data {
        Data::Float(row) => was_never(row[lane]),
        Data::Record(of) if of.names().of == Of::Vector => {
            of.fields().iter().any(|part| holds_nothing(part, lane))
        }
        _ => false,
    }
}

/// What a cell with a guard takes of these values, where it holds the others; none where it takes them as they are.
pub(super) fn taken<'c>(
    new: &Column,
    old: impl FnOnce() -> Option<&'c Column>,
) -> Result<Option<Data>, &'static str> {
    let old = LazyCell::new(old);
    let is_away = has_one_to_tell(&new.data, &new.active);
    if !(is_away && go_unasked(new, *old)) && is_finite(&new.data, &new.active) {
        return Ok(None);
    }
    let lanes = new.active.iter().enumerate();
    holds_no_open_message(&new.data, lanes.filter(|of| *of.1).map(|of| of.0))?;
    let there = |lane: usize| {
        let is_held = old.is_some_and(|old| old.active.get(lane) == Some(&true));
        is_held.then_some(lane)
    };
    let held = old.map(|old| &old.data);
    let parts = parted_in(How::Taken, (&new.data, &new.active), held, there);
    Ok(Some(parts))
}

/// The parts of these values in the lanes that compute, each beside the one in its lane of the others. The other lanes, which
/// nobody reads, get what one of these has: whether a raster that still lies there is finite nobody has to know.
fn parted_in(
    how: How,
    (data, active): (&Data, &[bool]),
    other: Option<&Data>,
    there: impl Fn(usize) -> Option<usize>,
) -> Data {
    let on = (0..active.len()).filter(|&lane| active[lane]);
    let pairs: Vec<_> = on.map(|lane| (lane, there(lane))).collect();
    let parts = parted(how, data, other, &Pairs::Of(&pairs));
    if pairs.len() == active.len() {
        return parts;
    }
    let mut next = 0;
    let from = active.iter().map(|&on| {
        let from = if on { next } else { 0 };
        next += usize::from(on);
        from
    });
    parts.pick(&from.collect::<Vec<_>>())
}

/// The same for these values, each beside the one that a cell holds in this place, if any.
pub(super) fn taken_beside(
    new: &Data,
    old: &Data,
    places: &[Option<usize>],
) -> Result<Data, &'static str> {
    holds_no_open_message(new, 0..new.len())?;
    let pairs: Vec<_> = places.iter().copied().enumerate().collect();
    Ok(parted(How::Taken, new, Some(old), &Pairs::Of(&pairs)))
}

/// What a cell with a guard that holds nothing takes of these values.
pub(super) fn as_the_first(new: Data) -> Result<Data, &'static str> {
    holds_no_open_message(&new, 0..new.len())?;
    Ok(first_of(new))
}

/// The same of values among which no message for an `OscOut` lies: those that lie in a raster, or in a cell already.
pub(super) fn first_of(new: Data) -> Data {
    match has_one(How::Taken, &new, None) {
        true => parted(How::Taken, &new, None, &Pairs::Alone(new.len())),
        false => new,
    }
}

/// The same for the texels of a raster.
fn as_the_first_raster(raster: Raster) -> Raster {
    match has_one(How::Taken, raster.texels(), None) {
        true => {
            let texels = first_of(raster.texels().clone());
            Raster::new(raster.size, Arc::new(texels))
        }
        false => raster,
    }
}

/// What a cell holds of a raster, with what its start value has at the same place for each part of a texel that was never
/// finite, else the neutral value (FINITE-13, FINITE-14); where it holds none, the start value as the guard has it.
pub(super) fn raster_in_place(held: Option<Raster>, start: Raster) -> Raster {
    if let Some(held) = &held
        && !has_one(How::Filled, held.texels(), None)
    {
        return held.clone();
    }
    let start = Data::Raster(vec![as_the_first_raster(start)]);
    let filled = match held {
        Some(held) => {
            let held = Data::Raster(vec![held]);
            parted(How::Filled, &held, Some(&start), &Pairs::AsTheyLie(1))
        }
        None => start,
    };
    match settled(filled) {
        Data::Raster(mut rasters) => rasters.remove(0),
        _ => unreachable!("it is of one type"),
    }
}

/// What a name shows in the tick in which its cell takes this: that, and the new value where a part was never finite
/// (FINITE-16, FINITE-17).
pub(super) fn shown(held: Data, new: &Column) -> Data {
    match has_never(&held, &new.active) {
        true => parted_in(How::Filled, (&held, &new.active), Some(&new.data), Some),
        false => held,
    }
}

/// These values as a start value beside a guard: the neutral value for each part that is not finite.
pub(super) fn as_a_start(start: &Data) -> Result<Data, &'static str> {
    holds_no_open_message(start, 0..start.len())?;
    Ok(match has_one(How::Begun, start, None) {
        true => parted(How::Begun, start, None, &Pairs::Alone(start.len())),
        false => start.clone(),
    })
}

/// The same for a value outside of the walk.
pub(crate) fn a_start_of(value: &Value, types: &[Defined]) -> Result<Value, &'static str> {
    Ok(as_a_start(&Data::of(value, 1, types))?.value(0))
}

/// The same as [`sent`] for what `show` sends to an input of an island, whose `:init` has this value, if it has one.
pub(crate) fn sent_by_show(
    new: &Value,
    last: Option<&Value>,
    start: Option<&Value>,
    types: &[Defined],
) -> Result<Option<Value>, &'static str> {
    let start = start.map(|start| Data::of(start, 1, types));
    sent(new, last, start.as_ref(), types)
}

/// What goes out where this is sent to an output that has sent the other value last, if it has sent one: the part of
/// that where one is not finite, else that of the `:init` at the output, else the neutral value (PORT-53, PORT-54). None
/// where that is nothing new and no part is finite.
pub(super) fn sent(
    new: &Value,
    last: Option<&Value>,
    start: Option<&Data>,
    types: &[Defined],
) -> Result<Option<Value>, &'static str> {
    let data = |value: &Value| Data::of(value, 1, types);
    let start = start.map(as_a_start).transpose()?;
    let last = last.map(data);
    let beside = |how: How, data: &Data, other: Option<&Data>| {
        let pairs = match other {
            Some(_) => Pairs::AsTheyLie(1),
            None => Pairs::Alone(1),
        };
        parted(how, data, other, &pairs)
    };
    let new_one = data(new);
    holds_no_open_message(&new_one, 0..1)?;
    let taken = beside(How::Taken, &new_one, last.as_ref());
    let goes = settled(beside(How::Filled, &taken, start.as_ref()));
    let is_nothing_new = match last.as_ref().or(start.as_ref()) {
        Some(known) => carried::same(&goes.value(0), &known.value(0)),
        // A single value on the GPU is a raster with one texel, and that there is one is new.
        None => !matches!(new, Value::Raster { .. }) && holds_nothing(&taken, 0),
    };
    Ok((!is_nothing_new || has_a_finite_part(new)).then(|| goes.value(0)))
}

/// What a cell holds, with the neutral value for each part that was never finite (FINITE-14).
pub(super) fn settled(held: Data) -> Data {
    match has_one(How::Settled, &held, None) {
        true => {
            let pairs = Pairs::Alone(held.len());
            parted(How::Settled, &held, None, &pairs)
        }
        false => held,
    }
}

/// After a swap.
impl Cells {
    /// Finds out in which of the cells a part lies that was never finite. Where the version before had no guard and this
    /// one has, nothing counts as taken that is not finite (SWAP-68); a state has the neutral value there (FINITE-28), and an
    /// event that waits for one is gone (FINITE-27).
    pub(super) fn go_on(&mut self, scoped: &Scoped, is_new: bool) -> Result<(), &'static str> {
        self.partly.clear();
        let partly = &mut self.partly;
        let mut looks_at = |at: Key, data: &mut Data| {
            if is_new && has_one(How::Taken, data, None) {
                *data = as_the_first(data.clone())?;
            }
            if lies_never(data) {
                partly.insert(at);
            }
            Ok(())
        };
        for (&at, column) in &mut self.values {
            // What is only compared stays as it is (STATE-43).
            match scoped.roles[at.1] {
                Role::Stateful {
                    of: Stateful::Changed,
                    ..
                } => {}
                Role::Stateful {
                    of: Stateful::Debounce,
                    ..
                } => {
                    let column = Arc::make_mut(column);
                    let Data::Record(of) = &column.data else {
                        continue;
                    };
                    let (names, mut fields) = (Arc::clone(of.names()), of.fields().to_vec());
                    if let Some(result) = fields.last_mut() {
                        looks_at(at, result)?;
                    }
                    column.data = Data::record(&names, fields, column.active.len());
                }
                _ => {
                    if has_one(How::Taken, &column.data, None) {
                        looks_at(at, &mut Arc::make_mut(column).data)?;
                    }
                }
            }
        }
        for (&at, held) in &mut self.readbacks {
            held.columns()
                .try_for_each(|column| looks_at(at, &mut column.data))?;
        }
        for (&at, held) in &mut self.fades {
            for fading in held {
                looks_at(at, &mut fading.value.data)?;
            }
        }
        for (&at, held) in &mut self.retained {
            looks_at(at, &mut held.values.data)?;
        }
        for held in self.automata.values_mut().filter(|_| is_new) {
            held.state.data = as_a_start(&held.state.data)?;
            for (state, _) in held.past.iter_mut().flatten() {
                *state = as_a_start(state)?;
            }
            for waiting in &mut held.waiting {
                waiting.retain(finite::is_finite);
            }
        }
        Ok(())
    }
}

impl Walk<'_, '_, '_> {
    /// Whether the name of this expression shows what a cell holds, as a `prev` looks back at it (FINITE-16).
    pub(super) fn shows_a_cell(&self, (_, node): Key) -> bool {
        self.is_guarded && self.scoped.shown_cell_of(node).is_some()
    }

    /// What the name of this expression shows in this tick, where a `prev` looks back at it: not what the expression
    /// gives, but what its cell holds after the tick (FINITE-16).
    pub(super) fn shows(
        &mut self,
        at @ (instance, node): Key,
        column: Arc<Column>,
    ) -> Result<Arc<Column>, &'static str> {
        let Some(name) = self.scoped.shown_cell_of(node).filter(|_| self.is_guarded) else {
            return Ok(column);
        };
        let held = || self.cells.values.get(&(instance, name)).map(|cell| &**cell);
        let Some(data) = taken(&column, held)? else {
            return Ok(column);
        };
        // It stands as long as the cell holds it.
        match are_of_rasters(&data) {
            true => self.settles.insert(at),
            false => self.strays.insert(at),
        };
        Ok(Arc::new(Column {
            data: shown(data, &column),
            active: column.active.clone(),
        }))
    }

    /// What was held, with what this value has at the same place for each part that was never finite, as a new cell takes
    /// it: it is the start value (FINITE-13, STATE-44).
    pub(super) fn filled_in(&self, held: &Data, value: &Column) -> Data {
        if !lies_never(held) {
            return held.clone();
        }
        let is_finite = !self.is_guarded || is_finite(&value.data, &value.active);
        let first = (!is_finite).then(|| first_of(value.data.clone()));
        let pairs = (0..held.len()).map(|lane| {
            let is_there = value.active.get(lane) == Some(&true);
            (lane, is_there.then_some(lane))
        });
        let pairs: Vec<_> = pairs.collect();
        let value = first.as_ref().unwrap_or(&value.data);
        parted(How::Filled, held, Some(value), &Pairs::Of(&pairs))
    }

    /// Whether what this gives is a single value on the GPU: that is a raster with one texel (RASTER-33). So what it holds
    /// that was never finite is a part of it (FINITE-13), and not the whole (FINITE-12).
    pub(super) fn is_one_on_the_gpu(&self, at @ (instance, node): Key) -> bool {
        let of = self.typed.gpu_values.get(&node);
        of.filter(|_| !self.is_on_the_gpu(at)).is_some_and(|of| {
            let of = self.stands_for(instance, of);
            matches!(of, Declared::Raster(Dimensions::Zero, _))
        })
    }

    /// The lanes of `active` in which the cell of this expression holds a value: none where that was never finite as a
    /// whole (FINITE-12).
    pub(super) fn holds_a_value(&self, at: Key, active: &[bool]) -> Vec<bool> {
        let mut held = self.cells.held(at, active);
        // What takes a value away leaves the mark that a part of it was never finite.
        let cell = self.cells.values.get(&at);
        let cell = cell.filter(|_| self.cells.partly.contains(&at) && !self.is_one_on_the_gpu(at));
        if let Some(cell) = cell {
            for (lane, held) in held.iter_mut().enumerate() {
                *held &= !(*held && holds_nothing(&cell.data, lane));
            }
        }
        held
    }

    /// Whether a part lies in what this cell holds that was never finite.
    pub(super) fn waits_for_parts(&self, place: Key, held: &Data) -> bool {
        self.cells.partly.contains(&place) && lies_never(held)
    }

    /// What the cell at this place gives where it has no start value: the neutral value for each part that was never finite
    /// (FINITE-14).
    pub(super) fn of_a_cell(&self, place: Key, held: &Arc<Column>) -> Arc<Column> {
        match self.waits_for_parts(place, &held.data) {
            true => Arc::new(Column {
                data: settled(held.data.clone()),
                active: held.active.clone(),
            }),
            false => Arc::clone(held),
        }
    }

    /// What this start value counts as: beside a guard the neutral value for each part that is not finite (FINITE-15).
    pub(super) fn as_the_guard_has_it(&self, start: &Column) -> Result<Column, &'static str> {
        Ok(
            match self.is_guarded && !is_finite(&start.data, &start.active) {
                true => Column {
                    data: as_a_start(&start.data)?,
                    active: start.active.clone(),
                },
                false => start.clone(),
            },
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::column::Extent;
    use crate::library::Vector;

    /// A raster of records with a field that has a number that is not finite, at its end, and one that has none.
    fn both() -> Raster {
        let row = |last: f32| Data::Float((0..999).map(|x| x as f32).chain([last]).collect());
        let names = Vector::VEC2.names();
        let texels = Data::record(&names, vec![row(f32::INFINITY), row(999.0)], 1000);
        Raster::new(Extent::of(&[1000, 1]), Arc::new(texels))
    }

    fn started(raster: &Raster) -> Vec<Raster> {
        // As many lanes as a block of a body has, all with the same raster.
        match as_a_start(&Data::Raster(vec![raster.clone(); 256])).expect("it is no message") {
            Data::Raster(of) => of.to_vec(),
            _ => unreachable!("a raster stays one"),
        }
    }

    /// FINITE-15: a body asks for each part of its texels for the start value of a cell. A raster and a field of one are
    /// made anew once for that, whichever copy of it is asked and however often.
    #[test]
    fn a_start_value_is_made_once() {
        let raster = both();
        let whole = started(&raster);
        let field = started(&raster.part(0));
        for (of, again) in [
            (&whole, raster.as_another()),
            (&field, raster.clone().part(0)),
        ] {
            let mut all = of
                .iter()
                .chain(&started(&again))
                .cloned()
                .collect::<Vec<_>>();
            let first = all.pop().expect("there are lanes");
            assert!(is_finite(first.texels(), &[true; 1000]));
            assert!(
                all.iter()
                    .all(|raster| Arc::ptr_eq(raster.holder(), first.holder()))
            );
        }
        assert!(!Arc::ptr_eq(whole[0].holder(), field[0].holder()));
        // The field without such a number stays what it is.
        let finite = started(&raster.part(1));
        assert!(Arc::ptr_eq(finite[0].holder(), raster.holder()));
    }

    /// Nobody looks at the texels of a raster again: what is known of them holds, here even where it is wrong.
    #[test]
    fn a_raster_is_looked_at_once() {
        for (k, is_so) in [(0, true), (1, false)] {
            let part = both().part(k);
            assert!(part.known().is_finite.get().is_none());
            assert_eq!(lies_in(How::Taken, &part), is_so);
            assert_eq!(part.known().is_finite.get(), Some(&!is_so));

            let part = both().part(k);
            part.known()
                .is_finite
                .set(is_so)
                .expect("nobody has looked");
            assert_eq!(lies_in(How::Taken, &part), !is_so);
            assert_eq!(lies_in(How::Begun, &part.clone()), !is_so);
        }
        let raster = both();
        raster
            .known()
            .has_never
            .set(true)
            .expect("nobody has looked");
        assert!(lies_in(How::Filled, &raster) && lies_in(How::Settled, &raster));
    }
}
