//! Columns: the engine computes in columns (ADR-0053 sentence 5). A column holds one value for each
//! lane: the top level has one, and what computes for many places at once has a lane for each
//! (`compute/instances.rs`).
//!
//! Every column carries a mask, `active`: which lanes compute. An `if` and a `for-each` turn lanes off, and a
//! lane that does not compute keeps what its cells hold (IF-02, PREV-03). In the column of a cell, it is the
//! lanes that hold a value.
//!
//! There is no mask for the numbers that are not finite: in a tick NaN and infinity are values like any other
//! (NUM-22). Only what a cell takes asks for them (FINITE-05; `compute/taken.rs`).
//!
//! There is no mask `valid`: no value among these parts can be missing. A hole comes with the box
//! `holes` and would bring it.

mod bytes;

use std::borrow::Cow;
use std::cell::RefCell;
use std::cmp::Ordering;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::hash;
use std::ops::Range;
use std::slice;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed};
use std::sync::{Arc, Mutex, OnceLock, PoisonError, Weak};

use crate::civil::Civil;
use crate::collection::PoolKind;
use crate::half::in_format;
use crate::identity::{Hash, Id, bits};
use crate::kernel::{Beyond, Channel, Computed, Kind, Slice, There};
use crate::lettering::Layout;
use crate::library::Vector;
pub(crate) use crate::mask::Mask;
use crate::port::Position;
use crate::row::{InRows, Row};
use crate::scope::{Declared, Defined, FIELDS_OF_A_CAMERA, Geometry, Parts};
use crate::score::{self, Score};
use crate::sound;
use crate::{Events, Texels, Value, Voice, carried};

/// What [`Data::any_within`] asks of values, of their lanes and of their type, as far as that is known.
type Holds<'f> = dyn Fn(&Data, &[usize], Option<&Declared>) -> bool + 'f;

/// The values of a column, one for each lane, all of one type. What is made of others keeps each
/// of its parts as a column of its own (ADR-0053 sentence 5), so that an operator over a field runs
/// over values in a row.
#[derive(Clone, Debug)]
pub(crate) enum Data {
    Int(Row<i32>),
    Float(Row<f32>),
    Bool(Row<bool>),
    /// Lanes share a text and do not each hold a copy.
    String(Vec<Arc<str>>),
    Keyword(Vec<Arc<str>>),
    Function(Vec<Function>),
    /// The one value of the type `Unit` (EFFECT-03).
    Unit(Vec<()>),
    /// Points of show time, in its units (TIME-02).
    ShowTime(Vec<i128>),
    /// Spans of show time, in its units (TIME-02).
    Duration(Vec<i64>),
    /// Points of the wall clock, days or times of day, as each is counted (TIME-21).
    Civil(Civil, Vec<i64>),
    Id(Vec<Id>),
    /// The events that a tick reads from a port, in their order (PORT-05).
    Events(Vec<Events>),
    /// Values of a record.
    Record(Arc<Record>),
    /// Values of an enum.
    Case(Arc<Cases>),
    List(Lists),
    Pool(Pools),
    Size(Vec<Extent>),
    TexelPlace(Vec<TexelPlace>),
    Raster(Vec<Raster>),
    /// Sound that is played as a whole (FILE-19).
    Audio(Vec<Arc<[Voice]>>),
    /// Texts that are set (LETTER-08).
    Layout(Vec<Arc<Layout>>),
    /// What a `Folder` takes (FILE-88): the name of a file and what is to stand in it.
    ToWrite(Vec<Arc<(String, Value)>>),
    /// Messages for the network (DEVICE-91): the address and the arguments.
    OscMessage(Vec<Arc<(String, Vec<Value>)>>),
    /// Scores (SCORE-01).
    Score(Vec<Arc<Score>>),
    /// Texels of a raster that lie on a device, or as they came from outside; only in a [`Raster`].
    Away(Arc<Away>),
}

/// How many elements of lists [`Data::same`] compares in one go, and how many steps one value is there, and a list
/// beside it.
const AT_ONCE: usize = 1 << 16;
const COMPARED: usize = 4;
const COMPARED_LIST: usize = 16;

const IN_A_RASTER: &str = "only a raster holds such texels";

/// The device went while it computed or while its texels were read. Nothing moves to the CPU in its place
/// (GPU-09).
pub(crate) const LOST: &str = "lost GPU";

/// Texels on the device that computed them (ADR-0119), or those of a picture that came from outside: a number or a `Bool`
/// each, or the number of a case. The CPU has them once it needs one of them.
#[derive(Debug)]
pub(crate) struct Away {
    there: Arc<dyn There>,
    /// The names of the enum, where they are the numbers of its cases.
    pub(crate) cases: Option<Arc<Names>>,
    here: OnceLock<Data>,
    /// How often the CPU has asked the device for some of them alone, in all ticks.
    asked: AtomicUsize,
    /// Whether it is known that every number is finite.
    are_finite: AtomicBool,
}

/// So often the CPU asks a device for some texels of a raster alone, as each time costs a pass and often it waits; then it
/// takes all, which stay.
const ASKED: usize = 8;

impl Away {
    pub(crate) fn new(there: Arc<dyn There>) -> Away {
        Away {
            there,
            cases: None,
            here: OnceLock::new(),
            asked: AtomicUsize::new(0),
            are_finite: AtomicBool::new(false),
        }
    }

    pub(crate) fn there(&self) -> &Arc<dyn There> {
        &self.there
    }

    /// Whether every number is finite. The CPU waits for the device, unless that is known.
    pub(crate) fn are_finite(&self) -> bool {
        if self.are_known_as_finite() {
            return true;
        }
        let are_finite = self.there.beyond() == Beyond::Nothing;
        if are_finite {
            self.are_finite.store(true, Relaxed);
        }
        are_finite
    }

    /// Whether that is known, or no other number is possible.
    pub(crate) fn are_known_as_finite(&self) -> bool {
        self.there.kind() != Kind::Float
            || self.are_finite.load(Relaxed)
            || self.there.are_known_as_finite()
    }

    /// The same as the numbers of the cases of this enum.
    pub(crate) fn of_an_enum(&self, names: &Arc<Names>) -> Away {
        Away {
            cases: Some(Arc::clone(names)),
            ..Away::new(Arc::clone(&self.there))
        }
    }

    /// Brings all of these to the CPU that do not lie there yet: at once, as the CPU waits for the device each time.
    fn bring(all: &[&Away]) -> Result<(), &'static str> {
        let mut met = HashSet::new();
        let are_missing =
            |of: &&&Away| of.here.get().is_none() && met.insert(std::ptr::from_ref(**of));
        let (channels, others): (Vec<&Away>, Vec<&Away>) = all
            .iter()
            .filter(are_missing)
            .partition(|of| of.there.as_any().is::<Channel>());
        for of in channels {
            let channel = of.there.as_any().downcast_ref::<Channel>();
            of.has_come(Data::Float(channel.expect("it is one").row()));
        }
        if let Some(first) = others.first() {
            let there: Vec<_> = others.iter().map(|of| &of.there).collect();
            let texels = first.there.read_all(&there).map_err(|_| LOST)?;
            for (of, texels) in others.iter().zip(texels) {
                of.has_come(Data::of_a_kernel(texels));
            }
        }
        Ok(())
    }

    /// They are gone with their device: zeros stand for them.
    fn is_none(&self) {
        let count = self.there.len();
        self.has_come(match self.there.kind() {
            Kind::Int => Data::Int(vec![0; count].into()),
            Kind::Float => Data::Float(Row::all(0.0, count)),
            Kind::Bool => Data::Bool(vec![false; count].into()),
        });
    }

    fn has_come(&self, texels: Data) {
        self.here.get_or_init(|| match &self.cases {
            Some(names) => Data::without_payload(names, texels.numbers_of_cases()),
            None => texels,
        });
    }
}

/// The names that the values of a record or an enum are shown with: its own, and those of its
/// fields or its cases.
#[derive(Debug, PartialEq)]
pub(crate) struct Names {
    pub(crate) name: String,
    pub(crate) parts: Vec<String>,
    pub(crate) of: Of,
}

/// What it is whose values are held as those of a record.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Of {
    /// A record, or an enum, by its name.
    Named,
    /// A vector, a colour or a sample for two loudspeakers, with its components as fields (LIB-32, LIB-42, STEREO-56).
    Vector,
    /// A pair, with its parts as fields (DATA-03).
    Pair,
    /// A map, with the list of its entries as the only field, each of them a pair (DATA-13).
    Map,
    /// A curve or a mesh, with the list of its vertices as the only field.
    Geometry(Geometry),
    /// What `draw` gives with more than one raster, each a field (DRAW-38).
    Rasters,
}

impl Names {
    pub(crate) fn of_a_camera() -> Arc<Names> {
        Arc::new(Names {
            name: String::from("Camera"),
            parts: FIELDS_OF_A_CAMERA.map(String::from).to_vec(),
            of: Of::Named,
        })
    }

    /// What a `playhead` holds, and what a snapshot of it says.
    pub(crate) fn of_a_head() -> Arc<Names> {
        Arc::new(Names {
            name: String::from("Head"),
            parts: ["at", "leaves", "runs", "leave"].map(String::from).to_vec(),
            of: Of::Named,
        })
    }

    pub(crate) fn of_a_pair() -> Arc<Names> {
        Arc::new(Names {
            name: String::from("Pair"),
            parts: FIELDS_OF_A_PAIR.map(String::from).to_vec(),
            of: Of::Pair,
        })
    }
}

/// The names of the parts of a pair (DATA-03).
pub(crate) const FIELDS_OF_A_PAIR: [&str; 2] = ["first", "second"];

/// The values of a record, for each field those of all lanes in a row.
#[derive(Debug)]
pub(crate) struct Record {
    names: Arc<Names>,
    fields: Vec<Data>,
    lanes: usize,
    size: usize,
    depth: usize,
    has_rasters: bool,
}

/// The values of an enum: for each lane the number of its case, and for each case that a lane has,
/// by its number, its payload, for each part the values of all lanes in a row. A lane of another
/// case has a value of no meaning there.
#[derive(Debug)]
pub(crate) struct Cases {
    names: Arc<Names>,
    case: Vec<usize>,
    payloads: Vec<(usize, Vec<Data>)>,
    size: usize,
    depth: usize,
    has_rasters: bool,
}

impl Record {
    pub(crate) fn names(&self) -> &Arc<Names> {
        &self.names
    }

    pub(crate) fn fields(&self) -> &[Data] {
        &self.fields
    }

    fn number(&self, name: &str) -> usize {
        let number = self.names.parts.iter().position(|part| part == name);
        number.expect("the checker passes only fields of the record")
    }

    fn value(&self, lane: usize) -> Value {
        named_as(&self.names, values_of(&self.fields, lane))
    }
}

impl Cases {
    pub(crate) fn names(&self) -> &Arc<Names> {
        &self.names
    }

    /// The number of the case in each lane.
    pub(crate) fn numbers(&self) -> &[usize] {
        &self.case
    }

    /// For each case that a lane has, by its number, its payload.
    pub(crate) fn payloads(&self) -> &[(usize, Vec<Data>)] {
        &self.payloads
    }

    fn value(&self, lane: usize) -> Value {
        let case = self.case[lane];
        let payload = self.payload(case).expect("a lane has the case");
        Value::Case {
            name: self.names.parts[case].clone(),
            payload: values_of(payload, lane),
        }
    }

    fn payload(&self, case: usize) -> Option<&Vec<Data>> {
        let mut payloads = self.payloads.iter();
        payloads
            .find(|(number, _)| *number == case)
            .map(|(_, payload)| payload)
    }
}

/// The lists of a column (COLL-05): the elements of all of them in one, and for each lane where its
/// own begin there and how many they are. Several columns can share the elements.
#[derive(Clone, Debug)]
pub(crate) struct Lists {
    pub(crate) spans: Vec<(usize, usize)>,
    /// Where there is no element, its kind of data says nothing.
    pub(crate) of: Arc<Data>,
}

/// The pools of a column (COLL-14): what is in their places, and for each lane where its own places
/// begin in `places` and how many they are.
#[derive(Clone, Debug)]
pub(crate) struct Pools {
    /// The values of the filled places, in the order of the places.
    pub(crate) values: Lists,
    pub(crate) spans: Vec<(usize, usize)>,
    pub(crate) places: Arc<Vec<Place>>,
    pub(crate) kinds: Vec<PoolKind>,
    pub(crate) pasts: Vec<Past>,
}

/// What makes two values the same ([`Data::same`]), and what counts of two pools beside what INCR-41 names.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Counts {
    /// Every bit: the two zeros of a `Float` are two values.
    Bits,
    /// The same as for the bits, and in which order the places were filled each time.
    BitsAndPast,
    /// What an equality compares: the two zeros are one.
    Value,
}

/// A place of a pool.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Place {
    pub(crate) filled: bool,
    /// How often it was filled: its generation (COLL-24).
    pub(crate) generation: u32,
    /// When it was filled last, among the places of its pool (COLL-26).
    pub(crate) since: u64,
    /// A swap has brought it, and the next `prev` that reads the pool puts there what its start value has
    /// there (SWAP-32). Until then it is not filled.
    pub(crate) awaits: bool,
}

/// What has come into a pool, those with it that are gone since.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Past {
    /// How many elements.
    come: u64,
    /// Into which places, in their order: a number that two others do not have in common.
    order: u64,
    /// How often the places behind its last one were filled, which a swap has taken away, up to the last that was filled
    /// at all: with these numbers they come back, and no element of them does (COLL-24, SWAP-31).
    lost: Option<Arc<Vec<u32>>>,
}

impl Past {
    /// An element comes into this place, which has this number.
    pub(crate) fn fill(&mut self, place: &mut Place, number: usize) {
        *place = Place {
            filled: true,
            generation: place.generation + 1,
            since: self.come,
            awaits: false,
        };
        self.come += 1;
        let order = (self.order ^ (number as u64 + 1)).wrapping_mul(0x9e37_79b9_7f4a_7c15);
        self.order = order ^ order >> 32;
    }

    /// Of a pool with these places so many stay, or so many are there now: how often each of those that come was filled.
    pub(crate) fn resize(&mut self, places: &[Place], length: usize) -> Vec<u32> {
        let lost = self.lost.take();
        let lost = lost.iter().flat_map(|lost| lost.iter().copied());
        let gone = places.iter().skip(length).map(|place| place.generation);
        let mut lost: Vec<u32> = gone.chain(lost).collect();
        let more = length.saturating_sub(places.len());
        let mut come: Vec<u32> = lost.drain(..more.min(lost.len())).collect();
        come.resize(more, 0);
        lost.truncate(lost.iter().rposition(|&n| n > 0).map_or(0, |last| last + 1));
        self.lost = (!lost.is_empty()).then(|| Arc::new(lost));
        come
    }
}

impl Pools {
    /// The places of the pool in one lane.
    pub(crate) fn places(&self, lane: usize) -> &[Place] {
        let (begin, length) = self.spans[lane];
        &self.places[begin..begin + length]
    }

    /// Whether a place of the pool in this lane waits for what the start value has there.
    pub(crate) fn awaits(&self, lane: usize) -> bool {
        self.places(lane).iter().any(|place| place.awaits)
    }

    /// Of each place in the lane how often it was filled, and how many filled ones were filled before it; none in an
    /// empty one.
    fn order(&self, lane: usize) -> Vec<(u32, Option<usize>)> {
        let places = self.places(lane);
        let mut filled: Vec<u64> = places
            .iter()
            .filter(|place| place.filled)
            .map(|place| place.since)
            .collect();
        filled.sort_unstable();
        let rank = |place: &Place| {
            let before = filled.partition_point(|&since| since < place.since);
            place.filled.then_some(before)
        };
        let places = places.iter().map(|place| (place.generation, rank(place)));
        places.collect()
    }

