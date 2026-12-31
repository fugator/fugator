//! Kernels that stay from tick to tick, for a device.
//!
//! A kernel hangs on the text of the program, which a new version replaces together with all that stays here, and on
//! what the builder asks the walk. What it asks in every tick it asks as a [`Question`]: what a name or a cell outside
//! the delegate gives, an argument of an operator over whole rasters, a port, a film or the clock. The next tick asks the
//! same questions, and where the answers are of the same kind as before, so is the kernel; only the numbers and the
//! rasters from outside are others. Where the builder looks at more than the kind of an answer, such as at the number
//! that says how many rounds a loop makes or at a time ([`Fixed::read`]), that must be the same one, too. For whatever
//! else it asks ([`Seen::now`]) the kernel does not stay.

use std::borrow::Cow;
use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;
use std::sync::Arc;

use super::Walk;
use super::costs::Origins;
use super::held::{Fixed, Held, What};
use super::instances::{TOP, Types};
use super::kernel::{Around, Builder, Callee, OfATexel, Ready};
use super::lifted::Lifted;
use super::medium::Reads;
use super::mixing::Mixer;
use super::outside::{Shape, Type};
use crate::check::Typed;
use crate::column::{Column, Data, Extent, Raster};
use crate::kernel::{Kernel, Kind, Scalar, Step};
use crate::read::Tree;
use crate::scope::{Declared, Scoped};

/// How many kernels stay for one delegate or one operator over whole rasters, such as for elements of a `for-each` that each
/// make other rounds.
const MOST: usize = 8;
/// For how many ticks they are looked at while none of them is the one.
const IN_VAIN: u64 = 8;
/// How many numbers a list in a GPU body has at most that stays with its kernel.
const MOST_FIXED: u128 = 1 << 12;

/// The walk as a [`Builder`] sees it.
pub(super) struct Seen<'w, 't, 'a, 'r> {
    walk: &'w Walk<'t, 'a, 'r>,
    pub(super) tree: &'t Tree<'a>,
    pub(super) scoped: &'t Scoped,
    pub(super) typed: &'t Typed,
    stays: Cell<bool>,
    /// Whether it has asked which strangers there are ([`Walk::strangers`]).
    asks_for_strangers: Cell<bool>,
}

impl<'w, 't, 'a, 'r> Seen<'w, 't, 'a, 'r> {
    pub(super) fn of(walk: &'w Walk<'t, 'a, 'r>) -> Self {
        Seen {
            walk,
            tree: walk.tree,
            scoped: walk.scoped,
            typed: walk.typed,
            stays: Cell::new(true),
            asks_for_strangers: Cell::new(false),
        }
    }

    /// What only this tick has: a kernel for which something was asked here does not stay.
    pub(super) fn now(&self) -> &'w Walk<'t, 'a, 'r> {
        self.stays.set(false);
        self.walk
    }

    /// The same for what a [`Question`] asks, or on which no kernel hangs.
    pub(super) fn beside(&self) -> &'w Walk<'t, 'a, 'r> {
        self.walk
    }

    pub(super) fn strangers(&self) -> Vec<(usize, Arc<str>)> {
        self.asks_for_strangers.set(true);
        self.walk.strangers()
    }

    /// The path of fields that stands at this node; without one an empty path.
    pub(super) fn path_at(&self, node: Option<usize>) -> &'t str {
        node.map_or("", |node| self.tree.fields(node))
    }

    /// The instance in whose code this node stands, seen from this lane of another one, and the lane there.
    pub(super) fn stands_in(&self, (instance, lane): Place, node: usize) -> Place {
        let (owner, lanes) = self.walk.owner(instance, node);
        (owner, lanes.map_or(lane, |lanes| lanes[lane]))
    }

    pub(super) fn is_guarded(&self) -> bool {
        self.walk.is_guarded
    }

    pub(super) fn arguments(&self, id: usize) -> &'t [usize] {
        self.walk.arguments(id)
    }

    pub(super) fn expression(&self, used: usize) -> usize {
        self.walk.expression(used)
    }

    pub(super) fn is_recursive(&self, base: usize) -> bool {
        self.walk.is_recursive(base)
    }

    pub(super) fn look(&self, id: usize) -> Reads<'t> {
        self.walk.look(id)
    }

    pub(super) fn resize_of(&self, prev: usize) -> Option<usize> {
        self.walk.resize_of(prev)
    }

    pub(super) fn operator_of(
        &self,
        node: usize,
        defop: usize,
        stands_for: impl Fn(&Declared) -> Declared,
    ) -> Result<(usize, Types), &'static str> {
        self.walk.operator_of(node, defop, stands_for)
    }

    pub(super) fn params(&self, base: usize) -> Cow<'t, [usize]> {
        self.walk.params(base)
    }

    pub(super) fn last_of(&self, node: usize) -> usize {
        self.walk.last_of(node)
    }

    pub(super) fn mixer(
        &self,
        node: usize,
        stands_for: impl Fn(&Declared) -> Declared,
    ) -> Option<Mixer> {
        self.walk.mixer(node, stands_for)
    }
}

/// An instance outside the delegate, and a lane of it.
pub(super) type Place = (usize, usize);

/// In which function outside the delegate something stands, whichever instance that has in this tick.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum From {
    /// In what is around the delegate.
    Here,
    /// In what is around the function that came from outside as the one of this number.
    Given(usize),
    /// In the code of the program.
    Top,
}

/// What the builder asks the walk in every tick, and in which function it stands.
#[derive(Clone, Copy)]
pub(super) struct Question {
    from: From,
    of: Asks,
}

#[derive(Clone, Copy)]
enum Asks {
    /// What the name of this expression gives, or the field whose path stands at this node.
    Name(usize, Option<usize>),
    /// What the cell of the name holds that is used here, which this `prev` reads.
    Cell(usize, usize),
    /// Whether that needs the start value ([`Builder::starts`]).
    Starts(usize),
    /// Whether a raster in it has waited since a swap ([`Walk::waits_in`]).
    Waits(usize),
    /// What this node gives that computes only with `now` ([`Walk::by_the_clock`]).
    Clock(usize),
    /// What a message brings to this node, the reader of this number.
    Message(usize, usize),
    /// The start value that stands at the port of the same.
    AtThePort(usize, usize),
    /// What this node reads that shows the picture of a source without a place or a time beside it.
    Picture(usize),
    /// What a `random` mixes before its arguments, whose calls these are ([`Asked::calls`]).
    Salts(usize),
    /// What the argument of this number has, where the kernel is that of an operator over whole rasters.
    Argument(usize),
}

impl Question {
    pub(super) fn name(from: From, expression: usize, at: Option<usize>) -> Question {
        let of = Asks::Name(expression, at);
        Question { from, of }
    }

    pub(super) fn cell(from: From, used: usize, prev: usize) -> Question {
        let of = Asks::Cell(used, prev);
        Question { from, of }
    }

    pub(super) fn starts(from: From, used: usize) -> Question {
        let of = Asks::Starts(used);
        Question { from, of }
    }

