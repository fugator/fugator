//! What is small, and what stands from tick to tick (`71-incremental`): INCR-15 to INCR-21, as far
//! as a finding rests on it: whether something stands for each element of a `for-each` (COLL-56), and whether
//! what runs in every tick is small (INCR-28, `rates`).

use std::cell::{Cell, OnceCell, RefCell};
use std::collections::{HashMap, HashSet};

use super::collections::is_of_collections;
use super::matching::{branches_of_a_match, fading_of};
use super::names::circles;
use super::unknown;
use super::{Hole, MANY_FINDINGS, Role, Scoped};
use crate::check::{Side, Sides, Ways};
use crate::collection::Operation;
use crate::leaf;
use crate::library::{Generic, OverScores};
use crate::meant::Meant;
use crate::medium::Look;
use crate::read::{Bracket, Item, Tree};
use crate::stateful::Stateful;
use crate::text::goes_over_a_text;
use crate::{module, part};

/// The box of the model where only a call knows which function a value names (INCR-18).
const INSTANCES: &str = "small-instances";
/// The box of the model where the work of a form on the GPU may be fixed (INCR-15).
const GPU_WORK: &str = "gpu-work";

/// How many methods, each in the body of the one before, the engine looks into.
const MOST_IN_ONE_ANOTHER: usize = 200;

/// What is small in a program whose types are known.
pub(crate) struct Small<'x, 'a> {
    pub(super) tree: &'x Tree<'a>,
    pub(super) out: &'x Scoped,
    /// Where the names of methods lead.
    ways: &'x Ways,
    /// Which functions a call runs, and which holes may name one.
    meant: &'x Meant,
    /// On which side each part computes.
    pub(super) sides: &'x Sides,
    /// What only the types say.
    types: OfTypes<'x>,
    /// Where each `fn` and `defop` is named (INCR-20): the leaves of its name, or the `fn` itself where it has
    /// none.
    named: HashMap<usize, Vec<usize>>,
    /// Of these the places on the CPU and those on the GPU, for each function that is named on both.
    named_on: [HashMap<usize, Vec<usize>>; 2],
    /// Of each function that was looked at, and of each form whose work on the GPU is fixed, whether something in its
    /// body is not small on this side.
    functions: RefCell<HashMap<There, Result<bool, &'static str>>>,
    /// The operators and the methods that lie in a circle of calls, where one of them calls a method.
    circles: OnceCell<Circles>,
    /// How many methods lie around the one that is looked at.
    depth: Cell<usize>,
    /// Whether something is small to the model that is not ([`Within::misses`]).
    misses: Cell<bool>,
}

/// A function or a form, on the side where it computes: what is fixed work on the GPU is not small on the CPU.
type There = (usize, Side);

/// What the types say of an expression.
#[derive(Clone, Copy)]
pub(crate) struct OfTypes<'x> {
    /// Whether the collection here is a pool on the GPU, or why nobody knows.
    pub(crate) is_on_the_gpu: &'x dyn Fn(usize) -> Result<bool, &'static str>,
    /// Whether this expression gets its value from a hole: a form that takes it never runs (INCR-15).
    pub(crate) is_from_a_hole: &'x dyn Fn(usize) -> bool,
    /// Whether it is a list.
    pub(crate) is_a_list: &'x dyn Fn(usize) -> bool,
    /// Whether it is a function.
    pub(crate) is_a_function: &'x dyn Fn(usize) -> bool,
    /// For each function that a form gets, and that is neither written there nor a name, what those compute that come there.
    pub(crate) given: &'x HashMap<usize, Vec<usize>>,
}

/// The operators and the methods that lie in a circle of calls.
struct Circles {
    /// The types say of each call in the circle which instance it takes.
    certain: HashSet<usize>,
    /// They may lie in one.
    possible: HashSet<usize>,
}

/// Whether something can stand at the places from which a function runs, as bits.
type Stands = u8;
const YES: Stands = 1;
const NO: Stands = 2;
/// Only an instance knows it.
const UNKNOWN: Stands = 4;

/// Whether the text describes what a call with this head computes, also where it is not written as it must be (FIND-09): of
/// a declaration, that it computes nothing. It does not of a type and of a name that has a value.
fn is_of_an_expression(head: &str) -> bool {
    let is_none = matches!(
        head,
        "frame" | "now" | "tick-dt" | "tick-rate" | "wall-clock"
    );
    let computes = matches!(head, "Some" | "None") || !leaf::begins_with_a_capital(head);
    is_declared(head) || module::is_given(head) && !is_none && computes
}

/// Whether a call with this head is a declaration, wherever it stands.
fn is_declared(head: &str) -> bool {
    matches!(head, "Pen" | "Stored" | "Timeline") || unknown::is_declared(head)
}