    /// Some lanes of some pools, one after the other.
    fn joined(pieces: &[(&Pools, usize, usize)]) -> Pools {
        let lanes = pieces.iter().flat_map(|&(pools, begin, length)| {
            let spans = pools.spans[begin..begin + length].iter();
            spans.map(|&span| (&pools.places, span))
        });
        let (spans, rows) = laid_out(lanes, Vec::len);
        let places = match rows[..] {
            [(places, _)] => Arc::clone(places),
            _ => {
                let parts = rows
                    .iter()
                    .map(|&(places, (begin, length))| &places[begin..begin + length]);
                Arc::new(parts.flatten().copied().collect())
            }
        };
        let kinds = pieces
            .iter()
            .map(|&(pools, begin, length)| &pools.kinds[begin..begin + length]);
        let pasts = pieces
            .iter()
            .map(|&(pools, begin, length)| &pools.pasts[begin..begin + length]);
        let values = pieces
            .iter()
            .map(|&(pools, begin, length)| (&pools.values, begin, length));
        Pools {
            values: Lists::joined(&values.collect::<Vec<_>>()),
            spans,
            places,
            kinds: kinds.flatten().copied().collect(),
            pasts: pasts.flatten().cloned().collect(),
        }
    }

    /// The number of each filled place of the pool in one lane.
    pub(crate) fn filled(&self, lane: usize) -> impl Iterator<Item = usize> {
        let places = self.places(lane).iter().enumerate();
        places.filter(|(_, place)| place.filled).map(|(k, _)| k)
    }
}

/// Some values in a row of some data: where they begin, and how many they are.
pub(crate) type Piece<'d> = (&'d Data, usize, usize);

impl Lists {
    /// Lists of these lengths, whose elements lie one after the other in `of`.
    pub(crate) fn of_lengths(lengths: impl IntoIterator<Item = usize>, of: Data) -> Lists {
        Lists {
            spans: one_after_the_other(lengths),
            of: Arc::new(of),
        }
    }

    /// The same without the elements that are off here.
    pub(crate) fn only(&self, stay: &[bool]) -> Lists {
        let mut left = Vec::new();
        let spans = self.spans.iter().map(|&(begin, length)| {
            let first = left.len();
            left.extend((begin..begin + length).filter(|&k| stay[k]));
            (first, left.len() - first)
        });
        Lists {
            spans: spans.collect(),
            of: Arc::new(self.of.pick(&left)),
        }
    }

    /// The same as events that stand at these places among the messages: in each lane the values of its list.
    pub(crate) fn as_events(&self, at: Vec<Vec<Position>>) -> Data {
        let of_a_lane = |(&(begin, length), mut at): (&(usize, usize), Vec<Position>)| {
            at.truncate(length);
            let values = (begin..begin + length).map(|k| self.of.value(k)).collect();
            Events { values, at }
        };
        Data::Events(self.spans.iter().zip(at).map(of_a_lane).collect())
    }

    /// The lists in the lanes these entries name, one after the other.
    fn pick(&self, lanes: &[usize]) -> Lists {
        Lists {
            spans: lanes.iter().map(|&lane| self.spans[lane]).collect(),
            of: Arc::clone(&self.of),
        }
    }

    /// Some lanes of some lists, one after the other.
    fn joined(pieces: &[(&Lists, usize, usize)]) -> Lists {
        let lanes = pieces.iter().flat_map(|&(lists, begin, length)| {
            let spans = lists.spans[begin..begin + length].iter();
            spans.map(|&span| (&lists.of, span))
        });
        let (spans, rows) = laid_out(lanes, Data::len);
        let of = match rows[..] {
            [(of, _)] => Arc::clone(of),
            _ => {
                let pieces: Vec<Piece<'_>> = rows
                    .iter()
                    .map(|&(of, (begin, length))| (&**of, begin, length))
                    .collect();
                Arc::new(Data::joined(&pieces))
            }
        };
        Lists { spans, of }
    }

    /// The elements of the list in one lane.
    pub(crate) fn piece(&self, lane: usize) -> Piece<'_> {
        let (begin, length) = self.spans[lane];
        (&self.of, begin, length)
    }

    /// Which elements stand in the lists of these lanes. Many lists can have the same ones, so of each only
    /// its ends are looked at.
    fn elements_of(&self, lanes: &[bool]) -> Vec<bool> {
        let mut ends = vec![(0, 0); self.of.len() + 1];
        let spans = self.spans.iter().zip(lanes).filter(|&(_, &here)| here);
        for (&(begin, length), _) in spans.filter(|((_, length), _)| *length > 0) {
            ends[begin].0 += 1;
            ends[begin + length].1 += 1;
        }
        let mut open = 0;
        let elements = ends[..self.of.len()].iter().map(|(begin, end)| {
            open = open + begin - end;
            open > 0
        });
        elements.collect()
    }

    /// How many elements the list in this lane has.
    pub(crate) fn length(&self, lane: usize) -> usize {
        self.spans[lane].1
    }
}

/// A part of a row: where it begins, and how many entries it has.
type Span = (usize, usize);

/// Parts of these lengths, which lie one after the other.
pub(crate) fn one_after_the_other(lengths: impl IntoIterator<Item = usize>) -> Vec<Span> {
    let mut begin = 0;
    let span = |length| {
        let span = (begin, length);
        begin += length;
        span
    };
    lengths.into_iter().map(span).collect()
}

/// The entries of a row that lie in these parts of it, each once and in their order.
pub(crate) fn covered(spans: impl Iterator<Item = Span>) -> Vec<usize> {
    let mut spans: Vec<Span> = spans.collect();
    spans.sort_unstable();
    let (mut out, mut end) = (Vec::new(), 0);
    for (begin, length) in spans {
        out.extend(begin.max(end)..begin + length);
        end = end.max(begin + length);
    }
    out
}