    pub(super) fn waits(from: From, used: usize) -> Question {
        let of = Asks::Waits(used);
        Question { from, of }
    }

    pub(super) fn clock(from: From, node: usize) -> Question {
        let of = Asks::Clock(node);
        Question { from, of }
    }

    pub(super) fn argument(k: usize) -> Question {
        let of = Asks::Argument(k);
        Question {
            from: From::Here,
            of,
        }
    }

    pub(super) fn picture(node: usize) -> Question {
        let of = Asks::Picture(node);
        Question {
            from: From::Top,
            of,
        }
    }

    pub(super) fn message(node: usize, read: usize) -> Question {
        let of = Asks::Message(node, read);
        Question {
            from: From::Top,
            of,
        }
    }

    pub(super) fn at_the_port(node: usize, read: usize) -> Question {
        let of = Asks::AtThePort(node, read);
        Question {
            from: From::Top,
            of,
        }
    }
}

#[derive(Clone)]
enum Answer {
    Held(Option<Held>),
    Whether(bool),
}

/// What makes two questions the same one: which kind, where, of what, and the path of fields.
type Known<'t> = (u8, From, usize, &'t str);

/// What a builder has asked, and at what of the answers it has looked.
#[derive(Default)]
pub(super) struct Asked<'t> {
    /// In their order.
    questions: Vec<Question>,
    known: BTreeMap<Known<'t>, Answer>,
    /// Whether it asks now, so that what comes from outside is an answer.
    asks: bool,
    /// Which of the values, the rasters and the images of the kernel came as answers.
    values: Vec<usize>,
    rasters: Vec<usize>,
    images: Vec<usize>,
    /// What no kernel computes with of the answers.
    fixed: Vec<Arc<Fixed>>,
    /// The other rasters: lists that every tick has alike, and copies.
    others: Vec<usize>,
    /// The values from outside that must be the same ones.
    exact: BTreeSet<usize>,
    /// Which images were compared, and whether they were one.
    compared: Vec<([usize; 2], bool)>,
    /// For each `random` the calls that lead to it, from the inside out.
    calls: Vec<Arc<[usize]>>,
    /// The nodes that move (`71-incremental`), and whether each stands in the body of an `every-when`.
    pub(super) moves: Vec<(usize, bool)>,
    /// The readers that begin with a start value, by their numbers, each with a value of its type.
    begins: Vec<(usize, Arc<Column>)>,
}

impl<'t> Builder<'_, 't, '_, '_> {
    fn known_by(&self, question: Question) -> Known<'t> {
        let of_a_cell = |used| (self.name_of(used), self.path_behind(used));
        let (kind, (of, path)) = match question.of {
            Asks::Name(of, at) => (0, (of, self.walk.path_at(at))),
            Asks::Cell(used, _) => (1, of_a_cell(used)),
            Asks::Starts(used) => (2, of_a_cell(used)),
            Asks::Waits(used) => (3, of_a_cell(used)),
            Asks::Clock(node) => (4, (node, "")),
            Asks::Salts(k) => (5, (k, "")),
            Asks::Message(node, _) => (6, (node, "")),
            Asks::AtThePort(node, _) => (7, (node, "")),
            Asks::Picture(node) => (8, (node, "")),
            Asks::Argument(k) => (9, (k, "")),
        };
        (kind, question.from, of, path)
    }

    /// What the walk holds for this question, which stands in a function that begins there. Each is asked once: a loop
    /// that is written again asks for the same raster.
    pub(super) fn ask(
        &mut self,
        question: Question,
        begins: Place,
    ) -> Result<Option<Held>, &'static str> {
        let known_by = self.known_by(question);
        if let Some(Answer::Held(held)) = self.asked.get_mut().known.get(&known_by) {
            return Ok(held.clone());
        }
        // It is there for every round that reads it later.
        let round = std::mem::take(&mut self.round);
        self.asked.get_mut().asks = true;
        let held = self.answer(question.of, begins);
        self.asked.get_mut().asks = false;
        self.round = round;
        if held.is_err() {
            // Why there is none, no question asks.
            self.walk.now();
        }
        let (held, asked) = (held?, self.asked.get_mut());
        asked.questions.push(question);
        asked.known.insert(known_by, Answer::Held(held.clone()));
        Ok(held)
    }

    fn answer(&mut self, of: Asks, begins: Place) -> Result<Option<Held>, &'static str> {
        match of {
            Asks::Name(expression, at) => {
                let place = self.walk.stands_in(begins, expression);
                let path = self.walk.path_at(at);
                self.read_outside(place, expression, path).map(Some)
            }
            Asks::Cell(used, prev) => {
                let name = self.name_of(used);
                let (instance, lane) = self.walk.stands_in(begins, name);
                let at = (instance, name, lane, self.path_behind(used));
                self.in_the_cell(at, self.type_of(prev))
            }
            Asks::Clock(node) => {
                let data = self.walk.beside().by_the_clock(node);
                let data = data.expect("it computes with now");
                self.walk.beside().note_what_moves(node, false);
                self.held_outside(&data, 0, Type::Unknown).map(Some)
            }
            Asks::Message(node, read) => {
                let walk = self.walk.beside();
                let of = &self.walk.scoped.outside.reads[read];
                walk.turn.has_run(self.walk.scoped, of);
                let there = walk.read_from(of, &[true])?;
                let held = there.map(|there| self.held_outside(&there.data, 0, self.type_of(node)));
                held.transpose()
            }
            Asks::AtThePort(node, read) => {
                let there = self.walk.beside().at_the_port(read);
                let held = there.map(|there| self.held_outside(&there, 0, self.type_of(node)));
                held.transpose()
            }
            Asks::Picture(node) => {
                let picture = self.walk.beside().picture_now(self.walk.look(node))?;
                let picture = picture.map(|picture| self.image(picture)).transpose()?;
                Ok(picture.map(|picture| What::Raster(picture).into()))
            }
            Asks::Salts(k) => {
                let calls = Arc::clone(&self.asked.get_mut().calls[k]);
                let before = self.walk.beside().before_the_salts_of(&calls, begins.0)?;
                self.outside(Scalar::Int(before.int())).map(Some)
            }
            Asks::Argument(k) => {
                let Given { of, lane } = self.given;
                let Some(column) = of[k] else { return Ok(None) };
                match &column.data {
                    Data::Raster(rasters) => {
                        let image = self.image(rasters[lane].clone())?;
                        Ok(Some(What::Raster(image).into()))
                    }
                    data => self.held_outside(data, lane, Type::Unknown).map(Some),
                }
            }
            Asks::Starts(_) | Asks::Waits(_) => unreachable!("that is no value"),
        }
    }

    /// What a `random` in this body mixes before its arguments, to which these calls lead from this instance.
    pub(super) fn ask_for_salts(
        &mut self,
        body: usize,
        calls: Vec<usize>,
        instance: usize,
    ) -> Result<Held, &'static str> {
        let (from, begins) = self.begins(body);
        let asked = self.asked.get_mut();
        asked.calls.push(calls.into());
        let of = Asks::Salts(asked.calls.len() - 1);
        let held = self.ask(Question { from, of }, (instance, begins.1))?;
        Ok(held.expect("it gives something"))
    }

    /// The same for a question whether something is so.
    pub(super) fn whether(&self, question: Question, begins: Place) -> Result<bool, &'static str> {
        let known_by = self.known_by(question);
        if let Some(Answer::Whether(is_so)) = self.asked.borrow().known.get(&known_by) {
            return Ok(*is_so);
        }
        let (Asks::Starts(used) | Asks::Waits(used)) = question.of else {
            unreachable!("that is a value")
        };
        let name = self.name_of(used);
        let (instance, lane) = self.walk.stands_in(begins, name);
        let (at, path) = ((instance, name), self.path_behind(used));
        let is_so = match question.of {
            Asks::Waits(_) => self.walk.beside().waits_in(at, lane, path),
            _ => self.starts(at, lane, path)?,
        };
        let mut asked = self.asked.borrow_mut();
        asked.questions.push(question);
        asked.known.insert(known_by, Answer::Whether(is_so));
        Ok(is_so)
    }

    /// One more value comes from outside: as an answer, or it is computed of what is the same in every tick, and so is
    /// the same itself.
    pub(super) fn value_comes(&mut self) {
        let asked = self.asked.get_mut();
        asked
            .values
            .extend(asked.asks.then_some(self.outside.len()));
    }

    /// The same for a raster.
    pub(super) fn raster_comes(&mut self) {
        let asked = self.asked.get_mut();
        let all = match asked.asks {
            true => &mut asked.rasters,
            false => &mut asked.others,
        };
        all.push(self.rasters.len());
    }

    /// The same for an image. One that is no answer is made of others, whose texels each tick has anew.
    pub(super) fn image_comes(&mut self) {
        let asked = self.asked.get_mut();
        match asked.asks {
            true => asked.images.push(self.images.len()),
            false => self.walk.stays.set(false),
        }
    }

    /// The same for a function.
    pub(super) fn function_comes(&mut self) {
        if !self.asked.get_mut().asks {
            self.walk.stays.set(false);
        }
    }

    /// The same for what no kernel computes with.
    pub(super) fn fixed_comes(&mut self, held: &Held) {
        let asked = self.asked.get_mut();
        if let (true, What::Same(of)) = (asked.asks, &held.what) {
            asked.fixed.push(Arc::clone(of));
        }
    }

    /// The kernel hangs on what this value from outside is, not only on its kind.
    pub(super) fn is_exact(&self, value: usize) {
        self.asked.borrow_mut().exact.insert(value);
    }

    /// The raster of this image, as it is in this tick.
    pub(super) fn raster_now(&self, image: usize) -> &Raster {
        self.walk.now();
        &self.images[image].raster
    }

    pub(super) fn size_of_image(&self, image: usize) -> Extent {
        self.walk.now();
        self.images[image].raster.size
    }

    /// Whether the port of this reader takes a start value of the type of this one, in this tick and in each other one.
    pub(super) fn begins_with(&mut self, read: usize, any: Column) -> Result<(), &'static str> {
        self.walk.beside().begins_with(read, &any)?;
        self.asked.get_mut().begins.push((read, Arc::new(any)));
        Ok(())
    }

    /// Whether these two images are of one raster.
    pub(super) fn are_one(&self, two: [usize; 2]) -> bool {
        let [a, b] = two.map(|image| &self.images[image].raster);
        let are_one = super::held::are_one(a, b);
        self.asked.borrow_mut().compared.push((two, are_one));
        are_one
    }
}

