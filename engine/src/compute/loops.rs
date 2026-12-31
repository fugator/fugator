//! Loops and lists in a GPU body as steps of its kernel ([`super::kernel`]).
//!
//! No kernel holds a list. What goes over one computes each element in the round that comes to it: a
//! list is only the way there, from the place in a `range` or in a list from outside through each
//! `for-each`, `filter` and `bounded` ([`Move`]). So a list that two loops go over is computed twice, and
//! no texel needs memory for the elements it has.
//!
//! A `fold`, an `iterate`, an `iterate-until` and an aggregate are loops of the kernel. What they keep
//! from round to round are the states of the loop, one for each number or `Bool` in the value. The CPU
//! computes a list before it goes over it; here an element that it computes counts as needed in its
//! round, whether or not anyone reads it, so that both stop at the same (IF-02). A list that
//! is handed on where maybe no one goes over it has a loop of its own for that.

use std::sync::Arc;

use super::held::{Among, Held, What};
use super::kernel::{At, Builder, Callee, NO_KERNEL, Round};
use super::outside::Shape;
use crate::collection::Operation;
use crate::effect::SIGNATURES;
use crate::kernel::{Field, Kind, Scalar, Step, Words};
use crate::library::Head;
use crate::op::Op;
use crate::reading::Edge;

/// In how many loops a step lies at most. The language of the shaders has room for some hundred blocks
/// in one another. On a device, where each loop makes a round, `MOST_MADE` ends it before.
const DEEPEST: usize = 32;

/// What is known of the value of a step.
#[derive(Clone, Copy)]
pub(super) struct Fact {
    /// The 0 or the `false` of its type.
    zero: Scalar,
    /// An `Int` than which it is not larger in this tick, where the text or a value from outside says
    /// one.
    most: Option<i32>,
    /// One that the text alone says, and so holds in every tick.
    ever: Option<i32>,
    /// Whether something hangs on it who needs it: a mark stands behind it.
    pub(super) counts: bool,
}

/// A list, or a `Seq`, in a GPU body.
pub(super) struct List {
    /// How the element of a round comes about: each move takes elements from a stack and puts one
    /// there, and the last one leaves the element.
    moves: Vec<Move>,
    /// The steps of the lengths of what its elements are read from: a loop over it has so many
    /// rounds that it comes to the end of the longest.
    lengths: Vec<usize>,
    /// Whether a `filter` takes elements out of it.
    pub(super) has_gaps: bool,
    /// Whether it is a pool on the GPU, so that an aggregate over it gives a value there (GPU-61).
    is_on_the_gpu: bool,
}

impl List {
    pub(super) fn lengths(&self) -> &[usize] {
        &self.lengths
    }
}

#[derive(Clone)]
pub(super) enum Move {
    /// The element at the place of the round.
    Source(Source),
    /// From here on a round comes to the place that is left when its own is divided by this step, so
    /// that a list of this length begins again at its end (EACH-10).
    Around(usize),
    /// From here on a round comes to the place that an element has among those that are there, so that a
    /// list goes beside one with gaps: the element so many before the last one.
    Beside(usize),
    /// Up to here.
    Straight,
    /// Of the last two the first one, where this step holds, else the second.
    Choose(usize),
    /// What this `for-each` gives for as many elements as it has collections. That of the collection with
    /// this number lies before the others.
    Each(At, usize, usize),
    /// A `filter` with this function.
    Filter(Callee),
    /// A `bounded` with this step.
    Bounded(usize),
    /// As a cell with a guard takes a start value ([`Builder::as_a_start`]).
    Start,
}

impl List {
    /// Whether both are lists from outside that are made of the same steps and rasters.
    pub(super) fn is_like(&self, other: &List) -> bool {
        let ([Move::Source(a)], [Move::Source(b)]) = (&self.moves[..], &other.moves[..]) else {
            return false;
        };
        let (
            Of::Outside {
                of,
                begin,
                places,
                start: None,
            },
            Of::Outside {
                of: other_of,
                begin: other_begin,
                places: other_places,
                start: None,
            },
        ) = (&a.of, &b.of)
        else {
            return false;
        };
        of.is_like(other_of)
            && (begin, places, a.length) == (other_begin, other_places, b.length)
            && (&self.lengths, self.has_gaps, self.is_on_the_gpu)
                == (&other.lengths, other.has_gaps, other.is_on_the_gpu)
    }
}

impl Move {
    /// Whether it takes an element as it lies there, or one of two such.
    fn only_reads(&self) -> bool {
        matches!(self, Move::Source(_) | Move::Choose(_) | Move::Start)
    }
}

/// The condition with which the last of these moves takes one of two lists, and the moves of both; none where they are no
/// such choice, or more than reading lies in one.
fn choice(moves: &[Move]) -> Option<(usize, [&[Move]; 2])> {
    let [rest @ .., Move::Choose(condition)] = moves else {
        return None;
    };
    if !rest.iter().all(Move::only_reads) {
        return None;
    }
    // How many lists are still to come, the last one first.
    let mut missing = 1;
    let begin = rest.iter().rposition(|of| {
        match of {
            Move::Source(_) => missing -= 1,
            Move::Choose(_) => missing += 1,
            _ => {}
        }
        missing == 0
    });
    let (first, second) = rest.split_at(begin.expect("it takes one of two"));
    Some((*condition, [first, second]))
}

impl List {
    /// The list of these moves, which only read.
    fn that_reads(moves: Vec<Move>) -> List {
        let lengths = moves.iter().filter_map(|of| match of {
            Move::Source(source) => Some(source.length),
            _ => None,
        });
        List {
            lengths: lengths.collect(),
            moves,
            has_gaps: false,
            is_on_the_gpu: false,
        }
    }
}

#[derive(Clone)]
pub(super) struct Source {
    of: Of,
    length: usize,
}

impl Source {
    /// The same, whose elements are of the shape that this makes of theirs.
    fn made_of(&self, shape: impl FnOnce(Arc<Shape>) -> Shape) -> Move {
        let of = match &self.of {
            Of::Place => Of::Place,
            Of::Outside {
                of,
                begin,
                places,
                start,
            } => Of::Outside {
                of: Arc::new(shape(Arc::clone(of))),
                begin: *begin,
                places: *places,
                start: start.clone(),
            },
        };
        Move::Source(Source {
            of,
            length: self.length,
        })
    }
}

#[derive(Clone)]
enum Of {
    /// Its place: a `range`.
    Place,
    /// What stands there in a list from outside, or in a pool.
    Outside {
        of: Arc<Shape>,
        /// The step of the place of its first element, where others have theirs in the same rasters.
        begin: Option<usize>,
        /// Of a pool the raster of the numbers of its places.
        places: Option<usize>,
        /// The start value, where a part of these was never finite: its element at the same place has that part.
        start: Option<Arc<Source>>,
    },
}

/// An element in a round.
#[derive(Clone)]
struct Element {
    held: Held,
    /// The step that says whether there is one, none where there always is.
    is_there: Option<usize>,
    /// The step of its place among those that are there, once something asks for it.
    place: Option<usize>,
    /// The step of the number of the place where it stands in a pool, none for that of a list: that is
    /// its index (COLL-17).
    in_a_pool: Option<usize>,
}

/// A loop that is being written.
pub(super) struct Making {
    /// Its number among the rounds, and that of the one around it.
    round: usize,
    around: usize,
    /// The step that begins it.
    begin: usize,
    /// For each state the step of its value in a round, and that of the value it gets for the next
    /// one, where it is another. The first state is the number of the round.
    states: Vec<(usize, Option<usize>)>,
    /// What each round computes, whether or not anyone reads it.
    also: Vec<usize>,
    /// How many rounds it makes at most: in every tick, where the text says so, else in this one.
    most: u64,
    /// How many steps texels made before it ([`Builder::made`]).
    made: u64,
    /// Whether it goes over one list only, and ends where that does.
    ends_with_it: bool,
    does: Does,
    moves: std::vec::IntoIter<Move>,
    /// The places in the lists that are read in a circle, around the next move.
    at: Vec<usize>,
    elements: Vec<Element>,
    /// The nodes it waits for: a key and the body of a `for-each`, or that of a function.
    pub(super) waits: Vec<At>,
    /// What it waits for is there: what it does with it.
    then: Then,
}