/// Lays the rows in which these lanes lie one after the other: where each lane lies then, and the
/// parts of the rows to put there. Rows are copied whole, each once, where that is less than a copy
/// for each lane; a single one needs no copy.
fn laid_out<'r, T>(
    lanes: impl Iterator<Item = (&'r Arc<T>, Span)> + Clone,
    length: impl Fn(&T) -> usize,
) -> (Vec<Span>, Vec<(&'r Arc<T>, Span)>) {
    // Mostly there is a single one, such as for a part of a list of lists.
    let one = lanes.clone().next().map(|(row, _)| row);
    let one = one.filter(|one| lanes.clone().all(|(row, _)| Arc::ptr_eq(row, one)));
    if let Some(row) = one {
        let there = lanes.map(|(_, span)| span);
        return (there.collect(), vec![(row, (0, length(row)))]);
    }
    // Where each row begins once they lie one after the other.
    let mut begins: HashMap<*const T, usize> = HashMap::new();
    let (mut rows, mut whole) = (Vec::new(), 0usize);
    for (row, _) in lanes.clone() {
        begins.entry(Arc::as_ptr(row)).or_insert_with(|| {
            let begin = whole;
            rows.push((row, (0, length(row))));
            whole += length(row);
            begin
        });
    }
    let needed = lanes
        .clone()
        .fold(0, |all: usize, (_, (_, length))| all.saturating_add(length));
    if whole <= needed {
        let there = lanes.map(|(row, (begin, length))| (begins[&Arc::as_ptr(row)] + begin, length));
        return (there.collect(), rows);
    }
    let lengths = lanes.clone().map(|(_, (_, length))| length);
    (one_after_the_other(lengths), lanes.collect())
}

impl Data {
    /// How many lanes it has.
    pub(crate) fn len(&self) -> usize {
        match self {
            Data::Int(v) => v.len(),
            Data::Float(v) => v.len(),
            Data::Bool(v) => v.len(),
            Data::String(v) => v.len(),
            Data::Keyword(v) => v.len(),
            Data::Function(v) => v.len(),
            Data::Unit(v) => v.len(),
            Data::ShowTime(v) => v.len(),
            Data::Duration(v) | Data::Civil(_, v) => v.len(),
            Data::Id(v) => v.len(),
            Data::Events(v) => v.len(),
            Data::Record(v) => v.lanes,
            Data::Case(v) => v.case.len(),
            Data::List(v) => v.spans.len(),
            Data::Pool(v) => v.spans.len(),
            Data::Size(v) => v.len(),
            Data::TexelPlace(v) => v.len(),
            Data::Raster(v) => v.len(),
            Data::Audio(v) => v.len(),
            Data::Layout(v) => v.len(),
            Data::ToWrite(v) => v.len(),
            Data::OscMessage(v) => v.len(),
            Data::Score(v) => v.len(),
            Data::Away(v) => v.there.len(),
        }
    }

    /// How many entries the rows have in which the elements of its collections and the places of
    /// its pools lie: all of them, or those of the rows that nothing else holds.
    pub(crate) fn entries(&self, all: bool) -> usize {
        let of = |lists: &Lists| match all || Arc::strong_count(&lists.of) == 1 {
            true => {
                let entries = lists.of.len().saturating_mul(lists.of.size());
                entries.saturating_add(lists.of.entries(all))
            }
            false => 0,
        };
        let each = |parts: &[Data]| {
            let entries = parts.iter().map(|part| part.entries(all));
            entries.fold(0, usize::saturating_add)
        };
        match self {
            Data::List(v) => of(v),
            Data::Pool(v) => {
                let places = match all || Arc::strong_count(&v.places) == 1 {
                    true => v.places.len(),
                    false => 0,
                };
                of(&v.values).saturating_add(places)
            }
            Data::Record(v) if all || Arc::strong_count(v) == 1 => each(&v.fields),
            Data::Case(v) if all || Arc::strong_count(v) == 1 => {
                let payloads = v.payloads.iter().map(|(_, payload)| each(payload));
                payloads.fold(0, usize::saturating_add)
            }
            Data::Score(v) => {
                let entries = v
                    .iter()
                    .map(|score| match all || Arc::strong_count(score) == 1 {
                        true => score.entries(all),
                        false => 0,
                    });
                entries.fold(0, usize::saturating_add)
            }
            _ => 0,
        }
    }

    /// Whether this holds of the values in these lanes or of some that lie in them. It gets them with their
    /// lanes and their type, as far as this type of all says it.
    pub(crate) fn any_within(
        &self,
        lanes: &[usize],
        of: Option<&Declared>,
        types: &[Defined],
        holds: &Holds<'_>,
    ) -> bool {
        if lanes.is_empty() {
            return false;
        }
        if holds(self, lanes, of) {
            return true;
        }
        let in_lists = |lists: &Lists| {
            let of = match of {
                Some(Declared::List(of)) => Some(&**of),
                _ => None,
            };
            let spans = lanes.iter().map(|&lane| lists.spans[lane]);
            lists.of.any_within(&covered(spans), of, types, holds)
        };
        let parts = match of {
            Some(&Declared::Named(number)) => Some(&types[number].parts),
            _ => None,
        };
        // Of a map the list of its entries.
        let entries = match of {
            Some(Declared::Map(of)) => {
                Some(Declared::List(Arc::new(Declared::Pair(Arc::clone(of)))))
            }
            _ => None,
        };
        let of_clips = match of {
            Some(Declared::Score(of)) => Some(Declared::clip(Declared::clone(of))),
            _ => None,
        };
        let in_parts = |parts: &[Data], lanes: &[usize], of: Option<&[Declared]>| {
            let mut parts = parts.iter().enumerate();
            parts.any(|(k, part)| part.any_within(lanes, of.and_then(|of| of.get(k)), types, holds))
        };
        match self {
            Data::List(v) => in_lists(v),
            Data::Pool(v) => in_lists(&v.values),
            Data::Record(v) => {
                let of = match (of, parts) {
                    (Some(Declared::Pair(of)), _) => Some(&of[..]),
                    (Some(Declared::Clip(of)), _) => Some(&of[..]),
                    (_, Some(Parts::Record(of))) => Some(&of[..]),
                    _ => entries.as_ref().map(slice::from_ref),
                };
                in_parts(&v.fields, lanes, of)
            }
            Data::Case(v) => v.payloads.iter().any(|(case, payload)| {
                let of = match parts {
                    Some(Parts::Enum(cases)) => cases.get(*case).map(Vec::as_slice),
                    _ => of.and_then(|of| of.held_in(*case)),
                };
                let with = lanes.iter().copied().filter(|&lane| v.case[lane] == *case);
                in_parts(payload, &with.collect::<Vec<_>>(), of)
            }),
            Data::Score(v) => lanes.iter().any(|&lane| {
                v[lane].pieces().any(|clips| {
                    let all: Vec<usize> = (0..clips.len()).collect();
                    clips.any_within(&all, of_clips.as_ref(), types, holds)
                })
            }),
            _ => false,
        }
    }

    /// Whether both are records in one place of the memory.
    pub(crate) fn is_one_with(&self, other: &Data) -> bool {
        matches!((self, other), (Data::Record(a), Data::Record(b)) if Arc::ptr_eq(a, b))
    }

    /// The values of these lanes, which lie one after another.
    pub(crate) fn part_of(&self, lanes: Range<usize>) -> Cow<'_, Data> {
        match lanes == (0..self.len()) {
            true => Cow::Borrowed(self),
            false => Cow::Owned(Data::joined(&[(self, lanes.start, lanes.len())])),
        }
    }

    /// Whether a raster can lie in these values, by their kinds alone.
    pub(crate) fn has_rasters(&self) -> bool {
        match self {
            Data::Raster(_) => true,
            Data::Record(of) => of.has_rasters,
            Data::Case(of) => of.has_rasters,
            Data::List(of) => of.of.has_rasters(),
            Data::Pool(of) => of.values.of.has_rasters(),
            Data::Score(of) => of.iter().any(|score| score.pieces().any(Data::has_rasters)),
            _ => false,
        }
    }

    /// The rasters that lie in it in this lane.
    pub(crate) fn rasters(&self, lane: usize) -> Vec<Raster> {
        let out = RefCell::new(Vec::new());
        let notes = |data: &Data, lanes: &[usize], _: Option<&_>| {
            if let Data::Raster(rasters) = data {
                let rasters = lanes.iter().map(|&lane| rasters[lane].clone());
                out.borrow_mut().extend(rasters);
            }
            false
        };
        if self.has_rasters() {
            self.any_within(&[lane], None, &[], &notes);
        }
        out.into_inner()
    }

    /// The same with another one in place of each raster in it for which there is one; none where there is none at all.
    pub(crate) fn with_rasters(&self, other: &dyn Fn(&Raster) -> Option<Raster>) -> Option<Data> {
        fn with<T: Clone>(all: &[T], other: impl Fn(&T) -> Option<T>) -> Option<Vec<T>> {
            let others: Vec<Option<T>> = all.iter().map(other).collect();
            let is_any = others.iter().any(Option::is_some);
            let all = all.iter().zip(others);
            is_any.then(|| {
                all.map(|(one, other)| other.unwrap_or_else(|| one.clone()))
                    .collect()
            })
        }
        let parts = |parts: &[Data]| with(parts, |part| part.with_rasters(other));
        let lists = |lists: &Lists| {
            Some(Lists {
                spans: lists.spans.clone(),
                of: Arc::new(lists.of.with_rasters(other)?),
            })
        };
        Some(match self {
            Data::Raster(rasters) => Data::Raster(with(rasters, other)?),
            Data::Record(of) => Data::record(&of.names, parts(&of.fields)?, of.lanes),
            Data::Case(of) => {
                let payloads = with(&of.payloads, |(case, payload)| {
                    parts(payload).map(|payload| (*case, payload))
                });
                Data::of_cases(&of.names, of.case.clone(), payloads?)
            }
            Data::List(of) => Data::List(lists(of)?),
            Data::Pool(of) => Data::Pool(Pools {
                values: lists(&of.values)?,
                ..of.clone()
            }),
            Data::Score(of) => Data::Score(with(of, |score| {
                score.each(|clips| clips.with_rasters(other)).map(Arc::new)
            })?),
            _ => return None,
        })
    }

    /// The same once a cell holds it from this tick on: none of its rasters is one that is computed later, though it may
    /// have the same texels.
    pub(crate) fn laid(&self, tick: u64) -> Option<Data> {
        let laid = |raster: &Raster| {
            raster.laid.is_none().then(|| Raster {
                laid: Some(tick),
                ..raster.clone()
            })
        };
        self.has_rasters().then(|| self.with_rasters(&laid))?
    }

    /// The same as other rasters.
    pub(crate) fn as_others(&self) -> Option<Data> {
        self.has_rasters()
            .then(|| self.with_rasters(&|raster| Some(raster.as_another())))?
    }

    /// The lanes these entries name, one after the other.
    pub(crate) fn pick(&self, lanes: &[usize]) -> Data {
        fn pick<T: Clone, V: FromIterator<T>>(values: &[T], lanes: &[usize]) -> V {
            lanes.iter().map(|&lane| values[lane].clone()).collect()
        }
        match self {
            Data::Int(v) => Data::Int(pick(v, lanes)),
            Data::Float(v) => Data::Float(pick(v, lanes)),
            Data::Bool(v) => Data::Bool(pick(v, lanes)),
            Data::String(v) => Data::String(pick(v, lanes)),
            Data::Keyword(v) => Data::Keyword(pick(v, lanes)),
            Data::Function(v) => Data::Function(pick(v, lanes)),
            Data::Unit(v) => Data::Unit(pick(v, lanes)),
            Data::ShowTime(v) => Data::ShowTime(pick(v, lanes)),
            Data::Duration(v) => Data::Duration(pick(v, lanes)),
            Data::Civil(of, v) => Data::Civil(*of, pick(v, lanes)),
            Data::Id(v) => Data::Id(pick(v, lanes)),
            Data::Events(v) => Data::Events(pick(v, lanes)),
            Data::Record(v) => {
                let fields = v.fields.iter().map(|part| part.pick(lanes));
                Data::record(&v.names, fields.collect(), lanes.len())
            }
            Data::Case(v) => {
                let payloads = v.payloads.iter().map(|(case, payload)| {
                    let payload = payload.iter().map(|part| part.pick(lanes));
                    (*case, payload.collect())
                });
                Data::of_cases(&v.names, pick(&v.case, lanes), payloads.collect())
            }
            Data::List(v) => Data::List(v.pick(lanes)),
            Data::Pool(v) => Data::Pool(Pools {
                values: v.values.pick(lanes),
                spans: pick(&v.spans, lanes),
                places: Arc::clone(&v.places),
                kinds: pick(&v.kinds, lanes),
                pasts: pick(&v.pasts, lanes),
            }),
            Data::Size(v) => Data::Size(pick(v, lanes)),
            Data::TexelPlace(v) => Data::TexelPlace(pick(v, lanes)),
            Data::Raster(v) => Data::Raster(pick(v, lanes)),
            Data::Audio(v) => Data::Audio(pick(v, lanes)),
            Data::Layout(v) => Data::Layout(pick(v, lanes)),
            Data::ToWrite(v) => Data::ToWrite(pick(v, lanes)),
            Data::OscMessage(v) => Data::OscMessage(pick(v, lanes)),
            Data::Score(v) => Data::Score(pick(v, lanes)),
            Data::Away(_) => self.here().pick(lanes),
        }
    }

    /// So many lanes, the new ones with a value of no meaning.
    fn grow(&mut self, lanes: usize) {
        fn grow<T: Clone>(values: &mut Vec<T>, lanes: usize) {
            if let Some(first) = values.first().cloned() {
                values.resize(lanes, first);
            }
        }
        fn longer<T: InRows>(values: &mut Row<T>, lanes: usize) {
            if let Some(&first) = values.first() {
                values.resize(lanes, first);
            }
        }
        match self {
            Data::Int(v) => longer(v, lanes),
            Data::Float(v) => longer(v, lanes),
            Data::Bool(v) => longer(v, lanes),
            Data::String(v) => grow(v, lanes),
            Data::Keyword(v) => grow(v, lanes),
            Data::Function(v) => grow(v, lanes),
            Data::Unit(v) => grow(v, lanes),
            Data::ShowTime(v) => grow(v, lanes),
            Data::Duration(v) | Data::Civil(_, v) => grow(v, lanes),
            Data::Id(v) => grow(v, lanes),
            Data::Events(v) => grow(v, lanes),
            Data::Record(_) | Data::Case(_) => {
                let now = self.len();
                if (1..lanes).contains(&now) {
                    let of = (0..lanes).map(|lane| if lane < now { lane } else { 0 });
                    *self = self.pick(&of.collect::<Vec<_>>());
                }
            }
            Data::List(v) => grow(&mut v.spans, lanes),
            Data::Pool(v) => {
                grow(&mut v.values.spans, lanes);
                grow(&mut v.spans, lanes);
                grow(&mut v.kinds, lanes);
                grow(&mut v.pasts, lanes);
            }
            Data::Size(v) => grow(v, lanes),
            Data::TexelPlace(v) => grow(v, lanes),
            Data::Raster(v) => grow(v, lanes),
            Data::Audio(v) => grow(v, lanes),
            Data::Layout(v) => grow(v, lanes),
            Data::ToWrite(v) => grow(v, lanes),
            Data::OscMessage(v) => grow(v, lanes),
            Data::Score(v) => grow(v, lanes),
            Data::Away(_) => unreachable!("{IN_A_RASTER}"),
        }
    }

    /// These pieces one after the other, all of one type where they have values. A list in a list
    /// is another level, of which the checker allows few (`LARGE_TYPES`).
    pub(crate) fn joined(pieces: &[Piece<'_>]) -> Data {
        let mut whole = pieces.iter().filter(|&&(_, _, length)| length > 0);
        macro_rules! of {
            ($variant:ident) => {{
                let mut all = Vec::new();
                for &(data, begin, length) in pieces.iter().filter(|&&(_, _, n)| n > 0) {
                    let Data::$variant(values) = data else {
                        unreachable!("the checker gives the elements one type")
                    };
                    all.extend_from_slice(&values[begin..begin + length]);
                }
                Data::$variant(all)
            }};
        }
        macro_rules! row_of {
            ($variant:ident) => {{
                let parts = pieces.iter().filter(|&&(_, _, n)| n > 0);
                let parts = parts.map(|&(data, begin, length)| match data {
                    Data::$variant(values) => &values[begin..begin + length],
                    _ => unreachable!("the checker gives the elements one type"),
                });
                Data::$variant(Row::joined(&parts.collect::<Vec<_>>()))
            }};
        }
        match whole.next().map(|&(data, _, _)| data) {
            None => Data::Int(Row::default()),
            Some(Data::Int(_)) => row_of!(Int),
            Some(Data::Float(_)) => row_of!(Float),
            Some(Data::Bool(_)) => row_of!(Bool),
            Some(Data::String(_)) => of!(String),
            Some(Data::Keyword(_)) => of!(Keyword),
            Some(Data::Function(_)) => of!(Function),
            Some(Data::Unit(_)) => of!(Unit),
            Some(Data::ShowTime(_)) => of!(ShowTime),
            Some(Data::Duration(_)) => of!(Duration),
            Some(Data::Id(_)) => of!(Id),
            Some(Data::Events(_)) => of!(Events),
            Some(Data::Size(_)) => of!(Size),
            Some(Data::TexelPlace(_)) => of!(TexelPlace),
            Some(Data::Raster(_)) => of!(Raster),
            Some(Data::Audio(_)) => of!(Audio),
            Some(Data::Layout(_)) => of!(Layout),
            Some(Data::ToWrite(_)) => of!(ToWrite),
            Some(Data::OscMessage(_)) => of!(OscMessage),
            Some(Data::Score(_)) => of!(Score),
            Some(Data::Away(_)) => unreachable!("{IN_A_RASTER}"),
            Some(Data::Civil(kind, _)) => {
                let mut all = Vec::new();
                for &(data, begin, length) in pieces.iter().filter(|&&(_, _, n)| n > 0) {
                    let Data::Civil(_, values) = data else {
                        unreachable!("the checker gives the elements one type")
                    };
                    all.extend_from_slice(&values[begin..begin + length]);
                }
                Data::Civil(*kind, all)
            }
            Some(Data::Record(first)) => Data::joined_records(&first.names, pieces),
            Some(Data::Case(first)) => Data::joined_cases(&first.names, pieces),
            Some(Data::List(_)) => {
                let mut lists = Vec::new();
                for &(data, begin, length) in pieces.iter().filter(|&&(_, _, n)| n > 0) {
                    let Data::List(of) = data else {
                        unreachable!("the checker gives the elements one type")
                    };
                    lists.push((of, begin, length));
                }
                Data::List(Lists::joined(&lists))
            }
            Some(Data::Pool(_)) => {
                let mut pools = Vec::new();
                for &(data, begin, length) in pieces.iter().filter(|&&(_, _, n)| n > 0) {
                    let Data::Pool(of) = data else {
                        unreachable!("the checker gives the elements one type")
                    };
                    pools.push((of, begin, length));
                }
                Data::Pool(Pools::joined(&pools))
            }
        }
    }

    /// Pieces of the values of one record, field by field.
    fn joined_records(names: &Arc<Names>, pieces: &[Piece<'_>]) -> Data {
        let mut records = Vec::new();
        for &(data, begin, length) in pieces.iter().filter(|&&(_, _, n)| n > 0) {
            let Data::Record(of) = data else {
                unreachable!("the checker gives the elements one type")
            };
            records.push((of, begin, length));
        }
        let field = |number: usize| {
            let parts = records.iter();
            let parts = parts.map(|&(of, begin, length)| (&of.fields[number], begin, length));
            Data::joined(&parts.collect::<Vec<_>>())
        };
        let lanes = records.iter().map(|&(_, _, length)| length).sum();
        Data::record(names, (0..names.parts.len()).map(field).collect(), lanes)
    }

    /// Pieces of the values of one enum: the cases, and for each case that one of them has its
    /// payload, part by part.
    fn joined_cases(names: &Arc<Names>, pieces: &[Piece<'_>]) -> Data {
        let mut enums = Vec::new();
        for &(data, begin, length) in pieces.iter().filter(|&&(_, _, n)| n > 0) {
            let Data::Case(of) = data else {
                unreachable!("the checker gives the elements one type")
            };
            enums.push((of, begin, length));
        }
        let case: Vec<usize> = enums
            .iter()
            .flat_map(|&(of, begin, length)| &of.case[begin..begin + length])
            .copied()
            .collect();
        let mut numbers = case.clone();
        numbers.sort_unstable();
        numbers.dedup();
        let payloads = numbers.into_iter().map(|number| {
            let mut with = enums.iter().filter_map(|(of, _, _)| of.payload(number));
            let some = with.next().expect("a lane has the case");
            let part = |k: usize| {
                // A piece without the case has values of no meaning there.
                let none: Vec<Option<Data>> = enums
                    .iter()
                    .map(|(of, _, length)| match of.payload(number) {
                        Some(_) => None,
                        None => Some(some[k].pick(&vec![0; *length])),
                    })
                    .collect();
                let parts = enums.iter().zip(&none);
                let parts = parts.map(|(&(of, begin, length), none)| match none {
                    Some(none) => (none, 0, length),
                    None => (
                        &of.payload(number).expect("it has the case")[k],
                        begin,
                        length,
                    ),
                });
                Data::joined(&parts.collect::<Vec<_>>())
            };
            (number, (0..some.len()).map(part).collect())
        });
        let payloads = payloads.collect();
        Data::of_cases(names, case, payloads)
    }

    /// How many steps it takes to compare its values beside one for each part of their type: the bytes of the
    /// texts in all lanes, and what lies in their lists.
    pub(crate) fn text(&self) -> usize {
        match self {
            Data::String(v) | Data::Keyword(v) => v.iter().map(|text| text.len()).sum(),
            Data::Record(v) => (v.fields.iter().map(Data::text)).fold(0, usize::saturating_add),
            Data::Case(v) => {
                let payloads = v.payloads.iter().flat_map(|(_, payload)| payload);
                payloads.map(Data::text).fold(0, usize::saturating_add)
            }
            Data::List(_) | Data::Score(_) => {
                let written = self.sizes().into_iter().fold(0, usize::saturating_add);
                written.saturating_add(self.entries(true))
            }
            _ => 0,
        }
    }

    /// For each lane how much its value is once it is written out: itself, the bytes of a text, and
    /// what lies in it, however many share that.
    fn sizes(&self) -> Vec<usize> {
        // For each entry of a row how much lies before it, and at the end how much is in all.
        let before = |of: &Data| -> Vec<usize> {
            let mut all = 0usize;
            let mut before = vec![0];
            before.extend(of.sizes().into_iter().map(|size| {
                all = all.saturating_add(size);
                all
            }));
            before
        };
        // What lies in the parts of a value beside itself.
        let parts = |parts: &[Data], has: &dyn Fn(usize) -> bool, sizes: &mut Vec<usize>| {
            for part in parts {
                for (lane, (all, one)) in sizes.iter_mut().zip(part.sizes()).enumerate() {
                    if has(lane) {
                        *all = all.saturating_add(one);
                    }
                }
            }
        };
        match self {
            Data::String(v) | Data::Keyword(v) => v.iter().map(|text| 1 + text.len()).collect(),
            Data::Record(v) => {
                let mut sizes = vec![1; v.lanes];
                parts(&v.fields, &|_| true, &mut sizes);
                sizes
            }
            Data::Case(v) => {
                let mut sizes = vec![1; v.case.len()];
                for (case, payload) in &v.payloads {
                    parts(payload, &|lane| v.case[lane] == *case, &mut sizes);
                }
                sizes
            }
            Data::List(v) => {
                let before = before(&v.of);
                let size = |&(begin, length): &Span| {
                    (before[begin + length] - before[begin]).saturating_add(1)
                };
                v.spans.iter().map(size).collect()
            }
            Data::Pool(v) => {
                let before = before(&v.values.of);
                let size = |(&(begin, length), &(_, places)): (&Span, &Span)| {
                    (before[begin + length] - before[begin]).saturating_add(1 + places)
                };
                v.values.spans.iter().zip(&v.spans).map(size).collect()
            }
            Data::Raster(v) => v.iter().map(|raster| 1 + raster.texels().len()).collect(),
            Data::Audio(v) => v.iter().map(|voices| sound::size(voices)).collect(),
            Data::Layout(v) => v.iter().map(|text| text.elements()).collect(),
            Data::ToWrite(v) => {
                let size = |(name, content): &(String, Value)| {
                    let texels = match content {
                        Value::Raster { size, .. } => {
                            size.iter().map(|&side| side as usize).product()
                        }
                        content => carried::size(content),
                    };
                    1 + name.len() + texels
                };
                v.iter().map(|of| size(of)).collect()
            }
            Data::OscMessage(v) => {
                let size = |(address, arguments): &(String, Vec<Value>)| {
                    1 + address.len() + arguments.iter().map(carried::size).sum::<usize>()
                };
                v.iter().map(|of| size(of)).collect()
            }
            Data::Events(v) => {
                let size = |of: &Events| 1 + of.values.iter().map(carried::size).sum::<usize>();
                v.iter().map(size).collect()
            }
            Data::Score(v) => {
                let clips = |of: &Data| of.sizes().into_iter().fold(0, usize::saturating_add);
                let size = |of: &Arc<Score>| of.pieces().map(clips).fold(3, usize::saturating_add);
                v.iter().map(size).collect()
            }
            _ => vec![1; self.len()],
        }
    }

    /// The value in one lane as far as it takes no work to say it: the cases, and the single values in them. Anything
    /// else, such as a list or what lies on the GPU, is `…`.
    pub(crate) fn outline(&self, lane: usize) -> Value {
        match self {
            Data::Case(of) => {
                let case = of.case[lane];
                let payload = of.payload(case).into_iter().flatten();
                Value::Case {
                    name: of.names.parts[case].clone(),
                    payload: payload.map(|part| part.outline(lane)).collect(),
                }
            }
            Data::Int(_)
            | Data::Float(_)
            | Data::Bool(_)
            | Data::String(_)
            | Data::Keyword(_)
            | Data::Unit(_)
            | Data::ShowTime(_)
            | Data::Duration(_)
            | Data::Civil(..) => self.value(lane),
            _ => Value::Keyword("…".to_string()),
        }
    }

    /// The value in one lane. It calls itself for what stands in the value, as deep as a value goes. So what needs
    /// more room stands in a function of its own, and a loop takes the place of an iterator that collects: both keep
    /// a deep value from ending the stack.
    pub(crate) fn value(&self, lane: usize) -> Value {
        match self {
            Data::Away(_) => self.here().value(lane),
            Data::Record(of) => of.value(lane),
            Data::Case(of) => of.value(lane),
            Data::List(v) => {
                let (of, begin, length) = v.piece(lane);
                let mut items = Vec::with_capacity(length);
                for k in begin..begin + length {
                    items.push(of.value(k));
                }
                Value::List(items)
            }
            Data::Pool(v) => {
                let (of, mut next, _) = v.values.piece(lane);
                let mut places = Vec::with_capacity(v.places(lane).len());
                for place in v.places(lane) {
                    places.push(match place.filled {
                        true => Some(of.value(next)),
                        false => None,
                    });
                    next += usize::from(place.filled);
                }
                Value::Pool {
                    places,
                    on_the_gpu: v.kinds[lane].on_the_gpu,
                }
            }
            Data::Score(v) => v[lane].value(),
            _ => self.value_without_parts(lane),
        }
    }

    fn value_without_parts(&self, lane: usize) -> Value {
        match self {
            Data::Int(v) => Value::Int(v[lane]),
            Data::Float(v) => Value::Float(v[lane]),
            Data::Bool(v) => Value::Bool(v[lane]),
            Data::String(v) => Value::String(v[lane].to_string()),
            Data::Keyword(v) => Value::Keyword(v[lane].to_string()),
            Data::Unit(_) => Value::Unit,
            Data::ShowTime(v) => Value::ShowTime(v[lane]),
            Data::Duration(v) => Value::Duration(v[lane]),
            Data::Civil(of, v) => Value::Civil(*of, v[lane]),
            Data::Id(v) => Value::Id(v[lane].clone()),
            Data::Events(v) => Value::Events(v[lane].clone()),
            Data::Function(_) => unreachable!("the checker lets no function be a value of main"),
            Data::Size(v) => Value::Size(v[lane].sides().to_vec()),
            Data::TexelPlace(_) => unreachable!("the checker lets no place out of its delegate"),
            Data::Raster(v) => Value::Raster {
                size: v[lane].size.sides().to_vec(),
                texels: v[lane].texels().as_texels(),
            },
            Data::Audio(v) => Value::Audio(v[lane].to_vec()),
            Data::Layout(v) => Value::Layout(Layout::clone(&v[lane])),
            Data::ToWrite(v) => {
                let (name, content) = &*v[lane];
                Value::ToWrite {
                    name: name.clone(),
                    content: Box::new(content.clone()),
                }
            }
            Data::OscMessage(v) => {
                let (address, arguments) = &*v[lane];
                Value::OscMessage {
                    address: address.clone(),
                    arguments: arguments.clone(),
                }
            }
            Data::Away(_)
            | Data::Record(_)
            | Data::Case(_)
            | Data::List(_)
            | Data::Pool(_)
            | Data::Score(_) => unreachable!("other values stand in it"),
        }
    }

    /// The texels of a raster that hold these, one for each lane, as a value has them.
    pub(crate) fn as_texels(&self) -> Texels {
        match self.here() {
            Data::Int(v) => Texels::Int(v.to_vec()),
            Data::Float(v) => Texels::Float(v.to_vec()),
            Data::Bool(v) => Texels::Bool(v.to_vec()),
            Data::Record(of) if of.names.of == Of::Vector => {
                Texels::Vector(of.fields.iter().map(Data::as_texels).collect())
            }
            of => Texels::Others((0..of.len()).map(|k| of.value(k)).collect()),
        }
    }

    /// What a kernel gives, a number or a bit for each texel.
    pub(crate) fn of_a_kernel(texels: Texels) -> Data {
        match texels {
            Texels::Int(texels) => Data::Int(texels.into()),
            Texels::Float(texels) => Data::Float(texels.into()),
            Texels::Bool(texels) => Data::Bool(texels.into()),
            Texels::Vector(_) | Texels::Others(_) => {
                unreachable!("a kernel gives numbers and bits alone")
            }
        }
    }

    /// Texels where a device has computed them.
    pub(crate) fn computed(texels: Computed) -> Data {
        match texels {
            Computed::Here(texels) => Data::of_a_kernel(texels),
            Computed::There(there) => Data::Away(Arc::new(Away::new(there))),
        }
    }

    /// The same where it is known that every number is finite.
    pub(crate) fn computed_as_finite(texels: Computed) -> Data {
        let texels = Data::computed(texels);
        if let Data::Away(of) = &texels {
            of.are_finite.store(true, Relaxed);
        }
        texels
    }

    /// One value in each of so many lanes. The walk is as deep as the value goes, so what needs more room stands in a
    /// function of its own, and a loop takes the place of an iterator that collects, as in `value`.
    pub(crate) fn of(value: &Value, lanes: usize, types: &[Defined]) -> Data {
        let mut parts = Vec::new();
        match value {
            Value::Record { fields, .. } | Value::Layers(fields) => {
                for (_, of) in fields {
                    parts.push(Data::of(of, lanes, types));
                }
            }
            Value::Vector(of) | Value::Stereo(of) | Value::Case { payload: of, .. } => {
                for of in of {
                    parts.push(Data::of(of, lanes, types));
                }
            }
            Value::Pair(both) => {
                parts.push(Data::of(&both[0], lanes, types));
                parts.push(Data::of(&both[1], lanes, types));
            }
            Value::List(of)
            | Value::Curve(of)
            | Value::Mesh(of)
            | Value::Anim(of)
            | Value::Score { clips: of, .. } => {
                for of in of {
                    parts.push(Data::of(of, 1, types));
                }
            }
            Value::Map(entries) => {
                for (key, of) in entries {
                    let both = [Data::of(key, 1, types), Data::of(of, 1, types)];
                    parts.push(Data::pair(both, 1));
                }
            }
            Value::Pool { places, .. } => {
                for of in places.iter().flatten() {
                    parts.push(Data::of(of, 1, types));
                }
            }
            _ => {}
        }
        Data::of_parts(value, parts, lanes, types)
    }

    /// The same, where these are the values that stand in it: each in as many lanes, and the elements of a list in one.
    fn of_parts(value: &Value, parts: Vec<Data>, lanes: usize, types: &[Defined]) -> Data {
        let list = |parts: Vec<Data>| Lists {
            spans: vec![(0, parts.len()); lanes],
            of: Arc::new(Data::one_by_one(&parts)),
        };
        match value {
            Value::Int(x) => Data::Int(Row::all(*x, lanes)),
            Value::Float(x) => Data::Float(Row::all(*x, lanes)),
            Value::Bool(x) => Data::Bool(Row::all(*x, lanes)),
            Value::String(x) => Data::String(vec![x.as_str().into(); lanes]),
            Value::Keyword(x) => Data::Keyword(vec![x.as_str().into(); lanes]),
            Value::Unit => Data::Unit(vec![(); lanes]),
            Value::ShowTime(x) => Data::ShowTime(vec![*x; lanes]),
            Value::Duration(x) => Data::Duration(vec![*x; lanes]),
            Value::Civil(of, x) => Data::Civil(*of, vec![*x; lanes]),
            Value::Id(x) => Data::Id(vec![x.clone(); lanes]),
            Value::Events(x) => Data::Events(vec![x.clone(); lanes]),
            Value::Record { name, fields } => {
                let records = types
                    .iter()
                    .filter(|of| matches!(of.parts, Parts::Record(_)));
                // A type of the program may be called as the one of the library.
                let is_of = |of: &&Arc<Names>| {
                    of.name == *name && of.parts.iter().eq(fields.iter().map(|(name, _)| name))
                };
                let names = records.map(|of| &of.names).find(is_of);
                let of_a_clip = Some(score::names_of_a_clip()).filter(is_of);
                let of_a_camera = Names::of_a_camera();
                Data::record(names.or(of_a_clip).unwrap_or(&of_a_camera), parts, lanes)
            }
            Value::Vector(of) => Data::record(&Vector::of_these(of).names(), parts, lanes),
            Value::Stereo(_) => Data::record(&Vector::STEREO.names(), parts, lanes),
            Value::Case { name, .. } => {
                let mut enums = types.iter().filter(|of| matches!(of.parts, Parts::Enum(_)));
                let case = enums.find_map(|of| {
                    let case = of.names.parts.iter().position(|part| part == name)?;
                    Some((&of.names, case))
                });
                let (names, case) = case.expect("the program defines it");
                Data::case(names, case, parts, lanes)
            }
            Value::List(_) => Data::List(list(parts)),
            Value::Audio(voices) => Data::Audio(vec![voices.as_slice().into(); lanes]),
            Value::Layout(text) => {
                let one = Arc::new(text.clone());
                Data::Layout(vec![one; lanes])
            }
            Value::ToWrite { name, content } => {
                let one = Arc::new((name.clone(), (**content).clone()));
                Data::ToWrite(vec![one; lanes])
            }
            Value::OscMessage { address, arguments } => {
                let one = Arc::new((address.clone(), arguments.clone()));
                Data::OscMessage(vec![one; lanes])
            }
            Value::Medium(_) => unreachable!("a tick reads what it shows and how long it lasts"),
            Value::Score { free, reach, .. } => {
                let clips = Data::one_by_one(&parts);
                let one = Arc::new(Score::restored(&clips, *free, *reach));
                Data::Score(vec![one; lanes])
            }
            Value::Pair(_) => Data::record(&Names::of_a_pair(), parts, lanes),
            Value::Map(_) => Data::map(Data::List(list(parts)), lanes),
            Value::Curve(_) => Data::geometry(Geometry::Curve, Data::List(list(parts)), lanes),
            Value::Mesh(_) => Data::geometry(Geometry::Mesh, Data::List(list(parts)), lanes),
            Value::Anim(_) => Data::geometry(Geometry::Anim, Data::List(list(parts)), lanes),
            Value::Pool { places, on_the_gpu } => {
                let place = |place: &Option<Value>| Place {
                    filled: place.is_some(),
                    ..Place::default()
                };
                let kind = PoolKind {
                    on_the_gpu: *on_the_gpu,
                    ..PoolKind::default()
                };
                Data::Pool(Pools {
                    values: list(parts),
                    spans: vec![(0, places.len()); lanes],
                    places: Arc::new(places.iter().map(place).collect()),
                    kinds: vec![kind; lanes],
                    pasts: vec![Past::default(); lanes],
                })
            }
            Value::Size(sides) => Data::Size(vec![Extent::of(sides); lanes]),
            // A single value on the GPU is one like any other here (RASTER-33).
            Value::Raster { size, texels } if size.is_empty() => {
                Data::of(&texels.value(0), lanes, types)
            }
            Value::Raster { size, texels } => {
                let texels = Arc::new(Data::of_texels(texels, types));
                Data::Raster(vec![Raster::new(Extent::of(size), texels); lanes])
            }
            Value::Layers(fields) => {
                let names = Names {
                    name: String::new(),
                    parts: fields.iter().map(|(name, _)| name.clone()).collect(),
                    of: Of::Rasters,
                };
                Data::record(&Arc::new(names), parts, lanes)
            }
        }
    }

    /// Each of these, which have one lane, in a lane of its own.
    fn one_by_one(values: &[Data]) -> Data {
        let pieces: Vec<Piece<'_>> = values.iter().map(|of| (of, 0, 1)).collect();
        Data::joined(&pieces)
    }

    /// Each of the texels in a lane of its own.
    pub(crate) fn of_texels(texels: &Texels, types: &[Defined]) -> Data {
        match texels {
            Texels::Int(texels) => Data::Int(texels.clone().into()),
            Texels::Float(texels) => Data::Float(texels.clone().into()),
            Texels::Bool(texels) => Data::Bool(texels.clone().into()),
            Texels::Vector(components) => {
                let lanes = texels.len();
                let of_int = matches!(components[0], Texels::Int(_));
                let of = Vector::new(of_int, components.len());
                let components = components.iter().map(|of| Data::of_texels(of, types));
                Data::record(&of.names(), components.collect(), lanes)
            }
            Texels::Others(values) => {
                let values = values.iter().map(|of| Data::of(of, 1, types));
                Data::one_by_one(&values.collect::<Vec<_>>())
            }
        }
    }

    /// The values of a record in so many lanes, whose fields have these values.
    pub(crate) fn record(names: &Arc<Names>, fields: Vec<Data>, lanes: usize) -> Data {
        Data::Record(Arc::new(Record {
            names: names.clone(),
            size: size(&fields),
            depth: depth(&fields),
            has_rasters: fields.iter().any(Data::has_rasters),
            fields,
            lanes,
        }))
    }

    /// The pairs in so many lanes with these parts (DATA-02).
    pub(crate) fn pair(parts: [Data; 2], lanes: usize) -> Data {
        Data::record(&Names::of_a_pair(), parts.into(), lanes)
    }

    /// The maps in so many lanes with these lists of entries, in which no key stands twice.
    pub(crate) fn map(entries: Data, lanes: usize) -> Data {
        let names = Names {
            name: String::from("Map"),
            parts: vec![String::from("entries")],
            of: Of::Map,
        };
        Data::record(&Arc::new(names), vec![entries], lanes)
    }

    /// The lists of the entries of maps.
    pub(crate) fn entries_of_maps(&self) -> &Lists {
        match self.fields() {
            [Data::List(entries)] => entries,
            _ => unreachable!("the checker gives a map"),
        }
    }

    /// The curves or meshes in so many lanes with these lists of vertices.
    pub(crate) fn geometry(of: Geometry, vertices: Data, lanes: usize) -> Data {
        let names = Names {
            name: of.name().to_string(),
            parts: vec![String::from("vertices")],
            of: Of::Geometry(of),
        };
        Data::record(&Arc::new(names), vec![vertices], lanes)
    }

    /// The lists of the vertices of curves or meshes, or of the keys of animations.
    pub(crate) fn vertices(&self) -> &Lists {
        match self {
            Data::Record(of) => match &of.fields[..] {
                [Data::List(vertices)] => vertices,
                _ => unreachable!("they have the list of their vertices"),
            },
            _ => unreachable!("the checker gives a curve, a mesh or an animation"),
        }
    }

    /// The values of an enum, in every lane this case with these values as its payload.
    pub(crate) fn case(names: &Arc<Names>, case: usize, payload: Vec<Data>, lanes: usize) -> Data {
        Data::of_cases(names, vec![case; lanes], vec![(case, payload)])
    }

    /// The values of an enum with in each lane a case of its own, and for each case that a lane has its
    /// payload.
    pub(crate) fn of_cases(
        names: &Arc<Names>,
        case: Vec<usize>,
        payloads: Vec<(usize, Vec<Data>)>,
    ) -> Data {
        Data::Case(Arc::new(Cases {
            names: names.clone(),
            depth: payloads
                .iter()
                .map(|(_, payload)| depth(payload))
                .max()
                .unwrap_or(1),
            size: payloads.iter().fold(1, |all, (_, payload)| {
                usize::saturating_add(all, size(payload))
            }),
            has_rasters: payloads
                .iter()
                .any(|(_, payload)| payload.iter().any(Data::has_rasters)),
            case,
            payloads,
        }))
    }

    /// Of how many rows of plain values it is made. What two values share counts for each, as a
    /// walk over them meets it twice.
    pub(crate) fn size(&self) -> usize {
        match self {
            Data::Record(of) => of.size,
            Data::Case(of) => of.size,
            Data::List(of) => of.of.size().saturating_add(1),
            Data::Pool(of) => of.values.of.size().saturating_add(1),
            Data::Score(of) => {
                let sizes = of.iter().flat_map(|score| score.pieces()).map(Data::size);
                sizes.max().unwrap_or(0).saturating_add(1)
            }
            _ => 1,
        }
    }

    /// How deep values lie in one another in it: a type can hold itself in a list (TYPE-11), and
    /// then only the values say it.
    pub(crate) fn depth(&self) -> usize {
        match self {
            Data::Record(of) => of.depth,
            Data::Case(of) => of.depth,
            Data::List(of) => of.of.depth() + 1,
            Data::Pool(of) => of.values.of.depth() + 1,
            // One that came through a port can lie in what is sent there next.
            Data::Events(of) => {
                let values = of.iter().flat_map(|of| &of.values);
                1 + values.map(carried::depth).max().unwrap_or(0)
            }
            Data::Score(of) => {
                let depths = of.iter().flat_map(|score| score.pieces()).map(Data::depth);
                1 + depths.max().unwrap_or(0)
            }
            _ => 1,
        }
    }

    /// What the fields of these names give, one of the other (REC-04): of a raster the raster of what each
    /// texel gives (RASTER-08, RASTER-81).
    pub(crate) fn behind<'n>(&self, names: impl Iterator<Item = &'n str>) -> Cow<'_, Data> {
        let (mut of, mut rasters) = (self, None);
        for name in names {
            if let (Data::Raster(lanes), None) = (of, &rasters) {
                rasters = Some(lanes.clone());
            }
            match &mut rasters {
                Some(rasters) => {
                    for raster in rasters {
                        // A lane that computes none has nothing in it.
                        if let Data::Record(record) = raster.texels() {
                            *raster = raster.part(record.number(name));
                        }
                    }
                }
                None => of = &of.fields()[of.number(name)],
            }
        }
        match rasters {
            Some(rasters) => Cow::Owned(Data::Raster(rasters)),
            None => Cow::Borrowed(of),
        }
    }

    /// How far these names lead until the texels of a raster begin, and what lies there.
    pub(crate) fn way_behind<'n>(&self, names: impl Iterator<Item = &'n str>) -> (usize, &Data) {
        let (mut of, mut steps) = (self, 0);
        for name in names {
            if matches!(of, Data::Raster(_)) {
                break;
            }
            of = &of.fields()[of.number(name)];
            steps += 1;
        }
        (steps, of)
    }

    /// What the field of this name holds, where these are values of a record of the program that has one.
    pub(crate) fn field(&self, name: &str) -> Option<&Data> {
        match self {
            Data::Record(of) if of.names.of == Of::Named => {
                let number = of.names.parts.iter().position(|part| part == name)?;
                Some(&of.fields[number])
            }
            _ => None,
        }
    }

    /// The number of the field of this name.
    fn number(&self, name: &str) -> usize {
        match self {
            Data::Record(of) => of.number(name),
            _ => unreachable!("the checker finds fields only in records"),
        }
    }

    /// The names of a vector and its components, where these are vectors (LIB-32).
    pub(crate) fn vector(&self) -> Option<&Arc<Names>> {
        match self {
            Data::Record(of) if of.names.of == Of::Vector => Some(&of.names),
            _ => None,
        }
    }

    /// Whether these are values of a record or an enum.
    pub(crate) fn is_of_the_program(&self) -> bool {
        matches!(self, Data::Record(_) | Data::Case(_)) && self.vector().is_none()
    }

    /// The values of the fields of a record, or of the components of a vector.
    pub(crate) fn fields(&self) -> &[Data] {
        match self {
            Data::Record(of) => &of.fields,
            _ => unreachable!("the checker finds fields only in records and vectors"),
        }
    }

    /// The number of the case in each lane, where these are the values of an enum.
    pub(crate) fn cases(&self) -> Option<&[usize]> {
        match self {
            Data::Case(of) => Some(&of.case),
            _ => None,
        }
    }

    /// Mixes the value of a lane into a `hash` (RAND-05): of a record or a vector the values of its fields, one after
    /// the other, and of an enum the number of its case and behind it the values of its payload (IFACE-26).
    pub(crate) fn mix(&self, lane: usize, hash: &mut Hash) {
        match self {
            Data::Record(of) => of.fields.iter().for_each(|field| field.mix(lane, hash)),
            Data::Case(of) => {
                hash.word(of.case[lane] as u32);
                let payload = of.payload(of.case[lane]).into_iter().flatten();
                payload.for_each(|part| part.mix(lane, hash));
            }
            _ => hash.value(&self.value(lane)),
        }
    }

    /// The names of an enum and its cases, where these are its values.
    pub(crate) fn names_of_cases(&self) -> Option<&Arc<Names>> {
        match self {
            Data::Case(of) => Some(&of.names),
            _ => None,
        }
    }

    /// The number of the case in each lane, and the parts of the payload of this case; nothing
    /// where no lane has the case.
    pub(crate) fn payload(&self, case: usize) -> (&[usize], &[Data]) {
        let Data::Case(of) = self else {
            unreachable!("the checker finds cases only in enums")
        };
        (&of.case, of.payload(case).map_or(&[], Vec::as_slice))
    }

    /// Of how many parts it is made itself: a record of its fields, a case of its payload.
    pub(crate) fn parts(&self) -> usize {
        match self {
            Data::Record(of) => of.fields.len(),
            Data::Case(of) => of.payloads.iter().map(|(_, payload)| payload.len()).sum(),
            _ => 0,
        }
    }

    /// The record with other values in these fields (REC-09).
    pub(crate) fn with<'n>(&self, new: impl IntoIterator<Item = (&'n str, Data)>) -> Data {
        let Data::Record(of) = self else {
            unreachable!("the checker lets with change only records")
        };
        let mut fields = of.fields.clone();
        for (name, data) in new {
            fields[of.number(name)] = data;
        }
        Data::record(&of.names, fields, of.lanes)
    }

    /// In each lane whether the two values are equal: numbers, `Bool`, `String` and `Keyword` by
    /// themselves, two values of an enum in one case with equal payloads (IFACE-01), two of a record
    /// field by field (IFACE-14), two lists of one length element by element (DATA-37). The walk is as
    /// deep as types lie in one another. Every kind of value has a line here, so that the compiler asks
    /// for a new one.
    pub(crate) fn equal(&self, other: &Data, lanes: usize) -> Row<bool> {
        fn each<T: PartialEq>(a: &[T], b: &[T]) -> Row<bool> {
            a.iter().zip(b).map(|(a, b)| a == b).collect()
        }
        fn all(lanes: usize, a: &[Data], b: &[Data]) -> Row<bool> {
            let mut equal = Row::all(true, lanes);
            for (a, b) in a.iter().zip(b) {
                for (all, one) in equal.iter_mut().zip(&a.equal(b, lanes)) {
                    *all &= one;
                }
            }
            equal
        }
        match (self, other) {
            (Data::Int(a), Data::Int(b)) => each(a, b),
            // NUM-17: equal by IEEE 754.
            (Data::Float(a), Data::Float(b)) => each(a, b),
            (Data::Bool(a), Data::Bool(b)) => each(a, b),
            (Data::String(a), Data::String(b)) | (Data::Keyword(a), Data::Keyword(b)) => each(a, b),
            // ID-03.
            (Data::Id(a), Data::Id(b)) => each(a, b),
            // TIME-04.
            (Data::ShowTime(a), Data::ShowTime(b)) => each(a, b),
            (Data::Duration(a), Data::Duration(b)) => each(a, b),
            // TIME-35.
            (Data::Civil(_, a), Data::Civil(_, b)) => each(a, b),
            // IFACE-14.
            (Data::Record(a), Data::Record(b)) => all(lanes, &a.fields, &b.fields),
            (Data::Case(a), Data::Case(b)) => {
                let mut equal = each(&a.case, &b.case);
                for (case, x) in &a.payloads {
                    let Some(y) = b.payload(*case) else {
                        continue;
                    };
                    for (lane, &same) in all(lanes, x, y).iter().enumerate() {
                        equal[lane] &= same || a.case[lane] != *case;
                    }
                }
                equal
            }
            // DATA-37. The elements of an empty list have no type.
            (Data::List(a), Data::List(b)) => {
                let same = |lane: usize| {
                    let ((x, i, length), (y, j, other)) = (a.piece(lane), b.piece(lane));
                    let of = |of: &Data, begin: usize| of.part(begin..begin + length);
                    length == other
                        && (length == 0 || !of(x, i).equal(&of(y, j), length).contains(&false))
                };
                (0..lanes).map(same).collect()
            }
            (Data::Function(_) | Data::Unit(_) | Data::Events(_) | Data::Pool(_), _) => {
                unreachable!("the checker compares no functions (FN-27), Unit, events or pools")
            }
            (Data::Size(_) | Data::TexelPlace(_) | Data::Raster(_), _) => {
                unreachable!("the checker compares no sizes, places and rasters")
            }
            (Data::Audio(_) | Data::Layout(_) | Data::ToWrite(_) | Data::OscMessage(_), _) => {
                unreachable!(
                    "the checker compares no sounds, no texts that are set, no files and no messages"
                )
            }
            (Data::Score(_), _) => unreachable!("the checker compares no scores"),
            (
                Data::Int(_)
                | Data::Float(_)
                | Data::Bool(_)
                | Data::String(_)
                | Data::Keyword(_)
                | Data::ShowTime(_)
                | Data::Duration(_)
                | Data::Civil(..)
                | Data::Id(_)
                | Data::Record(_)
                | Data::Case(_)
                | Data::Away(_)
                | Data::List(_),
                _,
            ) => unreachable!("the checker gives both sides one type"),
        }
    }

    /// In each lane which of the two values stands before the other, and `Equal` where neither does: numbers,
    /// texts and times by `<` (NUM-07, IFACE-21, TIME-06), two of a record by the first field that tells
    /// them apart (IFACE-23), two of an enum by the numbers of their cases, and in one case by its payload
    /// (IFACE-24).
    pub(crate) fn order(&self, other: &Data, lanes: usize) -> Vec<Ordering> {
        fn each<T: Ord>(a: &[T], b: &[T]) -> Vec<Ordering> {
            a.iter().zip(b).map(|(a, b)| a.cmp(b)).collect()
        }
        fn first(lanes: usize, a: &[Data], b: &[Data]) -> Vec<Ordering> {
            let mut order = vec![Ordering::Equal; lanes];
            for (a, b) in a.iter().zip(b) {
                for (so_far, one) in order.iter_mut().zip(a.order(b, lanes)) {
                    *so_far = so_far.then(one);
                }
            }
            order
        }
        match (self, other) {
            (Data::Int(a), Data::Int(b)) => each(a, b),
            // NUM-18: beside NaN neither is less.
            (Data::Float(a), Data::Float(b)) => {
                let pairs = a.iter().zip(b);
                let order = pairs.map(|(a, b)| a.partial_cmp(b).unwrap_or(Ordering::Equal));
                order.collect()
            }
            // The bytes of UTF-8 stand in the order of the code points.
            (Data::String(a), Data::String(b)) => each(a, b),
            (Data::ShowTime(a), Data::ShowTime(b)) => each(a, b),
            (Data::Duration(a), Data::Duration(b)) => each(a, b),
            (Data::Civil(_, a), Data::Civil(_, b)) => each(a, b),
            (Data::Record(a), Data::Record(b)) => first(lanes, &a.fields, &b.fields),
            (Data::Case(a), Data::Case(b)) => {
                let mut order = each(&a.case, &b.case);
                for (case, x) in &a.payloads {
                    let Some(y) = b.payload(*case) else {
                        continue;
                    };
                    for (lane, within) in first(lanes, x, y).into_iter().enumerate() {
                        if a.case[lane] == *case {
                            order[lane] = order[lane].then(within);
                        }
                    }
                }
                order
            }
            _ => unreachable!("the checker orders only values of one type with Ord"),
        }
    }

    /// In each lane whether this value stands before the other one.
    pub(crate) fn less(&self, other: &Data, lanes: usize) -> Row<bool> {
        let order = self.order(other, lanes);
        order.into_iter().map(Ordering::is_lt).collect()
    }

    /// For each lane a number that is less than that of another one where its value stands before that one's, and the
    /// same where neither does: so many numbers take the place of the values that are sorted (DATA-20). The order is
    /// that of [`Data::order`], but NaN, beside which neither is less there, stands behind every other `Float`, also in
    /// a part (DATA-22).
    pub(crate) fn ranks(&self) -> Vec<usize> {
        fn ranked<K: Ord>(keys: impl Iterator<Item = K>) -> Vec<usize> {
            let keys: Vec<K> = keys.collect();
            let mut lanes: Vec<usize> = (0..keys.len()).collect();
            lanes.sort_by(|&a, &b| keys[a].cmp(&keys[b]));
            let mut ranks = vec![0; keys.len()];
            for next in lanes.windows(2) {
                let is_more = keys[next[0]] < keys[next[1]];
                ranks[next[1]] = ranks[next[0]] + usize::from(is_more);
            }
            ranks
        }
        match self {
            Data::Int(of) => ranked(of.iter()),
            Data::Float(of) => ranked(of.iter().map(|&x| place_in_order(x))),
            Data::String(of) => ranked(of.iter()),
            Data::ShowTime(of) => ranked(of.iter()),
            Data::Duration(of) => ranked(of.iter()),
            // IFACE-23.
            Data::Record(of) => {
                let fields = of.fields.iter().map(Data::ranks);
                fields.fold(vec![0; of.lanes], |all, field| {
                    ranked(all.into_iter().zip(field))
                })
            }
            // IFACE-24.
            Data::Case(of) => {
                let parts = of
                    .payloads
                    .iter()
                    .flat_map(|(case, payload)| payload.iter().map(move |part| (case, part)));
                parts.fold(ranked(of.case.iter()), |all, (case, part)| {
                    // What a payload has in the lanes of another case says nothing.
                    let part = part.ranks().into_iter().zip(&of.case);
                    let part = part.map(|(part, there)| (there == case).then_some(part));
                    ranked(all.into_iter().zip(part))
                })
            }
            _ => unreachable!("the checker orders only values of one type with Ord"),
        }
    }

    /// For each lane the first one whose value is equal to its own ([`Data::equal`]).
    pub(crate) fn first_equals(&self) -> Vec<usize> {
        fn first<K: Eq + hash::Hash>(keys: impl Iterator<Item = K>) -> Vec<usize> {
            let mut met = HashMap::new();
            let lanes = keys.enumerate();
            lanes
                .map(|(lane, key)| *met.entry(key).or_insert(lane))
                .collect()
        }
        match self {
            Data::Int(of) => first(of.iter()),
            // The two zeros are equal, and NaN equals nothing (NUM-17).
            Data::Float(of) => first(of.iter().enumerate().map(|(lane, x)| match x.is_nan() {
                true => Err(lane),
                false => Ok((x + 0.0).to_bits()),
            })),
            Data::Bool(of) => first(of.iter()),
            Data::String(of) | Data::Keyword(of) => first(of.iter()),
            Data::Id(of) => first(of.iter()),
            Data::ShowTime(of) => first(of.iter()),
            Data::Duration(of) | Data::Civil(_, of) => first(of.iter()),
            Data::Record(of) => {
                let fields = of.fields.iter().map(Data::first_equals);
                fields.fold(vec![0; of.lanes], |all, field| {
                    first(all.into_iter().zip(field))
                })
            }
            Data::Case(of) => {
                let parts = of
                    .payloads
                    .iter()
                    .flat_map(|(case, payload)| payload.iter().map(move |part| (case, part)));
                parts.fold(first(of.case.iter()), |all, (case, part)| {
                    // What a payload has in the lanes of another case says nothing.
                    let part = part.first_equals().into_iter().zip(&of.case);
                    let part = part.map(|(part, there)| (there == case).then_some(part));
                    first(all.into_iter().zip(part))
                })
            }
            // Two lists are equal where their elements are, one after another (DATA-38). Two that share their elements
            // count as equal here also with a NaN in them.
            Data::List(of) => {
                let elements = match of.spans.iter().any(|&(_, length)| length > 0) {
                    true => of.of.first_equals(),
                    false => Vec::new(),
                };
                let spans = of.spans.iter();
                first(spans.map(|&(begin, length)| match length {
                    0 => &[],
                    _ => &elements[begin..begin + length],
                }))
            }
            Data::Function(_)
            | Data::Unit(_)
            | Data::Events(_)
            | Data::Pool(_)
            | Data::Size(_)
            | Data::TexelPlace(_)
            | Data::Away(_)
            | Data::Raster(_)
            | Data::Audio(_)
            | Data::Layout(_)
            | Data::ToWrite(_)
            | Data::OscMessage(_)
            | Data::Score(_) => unreachable!("they have no equality"),
        }
    }

    /// For each entry whether the value in this lane is that of the other one, in the lane beside it, bit for bit
    /// (INCR-10, STATE-06), or as [`Counts`] says otherwise. Two pools are the same where their places show the same and
    /// were filled as often, their elements came in the same order, and both have one `:overflow` (INCR-41). Two rasters
    /// are where all their texels are, which whoever compares them brings ([`Data::bring_in`]). Every kind of value has a
    /// line here.
    ///
    /// What lies in a value for each of its lanes can be far more than what it holds. So elements and texels are
    /// compared in parts, and in each part once what several lanes share, where it lies alike in both values. It may
    /// make as many steps as are `left`; once that is nothing, the answer says nothing.
    pub(crate) fn same(
        &self,
        other: &Data,
        lanes: &[[usize; 2]],
        what: Counts,
        left: &mut usize,
    ) -> Vec<bool> {
        fn each<T: PartialEq>(a: &[T], b: &[T], lanes: &[[usize; 2]]) -> Vec<bool> {
            lanes.iter().map(|&[k, l]| a[k] == b[l]).collect()
        }
        /// The answers for these lanes, asked once for those whose values lie at one place.
        fn once<At: Eq + hash::Hash>(
            lanes: &[[usize; 2]],
            at: impl Fn([usize; 2]) -> At,
            mut is_same: impl FnMut([usize; 2]) -> bool,
        ) -> Vec<bool> {
            let mut met = HashMap::new();
            let answers = lanes
                .iter()
                .map(|&lane| *met.entry(at(lane)).or_insert_with(|| is_same(lane)));
            answers.collect()
        }
        /// Where these parts of the values are the same, in the entries that are still on.
        fn all(
            same: &mut [bool],
            (a, b): (&[Data], &[Data]),
            lanes: &[[usize; 2]],
            what: Counts,
            left: &mut usize,
        ) {
            let on: Vec<usize> = (0..same.len()).filter(|&k| same[k]).collect();
            let there: Vec<[usize; 2]> = on.iter().map(|&k| lanes[k]).collect();
            for (a, b) in a.iter().zip(b) {
                for (&k, one) in on.iter().zip(a.same(b, &there, what, left)) {
                    same[k] &= one;
                }
            }
        }
        fn in_lists(
            same: &mut [bool],
            (a, b): (&Lists, &Lists),
            lanes: &[[usize; 2]],
            what: Counts,
            left: &mut usize,
        ) {
            *left = left.saturating_sub(COMPARED_LIST.saturating_mul(lanes.len()));
            if *left == 0 {
                return;
            }
            // Of each two lists how far the elements of the second lie behind those of the first, the first of these,
            // how many there are, and the entry. In this order lists that share elements stand side by side.
            let mut lists: Vec<[usize; 4]> = Vec::new();
            for (k, &[i, j]) in lanes.iter().enumerate() {
                let ((first, length), (other, others)) = (a.spans[i], b.spans[j]);
                same[k] &= length == others;
                if same[k] && length > 0 {
                    lists.push([other.wrapping_sub(first), first, length, k]);
                }
            }
            lists.sort_unstable();
            let (mut elements, mut answered) = (Vec::new(), 0);
            // Compares these elements, and answers for the lists that need no other one. The next one has all those
            // that were compared from its first on, and there none differs: so no list behind it needs them either.
            let mut compare = |elements: &mut Vec<[usize; 2]>| {
                let answers = a.of.same(&b.of, elements, what, left);
                let at = |&[n, other]: &[usize; 2]| [other.wrapping_sub(n), n];
                let last = elements.last().map(at);
                let answers = elements.drain(..).zip(answers);
                let differing = answers.filter(|&(_, is_same)| !is_same);
                let differing: Vec<[usize; 2]> = differing.map(|(of, _)| at(&of)).collect();
                while let Some(&[behind, first, length, k]) = lists.get(answered) {
                    let next = differing.partition_point(|&of| of < [behind, first]);
                    let end = [behind, first + length];
                    let differs = differing.get(next).is_some_and(|&of| of < end);
                    if !differs && last.is_none_or(|[of, n]| [of, n + 1] < end) {
                        break;
                    }
                    same[k] = !differs;
                    answered += 1;
                }
                *left > 0
            };
            // Up to where the elements that lie so far behind the others were met.
            let mut met = [0, 0];
            for &[behind, first, length, _] in &lists {
                let from = match met[0] == behind {
                    true => first.max(met[1]),
                    false => first,
                };
                for n in from..first + length {
                    if elements.len() == AT_ONCE && !compare(&mut elements) {
                        return;
                    }
                    elements.push([n, n.wrapping_add(behind)]);
                }
                met = [behind, from.max(first + length)];
            }
            // Where there is no element, its kind of data says nothing.
            if !elements.is_empty() {
                compare(&mut elements);
            }
        }
        *left = left.saturating_sub(COMPARED.saturating_mul(lanes.len()));
        let mut same = vec![true; lanes.len()];
        if *left == 0 {
            return same;
        }
        match (self.here(), other.here()) {
            (Data::Int(a), Data::Int(b)) => return each(a, b, lanes),
            (Data::Float(a), Data::Float(b)) => {
                let is_a_value = what == Counts::Value;
                let is_same =
                    |&[k, l]: &[usize; 2]| bits(a[k]) == bits(b[l]) || is_a_value && a[k] == b[l];
                return lanes.iter().map(is_same).collect();
            }
            (Data::Bool(a), Data::Bool(b)) => return each(a, b, lanes),
            (Data::String(a), Data::String(b)) | (Data::Keyword(a), Data::Keyword(b)) => {
                let texts = lanes.iter().map(|&[k, _]| a[k].len());
                *left = left.saturating_sub(texts.fold(0, usize::saturating_add));
                return match *left {
                    0 => same,
                    _ => each(a, b, lanes),
                };
            }
            (Data::Unit(_), Data::Unit(_)) => {}
            (Data::Id(a), Data::Id(b)) => return each(a, b, lanes),
            (Data::ShowTime(a), Data::ShowTime(b)) => return each(a, b, lanes),
            (Data::Duration(a), Data::Duration(b)) => return each(a, b, lanes),
            (Data::Civil(_, a), Data::Civil(_, b)) => return each(a, b, lanes),
            (Data::Size(a), Data::Size(b)) => return each(a, b, lanes),
            (Data::Record(a), Data::Record(b)) => {
                all(&mut same, (&a.fields, &b.fields), lanes, what, left)
            }
            (Data::Case(a), Data::Case(b)) => {
                same = each(&a.case, &b.case, lanes);
                for (case, x) in &a.payloads {
                    let on = (0..lanes.len()).filter(|&k| same[k] && a.case[lanes[k][0]] == *case);
                    let on: Vec<usize> = on.collect();
                    let Some(y) = b.payload(*case).filter(|_| !on.is_empty()) else {
                        continue;
                    };
                    let there: Vec<[usize; 2]> = on.iter().map(|&k| lanes[k]).collect();
                    let mut of_it = vec![true; on.len()];
                    all(&mut of_it, (x, y), &there, what, left);
                    for (k, one) in on.into_iter().zip(of_it) {
                        same[k] = one;
                    }
                }
            }
            (Data::List(a), Data::List(b)) => in_lists(&mut same, (a, b), lanes, what, left),
            (Data::Pool(a), Data::Pool(b)) => {
                let kinds = |[i, j]: [usize; 2]| a.kinds[i] == b.kinds[j];
                let pasts = |[i, j]: [usize; 2]| match what {
                    Counts::Bits | Counts::Value => true,
                    Counts::BitsAndPast => a.pasts[i] == b.pasts[j],
                };
                let spans = |[i, j]: [usize; 2]| [a.spans[i], b.spans[j]];
                same = once(lanes, spans, |[i, j]| {
                    let places = [a.places(i), b.places(j)];
                    let steps = COMPARED.saturating_mul(16 + places[0].len() + places[1].len());
                    *left = left.saturating_sub(steps);
                    let [x, y] = places.map(|of| of.iter().map(|place| place.filled));
                    *left == 0 || x.eq(y) && a.order(i) == b.order(j)
                });
                for (same, &lane) in same.iter_mut().zip(lanes) {
                    *same &= kinds(lane) && pasts(lane);
                }
                in_lists(&mut same, (&a.values, &b.values), lanes, what, left);
            }
            (Data::Raster(a), Data::Raster(b)) => {
                let sizes = |[i, j]: [usize; 2]| a[i].size == b[j].size;
                let texels = |[i, j]: [usize; 2]| [&a[i], &b[j]].map(|of| of.texels());
                let of = |lane| (sizes(lane), texels(lane).map(std::ptr::from_ref));
                same = once(lanes, of, |lane| {
                    let [a, b] = texels(lane);
                    let mut parts = (0..a.len()).step_by(AT_ONCE);
                    sizes(lane)
                        && parts.all(|first| {
                            if *left == 0 {
                                return true;
                            }
                            let part = first..a.len().min(first + AT_ONCE);
                            let part: Vec<[usize; 2]> = part.map(|k| [k, k]).collect();
                            !a.same(b, &part, what, left).contains(&false)
                        })
                });
            }
            // They come through a port in a case, a record or a list.
            (Data::Events(a), Data::Events(b)) => {
                let steps = |of: &Events| of.values.iter().map(carried::size).sum::<usize>();
                same = once(
                    lanes,
                    |lane| lane,
                    |[i, j]| {
                        let (a, b) = (&a[i], &b[j]);
                        *left = left.saturating_sub(COMPARED.saturating_mul(steps(a)));
                        let mut each = a.values.iter().zip(&b.values);
                        let are_same = a.values.len() == b.values.len();
                        *left == 0 || are_same && each.all(|(a, b)| carried::same(a, b))
                    },
                );
            }
            (Data::Audio(_), Data::Audio(_))
            | (Data::Layout(_), Data::Layout(_))
            | (Data::ToWrite(_), Data::ToWrite(_))
            | (Data::OscMessage(_), Data::OscMessage(_)) => {
                same = once(
                    lanes,
                    |lane| lane,
                    |[i, j]| {
                        let (a, b) = (self.value(i), other.value(j));
                        *left = left.saturating_sub(COMPARED.saturating_mul(carried::size(&a)));
                        *left == 0 || carried::same(&a, &b)
                    },
                );
            }
            (Data::Score(a), Data::Score(b)) => {
                let of = |[i, j]: [usize; 2]| [&a[i], &b[j]].map(Arc::as_ptr);
                same = once(lanes, of, |[i, j]| {
                    let Some(rows) = a[i].beside(&b[j]) else {
                        return false;
                    };
                    rows.iter().all(|[a, b]| {
                        let all: Vec<[usize; 2]> = (0..a.len()).map(|k| [k, k]).collect();
                        !a.same(b, &all, what, left).contains(&false)
                    })
                });
            }
            (Data::Function(_) | Data::TexelPlace(_), _) => {
                unreachable!("no cell holds a function, and none here the place of a texel")
            }
            _ => unreachable!("the checker gives both one type"),
        }
        same
    }

    /// In each lane the value of `a` where the condition holds there and else that of `b`. A lane
    /// takes the other one where its own is missing: it does not compute, and its value has no
    /// meaning. Where all lanes take one of the two, the parts of a value stay the shared ones they
    /// are.
    pub(crate) fn select(condition: &[bool], a: &Data, b: &Data) -> Data {
        fn pick<T: Clone, V: FromIterator<T>>(condition: &[bool], a: &[T], b: &[T]) -> V {
            let lanes = condition.iter().zip(a.iter().zip(b));
            lanes
                .map(|(&c, (a, b))| if c { a } else { b }.clone())
                .collect()
        }
        fn each(condition: &[bool], a: &[Data], b: &[Data]) -> Vec<Data> {
            let parts = a.iter().zip(b);
            parts.map(|(a, b)| Data::select(condition, a, b)).collect()
        }
        if !condition.contains(&false) {
            return a.clone();
        }
        if !condition.contains(&true) {
            return b.clone();
        }
        match (a, b) {
            (Data::Int(a), Data::Int(b)) => Data::Int(pick(condition, a, b)),
            (Data::Float(a), Data::Float(b)) => Data::Float(pick(condition, a, b)),
            (Data::Bool(a), Data::Bool(b)) => Data::Bool(pick(condition, a, b)),
            (Data::String(a), Data::String(b)) => Data::String(pick(condition, a, b)),
            (Data::Keyword(a), Data::Keyword(b)) => Data::Keyword(pick(condition, a, b)),
            (Data::Function(a), Data::Function(b)) => Data::Function(pick(condition, a, b)),
            (Data::Unit(a), Data::Unit(_)) => Data::Unit(a.clone()),
            (Data::ShowTime(a), Data::ShowTime(b)) => Data::ShowTime(pick(condition, a, b)),
            (Data::Duration(a), Data::Duration(b)) => Data::Duration(pick(condition, a, b)),
            (Data::Civil(of, a), Data::Civil(_, b)) => Data::Civil(*of, pick(condition, a, b)),
            (Data::Id(a), Data::Id(b)) => Data::Id(pick(condition, a, b)),
            (Data::Events(a), Data::Events(b)) => Data::Events(pick(condition, a, b)),
            (Data::Size(a), Data::Size(b)) => Data::Size(pick(condition, a, b)),
            (Data::TexelPlace(a), Data::TexelPlace(b)) => Data::TexelPlace(pick(condition, a, b)),
            (Data::Raster(a), Data::Raster(b)) => Data::Raster(pick(condition, a, b)),
            (Data::Audio(a), Data::Audio(b)) => Data::Audio(pick(condition, a, b)),
            (Data::Layout(a), Data::Layout(b)) => Data::Layout(pick(condition, a, b)),
            (Data::ToWrite(a), Data::ToWrite(b)) => Data::ToWrite(pick(condition, a, b)),
            (Data::OscMessage(a), Data::OscMessage(b)) => Data::OscMessage(pick(condition, a, b)),
            (Data::Score(a), Data::Score(b)) => Data::Score(pick(condition, a, b)),
            (Data::Record(a), Data::Record(b)) => {
                Data::record(&a.names, each(condition, &a.fields, &b.fields), a.lanes)
            }
            (Data::Case(a), Data::Case(b)) => {
                let case: Vec<usize> = pick(condition, &a.case, &b.case);
                let mut numbers = case.clone();
                numbers.sort_unstable();
                numbers.dedup();
                let payloads = numbers.into_iter().map(|number| {
                    let payload = match (a.payload(number), b.payload(number)) {
                        (Some(a), Some(b)) => each(condition, a, b),
                        (one, other) => one.or(other).expect("a lane has the case").clone(),
                    };
                    (number, payload)
                });
                let payloads = payloads.collect();
                Data::of_cases(&a.names, case, payloads)
            }
            (Data::List(_), Data::List(_)) | (Data::Pool(_), Data::Pool(_)) => {
                let lanes = condition.iter().enumerate();
                let pieces = lanes.map(|(lane, &c)| (if c { a } else { b }, lane, 1));
                Data::joined(&pieces.collect::<Vec<Piece<'_>>>())
            }
            _ => unreachable!("the checker gives both one type"),
        }
    }
}