/// What a kernel that stays must know of the builder that has made it.
pub(super) struct Recorded {
    questions: Vec<Question>,
    /// Which of the values from outside are the answers, in their order, and what each raster is.
    values: Vec<usize>,
    rasters: Vec<Comes>,
    /// The steps read no texel of the others.
    is_read: Vec<bool>,
    /// By the numbers that the values and the images have among the answers, in the order in which they come: those values
    /// that must be the same ones, and whether two images must be one.
    exact: Vec<(usize, Scalar)>,
    /// Which of the answers that no kernel computes with the builder has read.
    fixed: Vec<bool>,
    compared: Vec<([usize; 2], bool)>,
    calls: Vec<Arc<[usize]>>,
    moves: Vec<(usize, bool)>,
    begins: Vec<(usize, Arc<Column>)>,
    asks_for_strangers: bool,
    parts: usize,
}

/// What a raster of a kernel is in every tick.
enum Comes {
    /// The one of this number among the answers.
    Answer(usize),
    /// The same one.
    Fixed(Raster),
}

impl Builder<'_, '_, '_, '_> {
    fn has_all(&self) -> bool {
        self.readers.is_empty() && self.missing.is_empty() && self.needs.is_empty()
    }

    /// What the kernel needs to stay, whose steps read the texels of these of its rasters; none where it does not stay.
    pub(super) fn recorded(&self, is_read: &[bool]) -> Option<Recorded> {
        let asks_for_strangers = self.walk.asks_for_strangers.get();
        let knows_strangers = asks_for_strangers && !self.walk.walk.strangers().is_empty();
        if !self.for_a_device || !self.walk.stays.get() || !self.has_all() || knows_strangers {
            return None;
        }
        let asked = self.asked.borrow();
        let among = |all: &[usize], one: usize| all.binary_search(&one).ok();
        let raster = |k: usize| {
            if asked.others.binary_search(&k).is_err() {
                return among(&asked.rasters, k).map(Comes::Answer);
            }
            if let Some(&(_, of)) = self.copies.iter().find(|(copy, _)| *copy == k) {
                return among(&asked.rasters, of).map(Comes::Answer);
            }
            let raster = &self.rasters[k];
            let is_small = raster.size.texels() <= MOST_FIXED && !raster.texels().is_away();
            is_small.then(|| Comes::Fixed(raster.clone()))
        };
        let exact = asked.exact.iter();
        // One that is no answer is the same in every tick.
        let exact = exact.filter_map(|&k| Some((among(&asked.values, k)?, self.outside[k])));
        let compared = asked.compared.iter().map(|&([a, b], are_one)| {
            let two = [among(&asked.images, a)?, among(&asked.images, b)?];
            Some((two, are_one))
        });
        let mut compared = compared.collect::<Option<Vec<_>>>()?;
        compared.sort_by_key(|&([a, b], _)| a.max(b));
        Some(Recorded {
            questions: asked.questions.clone(),
            values: asked.values.clone(),
            rasters: (0..self.rasters.len()).map(raster).collect::<Option<_>>()?,
            is_read: is_read.to_vec(),
            exact: exact.collect(),
            fixed: asked.fixed.iter().map(|of| of.is_read()).collect(),
            compared,
            calls: asked.calls.clone(),
            moves: asked.moves.clone(),
            begins: asked.begins.clone(),
            asks_for_strangers,
            parts: self.parts(),
        })
    }