/// Where each function is named: a `defop` by its name, the `fn` that a `let` binds by the bound name, any other
/// where it is written.
fn names(tree: &Tree<'_>, out: &Scoped, ways: &Ways) -> HashMap<usize, Vec<usize>> {
    let mut named: HashMap<usize, Vec<usize>> = HashMap::new();
    let by_a_let = |binding: usize| {
        let of = &out.bindings[binding];
        out.roles[of.form].is_let().then_some(of.expression)
    };
    for binding in 0..out.bindings.len() {
        if let Some(function) = by_a_let(binding) {
            named.entry(function).or_default();
        }
    }
    for used in &out.uses {
        if let Some(function) = by_a_let(used.binding) {
            named.entry(function).or_default().push(used.node);
        }
    }
    for (node, role) in out.roles.iter().enumerate() {
        let (defop, name) = match *role {
            Role::Fn { .. } => {
                named.entry(node).or_insert_with(|| vec![node]);
                continue;
            }
            Role::Call { defop, .. } => (defop, tree.children(node)[0]),
            Role::Bare { defop, .. } => (defop, node),
            _ => continue,
        };
        named.entry(out.defops[defop].node).or_default().push(name);
    }
    let mut places: Vec<usize> = ways.places().collect();
    places.sort_unstable();
    for node in places {
        let name = tree.children(node).first().copied().unwrap_or(node);
        for method in ways.leads(out, node) {
            named.entry(method).or_default().push(name);
        }
    }
    named
}

/// The functions that one walk looks into, and the forms whose work on the GPU is fixed (INCR-15).
struct Within {
    /// Those that it is in, from outside to inside.
    open: Vec<Open>,
    /// Each that it began, with how many it began before.
    begun: HashMap<There, usize>,
    /// Those that ended and lie in a circle with one that is still open: what they are is known once the first of the
    /// circle ends.
    waiting: Vec<There>,
    /// Those of a circle that goes through a form, once it ended. Nothing more is known of them: from elsewhere the walk
    /// may come to the form first, and then that comes back to itself.
    unknown: HashSet<There>,
    /// Whether the walk came to such a circle from outside. That is not small (INCR-15), but the model looks into each
    /// function once, and finds nothing there (#1332).
    misses: bool,
}

/// One that the walk is in.
struct Open {
    id: There,
    /// How many the walk began before it.
    number: usize,
    /// The first one that it comes back to, by that number, also through what it calls: a circle (CYCLE-01, INCR-18).
    /// `usize::MAX` where it comes back to none.
    least: usize,
    /// How many waited when it began.
    waiting: usize,
}

impl Within {
    fn new(function: Option<There>) -> Within {
        let mut within = Within {
            open: Vec::new(),
            begun: HashMap::new(),
            waiting: Vec::new(),
            unknown: HashSet::new(),
            misses: false,
        };
        if let Some(function) = function {
            within.begin(function);
        }
        within
    }

    /// Whether the walk goes into this function or form, of which nothing is known yet: a second time it adds nothing.
    fn begin(&mut self, id: There) -> bool {
        if self.unknown.contains(&id) {
            return false;
        }
        if let Some(&number) = self.begun.get(&id) {
            // It is open, or waits for one that is.
            if let Some(last) = self.open.last_mut() {
                last.least = last.least.min(number);
            }
            return false;
        }
        let number = self.begun.len();
        self.begun.insert(id, number);
        self.open.push(Open {
            id,
            number,
            least: usize::MAX,
            waiting: self.waiting.len(),
        });
        true
    }

    /// Ends the innermost one: all that are known now to compute nothing that is not small.
    fn end(&mut self, is_a_form: impl Fn(usize) -> bool) -> Vec<There> {
        let ended = self.open.pop().expect("one that began");
        self.waiting.push(ended.id);
        if ended.least < ended.number {
            let around = self.open.last_mut().expect("the one it comes back to");
            around.least = around.least.min(ended.least);
            return Vec::new();
        }
        let is_a_circle = ended.least == ended.number;
        let known = self.waiting.split_off(ended.waiting);
        self.misses |= is_a_circle && known.iter().any(|&(id, _)| is_a_form(id));
        match self.misses {
            true => {
                self.unknown.extend(known);
                Vec::new()
            }
            false => known,
        }
    }
}

/// Whether a form with this head goes over a collection, the texels of a raster or a text, or is a native operator of the
/// library (INCR-15). The last ones the engine does not know yet.
pub(super) fn is_a_word_for_a_loop(head: &str) -> bool {
    head == "generate"
        || is_over_a_collection(head)
        || goes_over_a_text(head)
        || matches!(head, "layout" | "hud")
        || Stateful::of(head).is_some_and(Stateful::is_not_small)
        || matches!(
            head,
            "contains?" | "distinct" | "drop" | "merge" | "reverse" | "set-at" | "sort" | "sort-by"
        )
        || OverScores::named(head).is_some_and(OverScores::goes_over_all)
}

/// Whether a form with this head goes over a collection, and runs the function that it gets (INCR-17, INCR-21).
fn is_over_a_collection(head: &str) -> bool {
    is_of_collections(head)
        || matches!(
            head,
            "merge"
                | "curve"
                | "fit-curve"
                | "mesh"
                | "draw"
                | "draw-strokes"
                | "draw-text"
                | "text"
                | "anim"
                | "fit-anim"
        )
        || Generic::of(head).is_some_and(Generic::goes_over_a_collection)
        || Stateful::of(head).is_some_and(Stateful::compares_lists)
}

/// What is still to be looked at.
enum Part {
    /// These nodes, up to the second one, as what they stand in computes on this side.
    Nodes(usize, usize, Side),
    /// Nothing more of the body of the function that the walk is in.
    End,
}

/// Whether what a node does itself is small.
enum Size<'x> {
    Small,
    NotSmall,
    /// Where all of these are, on this side.
    OfThese(Vec<usize>, Side),
    /// Where the body of this function is.
    OfTheBody(usize, &'x [usize]),
}