/// A number for this one that is less where it stands before another one: the two zeros have the same, and NaN stands
/// at the end (NUM-17, DATA-22).
fn place_in_order(x: f32) -> i32 {
    match x.is_nan() {
        true => i32::MAX,
        false => {
            let bits = (x + 0.0).to_bits().cast_signed();
            // Of two numbers below zero the one with the greater bits is the lesser one.
            if bits < 0 { i32::MIN - bits } else { bits }
        }
    }
}

/// The values of these parts in one lane.
fn values_of(parts: &[Data], lane: usize) -> Vec<Value> {
    let mut values = Vec::with_capacity(parts.len());
    for part in parts {
        values.push(part.value(lane));
    }
    values
}

/// The value with these names whose parts have these values.
pub(crate) fn named_as(names: &Names, values: Vec<Value>) -> Value {
    let named = |values: Vec<Value>| names.parts.iter().cloned().zip(values).collect();
    match names.of {
        Of::Vector => {
            let of = Vector::named(&names.name).expect("it has the name of its type");
            of.value(values)
        }
        Of::Pair => {
            let Ok(parts) = <[Value; 2]>::try_from(values) else {
                unreachable!("a pair has two parts")
            };
            Value::Pair(Box::new(parts))
        }
        Of::Map => {
            let Some(Value::List(entries)) = values.into_iter().next() else {
                unreachable!("its field is the list of its entries")
            };
            let entries = entries.into_iter().map(|entry| match entry {
                Value::Pair(parts) => <(Value, Value)>::from(*parts),
                _ => unreachable!("an entry is a pair"),
            });
            Value::Map(entries.collect())
        }
        Of::Geometry(geometry) => {
            let Some(Value::List(vertices)) = values.into_iter().next() else {
                unreachable!("its field is the list of its vertices")
            };
            match geometry {
                Geometry::Curve => Value::Curve(vertices),
                Geometry::Mesh => Value::Mesh(vertices),
                Geometry::Anim => Value::Anim(vertices),
            }
        }
        Of::Rasters => Value::Layers(named(values)),
        Of::Named => Value::Record {
            name: names.name.clone(),
            fields: named(values),
        },
    }
}