    /// Asks these questions again, one after the other, for what stands there. None where one is not there yet,
    /// or where this says so of the answers up to one of them.
    fn asks_again(
        &mut self,
        recorded: &Recorded,
        begins: Place,
        mut goes_on: impl FnMut(&Self, &Answer) -> bool,
    ) -> Option<Vec<Answer>> {
        self.asked.get_mut().calls.clone_from(&recorded.calls);
        let mut answers = Vec::with_capacity(recorded.questions.len());
        for &question in &recorded.questions {
            let begins = match question.from {
                From::Here => begins,
                From::Given(k) => *self.functions.get(k)?,
                From::Top => (TOP, 0),
            };
            let answer = match question.of {
                Asks::Starts(_) | Asks::Waits(_) => {
                    Answer::Whether(self.whether(question, begins).ok()?)
                }
                _ => Answer::Held(self.ask(question, begins).ok()?),
            };
            if !goes_on(self, &answer) {
                return None;
            }
            answers.push(answer);
        }
        (self.has_all() && self.walk.stays.get()).then_some(answers)
    }

    /// What the answers are made of.
    fn looks(&self) -> Looks {
        let around = |&(instance, _): &Place| self.walk.walk.types_around(instance);
        Looks {
            steps: self.steps.clone(),
            shapes: self.images.iter().map(|of| Arc::clone(&of.shape)).collect(),
            kinds: (0..self.rasters.len()).map(|k| self.look_of(k)).collect(),
            wholes: self.wholes.clone(),
            colors: self.colors.clone(),
            functions: self.functions.iter().map(around).collect(),
            values: self.outside.iter().map(|of| of.kind()).collect(),
        }
    }

    fn lengths(&self) -> Lengths {
        [
            self.steps.len(),
            self.images.len(),
            self.rasters.len(),
            self.wholes.len(),
            self.colors.len(),
            self.functions.len(),
            self.outside.len(),
        ]
    }

    /// Whether what has come after so much, up to now, looks as it does there.
    fn goes_on_like(&self, all: &Looks, after: Lengths, now: Lengths) -> bool {
        let part = |k: usize| after[k]..now[k];
        let mut shapes = self.images[part(1)].iter().zip(&all.shapes[part(1)]);
        let mut functions = self.functions[part(5)].iter().zip(&all.functions[part(5)]);
        // No step says of which kind a value from outside is, and an operator takes more than one.
        let mut values = self.outside[part(6)].iter().zip(&all.values[part(6)]);
        self.steps[part(0)] == all.steps[part(0)]
            && part(2).all(|k| self.look_of(k) == all.kinds[k])
            && self.wholes[part(3)] == all.wholes[part(3)]
            && self.colors[part(4)] == all.colors[part(4)]
            && shapes.all(|(image, shape)| image.shape.is_like(shape))
            && functions.all(|(of, types)| self.walk.walk.types_around(of.0) == *types)
            && values.all(|(of, kind)| of.kind() == *kind)
    }
}

/// How many there are of each part of [`Looks`], in their order.
type Lengths = [usize; 7];

/// See [`Builder::looks`].
struct Looks {
    steps: Vec<Step>,
    shapes: Vec<Arc<Shape>>,
    kinds: Vec<(Option<Kind>, usize)>,
    wholes: Vec<Range<usize>>,
    colors: Vec<[usize; 4]>,
    /// For each function what the type variables around it stand for.
    functions: Vec<Vec<Types>>,
    /// Of the values from outside.
    values: Vec<Kind>,
}

fn are_all_like<T>(these: &[T], others: &[T], are_like: impl Fn(&T, &T) -> bool) -> bool {
    let mut two = these.iter().zip(others);
    these.len() == others.len() && two.all(|(a, b)| are_like(a, b))
}

impl Answer {
    fn is_like(&self, other: &Answer) -> bool {
        match (self, other) {
            (Answer::Held(None), Answer::Held(None)) => true,
            (Answer::Held(Some(a)), Answer::Held(Some(b))) => a.is_like(b),
            (Answer::Whether(a), Answer::Whether(b)) => a == b,
            _ => false,
        }
    }
}

impl Held {
    /// Whether both are made of the same steps, rasters and images in the same way, and what no kernel computes with is
    /// the same.
    pub(super) fn is_like(&self, other: &Held) -> bool {
        let all = |a: &[Held], b: &[Held]| are_all_like(a, b, Held::is_like);
        self.step == other.step
            && match (&self.what, &other.what) {
                (What::Value, What::Value)
                | (What::Keyword, What::Keyword)
                | (What::Other, What::Other) => true,
                (What::Place(a), What::Place(b)) | (What::Raster(a), What::Raster(b)) => a == b,
                (What::Record(a), What::Record(b)) => {
                    a.names == b.names && all(&a.fields, &b.fields)
                }
                (What::Case(a), What::Case(b)) => {
                    let are_like = |a: &(usize, Vec<Held>), b: &(usize, Vec<Held>)| {
                        a.0 == b.0 && all(&a.1, &b.1)
                    };
                    (&a.names, a.case) == (&b.names, b.case)
                        && are_all_like(&a.payloads, &b.payloads, are_like)
                }
                (What::Either(a, two), What::Either(b, others)) => {
                    a == b && all(&two[..], &others[..])
                }
                (What::Function(a), What::Function(b)) => {
                    (a.base, a.from, &a.types, a.slower.is_some())
                        == (b.base, b.from, &b.types, b.slower.is_some())
                }
                (What::List(a), What::List(b)) => a.is_like(b),
                (What::Same(a), What::Same(b)) => a.is_like(b),
                _ => false,
            }
    }
}

impl Shape {
    /// The same for the elements of a list.
    pub(super) fn is_like(&self, other: &Shape) -> bool {
        let all = |a: &[Shape], b: &[Shape]| are_all_like(a, b, Shape::is_like);
        match (self, other) {
            (Shape::Value(a), Shape::Value(b)) | (Shape::Keyword(a), Shape::Keyword(b)) => a == b,
            (Shape::Record(names, a), Shape::Record(others, b)) => names == others && all(a, b),
            (Shape::Case(names, number, a), Shape::Case(others, other, b)) => {
                let are_like = |a: &(usize, Vec<Shape>), b: &(usize, Vec<Shape>)| {
                    a.0 == b.0 && all(&a.1, &b.1)
                };
                (names, number) == (others, other) && are_all_like(a, b, are_like)
            }
            (
                Shape::List {
                    begins,
                    lengths,
                    most,
                    of,
                },
                Shape::List {
                    begins: other_begins,
                    lengths: other_lengths,
                    most: other_most,
                    of: other,
                },
            ) => {
                (begins, lengths, most) == (other_begins, other_lengths, other_most)
                    && of.is_like(other)
            }
            (Shape::Raster(a, of), Shape::Raster(b, others)) => {
                a == b && are_all_like(&of[..], &others[..], Held::is_like)
            }
            (Shape::Unread, Shape::Unread) => true,
            _ => false,
        }
    }
}

/// What an operator over whole rasters has as arguments, and the lane in which its kernel takes them; nothing for a
/// delegate. One is none that is a default or that a parameter `_` does not need.
#[derive(Clone, Copy, Default)]
pub(super) struct Given<'k> {
    pub(super) of: &'k [Option<&'k Column>],
    pub(super) lane: usize,
}