impl<'x, 'a> Small<'x, 'a> {
    pub(crate) fn new(
        tree: &'x Tree<'a>,
        out: &'x Scoped,
        ways: &'x Ways,
        meant: &'x Meant,
        sides: &'x Sides,
        types: OfTypes<'x>,
    ) -> Small<'x, 'a> {
        let named = names(tree, out, ways);
        let named_on = sides.named_on(tree, out, meant, &named);
        Small {
            tree,
            out,
            ways,
            meant,
            sides,
            types,
            named,
            named_on,
            functions: RefCell::default(),
            circles: OnceCell::new(),
            depth: Cell::new(0),
            misses: Cell::new(false),
        }
    }

    /// Whether the model took something for small that is not.
    pub(crate) fn takes_for_small(&self) -> bool {
        self.misses.get()
    }

    /// Where this function is named.
    pub(super) fn named(&self, function: usize) -> &[usize] {
        self.named.get(&function).map_or(&[], |places| places)
    }

    /// Of these places those on this side, one that gives it a further name where that name stands; all of them where there is
    /// none, since what it reads there of its parameters comes from here (INCR-43).
    pub(super) fn named_on(&self, function: usize, side: Side) -> &[usize] {
        let on = &self.named_on[usize::from(side == Side::Gpu)];
        on.get(&function)
            .map_or_else(|| self.named(function), |places| places)
    }

    /// The holes whose content may call this function from outside (FIND-17). One in a function through which that call
    /// would go on calls none of them first.
    pub(super) fn calling_holes(&self, function: usize, through: &[usize]) -> Vec<usize> {
        self.meant.calling_holes(self.out, function, through)
    }

    /// Whether a hole computes in this body, also in what it calls: what comes there may bring something that stands
    /// (FIND-17).
    fn has_a_hole(&self, body: &[usize]) -> bool {
        let out = self.out;
        let mut todo = match out.blanks.is_empty() {
            true => Vec::new(),
            false => body.to_vec(),
        };
        let mut seen: HashSet<usize> = todo.iter().copied().collect();
        while let Some(place) = todo.pop() {
            let here = place..out.ends[place];
            if out.blanks.range(here).next().is_some() {
                return true;
            }
            let named = self.called_by_names(place);
            let next: Vec<usize> = self.leads_from(place).chain(named).collect();
            todo.extend(next.into_iter().filter(|&next| seen.insert(next)));
        }
        false
    }