/// How deep values lie in one another in one that holds these.
fn depth(parts: &[Data]) -> usize {
    parts.iter().map(Data::depth).max().unwrap_or(0) + 1
}

/// Of how many rows of plain values these are made.
fn size(parts: &[Data]) -> usize {
    parts
        .iter()
        .fold(1, |all, part| usize::saturating_add(all, part.size()))
}

impl Data {
    /// Brings these to the CPU, the texels of a raster, for whoever reads them there.
    pub(crate) fn bring(&self) -> Result<(), &'static str> {
        let mut away = Vec::new();
        self.find_away(&mut away);
        Away::bring(&away)
    }

    /// The same in one go for all of these, and for the texels of the rasters in a value of one lane beside them. Where a device
    /// is gone, zeros stand for what lay there.
    pub(crate) fn bring_all<'d>(
        all: impl Iterator<Item = &'d Data>,
        beside: Option<&'d Data>,
    ) -> Result<(), &'static str> {
        let mut away = Vec::new();
        all.for_each(|of| of.find_away(&mut away));
        let done = match beside {
            None => Away::bring(&away),
            Some(value) => {
                let mut away = away.clone();
                value.find_away_in(&[true], &mut away);
                Away::bring(&away)
            }
        };
        if done.is_err() {
            away.iter().for_each(|of| of.is_none());
        }
        done
    }

    /// These numbers, or vectors of them, which the CPU has by now, without what gave them.
    pub(crate) fn as_the_cpu_has_it(&self) -> Data {
        match self {
            Data::Record(of) => {
                let fields = of.fields.iter().map(Data::as_the_cpu_has_it);
                Data::record(of.names(), fields.collect(), self.len())
            }
            of => of.here().clone(),
        }
    }

    /// Whether these texels are numbers, or vectors of them.
    pub(crate) fn is_of_numbers(&self) -> bool {
        match self {
            Data::Away(of) => of.cases.is_none(),
            Data::Record(of) => {
                of.names().of == Of::Vector && of.fields.iter().all(Data::is_of_numbers)
            }
            of => of.kind().is_some(),
        }
    }

    /// Whether these texels are numbers of which the CPU has none yet, or only as they came from a file or a camera.
    pub(crate) fn is_away(&self) -> bool {
        match self {
            Data::Away(of) => of.here.get().is_none(),
            Data::Record(of) => !of.fields.is_empty() && of.fields.iter().all(Data::is_away),
            _ => false,
        }
    }

    /// Whether the CPU asks the device that computed these texels for some of them alone, as it does now, and not for all.
    pub(crate) fn gives_some(&self) -> bool {
        match self {
            Data::Away(of) if of.here.get().is_none() && !of.there.as_any().is::<Channel>() => {
                of.asked.fetch_add(1, Relaxed) < ASKED
            }
            Data::Record(of) => !of.fields.is_empty() && of.fields.iter().all(Data::gives_some),
            _ => false,
        }
    }

    /// Finds what of these texels lies on a device or came from outside.
    fn find_away<'d>(&'d self, away: &mut Vec<&'d Away>) {
        match self {
            Data::Away(of) => away.push(of),
            Data::Record(of) => of.fields.iter().for_each(|part| part.find_away(away)),
            Data::Case(of) => {
                let parts = of.payloads.iter().flat_map(|(_, payload)| payload);
                parts.for_each(|part| part.find_away(away));
            }
            _ => {}
        }
    }

    /// Brings the texels of the rasters in the values of these lanes to the CPU, for whoever takes their
    /// [`Data::value`]. Columns share the elements of their lists: each is asked for once, and those of no
    /// list here stay.
    pub(crate) fn bring_in(&self, lanes: &[bool]) -> Result<(), &'static str> {
        let mut away = Vec::new();
        self.find_away_in(lanes, &mut away);
        Away::bring(&away)
    }

    /// Whether texels of the rasters in the values of these lanes lie on a device or came from outside, also those that the
    /// CPU has as well.
    pub(crate) fn has_away(&self, lanes: &[bool]) -> bool {
        let mut away = Vec::new();
        self.find_away_in(lanes, &mut away);
        !away.is_empty()
    }

    fn find_away_in<'d>(&'d self, lanes: &[bool], away: &mut Vec<&'d Away>) {
        if !self.holds_rasters() {
            return;
        }
        let mut of_lists = |of: &'d Lists| of.of.find_away_in(&of.elements_of(lanes), away);
        match self {
            Data::List(of) => of_lists(of),
            Data::Pool(of) => of_lists(&of.values),
            Data::Raster(of) => {
                let of = of.iter().zip(lanes).filter(|&(_, &here)| here);
                of.for_each(|(raster, _)| raster.texels().find_away(away));
            }
            Data::Record(of) => {
                let parts = of.fields.iter();
                parts.for_each(|part| part.find_away_in(lanes, away));
            }
            Data::Case(of) => {
                for (number, payload) in &of.payloads {
                    let cases = of.case.iter().zip(lanes);
                    let lanes: Vec<bool> =
                        cases.map(|(case, &here)| here && case == number).collect();
                    let parts = payload.iter();
                    parts.for_each(|part| part.find_away_in(&lanes, away));
                }
            }
            Data::Score(of) => {
                let of = of.iter().zip(lanes).filter(|&(_, &here)| here);
                let clips = of.flat_map(|(score, _)| score.pieces());
                clips.for_each(|clips| clips.find_away_in(&vec![true; clips.len()], away));
            }
            _ => {}
        }
    }

    /// Whether there are rasters among its values or in them.
    fn holds_rasters(&self) -> bool {
        match self {
            Data::Raster(_) => true,
            Data::Record(of) => of.fields.iter().any(Data::holds_rasters),
            Data::Case(of) => {
                let mut parts = of.payloads.iter().flat_map(|(_, payload)| payload);
                parts.any(Data::holds_rasters)
            }
            Data::List(of) => of.of.holds_rasters(),
            Data::Pool(of) => of.values.of.holds_rasters(),
            Data::Score(of) => of
                .iter()
                .any(|score| score.pieces().any(Data::holds_rasters)),
            _ => false,
        }
    }

    /// Whether the value in this lane is of so few parts that it can be taken and compared in every tick: no raster,
    /// no pool, no events and none that is kept as a whole, and of its elements no more than `left`, which are counted down.
    pub(crate) fn is_of_few(&self, lane: usize, left: &mut usize) -> bool {
        match self {
            Data::Raster(_)
            | Data::Away(_)
            | Data::Pool(_)
            | Data::Audio(_)
            | Data::Layout(_)
            | Data::ToWrite(_)
            | Data::OscMessage(_) => false,
            // Those of one tick are not there in the next.
            Data::Events(of) => of[lane].values.is_empty(),
            Data::Record(of) => of.fields.iter().all(|part| part.is_of_few(lane, left)),
            Data::Case(of) => {
                let mut payloads = of.payloads.iter();
                let payload = payloads.find(|(number, _)| *number == of.case[lane]);
                payload.is_none_or(|(_, of)| of.iter().all(|part| part.is_of_few(lane, left)))
            }
            Data::List(of) => {
                let (begin, length) = of.spans[lane];
                let Some(rest) = left.checked_sub(length) else {
                    return false;
                };
                *left = rest;
                (begin..begin + length).all(|lane| of.of.is_of_few(lane, left))
            }
            Data::Score(of) => {
                let Some(rest) = left.checked_sub(of[lane].len()) else {
                    return false;
                };
                *left = rest;
                let mut clips = of[lane].pieces();
                clips.all(|of| (0..of.len()).all(|lane| of.is_of_few(lane, left)))
            }
            _ => true,
        }
    }

    /// Texels as they lie on the CPU, once they were brought there.
    pub(crate) fn here(&self) -> &Data {
        match self {
            Data::Away(of) => of.here.get().expect("whoever reads them brings them"),
            of => of,
        }
    }

    /// Whether these texels of a raster lie on a device, all of them, also where the CPU has asked for them.
    pub(crate) fn lies_there(&self) -> bool {
        let mut away = Vec::new();
        self.find_away(&mut away);
        !away.is_empty() && !away.iter().any(|of| of.there.as_any().is::<Channel>())
    }

    /// The type of the texels, where they are numbers, `Bool` or the numbers of cases.
    pub(crate) fn kind(&self) -> Option<Kind> {
        match self {
            Data::Int(_) => Some(Kind::Int),
            Data::Float(_) => Some(Kind::Float),
            Data::Bool(_) => Some(Kind::Bool),
            Data::Away(of) => Some(of.there.kind()),
            _ => None,
        }
    }

    /// The numbers of cases, or of keywords, as a kernel gives them.
    pub(crate) fn numbers_of_cases(&self) -> Vec<usize> {
        let Data::Int(numbers) = self else {
            unreachable!("the number of a case or of a keyword is an Int")
        };
        let numbers = numbers.iter().map(|&n| usize::try_from(n));
        numbers
            .map(|n| n.expect("no case has a number below 0"))
            .collect()
    }

    /// The texels at these places of a raster.
    pub(crate) fn part(&self, texels: Range<usize>) -> Data {
        match self.here() {
            Data::Int(of) => Data::Int(Row::from(&of[texels])),
            Data::Float(of) => Data::Float(Row::from(&of[texels])),
            Data::Bool(of) => Data::Bool(Row::from(&of[texels])),
            Data::Record(of) => {
                let fields = of.fields.iter().map(|field| field.part(texels.clone()));
                Data::record(&of.names, fields.collect(), texels.len())
            }
            of => of.pick(&texels.collect::<Vec<_>>()),
        }
    }

    /// Of each of these raster texels the one at its place, and where there is none the neutral value: 0 for
    /// numbers and vectors, `false` and the first case of an enum, of a record each field so (RASTER-44,
    /// RASTER-69).
    pub(crate) fn texels_at(rasters: &[&Data], at: &[Option<usize>]) -> Data {
        fn each<T: Copy + Default, V: FromIterator<T>>(
            rasters: &[&Data],
            at: &[Option<usize>],
            texels: impl Fn(&Data) -> &[T],
        ) -> V {
            let lanes = rasters.iter().zip(at);
            let of = |(raster, at): (&&Data, &Option<usize>)| at.map(|at| texels(raster)[at]);
            lanes.map(|lane| of(lane).unwrap_or_default()).collect()
        }
        const ONE_TYPE: &str = "the checker gives the rasters one type";
        let rasters: Vec<&Data> = rasters.iter().map(|of| of.here()).collect();
        let rasters = &rasters[..];
        match rasters.first() {
            Some(Data::Int(_)) => Data::Int(each(rasters, at, |of| match of {
                Data::Int(of) => of,
                _ => unreachable!("{ONE_TYPE}"),
            })),
            Some(Data::Float(_)) => Data::Float(each(rasters, at, |of| match of {
                Data::Float(of) => of,
                _ => unreachable!("{ONE_TYPE}"),
            })),
            Some(Data::Bool(_)) => Data::Bool(each(rasters, at, |of| match of {
                Data::Bool(of) => of,
                _ => unreachable!("{ONE_TYPE}"),
            })),
            Some(Data::Case(first)) => {
                let cases = each(rasters, at, |of| match of {
                    Data::Case(of) => &of.case,
                    _ => unreachable!("{ONE_TYPE}"),
                });
                Data::without_payload(&first.names, cases)
            }
            Some(Data::Record(first)) => {
                let fields = (0..first.fields.len()).map(|k| {
                    let fields: Vec<&Data> = rasters.iter().map(|of| &of.fields()[k]).collect();
                    Data::texels_at(&fields, at)
                });
                Data::record(&first.names, fields.collect(), at.len())
            }
            _ => unreachable!("a texel is made of numbers, Bool and cases (RASTER-90)"),
        }
    }

    /// The values of an enum whose cases have no payload.
    pub(crate) fn without_payload(names: &Arc<Names>, cases: Vec<usize>) -> Data {
        let numbers: BTreeSet<usize> = cases.iter().copied().collect();
        let payloads = numbers.into_iter().map(|number| (number, Vec::new()));
        Data::of_cases(names, cases, payloads.collect())
    }

    /// The texels of a raster that a kernel reads.
    pub(crate) fn slice(&self) -> Slice<'_> {
        match self {
            Data::Int(of) => Slice::Int(of),
            Data::Float(of) => Slice::Float(of),
            Data::Bool(of) => Slice::Bool(of),
            Data::Away(of) => Slice::There(&of.there),
            _ => unreachable!("a kernel reads numbers and Bool"),
        }
    }

    /// The same for the CPU: numbers and `Bool` that it has brought from a device it reads here.
    pub(crate) fn slice_here(&self) -> Slice<'_> {
        match self {
            Data::Away(of) => match of.here.get() {
                Some(here) if of.cases.is_none() => here.slice(),
                _ => self.slice(),
            },
            _ => self.slice(),
        }
    }
}

