//! Kernels that stay from tick to tick, for a device.
//!
//! A kernel hangs on the text of the program, which a new version replaces together with all that stays here, and on
//! what the builder asks the walk. What it asks in every tick it asks as a [`Question`]: what a name or a cell outside
//! the delegate gives, a port, a film or the clock. The next tick asks the same questions, and where the answers are of
//! the same kind as before, so is the kernel; only the numbers and the rasters from outside are others. Where the builder
//! looks at more than the kind of an answer, such as at the number that says how many rounds a loop makes or at a time
//! ([`Fixed::read`]), that must be the same one, too. For whatever else it asks ([`Seen::now`]) the kernel does not stay.

use std::borrow::Cow;
use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;
use std::rc::Rc;

use super::Walk;
use super::held::{Fixed, Held, What};
use super::instances::{TOP, Types};
use super::kernel::{Around, Builder, Callee, OfATexel, Ready};
use super::medium::Reads;
use super::mixing::Mixer;
use super::outside::{Shape, Type};
use crate::check::Typed;
use crate::column::{Column, Extent, Raster};
use crate::kernel::{Kernel, Kind, Scalar, Step};
use crate::read::Tree;
use crate::scope::{Declared, Scoped};

/// How many kernels stay for one delegate, such as for elements of a `for-each` that each make other rounds.
const MOST: usize = 8;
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

    pub(super) fn strangers(&self) -> Vec<(usize, Rc<str>)> {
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
    fixed: Vec<Rc<Fixed>>,
    /// The other rasters: lists that every tick has alike, and copies.
    others: Vec<usize>,
    /// The values from outside that must be the same ones, and the images that must have the same size.
    exact: BTreeSet<usize>,
    sizes: BTreeSet<usize>,
    /// Which images were compared, and whether they were one.
    compared: Vec<([usize; 2], bool)>,
    /// For each `random` the calls that lead to it, from the inside out.
    calls: Vec<Rc<[usize]>>,
    /// The nodes that move (`71-incremental`), and whether each stands in the body of an `every-when`.
    pub(super) moves: Vec<(usize, bool)>,
    /// The readers that begin with a start value, by their numbers, each with a value of its type.
    begins: Vec<(usize, Rc<Column>)>,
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
                let calls = Rc::clone(&self.asked.get_mut().calls[k]);
                let before = self.walk.beside().before_the_salts_of(&calls, begins.0)?;
                self.outside(Scalar::Int(before.int())).map(Some)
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
            asked.fixed.push(Rc::clone(of));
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
        self.asked.borrow_mut().sizes.insert(image);
        self.images[image].raster.size
    }

    /// Whether the port of this reader takes a start value of the type of this one, in this tick and in each other one.
    pub(super) fn begins_with(&mut self, read: usize, any: Column) -> Result<(), &'static str> {
        self.walk.beside().begins_with(read, &any)?;
        self.asked.get_mut().begins.push((read, Rc::new(any)));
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
    /// By the numbers that the values and the images have among the answers: those values that must be the same ones,
    /// the images whose size must be this one, and whether two images must be one.
    exact: Vec<(usize, Scalar)>,
    sizes: Vec<(usize, Extent)>,
    /// Which of the answers that no kernel computes with the builder has read.
    fixed: Vec<bool>,
    compared: Vec<([usize; 2], bool)>,
    calls: Vec<Rc<[usize]>>,
    moves: Vec<(usize, bool)>,
    begins: Vec<(usize, Rc<Column>)>,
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
        let sizes = asked.sizes.iter();
        let sizes = sizes.map(|&k| Some((among(&asked.images, k)?, self.images[k].raster.size)));
        let compared = asked.compared.iter().map(|&([a, b], are_one)| {
            let two = [among(&asked.images, a)?, among(&asked.images, b)?];
            Some((two, are_one))
        });
        Some(Recorded {
            questions: asked.questions.clone(),
            values: asked.values.clone(),
            rasters: (0..self.rasters.len()).map(raster).collect::<Option<_>>()?,
            is_read: is_read.to_vec(),
            exact: exact.collect(),
            sizes: sizes.collect::<Option<_>>()?,
            fixed: asked.fixed.iter().map(|of| of.is_read()).collect(),
            compared: compared.collect::<Option<_>>()?,
            calls: asked.calls.clone(),
            moves: asked.moves.clone(),
            begins: asked.begins.clone(),
            asks_for_strangers,
            parts: self.parts(),
        })
    }

    /// Asks these questions again, one after the other, for a delegate that stands there. None where an answer is not
    /// like the one before, or not there yet.
    fn asks_again(
        &mut self,
        recorded: &Recorded,
        before: Option<&[Answer]>,
        begins: Place,
    ) -> Option<Vec<Answer>> {
        self.asked.get_mut().calls.clone_from(&recorded.calls);
        let mut answers = Vec::with_capacity(recorded.questions.len());
        for (k, &question) in recorded.questions.iter().enumerate() {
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
            if before.is_some_and(|before| !answer.is_like(&before[k])) {
                return None;
            }
            answers.push(answer);
        }
        (self.has_all() && self.walk.stays.get()).then_some(answers)
    }

    /// What the answers are made of.
    fn looks(&self) -> Looks {
        let functions = self.functions.iter();
        let functions = functions.map(|&(instance, _)| self.walk.walk.types_around(instance));
        Looks {
            steps: self.steps.clone(),
            shapes: self.images.iter().map(|of| Rc::clone(&of.shape)).collect(),
            kinds: (0..self.rasters.len()).map(|k| self.look_of(k)).collect(),
            wholes: self.wholes.clone(),
            colors: self.colors.clone(),
            functions: functions.collect(),
        }
    }
}

