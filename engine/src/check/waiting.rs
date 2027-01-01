//! The checks that need a type which is not known yet: each waits until it is ([`Checker::soon`]), and
//! once something has fixed a type, those that wait for it run in the order in which they came.

use std::collections::hash_map::Entry;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::rc::Rc;

use super::operators::Call;
use super::raster::ByRaster;
use super::types::{Shape, Type, Types, UNIT};
use super::{Checker, MISFIT};
use crate::library::Generic;
use crate::scope::{Common, Dimensions, Geometry, Limited, Says};

/// A check that may have to wait for a type.
#[derive(Clone)]
pub(super) enum Later<'a> {
    /// What the place of a line of a script says of the type of its value.
    Said {
        of: Type,
        value: usize,
    },
    /// The field of a value, or of each texel of a raster.
    Field {
        of: Type,
        field: &'a str,
        node: usize,
        out: Type,
    },
    /// What a form chooses is no function (FN-29).
    Chosen {
        got: Type,
        node: usize,
    },
    /// No function lies in what is an element, or is held in a cell (FN-27); what the elements of the
    /// collection around it are, and which: one that is a function only because another one is has no finding.
    Held {
        got: Type,
        node: usize,
        element: Option<Type>,
        among: Rc<[usize]>,
    },
    /// A type variable stands for no function (FN-27).
    NoFunction {
        of: Type,
        node: usize,
    },
    /// What an operator keeps for a later tick is no function (STATE-06, STATE-28, STATE-29).
    Kept {
        of: Type,
        node: usize,
    },
    /// A type needs an instance of an interface (IFACE-03).
    Needs {
        interface: usize,
        of: Type,
        node: usize,
    },
    /// The record that `with` changes.
    With {
        of: Type,
        node: usize,
    },
    /// Every value fits a branch of a `match`, or of an `xfade` over these cases (MATCH-06).
    Covered {
        of: Type,
        cases: Option<Type>,
        node: usize,
    },
    /// The states of a `states` with this `start` are values of an enum (STATES-04).
    States {
        of: Type,
        start: usize,
    },
    /// A word in a pattern is no case of the type (MATCH-05).
    Word {
        of: Type,
        leaf: usize,
    },
    /// `<` and `=` at a type.
    Ordering {
        of: Type,
        node: usize,
    },
    Equality {
        of: Type,
        node: usize,
    },
    /// A call whose arguments must be known first.
    Computed {
        call: Call,
        out: Type,
    },
    /// The same with an own sign: a value of it has a type of the program (SIGN-05).
    Own {
        call: Call,
        out: Type,
    },
    /// `min`, `max` or `clamp` over numbers and types that nothing has fixed: one of them may still be a vector.
    NumberOrVector {
        call: Call,
        out: Type,
    },
    /// An `or-else` or an `and-then` over a value of this type.
    OverEither {
        first: Type,
        of: Generic,
        node: usize,
        out: Type,
    },
    /// What a `raise` with this type gets.
    Raised {
        of: Type,
        given: usize,
        out: Type,
    },
    /// What such a call gives is known before they are.
    Result {
        call: Call,
        out: Type,
    },
    /// The elements of a collection.
    Element {
        collection: Type,
        node: usize,
        out: Type,
    },
    /// What an aggregate goes over: the elements, or the texels of a raster (RASTER-54).
    Aggregated {
        collection: Type,
        node: usize,
        out: Type,
    },
    /// What it gives: over a raster or a pool on the GPU a value there (RASTER-84, GPU-61).
    Aggregate {
        of: Type,
        collection: Type,
        over: usize,
        node: usize,
        out: Type,
    },
    /// The type of a collection, for an operation that gives another one of it.
    Same {
        collection: Type,
        of_events: Option<Type>,
        node: usize,
        out: Type,
    },
    /// An aggregate with one argument more, which may be a delegate (COLL-47).
    Delegate {
        of: Type,
        node: usize,
    },
    /// What a `for-each` gives, over a first collection of this type.
    Each {
        first: Type,
        inner: Type,
        element: Type,
        out: Type,
        node: usize,
        last: usize,
    },
    /// Nothing made a `Unit` of what this `for-each` gives, and what stands outside of it may still fix it (TYPE-01).
    EndOfAnEach(usize),
    /// What stands here has one of the types that a word in a hole leaves it ([`Checker::choices`]).
    OneWay {
        node: usize,
        out: Type,
    },
    /// A key (EACH-22).
    Key {
        of: Type,
        node: usize,
    },
    /// A pool holds values of a fixed size (COLL-15).
    FixedSize {
        of: Type,
        node: usize,
        on_the_gpu: Option<bool>,
    },
    /// The function of the library in this call mixes the value (RAND-05).
    Mixed {
        of: Type,
        node: usize,
        call: usize,
    },
    /// The type of a `states` holds a function: each of these states brings it, or that shows later.
    HeldInStates {
        of: Type,
        states: Vec<usize>,
    },
    /// The same check again, once something says what one of these open types is.
    Again {
        open: Vec<u32>,
        asks: Box<Later<'a>>,
    },
    /// The value is an argument of `str` or `format`, which gives its text (TEXT-07).
    Shown {
        of: Type,
        node: usize,
    },
    /// The value is what this `format-time` writes (TIME-46).
    Pattern {
        of: Type,
        node: usize,
    },
    /// The value is a part of the `Id` that this call makes.
    PartOfAnId {
        of: Type,
        call: usize,
    },
    /// What a `readback` reads, and what it holds.
    ReadBack {
        got: Type,
        cell: Type,
        read: usize,
        start: usize,
        node: usize,
    },
    /// Whether a call that gives this for one texel each gives a raster (RASTER-30).
    PerTexel {
        texel: Type,
        args: Vec<Type>,
        node: usize,
        out: Type,
    },
    /// A raster among the arguments of a call stands beside texel types alone (RASTER-31).
    BesideTexels {
        args: Vec<(Type, usize)>,
        values: Vec<Type>,
    },
    /// A call of a method of an interface that has an instance for a raster: whether it is that one, or
    /// the call is lifted (IFACE-36).
    Method {
        interface: usize,
        values: Vec<Type>,
        node: usize,
        out: Type,
    },
    /// What a use in a GPU body takes of a name is a texture or a volume as it is.
    Images {
        want: Type,
        either: Type,
        node: usize,
    },
    /// What nothing else says of such a use, the name does.
    AsTheName {
        want: Type,
        either: Type,
        node: usize,
    },
    /// What stands in a hole says it ([`Checker::one_says_it`]).
    OneSays {
        want: Type,
        either: Type,
        node: usize,
    },
    /// What a size says of a raster, or a raster of a size.
    ByRaster {
        what: ByRaster,
        got: Type,
        item: usize,
        node: usize,
        out: Type,
    },
    /// A raster holds this for each texel (GPU-84).
    Texel {
        of: Type,
        node: usize,
    },
    /// What is given to an output for a picture (DEVICE-67).
    Presented {
        of: Type,
        node: usize,
    },
    /// Which picture of a folder a `texture` names (FILE-34, FILE-35).
    Place {
        of: Type,
        node: usize,
    },
    /// What stands behind `:on` at a film or a sound (FILE-17).
    Events {
        of: Type,
        node: usize,
    },
    /// What is given to an output for sound (DEVICE-76).
    Heard {
        of: Type,
        node: usize,
    },
    /// What this device gets as a message (DEVICE-90).
    Told {
        of: Type,
        device: usize,
        node: usize,
    },
    /// What stands behind the address of a message for the network (DEVICE-91).
    Argument {
        of: Type,
        node: usize,
    },
    /// What a cue or a preset gives to a Control of this type (CUE-10).
    Stands {
        want: Type,
        got: Type,
        node: usize,
    },
    /// What `texel` and `sample` read of a raster.
    TexelOf {
        got: Type,
        node: usize,
        out: Type,
    },
    /// The vertex of a curve or a mesh, also of one that a call builds.
    Vertex {
        geometry: Geometry,
        of: Type,
        node: usize,
        is_built: bool,
    },
    /// What the slots of a `draw` get of these `:instances`.
    Instance {
        got: Type,
        item: usize,
        node: usize,
        out: Type,
    },
    /// The fields of an element that `draw-strokes` reads: the types of its vertices and of its id.
    Stroke {
        element: Type,
        node: usize,
        wants: [Type; 2],
    },
    /// What `draw-text` draws one by one.
    Texts {
        got: Type,
        item: usize,
        out: Type,
    },
    /// A value or a function in a slot of a text, the fields of its element, and its place.
    Slot {
        says: Says,
        got: Type,
        element: Type,
        node: usize,
    },
    Lettered {
        element: Type,
        node: usize,
    },
    At {
        got: Type,
        node: usize,
    },
    /// A target from `:into`, and a new one for such a value.
    Target {
        got: Type,
        item: usize,
        node: usize,
        out: Type,
    },
    Drawn {
        value: Type,
        node: usize,
        out: Type,
    },
    /// All that a `merge` takes has one type.
    Merged {
        args: Vec<Type>,
        node: usize,
    },
    /// The type of what `main` sends is the one that an input names which reads it (PORT-42).
    Named {
        of: Type,
        named: Type,
        node: usize,
    },
    /// The same in the end, where neither a send nor a reader has said that type.
    NamedInTheEnd {
        output: usize,
        named: Type,
        node: usize,
    },
    /// The type of what an `xfade` gives.
    Lifted {
        of: Type,
        node: usize,
    },
    /// What nothing says more of than that a pure operator of the library takes it for a list of these is one (COLL-74).
    Listed(Type, Type),
    /// What nothing says anything of is like a hole in the end.
    GivenUp(Type),
    /// What a hole that reads it may still fix, but not what a number in the text is (FIND-17).
    BesideAHole(Type),
    /// What a `prev` writes into its cell.
    Cell {
        cell: Type,
        written: Type,
        target: usize,
    },
    /// The answer of a waiting step that waits for this (STEP-14).
    Answer {
        of: Type,
        until: usize,
        limited: Limited,
        out: Type,
    },
    /// What uses the answer of this step, at the end of the round (STEP-57); and what it waits for, where that is the
    /// answer, too.
    Answered {
        step: usize,
        out: Type,
        waited: Option<Type>,
    },
    /// This sequence gives values, and it may end (STEP-20): at the end of the round, and once their type is known.
    MayEnd {
        of: Type,
        node: usize,
    },
    Ends {
        of: Type,
        node: usize,
    },
    /// A step gives nothing that somebody takes (STEP-40).
    Unheard {
        got: Type,
        node: usize,
    },
}