/// What gives a kernel that may stay: a delegate, or an operator over whole rasters.
pub(super) struct Giver<'k> {
    /// The delegate and the directions of its raster; of an operator its node and no direction.
    at: (usize, usize),
    /// Where its code stands.
    begins: Place,
    hangs_on: HangsOn,
    given: Given<'k>,
}

/// What a kernel hangs on besides the answers.
#[derive(PartialEq)]
enum HangsOn {
    /// Of a delegate what its type variables stand for and those around it, and whether it stands in the body of an
    /// `every-when`.
    Delegate([Vec<Types>; 2], bool),
    Operator(Lifted),
    /// The same of the body of a `defop`, and which one it is.
    Defop(usize, Types, bool),
}

impl<'k> Giver<'k> {
    /// The operator of this node.
    pub(super) fn operator(of: Lifted, node: usize, given: Given<'k>) -> Self {
        Giver {
            at: (node, 0),
            begins: (TOP, 0),
            hangs_on: HangsOn::Operator(of),
            given,
        }
    }

    /// The `defop` that this node calls.
    pub(super) fn defop(of: &Callee, node: usize, given: Given<'k>) -> Self {
        Giver {
            at: (node, 0),
            begins: (TOP, 0),
            hangs_on: HangsOn::Defop(of.base, Types::clone(&of.types), of.slower.is_some()),
            given,
        }
    }

    #[cfg(test)]
    pub(super) fn is_a_delegate(&self) -> bool {
        matches!(self.hangs_on, HangsOn::Delegate(..))
    }
}

/// A kernel that stays.
struct Kept {
    recorded: Recorded,
    hangs_on: HangsOn,
    /// Each with how much there was once it had come.
    answers: Vec<(Answer, Lengths)>,
    looks: Looks,
    kernel: Arc<Kernel>,
    origins: Arc<Origins>,
    /// All its values from outside; those that are no answers are so in every tick.
    values: Vec<Scalar>,
    made: u64,
    value: Held,
    /// How many parts its builder has looked at beside the answers.
    parts: usize,
}

/// Takes those at the front of which this is so.
fn taken<'s, T>(all: &mut &'s [T], is_so: impl Fn(&T) -> bool) -> &'s [T] {
    let (front, rest) = all.split_at(all.partition_point(is_so));
    *all = rest;
    front
}

/// The kernels that stay, by what gives them ([`Giver::at`]). They are no state: without them the next tick
/// makes the same ones anew.
#[derive(Default)]
pub(super) struct Kernels(RefCell<BTreeMap<(usize, usize), Variants>>);

struct Variants {
    all: Vec<Variant>,
    /// The one that was used last.
    last: usize,
    /// The last tick in which one of them was the one.
    found: u64,
}

struct Variant {
    kept: Arc<Kept>,
    /// The one that was used after this one the last time: a loop comes to them in the same order in each tick.
    next: usize,
    /// In which tick it was used the last time.
    used: u64,
}

impl Variants {
    fn since(tick: u64) -> Variants {
        Variants {
            all: Vec::new(),
            last: 0,
            found: tick,
        }
    }

    /// For how many ticks none of them was the one.
    fn in_vain(&self, tick: u64) -> u64 {
        tick.saturating_sub(self.found)
    }

    /// The one with this number is used now.
    fn uses(&mut self, k: usize, tick: u64) {
        if let Some(last) = self.all.get_mut(self.last) {
            last.next = k;
        }
        (self.last, self.all[k].used) = (k, tick);
    }

    /// Where there is room for another one: none that this tick or the one before has used goes for it, or a loop over
    /// one more than there is room for would find none of them again.
    fn room(&self, tick: u64) -> Option<usize> {
        if self.all.len() < MOST {
            return Some(self.all.len());
        }
        let oldest = (0..self.all.len()).min_by_key(|&k| self.all[k].used)?;
        (self.all[oldest].used + 1 < tick).then_some(oldest)
    }
}

impl Clone for Kernels {
    fn clone(&self) -> Kernels {
        Kernels::default()
    }
}