/// A size: how many texels in each of its two or three directions (RASTER-04).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Extent {
    /// The sides, 0 where there is no third one.
    sides: [u32; 3],
}

impl Extent {
    /// A size of these two or three sides, each at least 1.
    pub(crate) fn of(sides: &[u32]) -> Extent {
        let mut all = [0; 3];
        all[..sides.len()].copy_from_slice(sides);
        Extent { sides: all }
    }

    pub(crate) fn sides(&self) -> &[u32] {
        let volume = self.sides[2] > 0;
        &self.sides[..if volume { 3 } else { 2 }]
    }

    /// How many texels a raster of this size has.
    pub(crate) fn texels(&self) -> u128 {
        self.sides().iter().map(|&side| u128::from(side)).product()
    }
}

/// The place `p` of a texel that the delegate of a `generate` gets (RASTER-09).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct TexelPlace {
    /// The size of the raster.
    pub(crate) size: Extent,
    /// Which texel it is in each direction, counted from 0 (RASTER-10).
    pub(crate) texel: [u32; 3],
}

/// A raster (RASTER-01).
#[derive(Clone, Debug)]
pub(crate) struct Raster {
    pub(crate) size: Extent,
    /// Its texels in the order of [`Value::Raster`], or those of which it has a field.
    whole: Arc<Data>,
    /// What is known of `whole` and of its fields. All that share the texels share it.
    known: Arc<Mutex<Vec<Arc<Known>>>>,
    /// The numbers of the fields that lead to its own texels, one in the other.
    fields: Vec<usize>,
    /// What tells it from another one with the same texels, such as the one that a swap found in a cell from what a `prev`
    /// has read there (SWAP-64).
    other: Option<Arc<()>>,
    /// The tick in which a cell held it for the first time. What stands (INCR-06) gives in each tick the texels of the
    /// one before, but another raster, as if it had been computed.
    laid: Option<u64>,
}