/// See [`Builder::looks`].
struct Looks {
    steps: Vec<Step>,
    shapes: Vec<Rc<Shape>>,
    kinds: Vec<(Option<Kind>, usize)>,
    wholes: Vec<Range<usize>>,
    colors: Vec<[usize; 4]>,
    /// For each function what the type variables around it stand for.
    functions: Vec<Vec<Types>>,
}

impl Looks {
    fn is_like(&self, other: &Looks) -> bool {
        self.steps == other.steps
            && self.kinds == other.kinds
            && self.wholes == other.wholes
            && self.colors == other.colors
            && self.functions == other.functions
            && are_all_like(&self.shapes, &other.shapes, |a, b| a.is_like(b))
    }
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

/// A kernel that stays.
struct Kept {
    recorded: Recorded,
    /// What it hangs on besides the answers: what the type variables of the delegate stand for and those around it, and
    /// whether it stands in the body of an `every-when`.
    types: [Vec<Types>; 2],
    is_slower: bool,
    answers: Vec<Answer>,
    looks: Looks,
    kernel: Rc<Kernel>,
    /// All its values from outside; those that are no answers are so in every tick.
    values: Vec<Scalar>,
    made: u64,
    value: Held,
    /// How many parts its builder has looked at beside the answers.
    parts: usize,
}

/// The kernels that stay, by the delegate and the directions of its raster. They are no state: without them the next tick
/// makes the same ones anew.
#[derive(Default)]
pub(super) struct Kernels(RefCell<BTreeMap<(usize, usize), Variants>>);

#[derive(Default)]
struct Variants {
    /// The one that was used last comes first.
    all: Vec<Rc<Kept>>,
    /// How many times in a row none of them was the one.
    misses: usize,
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

    fn types_of(&self, of: &Callee, instance: usize) -> [Vec<Types>; 2] {
        [vec![Types::clone(&of.types)], self.types_around(instance)]
    }

    /// The kernel of this delegate that has stayed, if it is that of this tick.
    pub(super) fn kept_kernel(&self, of: &Callee, directions: usize) -> Option<OfATexel> {
        let Around::Outside(instance, lane) = of.around else {
            unreachable!("a delegate stands outside")
        };
        let at = (of.base, directions);
        let known = self.cells.kernels.0.borrow().get(&at)?.all.clone();
        let types = self.types_of(of, instance);
        let found = known.iter().enumerate().find_map(|(k, kept)| {
            let may_be = kept.types == types && kept.is_slower == of.slower.is_some();
            let kernel = may_be.then(|| self.as_of_now(kept, (instance, lane)))??;
            Some((k, kernel))
        });
        let mut kernels = self.cells.kernels.0.borrow_mut();
        let variants = kernels.get_mut(&at)?;
        let Some((k, kernel)) = found else {
            variants.misses += 1;
            // Where each tick has another one, none of those that stay is worth a look.
            if variants.misses > MOST {
                variants.all.clear();
            }
            return None;
        };
        variants.misses = 0;
        variants.all[..=k].rotate_right(1);
        Some(kernel)
    }