impl Walk<'_, '_, '_> {
    /// What the type variables stand for in this instance and in those around it.
    fn types_around(&self, mut instance: usize) -> Vec<Types> {
        let mut types = Vec::new();
        loop {
            let frame = &self.frames[&instance];
            types.push(frame.types().clone());
            match frame.around() {
                Some(&(around, _)) => instance = around,
                None => return types,
            }
        }
    }

    /// This delegate for a raster of so many directions.
    pub(super) fn giver(&self, of: &Callee, directions: usize) -> Giver<'static> {
        let Around::Outside(instance, lane) = of.around else {
            unreachable!("a delegate stands outside")
        };
        let types = [vec![Types::clone(&of.types)], self.types_around(instance)];
        Giver {
            at: (of.base, directions),
            begins: (instance, lane),
            hangs_on: HangsOn::Delegate(types, of.slower.is_some()),
            given: Given::default(),
        }
    }

    /// The kernel of this one that has stayed, if it is that of this tick.
    pub(super) fn kept_kernel(&self, of: &Giver<'_>) -> Option<OfATexel> {
        let at = of.at;
        let (known, first) = {
            let kernels = self.cells.kernels.0.borrow();
            let variants = kernels.get(&at)?;
            let known = variants.all.iter().map(|of| Arc::clone(&of.kept));
            let last = variants.all.get(variants.last);
            (known.collect::<Vec<_>>(), last.map_or(0, |last| last.next))
        };
        let found = (first..known.len()).chain(0..first).find_map(|k| {
            let kept = &known[k];
            let may_be = kept.hangs_on == of.hangs_on;
            let kernel = may_be.then(|| self.as_of_now(kept, of))??;
            Some((k, kernel))
        });
        let tick = self.cells.ticks;
        let mut kernels = self.cells.kernels.0.borrow_mut();
        let variants = kernels.get_mut(&at)?;
        let Some((k, kernel)) = found else {
            // Where each tick has another one, none of those that stay is worth a look.
            if variants.in_vain(tick) > IN_VAIN {
                variants.all.clear();
            }
            return None;
        };
        variants.found = tick;
        variants.uses(k, tick);
        Some(kernel)
    }

    /// This kernel with the values and the rasters of now; none where the builder would make another one.
    ///
    /// It ends at the first answer that is another one. Up to there the builder would ask the same, so that asking has not
    /// noted anything, nor brought a picture, for which nobody asks in this tick.
    fn as_of_now(&self, kept: &Kept, of: &Giver<'_>) -> Option<OfATexel> {
        let recorded = &kept.recorded;
        let takes_it = |(read, any): &(usize, Arc<Column>)| self.begins_with(*read, any).is_ok();
        // One may come with each answer.
        let knows_strangers = || recorded.asks_for_strangers && !self.strangers().is_empty();
        if knows_strangers() || !recorded.begins.iter().all(takes_it) {
            return None;
        }
        let (mut before, mut after) = (kept.answers.iter(), Lengths::default());
        let (mut exact, mut compared) = (&recorded.exact[..], &recorded.compared[..]);
        let mut builder = Builder::new(self, of.given);
        builder.asks_again(recorded, of.begins, |builder, answer| {
            let (then, up_to) = before.next().expect("it asks the same questions");
            if knows_strangers()
                || builder.lengths() != *up_to
                || !answer.is_like(then)
                || !builder.goes_on_like(&kept.looks, after, *up_to)
            {
                return false;
            }
            after = *up_to;
            let (values, images) = (builder.outside.len(), builder.images.len());
            let is_that_one = |&(k, value): &(usize, Scalar)| builder.outside[k] == value;
            let are_as_before =
                |&(two, before): &([usize; 2], bool)| builder.are_one(two) == before;
            let are_there = |two: &[usize; 2]| two.iter().all(|&k| k < images);
            taken(&mut exact, |(k, _)| *k < values)
                .iter()
                .all(is_that_one)
                && taken(&mut compared, |(two, _)| are_there(two))
                    .iter()
                    .all(are_as_before)
        })?;
        if builder.more_parts(kept.parts).is_err() {
            return None;
        }
        for &(node, is_slower) in &recorded.moves {
            self.note_what_moves(node, is_slower);
        }
        for (task, ..) in &builder.seen {
            self.note_for_a_kernel(task, true);
        }
        let mut values = kept.values.clone();
        for (&k, &value) in recorded.values.iter().zip(&builder.outside) {
            values[k] = value;
        }
        let rasters = recorded.rasters.iter().zip(&recorded.is_read);
        let rasters = rasters.map(|(raster, is_read)| {
            let raster = match raster {
                Comes::Answer(k) => &builder.rasters[*k],
                Comes::Fixed(raster) => raster,
            };
            match is_read {
                true => raster.clone(),
                false => raster.without_texels(),
            }
        });
        Some(OfATexel {
            ready: Ready {
                kernel: Arc::clone(&kept.kernel),
                origins: Arc::clone(&kept.origins),
                values,
                rasters: rasters.collect(),
                readers: Vec::new(),
                missing: Vec::new(),
                made: kept.made,
                recorded: None,
            },
            value: kept.value.clone(),
        })
    }

    /// From now on this kernel stays, if it can.
    pub(super) fn keep_kernel(&self, of: Giver<'_>, kernel: &mut OfATexel) {
        let Some(recorded) = kernel.ready.recorded.take() else {
            return;
        };
        let mut kernels = self.cells.kernels.0.borrow_mut();
        let (at, tick) = (of.at, self.cells.ticks);
        let variants = kernels.entry(at).or_insert_with(|| Variants::since(tick));
        let Some(room) = variants.room(tick) else {
            return;
        };
        // One that is another in each tick is seldom worth it.
        let in_vain = variants.in_vain(tick);
        if in_vain > IN_VAIN && !in_vain.is_power_of_two() {
            return;
        }
        let mut builder = Builder::new(self, of.given);
        let mut lengths = Vec::with_capacity(recorded.questions.len());
        let answers = builder.asks_again(&recorded, of.begins, |builder, _| {
            lengths.push(builder.lengths());
            true
        });
        let Some(answers) = answers else {
            return;
        };
        let ready = &kernel.ready;
        let mut values = recorded.values.iter().zip(&builder.outside);
        let has_the_values = recorded.values.len() == builder.outside.len()
            && values.all(|(&k, value)| ready.values[k] == *value);
        debug_assert!(has_the_values, "who asks again gets the same answers");
        if !has_the_values {
            return;
        }
        for (of, is_read) in builder.asked.get_mut().fixed.iter().zip(&recorded.fixed) {
            if *is_read {
                of.read();
            }
        }
        let kept = Kept {
            hangs_on: of.hangs_on,
            answers: answers.into_iter().zip(lengths).collect(),
            looks: builder.looks(),
            kernel: Arc::clone(&ready.kernel),
            origins: Arc::clone(&ready.origins),
            values: ready.values.clone(),
            made: ready.made,
            value: kernel.value.clone(),
            parts: recorded.parts.saturating_sub(builder.parts()),
            recorded: *recorded,
        };
        let variant = Variant {
            kept: Arc::new(kept),
            next: 0,
            used: 0,
        };
        match variants.all.get_mut(room) {
            Some(oldest) => *oldest = variant,
            None => variants.all.push(variant),
        }
        variants.uses(room, tick);
    }
}

#[cfg(test)]
pub(super) mod tests {
    use std::cell::Cell;

    use crate::kernel::{Device, Given, Kernel, Outside, Refusal};
    use crate::{Outcome, Program, Recording, Size, run, run_on};

    thread_local! {
        /// How many kernels have been made: of delegates, and of operators over whole rasters.
        static MADE: [Cell<usize>; 2] = const { [Cell::new(0), Cell::new(0)] };
    }

    /// One more is made for this.
    pub(crate) fn made(of: &super::Giver<'_>) {
        MADE.with(|made| made[usize::from(!of.is_a_delegate())].update(|count| count + 1));
    }

    fn all_made() -> [usize; 2] {
        MADE.with(|made| [made[0].get(), made[1].get()])
    }

    /// It gives all texels at once.
    pub(crate) struct OneByOne;

    impl Device for OneByOne {
        fn texels(
            &mut self,
            kernel: &Kernel,
            sides: &[u32],
            outside: Outside<'_>,
        ) -> Result<Given, Refusal> {
            let all = sides.iter().map(|&side| side as usize).product();
            Ok(kernel.trace(sides, outside, 0..all).given)
        }
    }