/// What takes a look at every texel of a raster, or of a field of them, and is the same whoever asks: once someone has,
/// it stands here.
#[derive(Debug, Default)]
pub(crate) struct Known {
    fields: Vec<usize>,
    /// Whether every number is finite.
    pub(crate) is_finite: OnceLock<bool>,
    /// Whether a part lies there that was never finite in a cell.
    pub(crate) has_never: OnceLock<bool>,
    /// The raster that stands for it as a start value (FINITE-15).
    pub(crate) start: OnceLock<Raster>,
    /// Said of colours with a number that binary16 does not hold, which only the grey of a film without pictures has.
    pub(crate) is_finer: OnceLock<()>,
    /// What cells have taken of it without a question to the device that has it.
    gave: Mutex<Given>,
}

/// Rasters by the place of their texels.
#[derive(Debug, Default)]
struct Given {
    of: HashMap<usize, Identity>,
    /// Once there are so many, those go that nobody holds any more.
    room: usize,
}

impl Known {
    /// Whether a cell that holds this one has taken it of the raster of which this is known.
    pub(crate) fn gave(&self, held: &Raster) -> bool {
        let gave = self.gave.lock().unwrap_or_else(PoisonError::into_inner);
        let given = gave.of.get(&held.place());
        given.is_some_and(|of| of.has_the_texels_of(held))
    }

