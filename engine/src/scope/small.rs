//! What is small, and what stands from tick to tick (`71-incremental`): INCR-15 to INCR-21, as far
//! as a finding rests on it: whether something stands for each element of a `for-each` (COLL-56), and whether
//! what runs in every tick is small (INCR-28, `rates`).

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};

use super::collections::is_of_collections;
use super::defop::Defop;
use super::matching::{branches_of_a_match, fading_of};
use super::{GpuBody, Hole, Role, Scoped, TOP_LEVEL_FORMS};
use crate::civil;
use crate::collection::Operation;
use crate::leaf::{self, Kind};
use crate::library::Generic;
use crate::medium::Look;
use crate::read::{Bracket, Item, Tree};
use crate::stateful::Stateful;
use crate::text::goes_over_a_text;
use crate::{module, part};

/// The box of the model where only a call knows which function a value names (INCR-18).
const INSTANCES: &str = "small-instances";
/// The box of the model where the work of a form on the GPU may be fixed (INCR-15).
const GPU_WORK: &str = "gpu-work";

/// What is small in a program whose types are known.
pub(crate) struct Small<'x, 'a> {
    pub(super) tree: &'x Tree<'a>,
    pub(super) out: &'x Scoped,
    /// Those that compute on the GPU.
    bodies: &'x [GpuBody],
    /// Whether the collection here is a pool on the GPU, or why nobody knows.
    is_on_the_gpu: &'x dyn Fn(usize) -> Result<bool, &'static str>,
    /// Where each `fn` and `defop` is named (INCR-20): the leaves of its name, or the `fn` itself where it has
    /// none.
    named: HashMap<usize, Vec<usize>>,
    /// The names of the `defop` that the checker comes to: not of one in a form that is not written as it must be.
    defops: HashSet<&'a str>,
    /// Of each function that was looked at, whether something in its body is not small.
    functions: RefCell<HashMap<usize, Result<bool, &'static str>>>,
}

/// Whether a call with this head can be an expression that the text describes. None is one of a type or a
/// declaration, of a form that stands elsewhere, or of a name that has a value; of `catch`, `frame`, `try` and
/// `hold-when` the text says only what they are called.
fn is_of_an_expression(head: &str) -> bool {
    let is_none = matches!(
        head,
        "catch"
            | "frame"
            | "try"
            | "hold-when"
            | "wait"
            | "wait-for"
            | "stay"
            | "repeat"
            | "together"
            | "now"
            | "tick-dt"
            | "tick-rate"
            | "wall-clock"
    );
    module::is_given(head)
        && !is_none
        && (matches!(head, "Some" | "None") || !head.starts_with(char::is_uppercase))
        && !TOP_LEVEL_FORMS.contains(&head)
}

/// Where each function is named: a `defop` by its name, the `fn` that a `let` binds by the bound name, any other
/// where it is written.
fn names(tree: &Tree<'_>, out: &Scoped) -> HashMap<usize, Vec<usize>> {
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
    named
}

/// The names of the `defop`s where the checker looks at the first of that name.
fn defops<'a>(tree: &Tree<'a>, out: &Scoped) -> HashSet<&'a str> {
    let nodes = (0..out.roles.len()).filter(|&node| tree.head(node) == Some("defop"));
    let mut seen = HashSet::new();
    nodes
        .filter_map(|defop| Some((defop, tree.leaf(*tree.children(defop).get(1)?)?)))
        .filter(|&(defop, name)| seen.insert(name) && !matches!(out.roles[defop], Role::Other))
        .map(|(_, name)| name)
        .collect()
}

/// The functions that one walk looks into.
struct Within {
    /// Those that it is in, from outside to inside.
    open: Vec<usize>,
    /// Each that it began, with its place among those that were open then.
    begun: HashMap<usize, usize>,
    /// The outermost one that a function in it calls again, by its place: a circle of `fn` (CYCLE-01). What lies
    /// in it is known once that one ends.
    least: usize,
    /// Those that ended before that.
    waiting: Vec<usize>,
}

impl Within {
    fn new(function: Option<usize>) -> Within {
        let mut within = Within {
            open: Vec::new(),
            begun: HashMap::new(),
            least: usize::MAX,
            waiting: Vec::new(),
        };
        if let Some(function) = function {
            within.begin(function);
        }
        within
    }

    /// Whether the walk goes into this function: a second time it adds nothing.
    fn begin(&mut self, function: usize) -> bool {
        if let Some(&place) = self.begun.get(&function) {
            self.least = self.least.min(place);
            return false;
        }
        self.begun.insert(function, self.open.len());
        self.open.push(function);
        true
    }