    /// Bodies `b` of a raster `(generate (pixels 4 3) (fn [p] b))`, or programs, and how many kernels their delegates get
    /// in twelve ticks.
    const STAY: &[(&str, usize)] = &[
        ("(* h p.uv.x)", 1),
        ("(+ (seconds now) (random p.px t))", 1),
        ("(* (seconds now) p.uv.x)", 1),
        ("(* (seconds (+ now (seconds 0.5))) p.uv.x)", 12),
        ("(+ d.a d.v.x (float d.b))", 1),
        ("(+ (sum l) (texel r p.px))", 1),
        ("(half (* h p.uv.y))", 1),
        ("(* (twice u) p.uv.x)", 1),
        ("(* (since u) p.uv.x)", 12),
        ("(+ (prev h 0.5) p.uv.x)", 2),
        ("(if (> t 3) (sin h) p.uv.x)", 1),
        ("(match e ((A) 0.5) ((B x) x) ((C x v) (+ x v.y)))", 1),
        ("(sum m)", 3),
        ("(texel s p.px :edge :wrap)", 2),
        ("(f p.uv.x)", 1),
        ("(if (= k :red) p.uv.x h)", 1),
        ("(or-else o p.uv.x)", 1),
        ("(cycle now (seconds (+ 0.02 h)))", 12),
        (
            "(let [b (if (= (mod t 2) 0) r s)] (texel (if (< p.px.x 2) r b) p.px :edge :wrap))",
            2,
        ),
        // Whether two rasters are one, which it compares only once both have come.
        (
            "(let [b (if (= (mod t 2) 0) r (fill (pixels 4 3) (- 1.0 h)))] (generate (pixels 4 3) (fn [p] (+ h (texel \
             (iterate r 2 (fn [a i] (if (< p.uv.x 0.5) b a))) p.px)))))",
            2,
        ),
        ("(+ (dice p.px) (half (dice p.px)))", 1),
        ("(let [c (texel (texture film) p.px :edge :wrap)] c.r)", 1),
        ("(+ (* (control c) p.uv.x) (port i n))", 2),
        ("(hash-float (control word) p.px)", 3),
        // From the tick on that brings a word which does not stand in the text, each has its own.
        ("(+ h (hash-float (control word) p.px))", 11),
        ("(* (control w :init 0.5) (port i n :init 0.25) p.uv.x)", 3),
        ("(* (control w :init p.uv.x) (port i late :init p.uv.y))", 3),
        ("(* (control w :init (if (= k :red) 0.5 0.25)) p.uv.x)", 3),
        ("(if (fired? go) h (float (count (port i e))))", 7),
        (
            "(for-each [x (range 3)] (generate (pixels 4 3) (fn [p] (* (float x) p.uv.x))))",
            1,
        ),
        (
            "(for-each [x (range (mod t 4))] (generate (pixels 4 3) (fn [p] (* (float x) p.uv.x))))",
            1,
        ),
        (
            "(for-each [x [0.5 h]] (let [g (fn [u] (* u x))] (generate (pixels 4 3) (fn [p] (g p.uv.x)))))",
            1,
        ),
        ("[(plain h 0.5) (plain t 4)]", 2),
        // What stands for the numbers that are not finite is a list of another length in each tick: one kernel for each,
        // and one for the first tick.
        (
            "(let [w (for-each [x (range 2)] (/ 1.0 0.0)) z (for-each [x (range (mod t 3))] 0.5)] \
             (generate (pixels 4 3) (fn [p] (+ h (sum (bounded (prev w z) 3))))))",
            4,
        ),
        // Where there are more in turn than have room, the first of them stay.
        (
            "(for-each [x (range 8)] (let [q (range x)] (generate (pixels 4 3) (fn [p] (* h (float (sum q)))))))",
            8,
        ),
        (
            "(for-each [x (range 10)] (let [q (range x)] (generate (pixels 4 3) (fn [p] (* h (float (sum q)))))))",
            8 + 2 * 12,
        ),
        // Those that nobody has needed for a tick make room.
        (
            "(for-each [x (range 8)] (let [q (range (+ x (if (> t 3) 8 0)))] \
             (generate (pixels 4 3) (fn [p] (* h (float (sum q)))))))",
            8 + 2 * 8,
        ),
        (
            "(let [a (make h) b (make 0.25)] (generate (pixels 4 3) (fn [p] (+ (a p.uv.x) (b p.uv.y)))))",
            1,
        ),
        (
            "(let [q (for-each [x (range (+ 1 (mod t 2)))] (* h (float (+ x 1))))] \
             (generate (pixels 4 3) (fn [p] (* (sum q) p.uv.x))))",
            2,
        ),
        (
            "(let [q (for-each [x (range (mod t 3))] (D :a h :b x :v (vec2 h 0.5)))] \
             (generate (pixels 4 3) (fn [p] (fold 0.0 q (fn [a x] (+ a (* x.a x.v.y)))))))",
            3,
        ),
        (
            "(let [q (for-each [x (range 2)] (if (= (mod (+ x t) 2) 0) (A) (B h)))] (generate (pixels 4 3) \
             (fn [p] (match (or-else (at q (mod p.px.x 2)) (A)) ((A) 0.5) ((B x) x) ((C x v) v.y)))))",
            1,
        ),
        (
            "(let [q (for-each [x (range (+ 1 (mod t 2)))] (* r (float x)))] (generate (pixels 4 3) \
             (fn [p] (+ (texel (or-else (at q 1) r) p.px :edge :wrap) (float (count q))))))",
            2,
        ),
        (
            "(let [z (generate (pixels 4 3) (fn [p] (+ h (* 0.5 (texel (prev z r) p.px)))))] z)",
            2,
        ),
        (
            "(every-when (= (mod t 2) 0) (generate (pixels 4 3) (fn [p] (* h p.uv.x))))",
            1,
        ),
        (
            "(generate (pixels 4 (+ 1 (mod t 3))) (fn [p] (* h p.uv.x (float p.size.y))))",
            1,
        ),
        (
            "(if (< (mod t 4) 2) (generate (pixels 4 3) (fn [p] h)) (generate (pixels 4 3) (fn [p] p.uv.x)))",
            2,
        ),
    ];