    /// A cell takes this one.
    pub(crate) fn gives(&self, taken: &Raster) {
        let mut gave = self.gave.lock().unwrap_or_else(PoisonError::into_inner);
        if gave.of.len() >= gave.room {
            gave.of.retain(|_, of| !of.is_gone());
            gave.room = (2 * gave.of.len()).max(8);
        }
        gave.of.insert(taken.place(), taken.identity());
    }
}

/// Which raster it is, whatever texels it has. It does not hold on to them.
#[derive(Clone, Debug)]
pub(crate) struct Identity {
    whole: Weak<Data>,
    fields: Vec<usize>,
    other: Option<Weak<()>>,
    laid: Option<u64>,
}

impl Identity {
    /// Whether nothing holds it any more.
    pub(crate) fn is_gone(&self) -> bool {
        self.whole.strong_count() == 0
    }

    /// Whether that one has the same texels in the same memory, be it another one or not.
    pub(crate) fn has_the_texels_of(&self, raster: &Raster) -> bool {
        std::ptr::eq(self.whole.as_ptr(), Arc::as_ptr(&raster.whole))
            && self.fields == raster.fields
    }

    pub(crate) fn is(&self, raster: &Raster) -> bool {
        let is_no_other = match (&self.other, &raster.other) {
            (None, None) => true,
            (Some(one), Some(other)) => std::ptr::eq(one.as_ptr(), Arc::as_ptr(other)),
            _ => false,
        };
        std::ptr::eq(self.whole.as_ptr(), Arc::as_ptr(&raster.whole))
            && self.fields == raster.fields
            && self.laid == raster.laid
            && is_no_other
    }
}

impl Raster {
    /// What stands in a lane that computes none.
    pub(crate) fn none() -> Raster {
        Raster::new(Extent::default(), Arc::new(Data::Int(Row::default())))
    }

    /// Its size alone.
    pub(crate) fn without_texels(&self) -> Raster {
        Raster {
            size: self.size,
            ..Raster::none()
        }
    }

    /// One that has just been computed.
    pub(crate) fn new(size: Extent, texels: Arc<Data>) -> Raster {
        Raster {
            size,
            whole: texels,
            known: Arc::default(),
            fields: Vec::new(),
            other: None,
            laid: None,
        }
    }

    /// Which one it is.
    pub(crate) fn identity(&self) -> Identity {
        Identity {
            whole: Arc::downgrade(&self.whole),
            fields: self.fields.clone(),
            other: self.other.as_ref().map(Arc::downgrade),
            laid: self.laid,
        }
    }

    /// Where its texels lie, as long as someone holds them.
    fn place(&self) -> usize {
        Arc::as_ptr(&self.whole).addr()
    }

    /// One that has just been computed and has the same texels.
    pub(crate) fn computed_again(&self) -> Raster {
        Raster {
            other: None,
            laid: None,
            ..self.clone()
        }
    }

    /// Another one with the same texels.
    pub(crate) fn as_another(&self) -> Raster {
        Raster {
            other: Some(Arc::new(())),
            laid: None,
            ..self.clone()
        }
    }

    /// The same with each texel in its format (RASTER-50).
    pub(crate) fn held(size: Extent, texels: Data) -> Raster {
        let texels = in_format(texels, &vec![true; size.texels() as usize]);
        Raster::new(size, Arc::new(texels))
    }

    /// The raster of the field of this number of each texel.
    pub(crate) fn part(&self, field: usize) -> Raster {
        let mut part = self.clone();
        part.fields.push(field);
        part
    }

    /// Its texels in the order of [`Value::Raster`].
    pub(crate) fn texels(&self) -> &Data {
        let fields = self.fields.iter();
        fields.fold(&*self.whole, |of, &field| &of.fields()[field])
    }

    /// What is known of its texels, and the place for what someone finds out about them.
    pub(crate) fn known(&self) -> Arc<Known> {
        let mut all = self.known.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(known) = all.iter().find(|known| known.fields == self.fields) {
            return Arc::clone(known);
        }
        let known = Arc::new(Known {
            fields: self.fields.clone(),
            ..Known::default()
        });
        all.push(Arc::clone(&known));
        known
    }

    /// Whether both have the same texels, in one place of the memory.
    pub(crate) fn is_one_with(&self, other: &Raster) -> bool {
        self.size == other.size && std::ptr::eq(self.texels(), other.texels())
    }

    /// What holds its texels. As long as someone has it, they lie where they are.
    pub(crate) fn holder(&self) -> &Arc<Data> {
        &self.whole
    }
}

/// A function value (FN-05): its code, which is fixed by the text, and where it stands: there it
/// takes what it captures (FN-03) and reads its context (FN-04, FN-16).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Function {
    pub(crate) origin: Origin,
    /// The lane it stands in, in its instance.
    pub(crate) lane: usize,
}

/// What two function values have in common that one instance can compute.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct Origin {
    /// The `fn`, or the name of a `defop` or a method as a value (FN-16).
    pub(crate) node: usize,
    /// The instance it stands in.
    pub(crate) instance: usize,
    /// The context of `(entered?)` there: the branch and the `every-when`, each with its
    /// instance.
    pub(crate) branch: Option<(usize, usize)>,
    pub(crate) reader: Option<(usize, usize)>,
    /// The innermost `every-when` in whose body it stands, for `tick-dt` (EVERY-07).
    pub(crate) slower: Option<(usize, usize)>,
}

/// So many lanes, of which the new ones do not compute.
fn resized(lanes: &[bool], many: usize) -> Mask {
    let new = std::iter::repeat_n(false, many.saturating_sub(lanes.len()));
    lanes.iter().copied().take(many).chain(new).collect()
}

/// A column with its mask.
#[derive(Clone, Debug)]
pub(crate) struct Column {
    pub(crate) data: Data,
    /// The lanes that compute. An operator leaves the others alone, so that what a branch does that
    /// does not run has no effect on the run (IF-02).
    pub(crate) active: Mask,
}

impl Column {
    /// A column over these lanes.
    pub(crate) fn new(data: Data, active: impl Into<Mask>) -> Column {
        Column {
            data,
            active: active.into(),
        }
    }

    /// One value in each of these lanes, where these are the types that the program defines.
    pub(crate) fn of(value: &Value, active: &[bool], types: &[Defined]) -> Column {
        Column::new(Data::of(value, active.len(), types), active)
    }

    /// A column with a lane for each entry of `lanes`: the value and the masks that this one has in
    /// the lane the entry names.
    pub(crate) fn over(&self, lanes: &[usize]) -> Column {
        let mask = |mask: &[bool]| lanes.iter().map(|&lane| mask[lane]).collect();
        Column {
            data: self.data.pick(lanes),
            active: mask(&self.active),
        }
    }

    /// In each lane the value of `a` where the condition holds there and else that of `b`, in the
    /// lanes of `active`. A branch that no lane takes is not computed and has no column.
    pub(crate) fn select(
        condition: &[bool],
        a: Option<&Column>,
        b: Option<&Column>,
        active: &[bool],
    ) -> Column {
        let data = match (a, b) {
            (Some(a), Some(b)) => Data::select(condition, &a.data, &b.data),
            // A lane whose branch is not computed does not compute; it takes a value of no
            // meaning.
            (one, other) => one.or(other).expect("a lane takes a branch").data.clone(),
        };
        Column::new(data, active)
    }

    /// So many lanes, of which the new ones do not compute.
    pub(crate) fn grow(&mut self, lanes: usize) {
        self.data.grow(lanes);
        if self.active.len() != lanes {
            self.active = resized(&self.active, lanes);
        }
    }

    /// The same column for whoever computes in these lanes.
    pub(crate) fn in_lanes(column: &Arc<Column>, active: &Mask) -> Arc<Column> {
        match column.active == *active {
            true => Arc::clone(column),
            false => Arc::new(Column {
                active: active.clone(),
                ..Column::clone(column)
            }),
        }
    }

    /// The same once a cell holds it from this tick on ([`Data::laid`]).
    pub(crate) fn laid(self: Arc<Column>, tick: u64) -> Arc<Column> {
        match self.data.laid(tick) {
            Some(data) => Arc::new(Column {
                data,
                ..Arc::unwrap_or_clone(self)
            }),
            None => self,
        }
    }

    /// Takes over the lanes of `new` that compute; the others keep what they hold (PREV-03).
    pub(crate) fn keep(cell: &mut Option<Column>, new: Column) {
        match cell {
            None => *cell = Some(new),
            Some(old) => old.take_over(new),
        }
    }

    /// The same where others may read the two, as well.
    pub(crate) fn keep_in(cell: &mut Arc<Column>, new: Arc<Column>) {
        match cell.is_behind(&new) {
            true => *cell = new,
            false => Arc::make_mut(cell).take_over(Arc::unwrap_or_clone(new)),
        }
    }

    /// Whether nothing of it is left beside the new one.
    fn is_behind(&self, new: &Column) -> bool {
        new.active.len() >= self.active.len() && !new.active.contains(&false)
    }

    fn take_over(&mut self, mut new: Column) {
        if self.is_behind(&new) {
            *self = new;
            return;
        }
        // What a `for-each` computes can get more lanes while a tick runs.
        let lanes = self.active.len().max(new.active.len());
        self.grow(lanes);
        new.grow(lanes);
        let active = self.active.iter().zip(&*new.active);
        let active: Vec<bool> = active.map(|(&a, &b)| a || b).collect();
        *self = Column::select(&new.active, Some(&new), Some(self), &active);
    }

    /// The lanes that compute, to turn them on or off.
    pub(crate) fn lanes_mut(&mut self) -> &mut [bool] {
        self.active.to_mut()
    }

    /// How much the value in one lane is once it is written out.
    pub(crate) fn size(&self, lane: usize) -> usize {
        self.data.sizes()[lane]
    }

    /// How much its values are, written out in each lane that computes.
    pub(crate) fn written(&self) -> usize {
        let sizes = self.data.sizes().into_iter().zip(&*self.active);
        let sizes = sizes.filter(|(_, active)| **active);
        sizes.fold(0, |all, (size, _)| all.saturating_add(size))
    }

    /// Brings the texels of the rasters in the lanes that compute to the CPU.
    pub(crate) fn bring(&self) -> Result<(), &'static str> {
        self.data.bring_in(&self.active)
    }

    /// The value in one lane.
    pub(crate) fn value(&self, lane: usize) -> Value {
        self.data.value(lane)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// ADR-0053 sentence 5: a column has its mask over its lanes, and one more lane does not compute.
    #[test]
    fn a_column_has_a_mask_for_each_lane() {
        let values = Data::Float(vec![1.0, f32::INFINITY].into());
        let mut column = Column::new(values, vec![true, false]);
        assert_eq!(*column.active, [true, false]);
        column.grow(3);
        assert_eq!(*column.active, [true, false, false]);
    }

    /// DATA-22: NaN stands behind every other `Float`, also in a part of a key, and two of them stand at one place; so do
    /// the two zeros (NUM-17).
    #[test]
    fn nan_stands_behind_every_other_float() {
        let floats =
            || Data::Float(vec![f32::NAN, f32::MAX, -0.0, -f32::NAN, 0.0, f32::MIN].into());
        assert_eq!(floats().ranks(), [3, 2, 1, 3, 1, 0]);
        let names = Arc::new(Names {
            name: String::from("Key"),
            parts: vec![String::from("a"), String::from("b")],
            of: Of::Named,
        });
        let fields = vec![Data::Int(vec![1, 1, 0, 0, 2, 2].into()), floats()];
        assert_eq!(Data::record(&names, fields, 6).ranks(), [3, 2, 0, 1, 5, 4]);
    }

    /// PREV-03: a cell keeps what it holds in a lane that does not compute, and takes over the
    /// others.
    #[test]
    fn a_cell_keeps_the_lanes_that_do_not_compute() {
        let mut cell = None;
        Column::keep(
            &mut cell,
            Column::new(Data::Int(vec![1, 2].into()), vec![true, false]),
        );
        Column::keep(
            &mut cell,
            Column::new(Data::Int(vec![3, 4].into()), vec![false, true]),
        );
        let cell = cell.expect("it holds");
        assert!(matches!(cell.data, Data::Int(held) if held[..] == [1, 4]));
        assert_eq!(cell.active[..], [true, true]);
    }

    /// ADR-0053 sentence 5: what many lanes share is copied once and not once for each lane, and
    /// what a few lanes take out of long rows is copied without the rest.
    #[test]
    fn shared_elements_are_copied_once() {
        let row = |of: std::ops::Range<i32>| Arc::new(Data::Int(of.collect()));
        let lists = |of: &Arc<Data>, spans: &[(usize, usize)]| Lists {
            spans: spans.to_vec(),
            of: Arc::clone(of),
        };
        let (a, b) = (row(0..100), row(100..200));
        let element = |of: &Lists, lane: usize, at: usize| match &*of.of {
            Data::Int(all) => all[of.spans[lane].0 + at],
            _ => unreachable!("numbers"),
        };
        let shared = lists(&a, &[(0, 100); 50]);
        let one = Lists::joined(&[(&shared, 0, 50), (&shared, 7, 9)]);
        assert!(Arc::ptr_eq(&one.of, &a));
        assert_eq!(one.spans.len(), 59);

        let other = lists(&b, &[(10, 90); 50]);
        let both = Lists::joined(&[(&shared, 0, 50), (&other, 0, 50)]);
        assert_eq!(both.of.len(), 200);
        assert_eq!((element(&both, 49, 3), element(&both, 50, 3)), (3, 113));

        let short = lists(&b, &[(10, 2)]);
        let few = Lists::joined(&[(&lists(&a, &[(5, 1)]), 0, 1), (&short, 0, 1)]);
        assert_eq!(few.of.len(), 3);
        assert_eq!((element(&few, 0, 0), element(&few, 1, 1)), (5, 111));
    }
}