/// The checks that wait, by the order in which they came.
#[derive(Default)]
pub(super) struct Waiting<'a> {
    /// Each with the expression whose type the walk was at when it came ([`Checker::here`]).
    checks: BTreeMap<i64, (Later<'a>, Option<usize>)>,
    /// The numbers of the first and of the last of all that came.
    first: i64,
    next: i64,
    /// For each open type, the checks that wait for it.
    by: HashMap<u32, Vec<i64>>,
    /// The same of those that need nothing but this type: another open type in its place changes nothing.
    by_it_alone: HashMap<u32, Vec<i64>>,
    /// Those of which a type has changed since they were looked at.
    changed: BTreeSet<i64>,
    /// For each `for-each` whose type waits, that check.
    eaches: HashMap<usize, i64>,
    /// While something is only tried, what has changed.
    tried: Option<Tried<'a>>,
}

/// What a trial has changed among the checks that wait ([`Checker::try_out`]).
#[derive(Default)]
struct Tried<'a> {
    /// The checks that ran, and those that no list of an open type may name any more.
    ran: Vec<(i64, (Later<'a>, Option<usize>))>,
    looked_at: Vec<i64>,
    /// How many of the first in the list of an open type are among them already.
    noted: HashMap<u32, usize>,
    /// What they noted for the first time: of a place that mixes, of a call of an own sign, of one that is like a hole,
    /// or of a form with patterns that lacks a branch.
    mixed: Vec<usize>,
    own_calls: Vec<(usize, usize)>,
    of_unread_signs: Vec<usize>,
    lacking: Vec<usize>,
}

/// Where a trial began, with what the checker had found by then.
pub(super) struct Trial {
    types: usize,
    next: i64,
    sides: usize,
    heard: usize,
    computed: usize,
    interfaces_met: usize,
    asked: usize,
    found: BTreeSet<(u32, &'static str)>,
    found_in: HashMap<(u32, &'static str), Option<usize>>,
    open: Option<&'static str>,
    place: Option<(&'static str, usize)>,
    placeless: Option<&'static str>,
    stops: usize,
}

/// What a trial found, each with the form in which it did.
pub(super) type FoundIn = BTreeMap<(u32, &'static str), Option<usize>>;

impl Later<'_> {
    /// Whether the check always runs as soon as one type is known.
    fn needs_one_type(&self) -> bool {
        matches!(
            self,
            Later::Field { .. }
                | Later::Presented { .. }
                | Later::Place { .. }
                | Later::Events { .. }
                | Later::Heard { .. }
                | Later::Told { .. }
                | Later::Argument { .. }
                | Later::Stands { .. }
                | Later::Chosen { .. }
                | Later::NoFunction { .. }
                | Later::Kept { .. }
                | Later::With { .. }
                | Later::Covered { .. }
                | Later::States { .. }
                | Later::Word { .. }
                | Later::Result { .. }
                | Later::Key { .. }
                | Later::FixedSize { .. }
                | Later::Mixed { .. }
                | Later::Shown { .. }
                | Later::Pattern { .. }
                | Later::PartOfAnId { .. }
                | Later::ReadBack { .. }
                | Later::ByRaster { .. }
                | Later::Texel { .. }
                | Later::TexelOf { .. }
                | Later::Answer { .. }
                | Later::Ends { .. }
                | Later::Unheard { .. }
                | Later::Vertex { .. }
                | Later::Instance { .. }
                | Later::Stroke { .. }
                | Later::Texts { .. }
                | Later::Slot { .. }
                | Later::Lettered { .. }
                | Later::At { .. }
                | Later::Target { .. }
                | Later::Drawn { .. }
                | Later::OverEither { .. }
                | Later::Raised { .. }
        )
    }
}

impl<'a> Checker<'_, 'a> {
    /// The open types that a check waits for: none where it can run.
    fn waits_for(&mut self, check: &Later<'a>) -> Vec<u32> {
        // Until it is known at all, or known that it is a number.
        let root = |types: &mut Types, of: Type| {
            types.shorten(of);
            match types.now(of) {
                Type::Var(v) => vec![v],
                Type::Con(_) => Vec::new(),
            }
        };
        let plain = |types: &mut Types, of: Type| match types.is_plain(of) {
            true => root(types, of),
            false => Vec::new(),
        };
        match check {
            Later::Field { of, .. } | Later::Presented { of, .. } => {
                let waits = root(&mut self.types, *of);
                // Without two axes it is no picture, whatever its texels are.
                let is_presented = matches!(check, Later::Presented { .. });
                let needs_its_texels =
                    !is_presented || self.types.shape(*of) == Shape::Raster(Dimensions::Two);
                match self.types.texel_of(*of).filter(|_| needs_its_texels) {
                    Some(texel) => root(&mut self.types, texel),
                    None => waits,
                }
            }
            Later::Chosen { got: of, .. }
            | Later::Stands { want: of, .. }
            | Later::NoFunction { of, .. }
            | Later::Place { of, .. }
            | Later::Events { of, .. }
            | Later::Heard { of, .. }
            | Later::Told { of, .. }
            | Later::Argument { of, .. }
            | Later::Kept { of, .. }
            | Later::Covered { of, .. }
            | Later::States { of, .. }
            | Later::Word { of, .. }
            | Later::Result { out: of, .. }
            | Later::OverEither { first: of, .. }
            | Later::Raised { of, .. }
            | Later::Mixed { of, .. }
            | Later::Shown { of, .. }
            | Later::Pattern { of, .. }
            | Later::PartOfAnId { of, .. }
            | Later::ReadBack { got: of, .. }
            | Later::ByRaster { got: of, .. }
            | Later::Texel { of, .. }
            | Later::TexelOf { got: of, .. }
            | Later::Answer { of, .. }
            | Later::Ends { of, .. }
            | Later::Unheard { got: of, .. }
            | Later::Vertex { of, .. }
            | Later::Instance { got: of, .. }
            | Later::Stroke { element: of, .. }
            | Later::Texts { got: of, .. }
            | Later::Slot { got: of, .. }
            | Later::Lettered { element: of, .. }
            | Later::At { got: of, .. }
            | Later::Target { got: of, .. }
            | Later::Drawn { value: of, .. } => root(&mut self.types, *of),
            // In an `Option` or a `Result` also what stands in it.
            Later::Key { of, .. }
            | Later::FixedSize {
                of,
                on_the_gpu: Some(true),
                ..
            } => self.open_in_the_built_in(*of),
            // Of a value on the GPU that of its texel.
            Later::With { of, .. } => {
                let texel = self.types.off_the_gpu(*of);
                root(&mut self.types, texel)
            }
            // Where it may lie on the CPU also what a clip carries (COLL-73), and where it may lie on either also the value in
            // one on the GPU.
            Later::FixedSize { of, on_the_gpu, .. } => {
                let of = match on_the_gpu {
                    None => self.types.texel_view(*of),
                    Some(_) => *of,
                };
                self.open_of(self.types.behind_what_is_pooled(of))
            }
            Later::Element { collection: of, .. } | Later::Same { collection: of, .. } => {
                self.open_kind(*of)
            }
            Later::Delegate { of, .. } => plain(&mut self.types, *of),
            Later::Each {
                first, inner, node, ..
            } => {
                let mut waits = match self.ended.contains(node) {
                    true => Vec::new(),
                    false => plain(&mut self.types, *inner),
                };
                waits.extend(self.open_kind(*first));
                waits
            }
            Later::Aggregated { collection: of, .. } | Later::Aggregate { collection: of, .. } => {
                self.open_shapes(&[*of])
            }
            Later::PerTexel { args, .. } => {
                args.iter().for_each(|&of| self.types.shorten(of));
                match self.has_an_image(args) {
                    true => Vec::new(),
                    false => self.open_shapes(args),
                }
            }
            Later::BesideTexels { args, .. } => {
                let args: Vec<Type> = args.iter().map(|&(of, _)| of).collect();
                self.open_shapes(&args)
            }
            Later::Method { values, .. } => {
                let values = values.iter();
                values.flat_map(|&of| self.types.open(of)).collect()
            }
            Later::Images { want, either, .. } => {
                let both = [*want, *either];
                // Each use of a name has one, and each brings what they all stand for a step further away.
                both.iter().for_each(|&of| self.types.shorten(of));
                match self.types.is_any(*either) || self.has_an_image(&both) {
                    true => Vec::new(),
                    false => self.open_shapes(&both),
                }
            }
            Later::OneSays { want, either, .. } => {
                let open = [*want, *either].map(|of| self.types.root(of));
                match open.contains(&None) {
                    true => Vec::new(),
                    false => open.into_iter().flatten().collect(),
                }
            }
            Later::Held { got, .. } | Later::HeldInStates { of: got, .. } => {
                match self.types.is_open(*got) || !self.types.has_function(*got) {
                    true => self.types.open(*got),
                    false => Vec::new(),
                }
            }
            Later::Needs { of, .. } => self.types.open(*of),
            Later::Merged { args, .. } => {
                let args = args.iter();
                args.flat_map(|&of| self.types.open(of)).collect()
            }
            Later::Again { open, .. } => {
                let still = open.iter().filter(|&&v| self.types.is_plain(Type::Var(v)));
                match still.count() == open.len() {
                    true => open
                        .iter()
                        .flat_map(|&v| root(&mut self.types, Type::Var(v)))
                        .collect(),
                    false => Vec::new(),
                }
            }
            // What of its parts is open is a number at most (IFACE-15, DATA-38), and of a function nothing counts.
            Later::Ordering { of, .. } | Later::Equality { of, .. } => {
                match self.types.is_open(*of) || self.types.is_function(*of) {
                    true => root(&mut self.types, *of),
                    false => self.types.open_but_numbers(*of),
                }
            }
            Later::Computed { call, .. } => {
                let is_wrong = self.is_wrong_now(call);
                let is_plain = |&(of, _): &(Type, usize)| self.types.is_plain(of);
                if is_wrong || !call.args.iter().any(is_plain) {
                    return Vec::new();
                }
                let args = call.args.iter();
                args.flat_map(|&(of, _)| self.types.open(of)).collect()
            }
            Later::Own { call, .. } => self.own_waits_for(call),
            Later::NumberOrVector { call, out } => self.waits_for_a_vector(call, *out),
            Later::Named { of, .. } | Later::Lifted { of, .. } => self.types.open(*of),
            // They run at the end.
            Later::Cell { .. }
            | Later::NamedInTheEnd { .. }
            | Later::Answered { .. }
            | Later::MayEnd { .. }
            | Later::Listed(..)
            | Later::GivenUp(_)
            | Later::BesideAHole(_)
            | Later::AsTheName { .. }
            | Later::OneWay { .. }
            | Later::Said { .. }
            | Later::EndOfAnEach(_) => Vec::new(),
        }
    }

    /// What is open of this type itself and of what an `Option` or a `Result` holds in the end.
    fn open_in_the_built_in(&self, of: Type) -> Vec<u32> {
        self.open_of(self.types.behind_the_built_in(of))
    }

    fn open_of(&self, types: Vec<Type>) -> Vec<u32> {
        let open = types.into_iter().filter_map(|of| self.types.root(of));
        open.collect()
    }

    /// A check runs now where the types that it needs are known, else once they are.
    pub(super) fn soon(&mut self, check: Later<'a>) {
        if let Later::Needs {
            interface,
            of,
            node,
        } = check
        {
            self.asked.push((node, interface, of));
        }
        let waits = self.waits_for(&check);
        if waits.is_empty() {
            self.run(check);
        } else {
            // What a name takes as it is comes before anything else that waits for its type.
            let number = match check {
                Later::Images { .. } | Later::OneSays { .. } => {
                    self.waiting.first -= 1;
                    self.waiting.first
                }
                _ => {
                    self.waiting.next += 1;
                    self.waiting.next
                }
            };
            if let Later::Each { node, .. } = check {
                self.waiting.eaches.insert(node, number);
            }
            self.waiting.checks.insert(number, (check, self.here));
            self.wait(number, waits);
        }
    }

    fn wait(&mut self, check: i64, types: Vec<u32>) {
        let needs_one_type = match self.waiting.checks[&check].0 {
            Later::Held { got: of, .. }
            | Later::HeldInStates { of, .. }
            | Later::Needs { of, .. }
            | Later::Ordering { of, .. }
            | Later::Equality { of, .. } => self.types.is_open(of),
            ref check => check.needs_one_type(),
        };
        let by = match needs_one_type {
            true => &mut self.waiting.by_it_alone,
            false => &mut self.waiting.by,
        };
        for of in types {
            let waits = by.entry(of).or_default();
            if waits.last() != Some(&check) {
                waits.push(check);
            }
        }
    }

    /// Notes the checks that wait for what has been fixed since.
    fn note_changes(&mut self) {
        for of in std::mem::take(&mut self.types.fixed) {
            if let Some(names) = self.unmet.by.remove(&of) {
                self.unmet.changed.extend(names);
            }
            if let Some(checks) = self.waiting.by.remove(&of) {
                self.waiting.changed.extend(checks);
            }
            let Some(mut checks) = self.waiting.by_it_alone.remove(&of) else {
                continue;
            };
            if let Some(tried) = &mut self.waiting.tried {
                let noted = tried.noted.remove(&of).unwrap_or(0);
                tried.looked_at.extend(&checks[noted..]);
            }
            self.types.shorten(Type::Var(of));
            match self.types.now(Type::Var(of)) {
                Type::Var(other) => {
                    // The longer list takes the shorter one in.
                    let there = self.waiting.by_it_alone.entry(other).or_default();
                    if there.len() < checks.len() {
                        std::mem::swap(there, &mut checks);
                        if let Some(tried) = &mut self.waiting.tried {
                            tried.noted.insert(other, there.len());
                        }
                    }
                    there.append(&mut checks);
                }
                Type::Con(_) => self.waiting.changed.extend(checks),
            }
        }
        if std::mem::take(&mut self.types.let_go) {
            self.waiting.changed.extend(self.waiting.checks.keys());
        }
    }

    /// From here on everything is only tried: what is found by now is set aside until the end of the trial.
    pub(super) fn try_out(&mut self) -> Trial {
        self.note_changes();
        debug_assert!(self.waiting.tried.is_none(), "one trial at a time");
        self.waiting.tried = Some(Tried::default());
        Trial {
            types: self.types.mark(),
            next: self.waiting.next,
            sides: self.sides.len(),
            heard: self.heard.len(),
            computed: self.computed.len(),
            interfaces_met: self.interfaces_met.len(),
            asked: self.asked.len(),
            found: std::mem::take(&mut self.found),
            found_in: std::mem::take(&mut self.found_in),
            open: self.open,
            place: self.place,
            placeless: self.placeless,
            stops: self.stops.len(),
        }
    }

    /// Whether what is found now is only what would be found if an open type were this one.
    pub(super) fn is_trying(&self) -> bool {
        self.waiting.tried.is_some()
    }

    /// This place mixes values of this type.
    pub(super) fn note_mixed(&mut self, node: usize, of: Type) {
        if let Entry::Vacant(place) = self.mixed.entry(node) {
            place.insert(of);
            if let Some(tried) = &mut self.waiting.tried {
                tried.mixed.push(node);
            }
        }
    }

    /// The places that mix values of a type that is not known yet, each with this type and with what is open in it.
    pub(super) fn open_where_it_mixes(&mut self) -> Vec<(usize, Type, HashSet<u32>)> {
        let lerp = self.scoped.common(Common::Lerp);
        let checks = self.waiting.checks.values();
        let waiting = checks.filter_map(|(check, _)| match *check {
            Later::Needs {
                interface,
                of,
                node,
            } if interface == lerp => Some((node, of)),
            _ => None,
        });
        // Of rasters the texels wait once the place is noted.
        let waiting = waiting.filter(|(node, _)| !self.mixed.contains_key(node));
        let noted = self.mixed.iter().map(|(&node, &of)| (node, of));
        let mixed: Vec<(usize, Type)> = noted.chain(waiting).collect();
        let mixed = mixed.into_iter().map(|(node, of)| {
            let open: HashSet<u32> = self.types.open(of).into_iter().collect();
            (node, of, open)
        });
        mixed.filter(|(.., open)| !open.is_empty()).collect()
    }

    /// This step of a call is one of the own sign that is this form on the top level.
    pub(super) fn note_own_call(&mut self, call: (usize, usize), sign: usize) {
        let is_new = self.own_calls.insert(call, sign).is_none();
        if let Some(tried) = self.waiting.tried.as_mut().filter(|_| is_new) {
            tried.own_calls.push(call);
        }
    }

    /// This call is like a hole, for a sign of its name is not read.
    pub(super) fn note_unread_sign(&mut self, call: usize) {
        let is_new = self.of_unread_signs.insert(call);
        if let Some(tried) = self.waiting.tried.as_mut().filter(|_| is_new) {
            tried.of_unread_signs.push(call);
        }
    }

    /// This form with patterns lacks a branch; with it the cases in its patterns that are of no enum.
    pub(super) fn note_lacking(&mut self, form: usize, of_no_enum: Vec<usize>) {
        let is_new = self.lacking.insert(form, of_no_enum).is_none();
        if let Some(tried) = self.waiting.tried.as_mut().filter(|_| is_new) {
            tried.lacking.push(form);
        }
    }

    /// What was tried holds.
    pub(super) fn keep(&mut self, trial: Trial) {
        self.waiting.tried = None;
        let found = std::mem::replace(&mut self.found, trial.found);
        let found_in = std::mem::replace(&mut self.found_in, trial.found_in);
        for at in found {
            self.find_in(at, found_in.get(&at).copied().flatten());
        }
    }

    /// Nothing of what was tried holds: what it found.
    pub(super) fn go_back(&mut self, trial: Trial) -> FoundIn {
        let tried = self.waiting.tried.take().expect("a trial");
        self.types.undo(trial.types);
        self.waiting.checks.split_off(&(trial.next + 1));
        self.waiting.changed.split_off(&(trial.next + 1));
        self.waiting.changed.extend(tried.looked_at);
        for (number, check) in tried.ran {
            if number <= trial.next {
                self.waiting.changed.insert(number);
                self.waiting.checks.insert(number, check);
            }
        }
        self.sides.truncate(trial.sides);
        self.heard.truncate(trial.heard);
        self.computed.truncate(trial.computed);
        self.interfaces_met.truncate(trial.interfaces_met);
        self.asked.truncate(trial.asked);
        for node in tried.mixed {
            self.mixed.remove(&node);
        }
        for call in tried.own_calls {
            self.own_calls.remove(&call);
        }
        for node in tried.of_unread_signs {
            self.of_unread_signs.remove(&node);
        }
        for form in tried.lacking {
            self.lacking.remove(&form);
        }
        (self.open, self.place) = (trial.open, trial.place);
        self.placeless = trial.placeless;
        self.stops.truncate(trial.stops);
        let found = std::mem::replace(&mut self.found, trial.found);
        let found_in = std::mem::replace(&mut self.found_in, trial.found_in);
        let found = found.into_iter();
        found
            .map(|at| (at, found_in.get(&at).copied().flatten()))
            .collect()
    }

    /// What the checks that wait find with the types as they are now; nothing of it stays.
    pub(super) fn findings_now(&mut self) -> FoundIn {
        let trial = self.try_out();
        self.run_waiting();
        self.go_back(trial)
    }

    /// Runs the checks that wait until none of them gets further: over and over from the first to the
    /// last, those too that came meanwhile.
    pub(super) fn run_waiting(&mut self) {
        self.run_waiting_in(None);
    }

    /// The same, but only for the checks that this place waits for, or something in it.
    pub(super) fn run_waiting_in(&mut self, whole: Option<usize>) {
        let here = self.here;
        let mut elsewhere = Vec::new();
        let mut from = i64::MIN;
        loop {
            self.note_changes();
            let Some(&number) = self.waiting.changed.range(from..).next() else {
                if from == i64::MIN || self.types.is_large() {
                    break;
                }
                from = i64::MIN;
                continue;
            };
            self.waiting.changed.remove(&number);
            if let (Some(whole), Some((_, place))) = (whole, self.waiting.checks.get(&number))
                && !place.is_some_and(|place| self.lies_in(place, whole))
            {
                elsewhere.push(number);
                from = number + 1;
                continue;
            }
            if let Some(tried) = &mut self.waiting.tried {
                tried.looked_at.push(number);
            }
            self.types.visited += 1;
            from = number + 1;
            let Some((check, place)) = self.waiting.checks.get(&number).cloned() else {
                continue;
            };
            let waits = self.waits_for(&check);
            if waits.is_empty() {
                self.waiting.checks.remove(&number);
                if let Some(tried) = &mut self.waiting.tried {
                    tried.ran.push((number, (check.clone(), place)));
                }
                self.here = place;
                self.run(check);
            } else {
                self.wait(number, waits);
            }
        }
        self.waiting.changed.extend(elsewhere);
        self.here = here;
    }

    pub(super) fn run(&mut self, check: Later<'a>) {
        match check {
            Later::Field {
                of,
                field,
                node,
                out,
            } => self.field(of, field, node, out),
            Later::Chosen { got, node } => {
                if self.types.is_function(got) {
                    self.report("E-FUNKTION-01", self.line(node));
                    self.give_up(&[got]);
                }
            }
            Later::Held {
                got,
                node,
                element,
                among,
            } => self.held(got, node, element, &among),
            Later::NoFunction { of, node } => {
                if self.types.is_function(of) {
                    self.report("E-FUNKTION-03", self.line(node));
                }
            }
            Later::Kept { of, node } => self.kept(of, node),
            Later::Needs {
                interface,
                of,
                node,
            } => self.needs(interface, of, node),
            Later::With { of, node } => _ = self.with_of(of, node),
            Later::Covered { of, cases, node } => self.covered(node, of, cases),
            Later::States { of, start } => self.are_states(of, start),
            Later::HeldInStates { of, states } => self.no_function_in_states(of, &states),
            Later::Word { of, leaf } => self.word(of, leaf),
            Later::Merged { args, node } => self.merged(&args, node),
            Later::Ordering { of, node } => self.ordering(of, node),
            Later::Equality { of, node } => self.equality(of, node),
            Later::Own { call, out } => self.own_sign(&call, out),
            Later::NumberOrVector { call, out } => self.is_a_vector_there(call, out),
            Later::OverEither { of, node, out, .. } => self.over_either(of, node, out),
            Later::Raised { of, given, out } => self.is_raised(of, given, out),
            Later::GivenUp(of) => self.give_up(&[of]),
            Later::BesideAHole(of) => {
                let open = self.types.open_but_numbers(of).into_iter();
                self.holes.extend(open.map(Type::Var));
            }
            Later::Listed(of, element) => {
                let list = self.types.list(element);
                self.types.unify(of, list);
            }
            Later::Computed { call, out } => self.computes(&call, out),
            Later::Result { call, out } => self.result(&call, out),
            Later::Element {
                collection,
                node,
                out,
            } => self.element(collection, node, out),
            Later::Same {
                collection,
                of_events,
                node,
                out,
            } => self.same(collection, of_events, node, out),
            Later::Delegate { of, node } => self.may_be_a_delegate(of, node),
            Later::Each {
                first,
                inner,
                element,
                out,
                node,
                last,
            } => self.each(first, inner, element, out, node, last),
            Later::EndOfAnEach(node) => {
                if self.ended.insert(node)
                    && let Some(&number) = self.waiting.eaches.get(&node)
                {
                    self.waiting.changed.insert(number);
                }
            }
            Later::OneWay { node, out } => self.one_way(node, out),
            Later::Said { of, value } => self.said_by_its_place(of, value),
            Later::Key { of, node } => self.key(of, node),
            Later::FixedSize {
                of,
                node,
                on_the_gpu,
            } => self.fixed_size(of, node, on_the_gpu),
            Later::Mixed { of, node, call } => self.mixes(of, node, call),
            Later::Again { asks, .. } => self.soon(*asks),
            Later::Presented { of, node } => self.is_shown(of, node),
            Later::Stands { want, got, node } => _ = self.expect(want, got, node, MISFIT),
            Later::Shown { of, node } => self.has_a_text(of, node),
            Later::Place { of, node } => self.is_a_place(of, node),
            Later::Events { of, node } => self.are_events(of, node),
            Later::Heard { of, node } => self.is_heard(of, node),
            Later::Told { of, device, node } => self.is_told(of, device, node),
            Later::Argument { of, node } => self.is_an_argument(of, node),
            Later::Pattern { of, node } => self.fits_its_pattern(of, node),
            Later::PartOfAnId { of, call } => self.part_of_an_id(of, call),
            Later::ReadBack {
                got,
                cell,
                read,
                start,
                node,
            } => self.read_back(got, cell, read, start, node),
            Later::PerTexel {
                texel,
                args,
                node,
                out,
            } => self.lifted(texel, &args, node, out),
            Later::BesideTexels { args, values } => self.beside_texels(&args, &values),
            Later::Method {
                interface,
                values,
                node,
                out,
            } => self.which_method(interface, &values, node, out),
            Later::Images { want, either, node } => self.is_an_image(want, either, node),
            Later::AsTheName { want, either, node } => self.no_other_says_it(want, either, node),
            Later::OneSays { want, either, node } => self.one_says_it(want, either, node),
            Later::ByRaster {
                what,
                got,
                item,
                node,
                out,
            } => self.is_by_raster(what, got, item, node, out),
            Later::Texel { of, node } => self.only_texels(of, node),
            Later::TexelOf { got, node, out } => self.is_read_of(got, node, out),
            Later::Aggregated {
                collection,
                node,
                out,
            } => self.aggregated(collection, node, out),
            Later::Aggregate {
                of,
                collection,
                over,
                node,
                out,
            } => self.is_aggregated(of, collection, over, node, out),
            Later::Vertex {
                geometry,
                of,
                node,
                is_built,
            } => self.vertex(geometry, of, node, is_built),
            Later::Instance {
                got,
                item,
                node,
                out,
            } => self.instance(got, item, node, out),
            Later::Stroke {
                element,
                node,
                wants,
            } => self.stroke(element, node, wants),
            Later::Texts { got, item, out } => self.text_or_texts(got, item, out),
            Later::Slot {
                says,
                got,
                element,
                node,
            } => self.slot_of_a_text(says, got, element, node),
            Later::Lettered { element, node } => self.fields_of_a_text(element, node),
            Later::At { got, node } => self.place_of_a_text(got, node),
            Later::Target {
                got,
                item,
                node,
                out,
            } => self.target(got, item, node, out),
            Later::Drawn { value, node, out } => self.new_target(value, node, out),
            Later::Named { of, named, node } => {
                self.names(of, named, node);
            }
            Later::NamedInTheEnd {
                output,
                named,
                node,
            } => {
                let of = self.sent.get(&output).copied();
                let is_open = |of: &Type| {
                    let mut open = self.types.open(*of).into_iter();
                    open.any(|v| !self.types.is_number(Type::Var(v)))
                };
                if let Some(of) = of.filter(is_open) {
                    self.names(of, named, node);
                }
            }
            Later::Lifted { of, node } => self.lifts_a_fade(of, node),
            Later::Cell {
                cell,
                written,
                target,
            } => self.fits_cell(cell, written, target),
            Later::Answer {
                of,
                until,
                limited,
                out,
            } => self.answer(of, until, limited, out),
            Later::Answered { step, out, waited } => self.is_answered(step, out, waited),
            Later::MayEnd { of, node } => self.soon(Later::Ends { of, node }),
            Later::Ends { of, node } => self.gives_values_and_ends(of, node),
            Later::Unheard { got, node } => {
                self.expect(UNIT, got, node, "E-TYP-08");
            }
        }
    }
}