/// Where a loop goes on once the nodes are there that it waits for.
#[derive(Clone, Copy)]
enum Then {
    /// It has not begun.
    Begin,
    /// They are what a `for-each` gives for the last element.
    Each,
    /// It is whether a `filter` keeps the last element.
    Filter,
    /// It is whether an `iterate-until` is done; it makes at most so many rounds.
    Until(usize),
    /// It is the value of the next round.
    Step,
}

/// What a loop does in a round.
pub(super) enum Does {
    /// This function gives the next value: `fold`, `iterate` and `iterate-until`.
    Step(Box<Stepping>),
    /// An aggregate, of a `Float` or not, and whether over a pool on the GPU.
    Aggregate {
        of: Operation,
        float: bool,
        is_on_the_gpu: bool,
        over_nothing: OverNothing,
    },
    /// Whether an element equals this value (DATA-34).
    Contains(Held),
    /// The elements are computed, no more.
    Nothing,
}

/// The function that gives the next value of a loop, and that value.
pub(super) struct Stepping {
    step: Callee,
    /// Whether it takes an element, or the number of the round.
    of_an_element: bool,
    first: Held,
    /// The value in a round. Its parts are the states after the first one.
    value: Held,
}

/// What an aggregate gives over nothing.
#[derive(Clone)]
pub(super) enum OverNothing {
    /// 0, or as `any` and `all` do (COLL-50).
    Zero,
    /// The value after `:else` (COLL-49).
    Else(Held),
    /// Nothing: the engine stops there for a reason of its own ([`crate::check::Typed::sums_of_anything`]).
    Stop,
}

impl From<Held> for Element {
    /// One that is always there.
    fn from(held: Held) -> Element {
        Element {
            held,
            is_there: None,
            place: None,
            in_a_pool: None,
        }
    }
}