    /// This kernel with the values and the rasters of now; none where the builder would make another one.
    fn as_of_now(&self, kept: &Kept, begins: Place) -> Option<OfATexel> {
        let recorded = &kept.recorded;
        let mut builder = Builder::new(self);
        builder.asks_again(recorded, Some(&kept.answers), begins)?;
        let is_that_one = |&(k, value): &(usize, Scalar)| builder.outside[k] == value;
        let has_this_size = |&(k, size): &(usize, Extent)| builder.images[k].raster.size == size;
        let are_as_before = |&(two, before): &([usize; 2], bool)| builder.are_one(two) == before;
        let takes_it = |(read, any): &(usize, Rc<Column>)| self.begins_with(*read, any).is_ok();
        let is_the_same = builder.looks().is_like(&kept.looks)
            && recorded.exact.iter().all(is_that_one)
            && recorded.sizes.iter().all(has_this_size)
            && recorded.compared.iter().all(are_as_before)
            && recorded.begins.iter().all(takes_it)
            && !(recorded.asks_for_strangers && !self.strangers().is_empty());
        if !is_the_same || builder.more_parts(kept.parts).is_err() {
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
                kernel: Rc::clone(&kept.kernel),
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

    /// From now on this kernel of the delegate stays, if it can.
    pub(super) fn keep_kernel(&self, of: &Callee, directions: usize, kernel: &mut OfATexel) {
        let (Some(recorded), Around::Outside(instance, lane)) =
            (kernel.ready.recorded.take(), of.around)
        else {
            return;
        };
        let mut kernels = self.cells.kernels.0.borrow_mut();
        let variants = kernels.entry((of.base, directions)).or_default();
        // One that is another in each tick is seldom worth it.
        if variants.misses > MOST && !variants.misses.is_power_of_two() {
            return;
        }
        let mut builder = Builder::new(self);
        let Some(answers) = builder.asks_again(&recorded, None, (instance, lane)) else {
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
        variants.all.truncate(MOST - 1);
        let kept = Kept {
            types: self.types_of(of, instance),
            is_slower: of.slower.is_some(),
            answers,
            looks: builder.looks(),
            kernel: Rc::clone(&ready.kernel),
            values: ready.values.clone(),
            made: ready.made,
            value: kernel.value.clone(),
            parts: recorded.parts.saturating_sub(builder.parts()),
            recorded: *recorded,
        };
        variants.all.insert(0, Rc::new(kept));
    }
}

#[cfg(test)]
pub(super) mod tests {
    use std::cell::Cell;

    use crate::kernel::{Device, Given, Kernel, Outside, Refusal};
    use crate::{Outcome, Program, Recording, Size, run, run_on};

    thread_local! {
        /// How many kernels of delegates have been made.
        pub(crate) static MADE: Cell<usize> = const { Cell::new(0) };
    }

    struct OneByOne;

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
        ("(+ (dice p.px) (half (dice p.px)))", 1),
        ("(let [c (texel (texture film) p.px :edge :wrap)] c.r)", 1),
        ("(+ (* (control c) p.uv.x) (port i n))", 2),
        ("(hash-float (control word) p.px)", 2),
        ("(* (control w :init 0.5) (port i n :init 0.25) p.uv.x)", 3),
        ("(* (control w :init p.uv.x) (port i late :init p.uv.y))", 3),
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
                 ;; @ 0 film (Video :fps 25 :duration 4.0 :size 2 1)\n;; @ 3 c 0.25\n;; @ 4 word :pink\n;; @ 5 go\n;; @ 7 w 0.125\n;; @ 9 c 0.75"
            );
            let program = Program {
                size: Size::Of(8, 6),
                ..Program::new(&text)
            };
            let recording = Recording::of_block(&text, 12);
            let before = MADE.get();
            let with = run_on(&program, &recording, &mut OneByOne);
            let made = MADE.get() - before;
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
}