    /// Ends the innermost function: all that are known now.
    fn end(&mut self) -> Vec<usize> {
        self.waiting.extend(self.open.pop());
        if self.least < self.open.len() {
            return Vec::new();
        }
        self.least = usize::MAX;
        std::mem::take(&mut self.waiting)
    }
}

/// Whether a form with this head goes over a collection, the texels of a raster or a text. The last ones the engine
/// does not know yet.
pub(super) fn is_a_word_for_a_loop(head: &str) -> bool {
    matches!(
        head,
        "generate" | "curve" | "fit-curve" | "mesh" | "draw" | "draw-strokes"
    ) || is_over_a_collection(head)
        || goes_over_a_text(head)
        || Stateful::of(head).is_some_and(Stateful::is_over_a_collection)
        || matches!(
            head,
            "contains?" | "distinct" | "drop" | "merge" | "reverse" | "set-at" | "sort" | "sort-by"
        )
}

/// Whether a form with this head goes over a collection, and runs the function that it gets (INCR-17, INCR-21).
fn is_over_a_collection(head: &str) -> bool {
    is_of_collections(head)
        || Generic::of(head).is_some_and(Generic::goes_over_a_collection)
        || Stateful::of(head).is_some_and(Stateful::compares_lists)
}

/// What is still to be looked at.
enum Part {
    /// These nodes, up to the second one.
    Nodes(usize, usize),
    /// This stage of a chain, but for the value that the chain writes into it.
    Stage(usize, usize),
    /// Nothing more of the body of the function that the walk is in.
    End,
}

/// Whether what a node does itself is small.
enum Size<'x> {
    Small,
    NotSmall,
    /// Where all of these are.
    OfThese(Vec<usize>),
    /// Where the body of this function is.
    OfTheBody(usize, &'x [usize]),
}

impl<'x, 'a> Small<'x, 'a> {
    pub(crate) fn new(
        tree: &'x Tree<'a>,
        out: &'x Scoped,
        bodies: &'x [GpuBody],
        is_on_the_gpu: &'x dyn Fn(usize) -> Result<bool, &'static str>,
    ) -> Small<'x, 'a> {
        Small {
            tree,
            out,
            bodies,
            is_on_the_gpu,
            named: names(tree, out),
            defops: defops(tree, out),
            functions: RefCell::default(),
        }
    }

    /// Where this function is named.
    pub(super) fn named(&self, function: usize) -> &[usize] {
        self.named.get(&function).map_or(&[], |places| places)
    }