impl<'t> Builder<'_, 't, '_, '_> {
    /// `(range n)` with its `:max`.
    pub(super) fn range(&mut self, n: usize, most: Option<usize>) -> Result<Held, &'static str> {
        let length = self.at_most(n, most)?;
        Ok(source(Of::Place, length, false))
    }

    /// The smaller of a number and of the one after `:max`, if there is one.
    pub(super) fn at_most(&mut self, n: usize, most: Option<usize>) -> Result<usize, &'static str> {
        match most {
            None => Ok(n),
            Some(most) => self.push(Step::Call(Op::Library(Head::Min), vec![n, most])),
        }
    }

    /// `(bounded xs n)`.
    pub(super) fn bounded(&mut self, list: &Held, most: usize) -> Result<Held, &'static str> {
        let list = match list_of(list)? {
            Some(list) => list,
            None => return Ok(What::Unknown.into()),
        };
        self.more_parts(list.moves.len())?;
        let mut moves = list.moves.clone();
        // What nothing computes for each element ends there, also where one of two is taken.
        if moves.iter().all(Move::only_reads) {
            for of in &mut moves {
                if let Move::Source(source) = of {
                    source.length = self.at_most(source.length, Some(most))?;
                    // It gives a list, also of a pool.
                    if let Of::Outside { places, .. } = &mut source.of {
                        *places = None;
                    }
                }
            }
            return Ok(What::List(Arc::new(List::that_reads(moves))).into());
        }
        moves.push(Move::Bounded(most));
        let list = List {
            moves,
            lengths: list.lengths.clone(),
            has_gaps: list.has_gaps,
            // It gives a list.
            is_on_the_gpu: false,
        };
        Ok(What::List(Arc::new(list)).into())
    }

    /// The list with this mark at its length and at each of its elements ([`Builder::with_its_mark`]).
    pub(super) fn late(&mut self, list: &List, mark: usize) -> Result<List, &'static str> {
        let (mut moves, mut lengths) = (Vec::new(), Vec::new());
        for of in &list.moves {
            let Move::Source(source) = of else {
                unreachable!("a list from outside is nothing but that")
            };
            let length = self.push(Step::With(source.length, vec![mark]))?;
            lengths.push(length);
            let of = match &source.of {
                Of::Place => Of::Place,
                Of::Outside {
                    of,
                    begin,
                    places,
                    start,
                } => Of::Outside {
                    of: Arc::new(Shape::Late(mark, Arc::clone(of))),
                    begin: *begin,
                    places: *places,
                    start: start.clone(),
                },
            };
            moves.push(Move::Source(Source { of, length }));
        }
        Ok(List {
            moves,
            lengths,
            has_gaps: list.has_gaps,
            is_on_the_gpu: list.is_on_the_gpu,
        })
    }

    /// This list as a cell with a guard takes a start value: the neutral value for each part of an element that is not
    /// finite.
    pub(super) fn list_as_a_start(&mut self, list: &List) -> Result<List, &'static str> {
        self.more_parts(list.moves.len())?;
        let as_it_is = |moves| List {
            moves,
            lengths: list.lengths.clone(),
            has_gaps: list.has_gaps,
            is_on_the_gpu: list.is_on_the_gpu,
        };
        Ok(match &list.moves[..] {
            // One that takes parts of a start value has nothing else that is not finite.
            [
                Move::Source(Source {
                    of: Of::Place | Of::Outside { start: Some(_), .. },
                    ..
                }),
            ] => as_it_is(list.moves.clone()),
            [Move::Source(source)] => as_it_is(vec![source.made_of(Shape::Start)]),
            moves => as_it_is([moves, &[Move::Start]].concat()),
        })
    }

    /// This list out of a cell, with what the start value has at the same place of the same element for each part that was
    /// never finite ([`Builder::filled`]). There is a kernel only where that is a list from outside too, or one of two such,
    /// and no pool, or has no element.
    pub(super) fn filled_list(&mut self, list: &List, start: &List) -> Result<What, &'static str> {
        self.more_parts(start.moves.len())?;
        let first = match &start.moves[..] {
            [Move::Source(first)] => first,
            // What is not finite there is no part of an element here either.
            [rest @ .., Move::Start] if rest.iter().all(Move::only_reads) => {
                return self.filled_list(list, &List::that_reads(rest.to_vec()));
            }
            moves => {
                let (condition, two) = choice(moves).ok_or(NO_KERNEL)?;
                let two = two.map(|moves| List::that_reads(moves.to_vec()));
                let [a, b] = [
                    self.filled_list(list, &two[0])?,
                    self.filled_list(list, &two[1])?,
                ];
                return Ok(self.either(condition, &a.into(), &b.into())?.what);
            }
        };
        let has_none = match self.steps[first.length] {
            Step::Literal(length) => length == Scalar::Int(0),
            Step::Outside(length) => self.outside_of(length) == Scalar::Int(0),
            _ => false,
        };
        if has_none {
            return Ok(What::List(self.list_as_a_start(list)?.into()));
        }
        let filled = match (&list.moves[..], &first.of) {
            (
                [
                    Move::Source(Source {
                        of:
                            Of::Outside {
                                of,
                                begin,
                                places: None,
                                start: None,
                            },
                        length,
                    }),
                ],
                Of::Outside { places: None, .. },
            ) => List {
                moves: vec![Move::Source(Source {
                    of: Of::Outside {
                        of: Arc::clone(of),
                        begin: *begin,
                        places: None,
                        start: Some(Arc::new(first.clone())),
                    },
                    length: *length,
                })],
                lengths: list.lengths.clone(),
                has_gaps: list.has_gaps,
                is_on_the_gpu: list.is_on_the_gpu,
            },
            _ => return Err(NO_KERNEL),
        };
        Ok(What::List(filled.into()))
    }

    /// `(filter xs f)`.
    pub(super) fn filtered(&mut self, list: &Held, keep: &Held) -> Result<Held, &'static str> {
        let (Some(list), Some(keep)) = (list_of(list)?, function_of(keep)?) else {
            return Ok(What::Unknown.into());
        };
        self.more_parts(list.moves.len())?;
        let mut moves = list.moves.clone();
        moves.push(Move::Filter(keep));
        let list = List {
            moves,
            lengths: list.lengths.clone(),
            has_gaps: true,
            is_on_the_gpu: list.is_on_the_gpu,
        };
        Ok(What::List(Arc::new(list)).into())
    }

    /// The `for-each` at this node over these collections: up to the end of the shortest, or of the
    /// first, the others read in a circle (EACH-10).
    pub(super) fn each_of(
        &mut self,
        at: At,
        lists: &[Held],
        in_a_circle: bool,
    ) -> Result<Held, &'static str> {
        let mut all = Vec::new();
        for list in lists {
            let Some(list) = list_of(list)? else {
                return Ok(What::Unknown.into());
            };
            self.more_parts(list.moves.len())?;
            all.push(list);
        }
        let gaps = all.iter().filter(|list| list.has_gaps).count();
        // The round at which an element of a list with gaps comes says nothing of its place there: the
        // others go beside it. Two such lists come to one place in two rounds, and where one of them begins
        // again no one knows before all rounds are made.
        let leads = all.iter().position(|list| list.has_gaps).unwrap_or(0);
        if all.len() > 1 && (gaps > 1 || in_a_circle && leads > 0) {
            return Err(NO_KERNEL);
        }
        let (mut moves, mut lengths) = (Vec::new(), Vec::new());
        let others = (0..all.len()).filter(|&k| k != leads);
        for (before, k) in std::iter::once(leads).chain(others).enumerate() {
            let list = &all[k];
            lengths.extend(&list.lengths);
            let mut ways = Vec::new();
            if k != leads && gaps > 0 {
                ways.push(Move::Beside(before - 1));
            }
            if k > 0 && in_a_circle {
                ways.push(Move::Around(self.length_of(list)?));
            }
            let back = vec![Move::Straight; ways.len()];
            moves.extend(
                ways.into_iter()
                    .chain(list.moves.iter().cloned())
                    .chain(back),
            );
        }
        moves.push(Move::Each(at, lists.len(), leads));
        let list = List {
            moves,
            lengths,
            has_gaps: gaps > 0,
            // What it gives lies where the pool does that it goes over.
            is_on_the_gpu: all[0].is_on_the_gpu,
        };
        Ok(What::List(Arc::new(list)).into())
    }

    /// The first list where the condition holds, else the second. A round goes over both, and only the
    /// elements of the one that is taken are there.
    pub(super) fn either_list(
        &mut self,
        condition: usize,
        a: &List,
        b: &List,
    ) -> Result<What, &'static str> {
        self.more_parts(a.moves.len() + b.moves.len())?;
        let (mut moves, mut lengths) = (Vec::new(), Vec::new());
        for (list, is_the_first) in [(a, true), (b, false)] {
            for of in &list.moves {
                let mut of = of.clone();
                // Of the other list nothing is computed, nor is its length.
                if let Move::Source(source) = &mut of {
                    let none = self.push(Step::Literal(Scalar::Int(0)))?;
                    let (x, y) = match is_the_first {
                        true => (source.length, none),
                        false => (none, source.length),
                    };
                    source.length = self.push(Step::If(condition, x, y))?;
                    lengths.push(source.length);
                }
                moves.push(of);
            }
        }
        moves.push(Move::Choose(condition));
        Ok(What::List(Arc::new(List {
            moves,
            lengths,
            has_gaps: a.has_gaps || b.has_gaps,
            // The checker passes no two pools of which one lies there.
            is_on_the_gpu: a.is_on_the_gpu || b.is_on_the_gpu,
        })))
    }

    /// The step of the length of a list without gaps.
    fn length_of(&mut self, list: &List) -> Result<usize, &'static str> {
        self.more_parts(list.moves.len())?;
        let mut lengths = Vec::new();
        // None for one that is read in a circle and ends nothing.
        for of in &list.moves {
            match of {
                Move::Source(of) => lengths.push(Some(of.length)),
                Move::Straight => *lengths.last_mut().expect("it has a length") = None,
                Move::Around(_) | Move::Start => {}
                Move::Beside(_) => unreachable!("the list has no gaps"),
                Move::Choose(condition) => {
                    let [b, a] = [lengths.pop(), lengths.pop()].map(|of| of.flatten());
                    let [a, b] =
                        [a, b].map(|of| of.expect("no list to choose from is in a circle"));
                    lengths.push(Some(self.push(Step::If(*condition, a, b))?));
                }
                Move::Bounded(most) => {
                    let length = lengths.pop().flatten().expect("it has a length");
                    lengths.push(Some(self.at_most(length, Some(*most))?));
                }
                Move::Each(_, count, _) => {
                    let of = lengths.split_off(lengths.len() - count);
                    let mut of = of.into_iter().flatten();
                    let mut length = of.next().expect("the first one ends it");
                    for other in of {
                        length = self.at_most(length, Some(other))?;
                    }
                    lengths.push(Some(length));
                }
                Move::Filter(_) => unreachable!("the list has no gaps"),
            }
        }
        Ok(lengths.pop().flatten().expect("a list has a length"))
    }

    /// How many elements a list has, where nothing is computed for them.
    pub(super) fn count_of(&mut self, list: &Held) -> Result<Option<Held>, &'static str> {
        let What::List(list) = &list.what else {
            return Ok(None);
        };
        let computes = |of: &Move| matches!(of, Move::Each(..) | Move::Filter(_));
        if list.moves.iter().any(computes) {
            return Ok(None);
        }
        let length = self.length_of(list)?;
        let nothing = self.push(Step::Literal(Scalar::Int(0)))?;
        self.value(Step::Call(Op::Library(Head::Max), vec![length, nothing]))
            .map(Some)
    }

    /// Whether the elements of this list are computed, so that it counts though no one may go over it: a mark can
    /// stand behind one.
    pub(super) fn computes_elements(&self, held: &Held) -> bool {
        let computes = |of: &Move| matches!(of, Move::Each(..) | Move::Filter(_));
        matches!(&held.what, What::List(list) if list.moves.iter().any(computes))
    }

    /// Begins a loop that only computes the elements of a list, or goes on with it.
    pub(super) fn all_elements(
        &mut self,
        at: At,
        list: &Held,
    ) -> Result<Option<Held>, &'static str> {
        match list_of(list)? {
            Some(list) => self.go_over(at, &list, Does::Nothing),
            None => Ok(Some(What::Unknown.into())),
        }
    }

    /// The element of a list at this place, and whether the list has it (DATA-26 to DATA-28); none while the list is
    /// not computed yet. Where each element is computed, as in what a `for-each` gives, there is no kernel for it.
    pub(super) fn element_of(
        &mut self,
        list: &Held,
        at: &Held,
        edge: Option<Edge>,
    ) -> Result<Option<(Held, usize)>, &'static str> {
        let Some(list) = list_of(list)?.filter(|_| !matches!(at.what, What::Unknown)) else {
            return Ok(None);
        };
        if !list.moves.iter().all(Move::only_reads) {
            return Err(NO_KERNEL);
        }
        let (at, length) = (self.number(at)?, self.length_of(&list)?);
        let nothing = self.push(Step::Literal(Scalar::Int(0)))?;
        let mut call = |op: Op, a: usize, b: usize| self.push(Step::Call(op, vec![a, b]));
        let (place, is_there) = match edge {
            None => {
                let [before, inside] = [call(Op::Less, at, nothing)?, call(Op::Less, at, length)?];
                let never = self.push(Step::Literal(Scalar::Bool(false)))?;
                (at, self.push(Step::If(before, never, inside))?)
            }
            Some(edge) => {
                let is_there = call(Op::Less, nothing, length)?;
                let place = match edge {
                    Edge::Clamp => {
                        let least = call(Op::Library(Head::Max), at, nothing)?;
                        let one = self.push(Step::Literal(Scalar::Int(1)))?;
                        let last = self.push(Step::Call(Op::Subtract, vec![length, one]))?;
                        self.push(Step::Call(Op::Library(Head::Min), vec![least, last]))?
                    }
                    // The rest has the sign of the place (NUM-14), so the length comes to it once more.
                    Edge::Wrap => {
                        let rest = call(Op::Modulo, at, length)?;
                        let above = call(Op::Add, rest, length)?;
                        call(Op::Modulo, above, length)?
                    }
                    Edge::Zero | Edge::Mirror => unreachable!("`at` has two rules (DATA-29)"),
                };
                (place, is_there)
            }
        };
        let held = self.read_there(&list.moves, place)?;
        Ok(Some((held, is_there)))
    }

    /// What lies at this place of the list of these moves, which only read.
    fn read_there(&mut self, moves: &[Move], place: usize) -> Result<Held, &'static str> {
        self.more_parts(moves.len())?;
        match moves {
            [Move::Source(source)] => self.of_a_source(&source.of, place),
            [rest @ .., Move::Start] => {
                let held = self.read_there(rest, place)?;
                self.as_a_start(&held)
            }
            _ => {
                let (condition, two) = choice(moves).ok_or(NO_KERNEL)?;
                let two = [
                    self.read_there(two[0], place)?,
                    self.read_there(two[1], place)?,
                ];
                self.either(condition, &two[0], &two[1])
            }
        }
    }

    /// Begins to look for an element that equals this value (DATA-34).
    pub(super) fn contains(
        &mut self,
        at: At,
        [list, wanted]: [&Held; 2],
    ) -> Result<Option<Held>, &'static str> {
        match list_of(list)? {
            Some(list) if !matches!(wanted.what, What::Unknown) => {
                self.go_over(at, &list, Does::Contains(wanted.clone()))
            }
            _ => Ok(Some(What::Unknown.into())),
        }
    }

    /// Begins an aggregate over a list.
    pub(super) fn aggregate_of(
        &mut self,
        at: At,
        of: Operation,
        list: &Held,
        float: bool,
        over_nothing: OverNothing,
    ) -> Result<Option<Held>, &'static str> {
        let Some(list) = list_of(list)? else {
            return Ok(Some(What::Unknown.into()));
        };
        let does = Does::Aggregate {
            of,
            float,
            is_on_the_gpu: list.is_on_the_gpu,
            over_nothing,
        };
        self.go_over(at, &list, does)
    }

    /// Begins a `fold`.
    pub(super) fn fold(
        &mut self,
        at: At,
        [first, list, step]: [&Held; 3],
    ) -> Result<Option<Held>, &'static str> {
        let (Some(list), Some(step)) = (list_of(list)?, function_of(step)?) else {
            return Ok(Some(What::Unknown.into()));
        };
        let first = self.first.get(&at).unwrap_or(first);
        let does = Does::Step(Box::new(Stepping {
            step,
            of_an_element: true,
            first: first.clone(),
            value: first.clone(),
        }));
        self.go_over(at, &list, does)
    }

    /// Begins an `iterate` with at most so many rounds, or, where a function says whether it is done,
    /// an `iterate-until`.
    pub(super) fn iterate(
        &mut self,
        at: At,
        [first, step]: [&Held; 2],
        done: Option<&Held>,
        most: usize,
    ) -> Result<Option<Held>, &'static str> {
        let done = match done.map(function_of).transpose()? {
            None => None,
            Some(Some(done)) => Some(done),
            Some(None) => return Ok(Some(What::Unknown.into())),
        };
        let Some(step) = function_of(step)? else {
            return Ok(Some(What::Unknown.into()));
        };
        let first = self.first.get(&at).unwrap_or(first);
        let does = Does::Step(Box::new(Stepping {
            step,
            of_an_element: false,
            first: first.clone(),
            value: first.clone(),
        }));
        let Some(mut making) = self.begin(&[most], does)? else {
            return Ok(Some(What::Unknown.into()));
        };
        let index = making.states[0].0;
        let goes_on = self.push(Step::Call(Op::Less, vec![index, most]))?;
        match done {
            None => {
                self.push(Step::While(making.begin, goes_on))?;
                self.go(at, making)
            }
            // Whether it is done is asked before each step (COLL-40).
            Some(done) => {
                let Does::Step(stepping) = &making.does else {
                    unreachable!("it makes steps")
                };
                let body = self.body(done, vec![stepping.value.clone()])?;
                making.waits = vec![self.result_of(body)];
                making.then = Then::Until(goes_on);
                self.making.insert(at, making);
                Ok(None)
            }
        }
    }

    pub(super) fn go_over(
        &mut self,
        at: At,
        list: &List,
        does: Does,
    ) -> Result<Option<Held>, &'static str> {
        self.more_parts(list.moves.len())?;
        let Some(mut making) = self.begin(&list.lengths, does)? else {
            return Ok(Some(What::Unknown.into()));
        };
        let index = making.states[0].0;
        let mut goes_on = None;
        for &length in &list.lengths {
            let here = self.push(Step::Call(Op::Less, vec![index, length]))?;
            goes_on = Some(match goes_on {
                None => here,
                Some(before) => self.push(Step::Call(Op::Library(Head::Or), vec![before, here]))?,
            });
        }
        let goes_on = goes_on.expect("it goes over something");
        self.push(Step::While(making.begin, goes_on))?;
        making.ends_with_it = list.lengths.len() == 1;
        making.moves = list.moves.clone().into_iter();
        self.go(at, making)
    }

    /// Begins the round of a loop that makes no more rounds than the largest of these steps says; none
    /// where its first value is not computed yet.
    fn begin(&mut self, most: &[usize], does: Does) -> Result<Option<Making>, &'static str> {
        let mut rounds: u64 = 0;
        let mut ever = Some(0);
        for &most in most {
            let fact = self.facts.get(most);
            // No one can stop a GPU, so the end must be known before.
            let now = fact.and_then(|fact| fact.most).ok_or(NO_KERNEL)?;
            self.says_the_most(most);
            rounds = rounds.max(u64::try_from(now).unwrap_or(0));
            let always = fact.and_then(|fact| fact.ever);
            let always = always.map(|most| u64::try_from(most).unwrap_or(0));
            ever = ever.zip(always).map(|(a, b)| a.max(b));
        }
        let (around, made) = (self.round, self.made);
        let depth = self.rounds[around].depth + 1;
        if depth > DEEPEST {
            return Err(self.too_large());
        }
        // It asks once more than it makes rounds.
        let times = self.rounds[around].times.saturating_mul(rounds + 1);
        self.rounds.push(Round {
            order: Vec::new(),
            times,
            depth,
        });
        // It stands in the order once its round does.
        let begin = self.push(Step::Loop(Vec::new()))?;
        self.rounds[around].order.pop();
        let mut making = Making {
            round: self.rounds.len() - 1,
            around,
            begin,
            states: Vec::new(),
            also: Vec::new(),
            // What depends on it stays the same when a value from outside changes.
            most: ever.unwrap_or(rounds),
            made,
            ends_with_it: false,
            does: Does::Nothing,
            moves: Vec::new().into_iter(),
            at: Vec::new(),
            elements: Vec::new(),
            waits: Vec::new(),
            then: Then::Begin,
        };
        self.round = making.round;
        self.state_of(&mut making, Scalar::Int(0))?;
        making.does = match does {
            Does::Step(mut stepping) => {
                self.round = making.around;
                stepping.first = self.choices(&stepping.first, Among::Its(rounds))?;
                let leaves = self.leaves_that_count(&stepping.first)?;
                let Some((mut leaves, more)) = leaves else {
                    return Ok(None);
                };
                if let Some(first) = leaves.first_mut()
                    && !more.is_empty()
                {
                    *first = self.push(Step::With(*first, more))?;
                }
                self.round = making.round;
                let mut states = Vec::new();
                for leaf in leaves {
                    states.push(self.state(&mut making, leaf)?);
                }
                stepping.value = self.of_leaves(&stepping.first, &mut states.into_iter())?;
                Does::Step(stepping)
            }
            does => does,
        };
        Ok(Some(making))
    }

    /// One more state with this first value, a step before the loop: the step of its value in a round.
    fn state(&mut self, making: &mut Making, first: usize) -> Result<usize, &'static str> {
        let Step::Loop(all) = &mut self.steps[making.begin] else {
            unreachable!("a loop begins there")
        };
        all.push(first);
        let state = self.push(Step::State(making.begin, making.states.len()))?;
        making.states.push((state, None));
        Ok(state)
    }

    /// One more state that begins with this value.
    fn state_of(&mut self, making: &mut Making, first: Scalar) -> Result<usize, &'static str> {
        self.round = making.around;
        let first = self.push(Step::Literal(first));
        self.round = making.round;
        self.state(making, first?)
    }

    /// Goes on with a loop, and gives its value once it is written. None while it waits for a body.
    pub(super) fn go(&mut self, at: At, mut making: Making) -> Result<Option<Held>, &'static str> {
        self.round = making.round;
        let waits = std::mem::take(&mut making.waits);
        let given: Vec<Held> = waits.into_iter().map(|at| self.given(at)).collect();
        match making.then {
            Then::Begin => {}
            Then::Each => {
                let element = making.elements.last_mut().expect("it has an element");
                let is_there = element.is_there;
                element.held = given.last().expect("the body gives something").clone();
                for held in given {
                    self.also(&mut making, held.step, is_there)?;
                }
            }
            Then::Filter => {
                let element = making.elements.last_mut().expect("it has an element");
                let (keep, before) = (self.number(&given[0])?, element.is_there);
                element.is_there = Some(self.both(before, keep)?);
                element.place = None;
                self.also(&mut making, Some(keep), before)?;
            }
            Then::Until(most) => {
                let done = self.number(&given[0])?;
                let goes_on = self.push(Step::Call(Op::Not, vec![done]))?;
                let never = self.push(Step::Literal(Scalar::Bool(false)))?;
                let goes_on = self.push(Step::If(most, goes_on, never))?;
                self.push(Step::While(making.begin, goes_on))?;
            }
            Then::Step => return self.next_value(at, making, &given[0]),
        }
        while let Some(next) = making.moves.next() {
            match next {
                Move::Source(of) => {
                    let element = self.source_at(&making, &of)?;
                    making.elements.push(element);
                }
                Move::Around(length) => {
                    let at = making.at.last().copied().unwrap_or(making.states[0].0);
                    let rest = self.push(Step::Call(Op::Modulo, vec![at, length]))?;
                    making.at.push(rest);
                }
                Move::Beside(before) => {
                    let leads = making.elements.len() - 1 - before;
                    let mut element = making.elements.remove(leads);
                    let place = self.place_of(&mut making, &mut element)?;
                    making.elements.insert(leads, element);
                    making.at.push(place);
                }
                Move::Straight => {
                    making.at.pop();
                }
                Move::Choose(condition) => {
                    let elements = making.elements.split_off(making.elements.len() - 2);
                    let [a, b] = &elements[..] else {
                        unreachable!("it chooses between two")
                    };
                    let in_a_pool = match (a.in_a_pool, b.in_a_pool) {
                        (Some(x), Some(y)) => Some(self.push(Step::If(condition, x, y))?),
                        // Beside a pool stands no list: the other one is not computed yet, and who goes
                        // over it asks for that.
                        (x, y) => x.or(y),
                    };
                    // The lengths ask for the condition, those that count at all.
                    let is_there = match (a.is_there, b.is_there) {
                        (Some(x), Some(y)) => {
                            let holds = self.push(Step::Literal(Scalar::Bool(true)))?;
                            Some(self.push(Step::If(x, holds, y))?)
                        }
                        (None, None) => None,
                        _ => unreachable!("a loop asks both lists for their ends, or none"),
                    };
                    let place = match (a.place, b.place) {
                        (Some(x), Some(y)) if x == y => Some(x),
                        _ => None,
                    };
                    making.elements.push(Element {
                        held: self.either(condition, &a.held, &b.held)?,
                        is_there,
                        place,
                        in_a_pool,
                    });
                }
                Move::Bounded(most) => {
                    let mut element = making.elements.pop().expect("it has an element");
                    let place = self.place_of(&mut making, &mut element)?;
                    let inside = self.push(Step::Call(Op::Less, vec![place, most]))?;
                    element.is_there = Some(self.both(element.is_there, inside)?);
                    element.in_a_pool = None;
                    making.elements.push(element);
                }
                Move::Start => {
                    let element = making.elements.last_mut().expect("it has an element");
                    element.held = self.as_a_start(&element.held)?;
                }
                Move::Filter(keep) => {
                    let element = making.elements.last().expect("it has an element");
                    let body = self.body(keep, vec![element.held.clone()])?;
                    making.waits = vec![self.result_of(body)];
                    making.then = Then::Filter;
                    self.making.insert(at, making);
                    return Ok(None);
                }
                Move::Each(of, count, leads) => {
                    let mut elements = making.elements.split_off(making.elements.len() - count);
                    elements[..=leads].rotate_left(1);
                    let mut is_there = None;
                    for element in &elements {
                        if let Some(here) = element.is_there {
                            is_there = Some(self.both(is_there, here)?);
                        }
                    }
                    let mut element = Element {
                        held: What::Unknown.into(),
                        is_there,
                        place: elements[leads].place,
                        in_a_pool: elements[0].in_a_pool,
                    };
                    let mut given: Vec<Held> = elements.into_iter().map(|of| of.held).collect();
                    let (index, key) = self.index_and_key(of);
                    if index {
                        let place = match element.in_a_pool {
                            Some(place) => place,
                            None => self.place_of(&mut making, &mut element)?,
                        };
                        given.push(Held::of_step(place));
                    }
                    let mark = self.has_elements(of)?;
                    self.also(&mut making, mark, is_there)?;
                    let body = self.body_of_each(of, given)?;
                    making.waits = key.map(|key| (body, key)).into_iter().collect();
                    making.waits.push(self.result_of(body));
                    making.then = Then::Each;
                    making.elements.push(element);
                    self.making.insert(at, making);
                    return Ok(None);
                }
            }
        }
        let mut element = making.elements.pop();
        if let (Does::Contains(wanted), Some(element)) = (&making.does, &mut element) {
            element.held = self.equal(&element.held, &wanted.clone())?;
            making.does = Does::Aggregate {
                of: Operation::Any,
                float: false,
                is_on_the_gpu: false,
                over_nothing: OverNothing::Zero,
            };
        }
        if let Does::Step(stepping) = &making.does {
            let other = match (stepping.of_an_element, &element) {
                (true, Some(element)) => element.held.clone(),
                _ => Held::of_step(making.states[0].0),
            };
            let (step, value) = (stepping.step.clone(), stepping.value.clone());
            let body = self.body(step, vec![value, other])?;
            making.waits = vec![self.result_of(body)];
            making.then = Then::Step;
            making.elements.extend(element);
            self.making.insert(at, making);
            return Ok(None);
        }
        if let (&Does::Aggregate { is_on_the_gpu, .. }, Some(element)) = (&making.does, element) {
            let value = self.aggregated(making, &element)?;
            // What is on the GPU gives a value there, as on the CPU.
            return match is_on_the_gpu {
                true => self.in_format(&value).map(Some),
                false => Ok(Some(value)),
            };
        }
        // Else nothing hangs on it whether they are computed.
        let mut all = self.rounds[making.round].order.iter().chain(&making.also);
        if !all.any(|&step| self.facts[step].counts) {
            (self.round, self.made) = (making.around, making.made);
            return Ok(Some(What::Other.into()));
        }
        self.close(&making)?;
        let step = Some(self.after(&making, 0)?);
        let what = What::Other;
        Ok(Some(Held { what, step }))
    }

    /// The element of a source in this round.
    fn source_at(&mut self, making: &Making, of: &Source) -> Result<Element, &'static str> {
        let at = making.at.last().copied().unwrap_or(making.states[0].0);
        let is_there = match making.ends_with_it {
            true => None,
            false => Some(self.push(Step::Call(Op::Less, vec![at, of.length]))?),
        };
        let held = self.of_a_source(&of.of, at)?;
        let places = match &of.of {
            Of::Outside { places, .. } => *places,
            Of::Place => None,
        };
        let in_a_pool = places
            .map(|places| self.number_at(places, at))
            .transpose()?;
        Ok(Element {
            held,
            is_there,
            place: Some(at),
            in_a_pool,
        })
    }

    /// What stands at this place there. Behind the end it is any value.
    fn of_a_source(&mut self, of: &Of, at: usize) -> Result<Held, &'static str> {
        match of {
            Of::Place => Ok(Held::of_step(at)),
            Of::Outside {
                of, begin, start, ..
            } => {
                let place = match begin {
                    Some(begin) => self.push(Step::Call(Op::Add, vec![*begin, at]))?,
                    None => at,
                };
                let held = self.element_at(of, place)?;
                let Some(start) = start else {
                    return Ok(held);
                };
                let first = self.of_a_source(&start.of, at)?;
                let filled = self.filled(&held, &first)?;
                let none = self.as_a_start(&held)?;
                let has_one = self.push(Step::Call(Op::Less, vec![at, start.length]))?;
                self.either(has_one, &filled, &none)
            }
        }
    }

    /// The step of the place of an element among those that are there.
    fn place_of(
        &mut self,
        making: &mut Making,
        element: &mut Element,
    ) -> Result<usize, &'static str> {
        if let Some(place) = element.place {
            return Ok(place);
        }
        let place = self.state_of(making, Scalar::Int(0))?;
        let state = making.states.len() - 1;
        let one = self.push(Step::Literal(Scalar::Int(1)))?;
        let next = self.push(Step::Call(Op::Add, vec![place, one]))?;
        self.set(making, state, next, element.is_there)?;
        element.place = Some(place);
        Ok(place)
    }

    /// Whether both hold. Only who the first one holds for needs the second.
    pub(super) fn both(&mut self, a: Option<usize>, b: usize) -> Result<usize, &'static str> {
        match a {
            None => Ok(b),
            Some(a) => {
                let not = self.push(Step::Literal(Scalar::Bool(false)))?;
                self.push(Step::If(a, b, not))
            }
        }
    }

    /// Says what a state is in the next round: this, where the condition holds.
    fn set(
        &mut self,
        making: &mut Making,
        state: usize,
        next: usize,
        condition: Option<usize>,
    ) -> Result<(), &'static str> {
        let next = match condition {
            None => next,
            Some(condition) => {
                let as_ever = making.states[state].0;
                self.push(Step::If(condition, next, as_ever))?
            }
        };
        making.states[state].1 = Some(next);
        Ok(())
    }

    /// Ends the round of a loop. Its steps stand behind all that the loop needs from around it.
    fn close(&mut self, making: &Making) -> Result<(), &'static str> {
        let index = making.states[0].0;
        let one = self.push(Step::Literal(Scalar::Int(1)))?;
        let next = self.push(Step::Call(Op::Add, vec![index, one]))?;
        let next = self.with(Held::of_step(next), making.also.iter().copied())?;
        let mut all = vec![self.number(&next)?];
        let states = making.states[1..].iter();
        all.extend(states.map(|&(as_ever, next)| next.unwrap_or(as_ever)));
        self.push(Step::Next(making.begin, all))?;
        let order = std::mem::take(&mut self.rounds[making.round].order);
        self.round = making.around;
        let around = &mut self.rounds[making.around].order;
        around.push(making.begin);
        around.extend(order);
        Ok(())
    }

    /// The value of a state once the loop has ended.
    fn after(&mut self, making: &Making, state: usize) -> Result<usize, &'static str> {
        self.push(Step::After(making.begin, state))
    }

    /// What is known of the value of this step, which comes after all others.
    pub(super) fn fact_of(&self, step: &Step) -> Fact {
        let fact = self.of_the_value(step);
        let counts = |of: usize| self.facts.get(of).is_some_and(|fact| fact.counts);
        let behind = match step {
            Step::State(begin, _) | Step::After(begin, _) => counts(*begin),
            step => step.takes().into_iter().any(|(of, _)| counts(of)),
        };
        Fact {
            counts: behind || matches!(step, Step::Mark),
            ..fact
        }
    }

    /// The kernel hangs on how much this step gives at most in this tick, and so on the values from outside that say it.
    fn says_the_most(&self, step: usize) {
        let mut todo = vec![step];
        while let Some(step) = todo.pop() {
            match &self.steps[step] {
                Step::Outside(k) => self.is_exact(*k),
                Step::With(of, _) => todo.push(*of),
                Step::If(_, a, b) => todo.extend([a, b]),
                Step::Call(Op::Library(Head::Min), of) => todo.extend(of),
                _ => {}
            }
        }
    }

    /// The same, without whether it counts.
    fn of_the_value(&self, step: &Step) -> Fact {
        let some = |of: Scalar| Fact {
            zero: zero(of),
            most: None,
            ever: None,
            counts: false,
        };
        let known = |of: Scalar| Fact {
            most: match of {
                Scalar::Int(n) => Some(n),
                _ => None,
            },
            ..some(of)
        };
        let [int, float, bool] =
            [Scalar::Int(0), Scalar::Float(0.0), Scalar::Bool(false)].map(some);
        // A kernel that still waits for a value from outside may have no step yet; it is given up.
        let fact = |of: usize| self.facts.get(of).copied().unwrap_or(int);
        let of_texels = |raster: usize| match self.look_of(raster).0 {
            Some(Kind::Float) => float,
            Some(Kind::Bool) => bool,
            _ => int,
        };
        match step {
            Step::Literal(of) => Fact {
                ever: known(*of).most,
                ..known(*of)
            },
            Step::Outside(k) => known(self.outside[*k]),
            Step::Texel(raster) => of_texels(*raster),
            Step::Read(read) => of_texels(read.raster),
            Step::Side(..) | Step::Place(Field::Uv, _) => float,
            Step::HashFloat(_) | Step::Noise(..) | Step::Half(_) => float,
            Step::Place(..) | Step::Hash(..) => int,
            Step::Words(of, _) => match of {
                Words::Carry | Words::Borrow | Words::Sign | Words::OfSeconds(_) => int,
                Words::Below => bool,
                Words::Seconds | Words::Cycle | Words::Sound(..) => float,
            },
            Step::Same(..) => bool,
            Step::With(of, _) => fact(*of),
            Step::If(_, a, b) => {
                let [a, b] = [a, b].map(|&of| fact(of));
                let larger = |a: Option<i32>, b| a.zip(b).map(|(a, b): (i32, i32)| a.max(b));
                Fact {
                    most: larger(a.most, b.most),
                    ever: larger(a.ever, b.ever),
                    ..a
                }
            }
            Step::Call(op, of) => {
                let first = fact(of[0]);
                match op {
                    Op::Less | Op::Equal | Op::Not => bool,
                    Op::Library(head) => match head {
                        Head::And | Head::Or | Head::Greater | Head::AtMost | Head::AtLeast => bool,
                        Head::Int | Head::FloorInt | Head::CeilInt | Head::RoundInt => int,
                        Head::Float => float,
                        // It is as small as the smallest of them.
                        Head::Min => Fact {
                            most: of.iter().filter_map(|&of| fact(of).most).min(),
                            ever: of.iter().filter_map(|&of| fact(of).ever).min(),
                            ..first
                        },
                        _ => some(first.zero),
                    },
                    _ => some(first.zero),
                }
            }
            Step::State(begin, k) | Step::After(begin, k) => match &self.steps[*begin] {
                Step::Loop(first) => some(fact(first[*k]).zero),
                _ => unreachable!("a loop begins there"),
            },
            // They give no value.
            Step::Mark | Step::Loop(_) | Step::While(..) | Step::Next(..) | Step::Give(..) => bool,
        }
    }

    /// The 0 or the `false` of the type of this step.
    pub(super) fn zero(&self, step: usize) -> Scalar {
        self.facts[step].zero
    }

    /// A value of this shape that has no meaning.
    pub(super) fn nothing_like(&mut self, held: &Held) -> Result<Held, &'static str> {
        let held = &self.choices(held, Among::NoMatter)?;
        let Some(leaves) = self.leaves(held)? else {
            return Ok(What::Unknown.into());
        };
        let zeros = leaves.into_iter().map(|leaf| self.facts[leaf].zero);
        let zeros: Vec<Scalar> = zeros.collect();
        let zeros = zeros.into_iter().map(|zero| self.push(Step::Literal(zero)));
        let zeros: Vec<usize> = zeros.collect::<Result<_, _>>()?;
        self.of_leaves(held, &mut zeros.into_iter())
    }

    /// A round computes this step too, where the condition holds.
    fn also(
        &mut self,
        making: &mut Making,
        step: Option<usize>,
        condition: Option<usize>,
    ) -> Result<(), &'static str> {
        let Some(step) = step else {
            return Ok(());
        };
        making.also.push(match condition {
            None => step,
            Some(condition) => {
                let holds = self.push(Step::Literal(Scalar::Bool(true)))?;
                let with = self.push(Step::With(holds, vec![step]))?;
                self.push(Step::If(condition, with, holds))?
            }
        });
        Ok(())
    }

    /// The end of a loop that makes steps: this is the value of the next round.
    fn next_value(
        &mut self,
        at: At,
        mut making: Making,
        next: &Held,
    ) -> Result<Option<Held>, &'static str> {
        let is_there = making.elements.pop().and_then(|element| element.is_there);
        let Does::Step(stepping) = &making.does else {
            unreachable!("it makes steps")
        };
        let (first, value) = (stepping.first.clone(), stepping.value.clone());
        // An enum can come to a case that the first value does not have. Then the loop is written
        // again, with a state for its payload.
        let mut nothing = |builder: &mut Self, part: &Held| builder.nothing_like(part);
        self.round = making.around;
        if let Some(first) = self.as_wide_as(&first, next, &mut nothing)? {
            self.first.insert(at, first);
            return Ok(None);
        }
        self.round = making.round;
        let mut as_ever = |_: &mut Self, part: &Held| Ok(part.clone());
        let wide = self.as_wide_as(next, &value, &mut as_ever)?;
        let wide = self.choices(wide.as_ref().unwrap_or(next), Among::Those(&first))?;
        let leaves = self.leaves_that_count(&wide)?;
        let Some((leaves, more)) = leaves else {
            self.close(&making)?;
            return Ok(Some(What::Unknown.into()));
        };
        let more = more.into_iter().filter(|&step| Some(step) != next.step);
        for step in next.step.into_iter().chain(more) {
            self.also(&mut making, Some(step), is_there)?;
        }
        // Behind the states of its value a loop may have some that count elements.
        let parts = leaves.len();
        // An element of `[]` can have another shape than the value that it would follow: nothing says its type.
        if self.leaves(&first)?.map(|of| of.len()) != Some(parts) {
            return Err(NO_KERNEL);
        }
        for (state, leaf) in leaves.into_iter().enumerate() {
            self.set(&mut making, state + 1, leaf, is_there)?;
        }
        self.close(&making)?;
        let after = (1..=parts).map(|state| self.after(&making, state));
        let after: Vec<usize> = after.collect::<Result<_, _>>()?;
        let held = self.of_leaves(&first, &mut after.into_iter())?;
        // What the rounds compute counts also where nobody reads a part of the value, and where a part of
        // which there is only one has no state.
        let has_parts = matches!(held.what, What::Record(_) | What::Case(_));
        let is_a_state = !has_parts && held.step.is_some();
        if !self.facts[making.begin].counts || is_a_state {
            return Ok(Some(held));
        }
        let ends = self.after(&making, 0)?;
        self.with(held, [ends]).map(Some)
    }

    /// The end of an aggregate over this element in each round (COLL-46, COLL-52), and its value.
    fn aggregated(&mut self, mut making: Making, element: &Element) -> Result<Held, &'static str> {
        let Does::Aggregate {
            of,
            float,
            ref over_nothing,
            ..
        } = making.does
        else {
            unreachable!("it is an aggregate")
        };
        let over_nothing = over_nothing.clone();
        let is_there = element.is_there;
        if of == Operation::Count {
            let count = self.count(&mut making, is_there)?;
            self.close(&making)?;
            return self.after(&making, count).map(Held::of_step);
        }
        if let Operation::Sum | Operation::Mean = of {
            return self.sum(making, element, (of, float), over_nothing);
        }
        let x = self.number(&element.held)?;
        if matches!(of, Operation::Any | Operation::All) {
            let head = match of {
                Operation::Any => Head::Or,
                _ => Head::And,
            };
            let so_far = self.state_of(&mut making, Scalar::Bool(of == Operation::All))?;
            let state = making.states.len() - 1;
            let next = self.push(Step::Call(Op::Library(head), vec![so_far, x]))?;
            self.set(&mut making, state, next, is_there)?;
            self.close(&making)?;
            return self.after(&making, state).map(Held::of_step);
        }
        // The first of those that are equal, and not NaN beside a number (COLL-77).
        let zero = match float {
            true => Scalar::Float(0.0),
            false => Scalar::Int(0),
        };
        let any = self.state_of(&mut making, Scalar::Bool(false))?;
        let so_far = self.state_of(&mut making, zero)?;
        let state = making.states.len() - 1;
        let less = match of {
            Operation::MinOf => vec![x, so_far],
            _ => vec![so_far, x],
        };
        let less = self.push(Step::Call(Op::Less, less))?;
        let takes = match float {
            true => {
                let is_one = self.push(Step::Call(Op::Equal, vec![so_far, so_far]))?;
                let is_none = self.push(Step::Call(Op::Not, vec![is_one]))?;
                self.push(Step::Call(Op::Library(Head::Or), vec![less, is_none]))?
            }
            false => less,
        };
        let better = self.push(Step::If(takes, x, so_far))?;
        let next = self.push(Step::If(any, better, x))?;
        self.set(&mut making, state, next, is_there)?;
        let holds = self.push(Step::Literal(Scalar::Bool(true)))?;
        self.set(&mut making, state - 1, holds, is_there)?;
        self.close(&making)?;
        let any = self.after(&making, state - 1)?;
        let value = self.after(&making, state)?;
        self.unless_over_nothing(any, Held::of_step(value), over_nothing)
    }

    /// The end of a `sum` or a `mean` over this element in each round: of numbers, or of vectors
    /// component by component (LIB-33).
    fn sum(
        &mut self,
        mut making: Making,
        element: &Element,
        (of, float): (Operation, bool),
        over_nothing: OverNothing,
    ) -> Result<Held, &'static str> {
        let is_there = element.is_there;
        let (names, components) = match &element.held.what {
            What::Record(vector) => {
                self.also(&mut making, element.held.step, is_there)?;
                let components = vector.fields.iter().map(|field| self.number(field));
                (
                    Some(Arc::clone(&vector.names)),
                    components.collect::<Result<Vec<_>, _>>()?,
                )
            }
            _ => (None, vec![self.number(&element.held)?]),
        };
        let float = match names {
            Some(_) => matches!(self.zero(components[0]), Scalar::Float(_)),
            None => float,
        };
        let count = self.count(&mut making, is_there)?;
        let sums = match float {
            false => {
                let first = making.states.len();
                for &x in &components {
                    let so_far = self.state_of(&mut making, Scalar::Int(0))?;
                    let next = self.push(Step::Call(Op::Add, vec![so_far, x]))?;
                    let state = making.states.len() - 1;
                    self.set(&mut making, state, next, is_there)?;
                }
                self.close(&making)?;
                let sums = (first..making.states.len()).map(|state| self.after(&making, state));
                sums.collect::<Result<_, _>>()?
            }
            true => self.tree(&mut making, components, is_there)?,
        };
        let count = self.after(&making, count)?;
        let none = self.push(Step::Literal(Scalar::Int(0)))?;
        let any = self.push(Step::Call(Op::Less, vec![none, count]))?;
        let sums = sums.into_iter().map(Held::of_step).collect();
        let sum = match names {
            Some(names) => self.record(names, sums)?,
            None => sums.into_iter().next().expect("it has one"),
        };
        let value = match of {
            Operation::Mean => {
                let count = match float {
                    true => self.push(Step::Call(Op::Library(Head::Float), vec![count]))?,
                    false => count,
                };
                self.operator(Op::Divide, &[sum, Held::of_step(count)])?
            }
            _ => sum,
        };
        self.unless_over_nothing(any, value, over_nothing)
    }

    /// The value of an aggregate that had an element where the first step holds.
    fn unless_over_nothing(
        &mut self,
        any: usize,
        value: Held,
        over_nothing: OverNothing,
    ) -> Result<Held, &'static str> {
        let otherwise = match over_nothing {
            OverNothing::Zero => self.nothing_like(&value)?,
            OverNothing::Else(otherwise) => otherwise,
            OverNothing::Stop => {
                let nothing = self.nothing_like(&value)?;
                self.stops(&nothing, SIGNATURES)?
            }
        };
        self.either(any, &value, &otherwise)
    }

    /// The sums of the `Float` components of the elements: neighbours in pairs, level by level, a last one
    /// left over goes up a level unchanged (COLL-52). Each level keeps the sum that still waits for its
    /// neighbour. So the elements before a round have the levels of the 1 bits in their number, as a
    /// counter has.
    fn tree(
        &mut self,
        making: &mut Making,
        components: Vec<usize>,
        is_there: Option<usize>,
    ) -> Result<Vec<usize>, &'static str> {
        let levels = (u64::BITS - making.most.leading_zeros()).max(1);
        let holds = self.push(Step::Literal(Scalar::Bool(true)))?;
        let mut goes_up = is_there.unwrap_or(holds);
        let mut carried = components;
        // Of each level the state that says whether a sum waits there; the sums stand behind it.
        let mut kept = Vec::new();
        for _ in 0..levels {
            let waits = self.state_of(making, Scalar::Bool(false))?;
            let level = making.states.len() - 1;
            kept.push(level);
            let mut sums = Vec::new();
            // One that comes to a level waits there, or goes up with the one that does.
            for &x in &carried {
                sums.push(self.state_of(making, Scalar::Float(0.0))?);
                let state = making.states.len() - 1;
                self.set(making, state, x, Some(goes_up))?;
            }
            let changed = self.push(Step::Call(Op::Not, vec![waits]))?;
            self.set(making, level, changed, Some(goes_up))?;
            goes_up = self.push(Step::Call(Op::Library(Head::And), vec![goes_up, waits]))?;
            // The next level takes it only where it goes up.
            for (x, sum) in carried.iter_mut().zip(sums) {
                *x = self.push(Step::Call(Op::Add, vec![sum, *x]))?;
            }
        }
        self.close(making)?;
        // In the end the lowest goes up until it meets another.
        let mut any = self.after(making, kept[0])?;
        let mut sums = Vec::new();
        for k in 0..carried.len() {
            sums.push(self.after(making, kept[0] + 1 + k)?);
        }
        for &level in &kept[1..] {
            let waits = self.after(making, level)?;
            for (k, sum) in sums.iter_mut().enumerate() {
                let left = self.after(making, level + 1 + k)?;
                let both = self.push(Step::Call(Op::Add, vec![left, *sum]))?;
                let with_it = self.push(Step::If(any, both, left))?;
                *sum = self.push(Step::If(waits, with_it, *sum))?;
            }
            any = self.push(Step::Call(Op::Library(Head::Or), vec![any, waits]))?;
        }
        Ok(sums)
    }

    /// A state that counts the elements: its number.
    fn count(
        &mut self,
        making: &mut Making,
        is_there: Option<usize>,
    ) -> Result<usize, &'static str> {
        let so_far = self.state_of(making, Scalar::Int(0))?;
        let state = making.states.len() - 1;
        let one = self.push(Step::Literal(Scalar::Int(1)))?;
        let next = self.push(Step::Call(Op::Add, vec![so_far, one]))?;
        self.set(making, state, next, is_there)?;
        Ok(state)
    }
}