    /// Whether something stands for each element of a `for-each` in its body (COLL-56).
    pub(crate) fn stands_for_each(
        &self,
        body: &[usize],
        each: usize,
    ) -> Result<bool, &'static str> {
        // In a GPU body nothing does (INCR-21).
        let is_on_the_cpu = self.sides.of(each).contains(&Side::Cpu);
        Ok(is_on_the_cpu && self.look(body, None, Side::Cpu)? && self.can_stand(each)?)
    }

    /// Whether something that is like a hole computes in a `for-each`, also in what it calls (FIND-03, FIND-12): then
    /// nothing says that nothing stands in it. What stands beside the body, such as a collection, may call anything.
    /// `like_holes` are the calls that only the types show to be like one.
    ///
    /// As the model has it, a name leads also to each `fn` that stands somewhere in its expression, such as in the raster
    /// that it names, though that computes where the expression stands (INCR-20): `as_the_model`.
    pub(crate) fn may_stand_for_each(
        &self,
        body: &[usize],
        each: usize,
        like_holes: &HashSet<usize>,
        as_the_model: bool,
    ) -> bool {
        if self.has_a_hole(body) {
            return true;
        }
        let end = self.out.ends[each];
        let mut seen: HashSet<usize> = HashSet::new();
        let mut todo = body.to_vec();
        while let Some(place) = todo.pop() {
            if seen.insert(place) {
                todo.extend(self.leads_from(place));
                todo.extend(self.called_by_names(place));
            }
        }
        let is_in_the_body = |at: usize| {
            let mut body = body.iter();
            at == each || body.any(|&k| (k..self.out.ends[k]).contains(&at))
        };
        let own = |at: usize| (each..end).contains(&at) && !is_in_the_body(at);
        let mut todo: Vec<usize> = seen.drain().chain([each]).collect();
        while let Some(place) = todo.pop() {
            if !seen.insert(place) {
                continue;
            }
            if self.out.is_incomplete(self.tree, place) {
                return true;
            }
            for at in place..self.out.ends[place] {
                if like_holes.contains(&at) {
                    return true;
                }
                // Its body the checker does not read.
                let is_unread = matches!(
                    self.out.roles[at],
                    Role::Hole {
                        of: Hole::Defop,
                        ..
                    }
                );
                if is_unread && !own(at) {
                    return true;
                }
                todo.extend(Ways::of_an_operator(self.out, at).filter(|_| !own(at)));
            }
            todo.extend(self.functions_read(place));
            if as_the_model {
                todo.extend(self.functions_in_what_is_read(place));
            }
        }
        false
    }

    /// The operators and the methods that the names here may lead to.
    fn leads_from(&self, place: usize) -> impl Iterator<Item = usize> + '_ {
        let nodes = place..self.out.ends[place];
        nodes.flat_map(|at| self.ways.leads(self.out, at))
    }

    /// What the names of a `let` that stand here call, also through a further name: a `fn`, an operator or the methods.
    fn called_by_names(&self, place: usize) -> Vec<usize> {
        let here = place..self.out.ends[place];
        let used = self.out.uses.iter().enumerate();
        let used = used.filter(|(_, used)| here.contains(&used.node));
        let mut found = Vec::new();
        for (used, _) in used {
            let mut of = self.out.behind_a_use(used);
            while let Role::Body { body, .. } = &self.out.roles[of] {
                of = *body.last().expect("it is not empty");
            }
            match self.out.roles[of] {
                Role::Fn { .. } => found.push(of),
                Role::Bare { .. } => found.extend(self.ways.leads(self.out, of)),
                _ => {}
            }
        }
        found
    }

    /// Each `fn` that is the value of a name which stands here.
    fn functions_read(&self, place: usize) -> impl Iterator<Item = usize> + '_ {
        let here = place..self.out.ends[place];
        let used = self.out.uses.iter();
        let used = used.filter(move |used| here.contains(&used.node));
        used.filter_map(|used| {
            let of = &self.out.bindings[used.binding];
            let is_one = self.out.roles[of.form].is_let()
                && matches!(self.out.roles[of.expression], Role::Fn { .. });
            is_one.then_some(of.expression)
        })
    }

    /// Each `fn` in the expression of a name which stands here, but not in that of a name within it.
    fn functions_in_what_is_read(&self, place: usize) -> Vec<usize> {
        let here = place..self.out.ends[place];
        let used = self
            .out
            .uses
            .iter()
            .filter(|used| here.contains(&used.node));
        let read: HashSet<usize> = used.map(|used| used.binding).collect();
        let functions = self.out.functions.iter();
        let functions = functions.filter(|(_, owner)| read.contains(owner));
        functions.map(|&(function, _)| function).collect()
    }

    /// Whether something computes there on this side that is not small: a list that is written out, what goes over a
    /// collection, and a recursive call (INCR-17, INCR-18); in a GPU body fixed work is (INCR-43). What stands in a `fn`
    /// computes where the `fn` is called (INCR-20). It may be the body of this function, or what this form computes. What ends
    /// the walk is the first such thing in each function that it is in.
    fn look(
        &self,
        body: &[usize],
        function: Option<There>,
        side: Side,
    ) -> Result<bool, &'static str> {
        let mut within = Within::new(function);
        let found = self.look_through(body, side, &mut within);
        if within.misses && found == Ok(false) {
            self.misses.set(true);
        }
        let mut functions = self.functions.borrow_mut();
        functions.extend(within.open.into_iter().map(|of| (of.id, found)));
        found
    }

    fn look_through(
        &self,
        body: &[usize],
        side: Side,
        within: &mut Within,
    ) -> Result<bool, &'static str> {
        let ends = &self.out.ends;
        let ranges = |nodes: &[usize], side: Side| -> Vec<Part> {
            let ranges = nodes.iter().rev();
            ranges.map(|&k| Part::Nodes(k, ends[k], side)).collect()
        };
        let mut todo = ranges(body, side);
        while let Some(part) = todo.pop() {
            let (id, side) = match part {
                Part::Nodes(id, end, _) if id == end => continue,
                Part::Nodes(id, end, side) => {
                    todo.push(Part::Nodes(ends[id], end, side));
                    match self.parts_of(id) {
                        Some(parts) => todo.extend(ranges(&parts, side)),
                        None => todo.push(Part::Nodes(id + 1, ends[id], side)),
                    }
                    let is_there = self.sides.is_there(id);
                    (id, if is_there { Side::Gpu } else { side })
                }
                Part::End => {
                    let known = within.end(|id| self.is_a_loop(id)).into_iter();
                    let mut functions = self.functions.borrow_mut();
                    functions.extend(known.map(|function| (function, Ok(false))));
                    continue;
                }
            };
            let is_a_form = self.is_a_loop(id);
            within.misses |= self.comes_back_by_a_value(id, side)?;
            let (of, computed) = match self.size_of(id, side)? {
                Size::Small => continue,
                Size::NotSmall => return Ok(true),
                // What comes back to itself is not small (INCR-18). Of what the walk went through on the way that says nothing.
                Size::OfThese(..)
                    if let Some(at) = within.open.iter().position(|of| of.id.0 == id) =>
                {
                    within.open.truncate(at + 1);
                    return Ok(true);
                }
                Size::OfThese(computed, inside) => ((id, side), ranges(&computed, inside)),
                Size::OfTheBody(function, body) => ((function, side), ranges(body, side)),
            };
            match self.functions.borrow().get(&of) {
                Some(Ok(false)) => {}
                // Of a form that is not small the walk asks again: where a circle makes it so, the model misses that from
                // here ([`Within::misses`]).
                Some(&found) if !is_a_form => return found,
                _ if within.begin(of) => {
                    todo.push(Part::End);
                    todo.extend(computed);
                }
                _ => {}
            }
        }
        Ok(false)
    }

    /// Whether a list or a map is written out here.
    fn is_a_vector(&self, id: usize) -> bool {
        matches!(self.out.roles[id], Role::List(_) | Role::Map(_))
            && self.tree.call_of(id).is_none()
    }

    /// What computes in this form where not all that stands in it does: a `fn` computes where it is called, and
    /// the pattern of a branch computes nothing (MATCH-02, FADE-22).
    fn parts_of(&self, id: usize) -> Option<Vec<usize>> {
        let (mut parts, branches) = match &self.out.roles[id] {
            Role::Fn { .. } => return Some(Vec::new()),
            // The same where the checker does not look.
            Role::Apart(_) | Role::Other => return self.parts_by_the_text(id),
            Role::Match { value, branches } => (vec![*value], branches),
            Role::Fade {
                value,
                time,
                branches,
                ..
            } => ([*value].into_iter().chain(*time).collect(), branches),
            // The form that reads a track runs the `fn` of its clips (LINE-41).
            Role::Reads(_) if self.runs_a_clip(id) => {
                let clips = self.tree.clips(id).unwrap_or_default().iter();
                let bodies = clips.filter_map(|&(_, function)| match &self.out.roles[function] {
                    Role::Fn { body, .. } => Some(body),
                    _ => None,
                });
                let args = self.tree.children(id).iter();
                return Some(args.chain(bodies.flatten()).copied().collect());
            }
            _ => return None,
        };
        parts.extend(self.expressions_of(branches));
        Some(parts)
    }

    /// The same by the text alone. What is not written as a `match` or an `xfade` has no branches: all that stands
    /// in it is read like everything else.
    fn parts_by_the_text(&self, id: usize) -> Option<Vec<usize>> {
        let (mut parts, branches) = match self.tree.head(id)? {
            "fn" => return Some(Vec::new()),
            "match" => {
                let branches = branches_of_a_match(self.tree, id)?;
                (vec![self.tree.children(id)[1]], branches)
            }
            "xfade" => {
                let fading = fading_of(self.tree, id)?;
                let parts = [fading.value].into_iter().chain(fading.time).collect();
                (parts, fading.branches)
            }
            _ => return None,
        };
        parts.extend(branches.iter().map(|&k| self.tree.children(k)[1]));
        Some(parts)
    }

    /// What this node, which computes on this side, adds itself to what computes there.
    fn size_of(&self, id: usize, side: Side) -> Result<Size<'x>, &'static str> {
        if self.is_a_loop(id) {
            let fixed = self.fixed_on_the_gpu(id, side)?;
            return Ok(match fixed {
                Some((computed, side)) => Size::OfThese(computed, side),
                None => Size::NotSmall,
            });
        }
        let function = match &self.out.roles[id] {
            Role::Call { defop, .. } if self.out.defops[*defop].method.is_some() => {
                return self.size_of_a_method(id, side);
            }
            _ if self.out.mixes(self.tree, id) => return self.size_of_a_method(id, side),
            Role::Call { .. } | Role::Apply(_) => self.function_named(id, side)?,
            Role::Hole { .. } if self.tree.head(id).is_some_and(is_declared) => {
                return Ok(Size::Small);
            }
            // Which function it is that is wrong, nobody says.
            Role::Hole { of, .. }
                if !matches!(of, Hole::Builder | Hole::Case) && self.tree.leaf(id).is_none() =>
            {
                return Err(INSTANCES);
            }
            // Whether what nobody knows is small, nobody knows either, also where the checker does not look.
            Role::Line(_) => {
                return Err(part::LIBRARY);
            }
            Role::Apart(_) | Role::Other
                if self
                    .tree
                    .head(id)
                    .is_some_and(|head| !is_of_an_expression(head)) =>
            {
                return Err(part::LIBRARY);
            }
            _ => return Ok(Size::Small),
        };
        Ok(match &self.out.roles[function] {
            Role::Fn { body, .. } => Size::OfTheBody(function, body),
            Role::Defop(defop)
                if matches!(self.out.roles[id], Role::Apply(_))
                    || !self.is_recursive(function)? =>
            {
                Size::OfTheBody(function, &self.out.defops[*defop].body)
            }
            _ => Size::NotSmall,
        })
    }

    /// Whether a call of this operator or method leads back to it (INCR-18).
    fn is_recursive(&self, function: usize) -> Result<bool, &'static str> {
        let Role::Defop(defop) = self.out.roles[function] else {
            return Ok(false);
        };
        if self.ways.places().next().is_none() {
            return Ok(self.out.defops[defop].circle.is_some());
        }
        let circles = self.circles.get_or_init(|| self.circles());
        match circles.certain.contains(&function) {
            false if circles.possible.contains(&function) => Err(INSTANCES),
            is_one => Ok(is_one),
        }
    }

    fn circles(&self) -> Circles {
        let (tree, out) = (self.tree, self.out);
        let index: HashMap<usize, usize> = (out.defops.iter().enumerate())
            .map(|(k, defop)| (defop.node, k))
            .collect();
        let (mut certain, mut possible) = (Vec::new(), Vec::new());
        for defop in &out.defops {
            let (mut sure, mut any) = (Vec::new(), Vec::new());
            for node in defop.node..out.ends[defop.node] {
                let is_a_name = matches!(out.roles[node], Role::Call { .. } | Role::Bare { .. });
                if !is_a_name && !out.mixes(tree, node) {
                    continue;
                }
                let ways = self.ways.all(out, node);
                if let [only] = &ways[..] {
                    sure.extend(only.iter().map(|form| index[form]));
                }
                any.extend(ways.iter().flatten().map(|form| index[form]));
            }
            certain.push(sure);
            possible.push(any);
        }
        let of = |edges: &[Vec<usize>]| {
            let circles = circles(edges).into_iter().zip(&out.defops);
            let inside = circles.filter(|(circle, _)| circle.is_some());
            inside.map(|(_, defop)| defop.node).collect()
        };
        Circles {
            certain: of(&certain),
            possible: of(&possible),
        }
    }

    /// What the call of a method computes, or a form with which the library mixes: that of the instances that it can
    /// mean, where they agree (INCR-18).
    fn size_of_a_method(&self, id: usize, side: Side) -> Result<Size<'x>, &'static str> {
        let ways = self.ways.all(self.out, id);
        if ways.concat().is_empty() && !self.out.mixes(self.tree, id) {
            return Err(INSTANCES);
        }
        let answers = ways.into_iter().map(|way| {
            let mut found = Ok(false);
            for method in way {
                if found == Ok(false) {
                    found = self.is_large(method, side);
                }
            }
            found
        });
        Ok(match self.agreed(answers)? {
            true => Size::NotSmall,
            false => Size::Small,
        })
    }

    /// What holds of each instance that a name can mean.
    fn agreed(
        &self,
        answers: impl Iterator<Item = Result<bool, &'static str>>,
    ) -> Result<bool, &'static str> {
        let answers = answers.collect::<Result<Vec<bool>, _>>()?;
        let is_one = answers.contains(&true);
        match is_one && answers.contains(&false) {
            true => Err(INSTANCES),
            false => Ok(is_one),
        }
    }

    /// Whether a call of this operator or method is not small on this side.
    fn is_large(&self, function: usize, side: Side) -> Result<bool, &'static str> {
        if self.is_recursive(function)? {
            return Ok(true);
        }
        if let Some(&known) = self.functions.borrow().get(&(function, side)) {
            return known;
        }
        let Role::Defop(defop) = self.out.roles[function] else {
            return Ok(false);
        };
        if self.depth.get() == MOST_IN_ONE_ANOTHER {
            return Err(MANY_FINDINGS);
        }
        self.depth.set(self.depth.get() + 1);
        let body = &self.out.defops[defop].body;
        let found = self.look(body, Some((function, side)), side);
        self.depth.set(self.depth.get() - 1);
        found
    }

    /// Whether a node is a list or a map, or goes over a collection, the texels of a raster or a text (INCR-17), or a
    /// native operator that does not say that it is small (NATIVE-30).
    pub(super) fn is_a_loop(&self, id: usize) -> bool {
        let role = &self.out.roles[id];
        role.is_over_a_collection()
            || role.is_over_a_text()
            || matches!(role, Role::Generate { .. })
            || matches!(role, Role::Look { look, .. } if *look == Look::Count)
            || role.stateful().is_some_and(Stateful::is_not_small)
            || matches!(role, Role::Native(of) if !of.small)
            || matches!(role, Role::Miscalled { .. })
                && self.tree.head(id).is_some_and(is_a_word_for_a_loop)
    }

    /// Whether this is the call of a form over a collection, which runs a function that it gets (INCR-21): not a
    /// `for-each`, whose body is none, a `generate`, or one over a text. One that draws runs its slots.
    pub(super) fn runs_a_function(&self, id: usize) -> bool {
        let is_one = match &self.out.roles[id] {
            Role::ForEach { .. } | Role::Generate { .. } | Role::Native(_) => false,
            Role::OverScores(_) | Role::NoClips(_) => false,
            role if role.is_over_a_text() => false,
            Role::Miscalled { .. } => self.tree.head(id).is_some_and(is_over_a_collection),
            role => match role.stateful() {
                Some(of) => of.compares_lists(),
                None => self.is_a_loop(id),
            },
        };
        is_one && self.tree.call_of(id).is_some()
    }

    /// Whether this form runs a function that stands in it once, where it stands itself: a `play` (SCORE-12), or one that
    /// reads a track in which a `fn` computes.
    pub(super) fn runs_it_once(&self, id: usize) -> bool {
        let is_a_play = match &self.out.roles[id] {
            Role::OverScores(call) => call.of == OverScores::Play,
            Role::Miscalled { .. } => self.tree.head(id) == Some("play"),
            _ => false,
        };
        is_a_play || self.runs_a_clip(id)
    }

    /// Whether this form reads a track in which a `fn` computes, which it runs once where it stands (LINE-41).
    fn runs_a_clip(&self, id: usize) -> bool {
        matches!(&self.out.roles[id], Role::Reads(reading) if !reading.clips.is_empty())
    }

    /// Whether this is a call of a method or a form with which the library mixes, and an instance of the program computes
    /// there.
    pub(super) fn leads_to_a_method(&self, id: usize) -> bool {
        let is_a_call = match self.out.roles[id] {
            Role::Call { defop, .. } => self.out.defops[defop].method.is_some(),
            _ => self.out.mixes(self.tree, id),
        };
        is_a_call && !self.ways.leads(self.out, id).is_empty()
    }

    /// Whether this loop, or this call of a `defop` or a method, is not small by itself where it computes on this side,
    /// whatever its arguments are.
    pub(super) fn is_one_not_small(&self, id: usize, side: Side) -> Result<bool, &'static str> {
        if self.leads_to_a_method(id) {
            let size = self.size_of_a_method(id, side)?;
            return Ok(matches!(size, Size::NotSmall));
        }
        if let Role::Call { defop, .. } = &self.out.roles[id] {
            return self.is_large(self.out.defops[*defop].node, side);
        }
        match self.fixed_on_the_gpu(id, side)? {
            Some((body, inside)) => self.look(&body, Some((id, side)), inside),
            None => Ok(true),
        }
    }

    /// The expressions of the branches of a `match` or an `xfade`.
    fn expressions_of(&self, branches: &[usize]) -> Vec<usize> {
        let branches = branches.iter();
        branches
            .filter_map(|&branch| match self.out.roles[branch] {
                Role::Branch { expression, .. } => Some(expression),
                _ => None,
            })
            .collect()
    }

    /// What a form computes for each texel or element where its work on the GPU is fixed (INCR-15), and on which side: it is
    /// small where that is. This is so of the delegate of a `generate`, of the body of a `for-each` over a pool there without
    /// state, of the delegate of a `filter` over one, and in a GPU body of any form that counts steps or runs over a list
    /// (INCR-43).
    fn fixed_on_the_gpu(
        &self,
        id: usize,
        side: Side,
    ) -> Result<Option<(Vec<usize>, Side)>, &'static str> {
        let (role, of) = (&self.out.roles[id], &self.types);
        // One in square brackets is not small wherever it stands (INCR-17).
        if self.is_a_vector(id) {
            return Ok(None);
        }
        let over = match role {
            Role::ForEach { pairs, .. } => &pairs[..],
            _ => &[],
        };
        let over = over.iter().map(|(_, collection)| collection);
        let mut parts = self.tree.children(id).iter().chain(over);
        if parts.any(|&part| (of.is_from_a_hole)(part)) {
            return Ok(Some((Vec::new(), side)));
        }
        let (is_there, is_a_loop) = (side == Side::Gpu, || self.counts_or_runs_over_a_list(id));
        let fixed =
            |delegate: usize, side: Side| Ok(Some((self.computed_by(delegate, side)?, side)));
        match role {
            Role::Generate { delegate, .. } => fixed(*delegate, Side::Gpu),
            Role::Miscalled { .. }
                if self.tree.head(id) == Some("generate")
                    && let Some(&delegate) = self.tree.children(id).get(2) =>
            {
                fixed(delegate, Side::Gpu)
            }
            Role::Operation {
                of: Operation::Filter,
                args,
                ..
            } if args.len() > 1 && (of.is_on_the_gpu)(args[0])? => fixed(args[1], Side::Cpu),
            Role::ForEach { pairs, body, .. } => match (of.is_on_the_gpu)(pairs[0].1)? {
                true if !self.out.state_of_elements[id] => Ok(Some((body.clone(), side))),
                _ if is_there && is_a_loop() => Ok(Some((body.clone(), side))),
                false if !is_there => Ok(None),
                _ => Err(GPU_WORK),
            },
            _ if !is_there => Ok(None),
            _ if is_a_loop() => {
                let mut computed = Vec::new();
                for &part in self.tree.children(id) {
                    if (of.is_a_function)(part) {
                        computed.extend(self.computed_by(part, side)?);
                    }
                }
                Ok(Some((computed, side)))
            }
            _ => Err(GPU_WORK),
        }
    }

    /// Whether this form counts steps or runs over a list. In a GPU body its bound stands in the text, else it is a fault there
    /// (GPU-42, GPU-43).
    fn counts_or_runs_over_a_list(&self, id: usize) -> bool {
        let counts = matches!(self.tree.head(id), Some("iterate" | "iterate-until"));
        let mut parts = self.tree.children(id).iter().skip(1).chain([&id]);
        counts || parts.any(|&part| (self.types.is_a_list)(part))
    }

    /// Whether an operator that comes back to itself is called here as the value of a name, or by a form that gets it. That is
    /// not small (INCR-18), but the model finds it only where the body of the operator shows it, not by a default ([`Within::misses`]).
    fn comes_back_by_a_value(&self, id: usize, side: Side) -> Result<bool, &'static str> {
        let named = match &self.out.roles[id] {
            Role::Apply(_) => id,
            Role::Generate { delegate, .. } => *delegate,
            Role::Operation { args, .. } => match args.last() {
                Some(&delegate) => delegate,
                None => return Ok(false),
            },
            _ => return Ok(false),
        };
        let is_a_value = matches!(
            self.out.roles[named],
            Role::Apply(_) | Role::Bare { .. } | Role::Name(_)
        );
        let function = is_a_value.then(|| self.function_named(named, side));
        match function {
            Some(Ok(function)) => self.is_recursive(function),
            _ => Ok(false),
        }
    }

    /// Whether something that is not small stands in this function, which native code calls for each element (INCR-31): on the
    /// CPU.
    pub(crate) fn costs_each_element(&self, function: usize) -> Result<bool, &'static str> {
        let computed = self.computed_by(function, Side::Cpu)?;
        self.look(&computed, None, Side::Cpu)
    }

    /// What a function computes that a form gets on this side: the body of the `fn` there, or of the functions that its name or
    /// another expression gives (INCR-20, FN-29).
    fn computed_by(&self, delegate: usize, side: Side) -> Result<Vec<usize>, &'static str> {
        let body = |of: &Role| match of {
            Role::Fn { body, .. } => body.clone(),
            Role::Defop(defop) => self.out.defops[*defop].body.clone(),
            _ => Vec::new(),
        };
        let role = &self.out.roles[delegate];
        Ok(match role {
            Role::Fn { .. } => body(role),
            Role::Bare { .. } | Role::Name(_) => {
                let function = self.function_named(delegate, side)?;
                body(&self.out.roles[function])
            }
            // One of the library, or a fault that others name.
            _ if !(self.types.is_a_function)(delegate) => Vec::new(),
            _ => match self.types.given.get(&delegate) {
                Some(bodies) if !bodies.is_empty() => bodies.clone(),
                _ => return Err(INSTANCES),
            },
        })
    }

    /// The function that the name at the head of a call, or a name alone, means: a `defop`, or what a `let`
    /// binds to it, also through a name that a `let` binds to another; not where only a call knows it. Of the
    /// methods that a name can mean it is the first, where they agree. Of a `defop` that nobody reads it is its name.
    fn function_named(&self, node: usize, side: Side) -> Result<usize, &'static str> {
        let mut node = node;
        let mut seen = HashSet::new();
        loop {
            let used = match self.out.roles[node] {
                Role::Call { .. } | Role::Bare { .. } => {
                    let forms = self.ways.leads(self.out, node);
                    if forms.len() > 1 {
                        let is_large = forms.iter().map(|&form| self.is_large(form, side));
                        self.agreed(is_large)?;
                    }
                    return forms.first().copied().ok_or(INSTANCES);
                }
                Role::Apply(used) | Role::Name(used) => used,
                _ => return Err(INSTANCES),
            };
            let binding = self.out.uses[used].binding;
            let of = &self.out.bindings[binding];
            if !self.out.roles[of.form].is_let() || !seen.insert(binding) {
                return Err(INSTANCES);
            }
            node = of.expression;
            match self.out.roles[node] {
                Role::Fn { .. } => return Ok(node),
                // What a call gives, only that call knows.
                Role::Call { .. } => return Err(INSTANCES),
                _ => {}
            }
        }
    }

    /// Whether something can stand where this node computes on the CPU: in the body of a function where that
    /// is called (INCR-20), but not where an operation over a collection calls it (INCR-21), and where a hole stands that
    /// may call it (FIND-17). Where no one calls it, as it is written.
    fn can_stand(&self, node: usize) -> Result<bool, &'static str> {
        let Some(first) = self.function_around(node) else {
            return Ok(true);
        };
        let mut done: HashMap<usize, Stands> = HashMap::new();
        // The functions that the walk is in, each with the places that say it (by a hole with nothing of its own), how
        // many of them it has seen, and what they say.
        let places = |function: usize, through: &[usize]| {
            let named = self.named_on(function, Side::Cpu).iter();
            let named = named.map(|&place| (place, false));
            let holes = self.calling_holes(function, through).into_iter();
            let holes = holes.map(|hole| (hole, true));
            named.chain(holes).collect::<Vec<_>>()
        };
        struct Open {
            function: usize,
            places: Vec<(usize, bool)>,
            next: usize,
            found: Stands,
        }
        let begun = |function: usize, open: &[Open]| {
            let through: Vec<usize> = open.iter().map(|of| of.function).collect();
            let places = places(function, &through);
            Open {
                function,
                places,
                next: 0,
                found: 0,
            }
        };
        let mut open = vec![begun(first, &[])];
        while let Some(of) = open.last() {
            let Some(&(place, is_a_hole)) = of.places.get(of.next) else {
                let is_called = !self.named(of.function).is_empty();
                done.insert(
                    of.function,
                    if is_called { of.found } else { of.found | YES },
                );
                open.pop();
                continue;
            };
            let there = match is_a_hole {
                true => self.function_around(place).map_or(Ok(YES), Err),
                false => self.stands_at(place),
            };
            let there = match there {
                Ok(stands) => stands,
                Err(around) => match done.get(&around) {
                    Some(&stands) => stands,
                    // One that comes back to itself says nothing more.
                    None if open.iter().any(|of| of.function == around) => 0,
                    None => {
                        open.push(begun(around, &open));
                        continue;
                    }
                },
            };
            let calls = self.tree.parent(place);
            let ways = || calls.map_or(0, |call| self.ways.all(self.out, call).len());
            let last = open.last_mut().expect("just seen");
            last.next += 1;
            // Which of its calls come to a method, only their types say.
            last.found |= match there.count_ones() > 1 && !is_a_hole && ways() > 1 {
                true => UNKNOWN,
                false if is_a_hole => there & !NO,
                false => there,
            };
        }
        match done[&first] {
            found if found & YES != 0 => Ok(true),
            found if found & UNKNOWN != 0 => Err(INSTANCES),
            _ => Ok(false),
        }
    }

    /// Whether something can stand where the function named at this place runs, or the function around that place,
    /// which says it.
    fn stands_at(&self, place: usize) -> Result<Stands, usize> {
        let holder = self.tree.parent(place);
        let is_the_head = holder.is_some_and(|holder| {
            matches!(
                &self.tree.nodes()[holder].item,
                Item::Seq { bracket: Bracket::Round, children } if children[0] == place
            )
        });
        let is_given_to_one = holder.is_some_and(|holder| self.runs_a_function(holder));
        let runs_there = is_the_head || holder.is_some_and(|holder| self.runs_it_once(holder));
        match (runs_there, is_given_to_one) {
            (true, _) => self.function_around(place).map_or(Ok(YES), Err),
            (false, true) => Ok(NO),
            (false, false) => Ok(UNKNOWN),
        }
    }

    /// The innermost `fn`, `defop` or method of an instance around a node.
    fn function_around(&self, node: usize) -> Option<usize> {
        let mut around = std::iter::successors(self.tree.parent(node), |&k| self.tree.parent(k));
        around.find(|&k| match self.out.roles[k] {
            Role::Fn { .. } => true,
            Role::Defop(defop) => self.out.defops[defop].free || self.tree.head(k) == Some("defop"),
            _ => false,
        })
    }
}