    /// Whether something stands for each element of a `for-each` in its body (COLL-56).
    pub(crate) fn stands_for_each(
        &self,
        body: &[usize],
        each: usize,
    ) -> Result<bool, &'static str> {
        Ok(self.is_not_small(body)? && self.can_stand(each)?)
    }

    /// Whether something computes there that is not small: a list that is written out, what goes over a
    /// collection, and a recursive call (INCR-17, INCR-18). What stands in a `fn` computes where the `fn` is
    /// called (INCR-20).
    fn is_not_small(&self, body: &[usize]) -> Result<bool, &'static str> {
        self.look(body, None)
    }

    /// The same, where it is the body of this function. What ends the walk is the first such thing in each
    /// function that it is in.
    fn look(&self, body: &[usize], function: Option<usize>) -> Result<bool, &'static str> {
        let mut within = Within::new(function);
        let found = self.look_through(body, &mut within);
        let mut functions = self.functions.borrow_mut();
        functions.extend(within.open.into_iter().map(|function| (function, found)));
        found
    }

    fn look_through(&self, body: &[usize], within: &mut Within) -> Result<bool, &'static str> {
        let ends = &self.out.ends;
        let ranges = |nodes: &[usize]| -> Vec<Part> {
            let ranges = nodes.iter().rev().map(|&k| Part::Nodes(k, ends[k]));
            ranges.collect()
        };
        let mut todo = ranges(body);
        while let Some(part) = todo.pop() {
            let id = match part {
                Part::Nodes(id, end) if id == end => continue,
                Part::Nodes(id, end) => {
                    todo.push(Part::Nodes(ends[id], end));
                    // The value of a chain computes before the stage that it is written into (DEFOP-31).
                    if let Some(value) = self.tree.value_of_a_stage(id) {
                        todo.push(Part::Stage(id, value));
                        todo.push(Part::Nodes(value, ends[value]));
                        continue;
                    }
                    match self.parts_of(id) {
                        Some(parts) => todo.extend(ranges(&parts)),
                        None => todo.push(Part::Nodes(id + 1, ends[id])),
                    }
                    id
                }
                Part::Stage(id, value) => {
                    todo.push(Part::Nodes(ends[value], ends[id]));
                    todo.push(Part::Nodes(id + 1, value));
                    id
                }
                Part::End => {
                    let known = within.end().into_iter();
                    let mut functions = self.functions.borrow_mut();
                    functions.extend(known.map(|function| (function, Ok(false))));
                    continue;
                }
            };
            match self.size_of(id)? {
                Size::Small => {}
                Size::NotSmall => return Ok(true),
                Size::OfThese(computed) => todo.extend(ranges(&computed)),
                Size::OfTheBody(function, body) => {
                    let known = self.functions.borrow().get(&function).copied();
                    match known {
                        Some(Ok(false)) => {}
                        Some(found) => return found,
                        None if within.begin(function) => {
                            todo.push(Part::End);
                            todo.extend(ranges(body));
                        }
                        None => {}
                    }
                }
            }
        }
        Ok(false)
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

    /// What this node adds itself to what computes there.
    fn size_of(&self, id: usize) -> Result<Size<'x>, &'static str> {
        if self.is_a_loop(id) {
            let computed = self.fixed_on_the_gpu(id)?;
            return Ok(computed.map_or(Size::NotSmall, Size::OfThese));
        }
        let function = match &self.out.roles[id] {
            // Where it is only named, nothing computes (INCR-20).
            Role::Hole { .. } if self.is_of_an_unread(id) => match self.tree.leaf(id) {
                Some(_) => return Ok(Size::Small),
                None => id,
            },
            Role::Call { .. } | Role::Apply(_) => self.function_named(id).ok_or(INSTANCES)?,
            // Which function it is that is wrong, nobody says.
            Role::Hole { of, .. } if *of != Hole::Builder && self.tree.leaf(id).is_none() => {
                return Err(INSTANCES);
            }
            // What these compute, no rule says yet.
            _ if self
                .tree
                .head(id)
                .is_some_and(|head| head == "event-id" || civil::weekday(head).is_some()) =>
            {
                return Err(part::LIBRARY);
            }
            // Whether what nobody knows is small, nobody knows either, also where the checker does not look.
            Role::Waits(_) | Role::Repeat { .. } | Role::Together(_) => return Err(part::LIBRARY),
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
            Role::Defop(defop) if self.out.defops[*defop].circle.is_none() => {
                Size::OfTheBody(function, self.body_of(&self.out.defops[*defop])?)
            }
            Role::Hole { .. } => self.size_of_an_unread(function)?,
            _ => Size::NotSmall,
        })
    }

    /// Whether the name here, or at the head of this call, is that of a `defop` with an option that no rule
    /// explains (box `options`): none of what it computes counts.
    fn is_of_an_unread(&self, id: usize) -> bool {
        let is_one = matches!(
            self.out.roles[id],
            Role::Hole {
                of: Hole::Defop,
                ..
            }
        );
        let name = self.tree.children(id).first().copied().unwrap_or(id);
        let is_known = |name: &str| self.defops.contains(name);
        is_one
            && self.tree.leaf(name).is_some_and(is_known)
            && !self.out.is_like_a_hole(self.tree, name)
    }

    /// What the `defop` whose name stands here, one with such an option, computes in a call. Whether what it calls is
    /// small, nobody knows; one that comes back to itself, by the names in the text of it and of those that it names,
    /// is not small (INCR-18).
    fn size_of_an_unread(&self, id: usize) -> Result<Size<'x>, &'static str> {
        let tree = self.tree;
        let defops = tree.tops().iter().copied();
        let defops = defops.filter(|&top| tree.head(top) == Some("defop"));
        let name = |defop: usize| {
            tree.children(defop)
                .get(1)
                .and_then(|&name| tree.leaf(name))
        };
        let defops: HashMap<Option<&str>, usize> =
            defops.map(|defop| (name(defop), defop)).collect();
        let first = defops.get(&tree.leaf(id).or(tree.head(id)));
        let (mut todo, mut seen) = (Vec::from_iter(first), HashSet::new());
        let mut is_a_circle = false;
        while let Some(&defop) = todo.pop() {
            for id in tree.children(defop)[1] + 1..self.out.ends[defop] {
                let next = tree.leaf(id).and_then(|word| defops.get(&Some(word)));
                is_a_circle |= next.is_some() && next == first;
                todo.extend(next.filter(|&next| seen.insert(next)));
            }
        }
        let body = first.map(|&defop| tree.children(defop).get(5..).unwrap_or_default());
        let mut body = body.unwrap_or_default().iter();
        match (body.any(|&node| self.calls_by_a_name(node)), is_a_circle) {
            (true, _) => Err(part::LIBRARY),
            // The model sees no circle through a `fn` or a name alone.
            (false, true) => Err(part::FAULT),
            (false, false) => Ok(Size::Small),
        }
    }

    /// Whether something computes in this text that is a call but none of a form or an operator of Fuga: outside of
    /// each `fn` and of the patterns of a `match` or an `xfade`.
    fn calls_by_a_name(&self, node: usize) -> bool {
        let mut todo = vec![node];
        while let Some(node) = todo.pop() {
            let head = self.tree.head(node);
            if head.is_some_and(|head| head != "fn" && !is_of_an_expression(head)) {
                return true;
            }
            match self.parts_by_the_text(node) {
                Some(parts) => todo.extend(parts),
                None => todo.extend(self.tree.children(node)),
            }
        }
        false
    }

    /// The body of a `defop`. The model takes what `:where` asks for as an expression of it.
    fn body_of(&self, defop: &'x Defop) -> Result<&'x [usize], &'static str> {
        let children = self.tree.children(defop.node).iter();
        let first = defop.body.first().copied().unwrap_or_default();
        let mut before = children.take_while(|&&node| node < first);
        let bounds = before
            .any(|&node| self.tree.leaf(node) == Some(":where"))
            .then(|| before.next())
            .flatten();
        match bounds.is_some_and(|&bounds| !self.tree.children(bounds).is_empty()) {
            true => Err(part::FAULT),
            false => Ok(&defop.body),
        }
    }

    /// Whether a node is a list or a map, or goes over a collection, the texels of a raster or a text (INCR-17).
    pub(super) fn is_a_loop(&self, id: usize) -> bool {
        let role = &self.out.roles[id];
        role.is_over_a_collection()
            || matches!(
                role,
                Role::Generate { .. } | Role::Text(_) | Role::Format(_)
            )
            || matches!(role, Role::Look { look, .. } if *look == Look::Count)
            || role.stateful().is_some_and(Stateful::is_over_a_collection)
            || matches!(role, Role::Miscalled { .. })
                && self.tree.head(id).is_some_and(is_a_word_for_a_loop)
    }

    /// Whether this is the call of a form over a collection, which runs a function that it gets (INCR-21), one that
    /// draws among them (INCR-17): not a `for-each`, whose body is none, a `generate` or one over a text.
    pub(super) fn runs_a_function(&self, id: usize) -> bool {
        let is_one = match &self.out.roles[id] {
            Role::ForEach { .. } | Role::Generate { .. } | Role::Text(_) | Role::Format(_) => false,
            Role::Miscalled { .. } => self.tree.head(id).is_some_and(is_over_a_collection),
            role => match role.stateful() {
                Some(of) => of.compares_lists(),
                None => self.is_a_loop(id),
            },
        };
        is_one && self.tree.call_of(id).is_some()
    }

    /// Whether this loop, or this call of a `defop`, is not small by itself, whatever its arguments are.
    pub(super) fn is_one_not_small(&self, id: usize) -> Result<bool, &'static str> {
        if let Role::Call { defop, .. } = &self.out.roles[id] {
            let defop = &self.out.defops[*defop];
            if defop.circle.is_some() {
                return Ok(true);
            }
            let known = self.functions.borrow().get(&defop.node).copied();
            let body = self.body_of(defop)?;
            return known.unwrap_or_else(|| self.look(body, Some(defop.node)));
        }
        let body = self.fixed_on_the_gpu(id)?;
        body.map_or(Ok(true), |body| self.is_not_small(&body))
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

    /// What a form computes for each texel or element where its work on the GPU is fixed (INCR-15): it is
    /// small where that is.
    fn fixed_on_the_gpu(&self, id: usize) -> Result<Option<Vec<usize>>, &'static str> {
        let is_in_a_body = || {
            let mut bodies = self.bodies.iter();
            bodies.any(|body| (body.node..self.out.ends[body.node]).contains(&id))
        };
        let is_a_number = |node: usize| {
            let text = self.tree.leaf(node);
            text.is_some_and(|text| leaf::kind(text) == Kind::Number)
        };
        let delegate = match &self.out.roles[id] {
            Role::Generate { delegate, .. } => *delegate,
            Role::Miscalled { .. } if self.tree.head(id) == Some("generate") => {
                match self.tree.children(id).get(2) {
                    Some(&delegate) => delegate,
                    None if is_in_a_body() => return Err(GPU_WORK),
                    None => return Ok(None),
                }
            }
            Role::Operation {
                of: Operation::Filter,
                args,
                ..
            } if args.len() > 1 && (self.is_on_the_gpu)(args[0])? => args[1],
            Role::ForEach { pairs, body, .. } if (self.is_on_the_gpu)(pairs[0].1)? => {
                return match self.out.state_of_elements[id] {
                    true => Err(GPU_WORK),
                    false => Ok(Some(body.clone())),
                };
            }
            Role::Operation {
                of: Operation::Iterate,
                args,
                ..
            } if args.len() > 2 && is_a_number(args[1]) && is_in_a_body() => args[2],
            // One in square brackets is not small wherever it stands (INCR-17).
            Role::List(_) | Role::Map(_) if self.tree.call_of(id).is_none() => return Ok(None),
            _ if is_in_a_body() => return Err(GPU_WORK),
            _ => return Ok(None),
        };
        let body = |of: &Role| match of {
            Role::Fn { body, .. } => body.clone(),
            Role::Defop(defop) => self.out.defops[*defop].body.clone(),
            _ => Vec::new(),
        };
        let role = &self.out.roles[delegate];
        Ok(Some(match role {
            Role::Fn { .. } => body(role),
            Role::Bare { .. } | Role::Name(_) => {
                let function = self.function_named(delegate).ok_or(INSTANCES)?;
                body(&self.out.roles[function])
            }
            _ => Vec::new(),
        }))
    }

    /// The function that the name at the head of a call, or a name alone, means: a `defop`, or what a `let`
    /// binds to it, also through a name that a `let` binds to another; none where only a call knows it, as at a
    /// method. Of a `defop` that nobody reads it is its name.
    fn function_named(&self, node: usize) -> Option<usize> {
        let mut at = &self.out.roles[node];
        let mut seen = HashSet::new();
        loop {
            let used = match *at {
                Role::Call { defop, .. } | Role::Bare { defop, .. } => {
                    let of = &self.out.defops[defop];
                    return of.method.is_none().then_some(of.node);
                }
                Role::Apply(used) | Role::Name(used) => used,
                _ => return None,
            };
            let binding = self.out.uses[used].binding;
            let of = &self.out.bindings[binding];
            // The model follows a name through one binding of each `let` and stops at a second one.
            if !self.out.roles[of.form].is_let() || !seen.insert(of.form) {
                return None;
            }
            at = &self.out.roles[of.expression];
            match at {
                Role::Fn { .. } => return Some(of.expression),
                // What a call gives, only that call knows.
                Role::Call { .. } => return None,
                Role::Hole { .. } if self.is_of_an_unread(of.expression) => {
                    let is_a_name = self.tree.leaf(of.expression).is_some();
                    return is_a_name.then_some(of.expression);
                }
                _ => {}
            }
        }
    }

    /// Whether something can stand where this node computes: in the body of a function where that
    /// is called (INCR-20), but not where an operation over a collection calls it (INCR-21).
    /// Where no one calls it, as it is written.
    fn can_stand(&self, node: usize) -> Result<bool, &'static str> {
        let mut todo = vec![node];
        let mut seen = HashSet::new();
        while let Some(node) = todo.pop() {
            let mut around =
                std::iter::successors(self.tree.parent(node), |&k| self.tree.parent(k));
            let is_a_function = |&k: &usize| match self.out.roles[k] {
                Role::Fn { .. } => true,
                // A method of an instance computes where it is written.
                Role::Defop(_) => self.tree.head(k) == Some("defop"),
                _ => false,
            };
            let Some(function) = around.find(is_a_function) else {
                return Ok(true);
            };
            if !seen.insert(function) {
                continue;
            }
            let named = self.named(function);
            if named.is_empty() {
                return Ok(true);
            }
            let mut called = Vec::new();
            for &place in named {
                let holder = self.tree.parent(place);
                let is_the_head = holder.is_some_and(|holder| {
                    matches!(
                        &self.tree.nodes()[holder].item,
                        Item::Seq { bracket: Bracket::Round, children } if children[0] == place
                    )
                });
                let is_given_to_one = holder.is_some_and(|holder| self.runs_a_function(holder));
                match (is_the_head, is_given_to_one) {
                    (true, _) => called.push(place),
                    (false, true) => {}
                    (false, false) => return Err(INSTANCES),
                }
            }
            todo.extend(called.into_iter().rev());
        }
        Ok(false)
    }
}