/// The list whose elements lie in these rasters, with a step of its length, and one of where its first
/// element stands there if that is not in front; of a pool also with the raster of the numbers of their
/// places, and whether it is on the GPU.
pub(super) fn list_from_outside(
    of: Arc<Shape>,
    begin: Option<usize>,
    pool: Option<(usize, bool)>,
    length: usize,
) -> Held {
    let places = pool.map(|(places, _)| places);
    let of = Of::Outside {
        of,
        begin,
        places,
        start: None,
    };
    source(of, length, pool.is_some_and(|(_, there)| there))
}

fn source(of: Of, length: usize, is_on_the_gpu: bool) -> Held {
    let source = Source { of, length };
    let list = List {
        moves: vec![Move::Source(source)],
        lengths: vec![length],
        has_gaps: false,
        is_on_the_gpu,
    };
    What::List(Arc::new(list)).into()
}

/// The list that this is; none where that is not computed yet.
fn list_of(held: &Held) -> Result<Option<Arc<List>>, &'static str> {
    match &held.what {
        What::List(list) => Ok(Some(Arc::clone(list))),
        What::Unknown => Ok(None),
        _ => Err(NO_KERNEL),
    }
}

/// The function that this is; none where that is not computed yet.
pub(super) fn function_of(held: &Held) -> Result<Option<Callee>, &'static str> {
    match &held.what {
        What::Function(of) => Ok(Some(of.clone())),
        What::Unknown => Ok(None),
        _ => Err(NO_KERNEL),
    }
}

fn zero(of: Scalar) -> Scalar {
    match of {
        Scalar::Int(_) => Scalar::Int(0),
        Scalar::Float(_) => Scalar::Float(0.0),
        Scalar::Bool(_) => Scalar::Bool(false),
    }
}