    /// By its mark a device knows a kernel again that stays. A copy, which may become another one, has a mark of its own.
    #[test]
    fn a_kernel_that_stays_keeps_its_mark() {
        struct Marks(Vec<u64>);
        impl Device for Marks {
            fn texels(
                &mut self,
                kernel: &Kernel,
                sides: &[u32],
                outside: Outside<'_>,
            ) -> Result<Given, Refusal> {
                let copy = kernel.clone();
                assert!(copy == *kernel && copy.mark() != kernel.mark());
                self.0.push(kernel.mark());
                OneByOne.texels(kernel, sides, outside)
            }
        }
        // From some tick on the list is longer, and that is another kernel.
        let text = "(let [t (+ (prev t 0) 1) m (for-each [x (range (if (> t 6) 3 2))] (* 0.5 (float (+ x t))))]
                      (generate (pixels 4 3) (fn [p] (+ (sum m) p.uv.x))))";
        let program = Program {
            size: Size::Of(8, 6),
            ..Program::new(text)
        };
        let mut marks = Marks(Vec::new());
        let with = run_on(&program, &Recording::ticks(12), &mut marks);
        assert!(matches!(with, Outcome::Values { .. }), "{with:?}");
        assert_eq!(marks.0.len(), 12);
        marks.0.dedup();
        assert_eq!(marks.0.len(), 2);
    }

    /// Where the same kernel would come out, none is made anew.
    #[test]
    fn a_kernel_is_made_once() {
        let mut others = Vec::new();
        for &(body, times) in STAY {
            let of = match body.contains("generate") || body.contains("plain") {
                true => body.to_string(),
                false => format!("(generate (pixels 4 3) (fn [p] {body}))"),
            };
            let text = format!(
                "(defenum E (A) (B Float) (C Float Vec2)) (defrecord D (a Float) (b Int) (v Vec2)) \
                 (defop half [(x Float)] -> Float (* 0.5 x)) (defop dice [(k IVec2)] -> Float (random k)) \
                 (defrecord U (a Float) (at Duration)) (defop twice [(u U)] -> Float (* 2.0 u.a)) \
                 (defop since [(u U)] -> Float (+ u.a (seconds u.at))) \
                 (defop make [(k Float)] -> (Fn [Float] Float) (fn [u] (* u k))) \
                 (defop plain [(x a) (y a)] -> (Texture Float) :where [(Eq a)] \
                   (generate (pixels 4 3) (fn [p] (if (= x y) 0.5 p.uv.x)))) \
                 (Control c :default 0.5) (Control w) (Control word :default :red) (Trigger go) (Video film :file \"a.mp4\") \
                 (defisland i :tick 60 :out [(n Float :init 0.5) (late Float :init 2.0) (e (Events Int))] \
                   (let [u (+ (prev u 0) 1) a (send (/ 1.0 (float u)) -> n) b (when (= (mod u 2) 0) (send u -> e))] \
                     (when (> u 4) (send 1.5 -> late)))) \
                 (let [t (+ (prev t 0) 1) h (* 0.125 (float t)) \
                       r (fill (pixels 4 3) h) d (D :a h :b t :v (vec2 h 0.5)) l [0.5 h] u (U :a h :at (seconds h)) \
                       e (if (= (mod t 2) 0) (B h) (C h (vec2 0.5 h))) \
                       m (for-each [x (range (mod t 3))] (* h (float x))) \
                       s (generate (pixels (+ 2 (mod t 3)) 2) (fn [p] h)) \
                       f (fn [u] (* u h)) \
                       k (if (= (mod t 2) 0) :red :blue) o (if (= (mod t 2) 0) (Some h) (None))] {of})\n\
                 ;; @ 0 film (Video :fps 25 :duration 4.0 :size 2 1)\n;; @ 2 word :blue\n;; @ 3 c 0.25\n;; @ 4 word :pink\n;; @ 5 go\n;; @ 7 w 0.125\n;; @ 9 c 0.75"
            );
            let program = Program {
                size: Size::Of(8, 6),
                ..Program::new(&text)
            };
            let recording = Recording::of_block(&text, 12);
            let [before, _] = all_made();
            let with = run_on(&program, &recording, &mut OneByOne);
            let made = all_made()[0] - before;
            assert!(matches!(with, Outcome::Values { .. }), "{text}: {with:?}");
            assert_eq!(
                format!("{with:?}"),
                format!("{:?}", run(&program, &recording)),
                "{text}"
            );
            if made != times {
                others.push((body, made));
            }
        }
        assert!(others.is_empty(), "{others:?}");
    }

    /// Expressions over the rasters `r` and `s` of numbers, `c` and `d` of colours and `m` of bits, which all move, and how many
    /// kernels their operators get in twelve ticks.
    const LIFTED: &[(&str, usize)] = &[
        ("(+ r s)", 1),
        ("(+ (* 0.9 r) (* h s))", 3),
        ("(let [w (+ (* 0.9 (prev w r)) (* h s))] w)", 3),
        ("(select m r s)", 1),
        ("(mix c d h)", 1),
        ("(* c h)", 1),
        ("(rgba r s 0.5 h)", 1),
        ("(smooth r 0.05)", 1),
        ("(smooth r h)", 1),
        // Two calls are two nodes, and the lanes of one share its kernel.
        ("[(sin r) (sin s)]", 2),
        ("(for-each [x (range 3)] (* r (float x)))", 1),
        ("(for-each [x (range (mod t 4))] (+ s (float x)))", 1),
        ("[(both r s) (both s r)]", 1),
        ("(+ r (if (= (mod t 2) 0) r s))", 1),
        ("(for-each [x (range 2)] (+ s (if (= x 0) s r)))", 1),
        ("(+ r (if (= (mod t 2) 0) h (float t)))", 1),
        // So does the body of a `defop`, which computes with numbers. It may read what stands around it as a delegate does.
        ("(halved r)", 1),
        ("(for-each [x (range 3)] (halved (* r (float x))))", 2),
        ("(let [w (+ (halved (prev w r)) (halved h))] w)", 2),
        ("(bent r :by h)", 1),
        ("(bent (bent r :by h))", 2),
        ("[(least r s) (green (least c d)) (least s r)]", 3),
        // The argument of a parameter `_` has a value in some ticks only.
        (
            "(first r (match (if (= (mod t 2) 0) (Some h) (None)) ((Some x) x)))",
            2,
        ),
        // One left out has the default, also where the call stands in a lane.
        ("(for-each [x (range 2)] (bent (+ r (float x))))", 2),
        // One operator for whole numbers and for others has a kernel for each.
        ("(select (< (choose m t 7) 5) (choose m h 0.5) 0.0)", 6),
        ("(every-when (= (mod t 2) 0) (bent r :by h))", 1),
        ("(for-each [x (range 2)] (timed r (float x)))", 1),
        // Where a `random` stands in it, it does not know the call.
        ("(shaken r)", 12),
        ("(let [w (+ r (prev w (/ s (- s s))))] (* 2.0 w))", 4),
        // An argument of another form makes another kernel.
        ("[(pick m r s) (green (pick m c d)) (pick m s r)]", 3),
        // Those of a `random` over a whole raster do not stay, and do not count here.
        ("(random s)", 0),
    ];

    /// So it is for an operator over whole rasters.
    #[test]
    fn a_kernel_of_an_operator_is_made_once() {
        let mut others = Vec::new();
        for &(of, times) in LIFTED {
            let text = format!(
                "(defop both [(a (Texture Float)) (b (Texture Float))] -> (Texture Float) (- a b)) \
                 (defop pick [(m (Texture Bool)) (a (Texture x)) (b (Texture x))] -> (Texture x) (select m a b)) \
                 (defop first [(x Float) (_ Float)] -> Float (+ x 1.0)) \
                 (defop choose [(m (Texture Bool)) (a x) (b x)] -> (Texture x) (let [w (select m a b)] (select m w (prev w w)))) \
                 (defop halved [(x Float)] -> Float (* 0.5 x)) (defop least [(a x) (b x)] -> x :where [(Lerp x)] (mix a b 0.25)) \
                 (defop bent [(x Float) :by (by Float :default 2.0)] -> Float (if (> x by) (pow x by) (* x by))) \
                 (defop timed [(x Float) (k Float)] -> Float (+ x (* k (seconds now)))) \
                 (defop shaken [(x Float)] -> Float (+ x (random x))) \
                 (defop green [(x Color)] -> Float x.g) \
                 (let [t (+ (prev t 0) 1) h (* 0.125 (float t)) r (generate (pixels 4 3) (fn [p] (* h p.uv.x))) \
                       s (generate (pixels 4 3) (fn [p] (+ h p.uv.y))) c (generate (pixels 4 3) (fn [p] (rgba h p.uv.x 0.0 1.0))) \
                       d (generate (pixels 4 3) (fn [p] (rgba 0.5 h p.uv.y 1.0))) \
                       m (generate (pixels 4 3) (fn [p] (= (mod t 3) p.px.x)))] {of})"
            );
            let program = Program::new(&text);
            let recording = Recording::ticks(12);
            let [_, before] = all_made();
            let with = run_on(&program, &recording, &mut OneByOne);
            let made = all_made()[1] - before;
            assert!(matches!(with, Outcome::Values { .. }), "{text}: {with:?}");
            assert_eq!(
                format!("{with:?}"),
                format!("{:?}", run(&program, &recording)),
                "{text}"
            );
            if made != times {
                others.push((of, made));
            }
        }
        assert!(others.is_empty(), "{others:?}");
    }
}
