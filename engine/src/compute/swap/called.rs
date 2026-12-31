//! What the body of an `every-when` calls, as the rules say it (EVERY-20, EVERY-25): what stands at the head of a call in
//! it, the function that it hands to a form of the library, which calls it, the methods with which that mixes, and all that
//! is called in those again.
//!
//! No `if` gives a function (E-FUNKTION-01), and no list, record, enum, pair or cell holds one (E-FUNKTION-02,
//! E-FUNKTION-03). So the way to one leads over names, the ends of `let` and `do`, and calls, each with what it hands to
//! its parameters ([`Runs::meant`]). Only a `Some`, an `Ok` and an `Err` can hold a function, and a pattern or an `or-else`
//! takes it out again. On that way an expression may give one of several: then each of them is called. Any other form of
//! the library that gives such a value is not followed: there the answer is open, unless everything is the same that a
//! function could come from.

use std::collections::{HashMap, HashSet, VecDeque};
use std::rc::Rc;

use super::forms::Version;
use super::guide::{Level, Reads};
use super::handed::{DEEPEST, FOLLOWED, MOST_FOR_ONE, MOST_VISITED};
use super::hints::Start;
use super::slower::told_apart;
use crate::compute::instances::Types;
use crate::compute::mixing;
use crate::library::Generic;
use crate::part::{FAULT, HINTS};
use crate::scope::Role;

/// The number of [`Runs`] that stands for the top level.
const TOP: usize = 0;

/// An expression in a run of the code in which it stands.
type In = (usize, usize);

/// A function: the node of its code, an operator, a method or a `fn`, and where that `fn` stands or the name of the
/// operator, which says what its type variables stand for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct Function {
    code: usize,
    at: In,
}

/// What an expression gives.
#[derive(Clone, Debug)]
enum Meant {
    /// One of these functions, or a value that holds one of them; none where it gives something else, or nothing, for the
    /// operator that would give it calls itself for it, whatever it gets.
    Functions(Rc<[Function]>),
    /// Maybe a function, but nobody knows which, and where it comes from as far as it is followed.
    Lost(Option<In>),
}

impl Meant {
    fn nothing() -> Meant {
        Meant::Functions(Rc::new([]))
    }
}

/// What the value of a name can be.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shape {
    Function,
    /// A function that takes or gives another one, a value that holds one, or a type that is too large to say so.
    More,
    Other,
    /// Its type cannot be written.
    Unknown,
}

/// The code of a function that runs for a call.
struct Run {
    of: Function,
    /// The call and the run in which that stands. A form of the library that calls the function stands there itself: it
    /// says nothing of the arguments.
    call: In,
    types: Types,
    /// What tells this run from others of the same code: by which methods the types differ, and which functions its names
    /// can mean.
    sort: Option<usize>,
}

/// What tells one argument from another.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum Sort {
    /// No function.
    Other,
    /// One of these codes, each with the sort of the run in which it stands.
    Functions(Vec<(usize, usize, Vec<Vec<usize>>)>),
    /// A value from here that may hold one.
    From(usize, usize),
    Lost,
    /// What a default of the run gets that is told from others.
    Itself,
}

/// By which methods the types of a run differ, its code, the arguments, and the sort of the run around a `fn`.
type Sorts = (Vec<Vec<usize>>, usize, Vec<Sort>, usize);

/// What is called at a place in an expression: how far behind its begin, and the code, or none where nobody knows it.
type Called = (usize, Option<In>);

/// What is asked of an expression.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Asked {
    /// What it calls.
    Called,
    /// Everything that a function that it calls could come from.
    Reached,
}

/// The runs of the code of one version.
struct Runs<'r, 'v> {
    version: &'r Version<'v>,
    all: Vec<Run>,
    numbers: HashMap<(Function, In), usize>,
    meant: HashMap<In, Meant>,
    sorts: HashMap<Sorts, usize>,
    visited: usize,
}

impl<'r, 'v> Runs<'r, 'v> {
    /// Those of these calls, the outermost first, and the number of the innermost.
    fn of(version: &'r Version<'v>, calls: &[usize]) -> (Runs<'r, 'v>, usize) {
        let top = Run {
            of: Function {
                code: 0,
                at: (0, TOP),
            },
            call: (0, TOP),
            types: Types::default(),
            sort: Some(0),
        };
        let mut out = Runs {
            version,
            all: vec![top],
            numbers: HashMap::new(),
            meant: HashMap::new(),
            sorts: HashMap::new(),
            visited: 0,
        };
        let mut by = TOP;
        for &call in calls {
            if let Some(function) = out.operator((call, by)) {
                by = out.run(function, (call, by));
            }
        }
        (out, by)
    }

    fn visit(&mut self) -> Result<(), &'static str> {
        self.visited += 1;
        match self.visited > MOST_VISITED {
            true => Err(FOLLOWED),
            false => Ok(()),
        }
    }

    /// The operator that is called here or of which the name stands here, of a method that of the instance for the type
    /// (IFACE-11). Without an instance the checker has a finding.
    fn operator(&self, at: In) -> Option<Function> {
        let scoped = self.version.side.scoped;
        let (Role::Call { defop, .. } | Role::Bare { defop, .. }) = scoped.roles[at.0] else {
            return None;
        };
        let types = self.version.types_at(at.0, &self.all[at.1].types);
        let code = match scoped.defops[defop].method {
            Some(_) => scoped.method_at(defop, types.of.first())?,
            None => defop,
        };
        let code = scoped.defops[code].node;
        Some(Function { code, at })
    }

    fn run(&mut self, of: Function, call: In) -> usize {
        if let Some(&number) = self.numbers.get(&(of, call)) {
            return number;
        }
        let around = &self.all[of.at.1].types;
        let types = match self.version.side.scoped.roles[of.at.0] {
            Role::Fn { .. } => around.clone(),
            _ => self.version.types_at(of.at.0, around),
        };
        self.all.push(Run {
            of,
            call,
            types,
            sort: None,
        });
        self.numbers.insert((of, call), self.all.len() - 1);
        self.all.len() - 1
    }

    /// The calls of operators around the body to which this code belongs, the outermost first.
    fn calls_to(&self, mut run: usize) -> Vec<usize> {
        let mut out = Vec::new();
        while run != TOP {
            let Run { of, call, .. } = &self.all[run];
            // The names in a `fn` are those from where it stands.
            run = match self.is_a_fn(of.code) {
                true => of.at.1,
                false => {
                    out.push(call.0);
                    call.1
                }
            };
        }
        out.reverse();
        out
    }

    fn is_a_fn(&self, node: usize) -> bool {
        matches!(self.version.side.scoped.roles[node], Role::Fn { .. })
    }

    /// The run of the code in which a form stands, seen from a run of the same code or of a `fn` in it.
    fn run_around(&self, form: usize, mut run: usize) -> usize {
        let ends = &self.version.side.scoped.ends;
        while run != TOP {
            let of = self.all[run].of;
            if (of.code..ends[of.code]).contains(&form) {
                break;
            }
            run = if self.is_a_fn(of.code) { of.at.1 } else { TOP };
        }
        run
    }

    /// What gives a name its value in this run: what its `let` binds to it, or what the call hands to the parameter.
    fn given(&self, binding: usize, run: usize) -> Option<In> {
        let (tree, scoped) = (self.version.side.tree, self.version.side.scoped);
        let of = &scoped.bindings[binding];
        let run = self.run_around(of.form(), run);
        if let Some(value) = self.version.origins.bound(binding) {
            return Some((value, run));
        }
        // What a pattern takes out of it.
        if let Role::Branch { value, .. } = scoped.roles[of.form()] {
            return Some((value, run));
        }
        let Run { of: code, call, .. } = self.all.get(run).filter(|_| run != TOP)?;
        if code.code != of.form() {
            return None;
        }
        let (params, defaults) = match &scoped.roles[code.code] {
            Role::Fn { params, .. } => (params, None),
            &Role::Defop(operator) => {
                let operator = &scoped.defops[operator];
                (&operator.params, Some(&operator.defaults))
            }
            _ => return None,
        };
        let k = params.iter().position(|&leaf| leaf == of.expression)?;
        let arg = match &scoped.roles[call.0] {
            Role::Call { args, .. } => args.get(k),
            Role::Apply(_) => tree.children(call.0)[1..].get(k),
            _ => return None,
        };
        match arg {
            Some(&arg) if !scoped.is_default(arg) => Some((arg, call.1)),
            _ => Some((defaults?.get(k).copied().flatten()?, run)),
        }
    }

    fn shape(&self, binding: usize) -> Shape {
        let leaf = self.version.side.scoped.bindings[binding].name;
        match self.version.side.checked.held.get(&leaf) {
            None => Shape::Unknown,
            Some(of) if of.is_open => Shape::Unknown,
            Some(of) if of.is_cut => Shape::More,
            Some(of) if !of.function => Shape::Other,
            Some(of) => match of.text.starts_with("(Fn") && of.text.matches("(Fn").count() == 1 {
                true => Shape::Function,
                false => Shape::More,
            },
        }
    }

    /// The functions that this expression may give, or the value holds that it gives.
    fn meant(&mut self, from: In) -> Result<Meant, &'static str> {
        self.meant_behind(from, HashSet::new(), 0)
    }

    /// The same behind these calls, which are on the way since the last step that hangs on what a run gets.
    fn meant_behind(
        &mut self,
        from: In,
        mut calls: HashSet<usize>,
        deep: usize,
    ) -> Result<Meant, &'static str> {
        let is_whole = calls.is_empty();
        if let Some(known) = self.meant.get(&from).filter(|_| is_whole) {
            return Ok(known.clone());
        }
        if deep > DEEPEST {
            return Err(FOLLOWED);
        }
        let (tree, scoped) = (self.version.side.tree, self.version.side.scoped);
        let mut at = from;
        let mut steps = 0;
        let meant = loop {
            self.visit()?;
            steps += 1;
            if steps > MOST_FOR_ONE {
                return Err(FOLLOWED);
            }
            let (node, run) = at;
            if let Some(binding) = self.version.origins.binding(node) {
                if self.shape(binding) == Shape::Other || !tree.fields(node).is_empty() {
                    break Meant::nothing();
                }
                if self.version.origins.bound(binding).is_none() {
                    calls.clear();
                }
                match self.given(binding, run) {
                    Some(value) => at = value,
                    None => break Meant::Lost(None),
                }
                continue;
            }
            let several: Vec<In> = match &scoped.roles[node] {
                Role::Fn { .. } => {
                    break Meant::Functions(Rc::new([Function { code: node, at }]));
                }
                Role::Bare { .. } => {
                    let function = self.operator(at);
                    break function.map_or(Meant::Lost(None), |of| Meant::Functions(Rc::new([of])));
                }
                Role::Body { .. } => {
                    at.0 = *tree.children(node).last().expect("a body");
                    continue;
                }
                Role::Call { defop, .. } => match self.operator(at) {
                    // Of a method the types say which one runs.
                    Some(_) if scoped.defops[*defop].method.is_none() && !calls.insert(node) => {
                        break Meant::nothing();
                    }
                    Some(function) => {
                        at = self.end_of(function, at);
                        continue;
                    }
                    None => break Meant::Lost(None),
                },
                Role::Apply(used) => {
                    calls.clear();
                    let used = &scoped.uses[*used];
                    // It gives no function, whichever it is.
                    if self.shape(used.binding) == Shape::Function {
                        break Meant::nothing();
                    }
                    match self.meant_behind((used.node, run), HashSet::new(), deep + 1)? {
                        Meant::Functions(all) => all
                            .iter()
                            .map(|&function| self.end_of(function, at))
                            .collect(),
                        lost => break lost,
                    }
                }
                Role::Generic {
                    of: Generic::Some | Generic::None | Generic::Ok | Generic::Err | Generic::OrElse,
                    args,
                    ..
                } => args.iter().map(|&arg| (arg, run)).collect(),
                &Role::If {
                    then, otherwise, ..
                } => vec![(then, run), (otherwise, run)],
                Role::Match { branches, .. } | Role::Fade { branches, .. } => {
                    let ends = branches
                        .iter()
                        .filter_map(|&branch| match scoped.roles[branch] {
                            Role::Branch { expression, .. } => Some((expression, run)),
                            _ => None,
                        });
                    ends.collect()
                }
                _ if self.version.side.checked.functions.contains_key(&node) => {
                    break Meant::Lost(Some(at));
                }
                _ => break Meant::nothing(),
            };
            let mut all = Vec::new();
            let mut lost = None;
            for one in several {
                match self.meant_behind(one, calls.clone(), deep + 1)? {
                    Meant::Functions(more) => all.extend(more.iter().copied()),
                    Meant::Lost(_) => lost = Some(Meant::Lost(Some(at))),
                }
            }
            break lost.unwrap_or_else(|| Meant::Functions(all.into()));
        };
        if is_whole {
            self.meant.insert(from, meant.clone());
        }
        Ok(meant)
    }

    /// The last expression of this function, in the run for this call.
    fn end_of(&mut self, function: Function, call: In) -> In {
        let run = self.run(function, call);
        let children = self.version.side.tree.children(function.code);
        (*children.last().expect("a body"), run)
    }

    /// Whether a form of the library gets the value of this expression that calls it, if that is a function. A `Some`, an
    /// `Ok` and an `Err` keep it.
    fn is_taken(&self, node: usize) -> bool {
        let Some(up) = self.version.side.tree.parent(node) else {
            return false;
        };
        let role = &self.version.side.scoped.roles[up];
        let is_another = matches!(
            role,
            Role::Call { .. }
                | Role::Apply(_)
                | Role::Generic {
                    of: Generic::Some | Generic::Ok | Generic::Err,
                    ..
                }
        );
        !is_another && self.version.stays(node)
    }

    /// Whether the model takes this code for one that calls itself: a `fn` that is written as an argument. A `Some`, an `Ok`
    /// and an `Err` keep it.
    fn calls_itself(&self, node: usize) -> bool {
        let side = self.version.side;
        let up = side.tree.parent(node).map(|up| &side.scoped.roles[up]);
        let is_kept = matches!(
            up,
            Some(Role::Generic {
                of: Generic::Some | Generic::Ok | Generic::Err,
                ..
            })
        );
        self.is_a_fn(node) && !is_kept && self.version.stays(node)
    }

    /// What this expression calls, or what a function in it could come from, in the order of the text.
    fn called(&mut self, from: In, asked: Asked) -> Result<Vec<Called>, &'static str> {
        let side = self.version.side;
        let (first, run) = from;
        let within = first..side.scoped.ends[first];
        let mut out = Vec::new();
        let mut next = first;
        while next < within.end {
            let node = next;
            next += 1;
            self.visit()?;
            let at = (node, run);
            let role = &side.scoped.roles[node];
            let mut push = |of: Option<In>| out.push((node - first, of));
            match role {
                // What stands in a `fn` is called where that is.
                Role::Fn { .. } if asked == Asked::Called && node > first => {
                    next = side.scoped.ends[node];
                    if self.is_taken(node) {
                        let function = Function { code: node, at };
                        push(Some((node, self.run(function, at))));
                    }
                    continue;
                }
                Role::Call { .. } => {
                    if let Some(function) = self.operator(at) {
                        push(Some((function.code, self.run(function, at))));
                    }
                }
                Role::Bare { .. } if asked == Asked::Reached => {
                    let function = self.operator(at);
                    push(function.map(|of| (of.code, self.run(of, at))));
                }
                Role::Apply(used) if asked == Asked::Called => {
                    match self.meant((side.scoped.uses[*used].node, run))? {
                        Meant::Functions(all) => {
                            for &function in all.iter() {
                                push(Some((function.code, self.run(function, at))));
                            }
                        }
                        Meant::Lost(_) => push(None),
                    }
                }
                _ => {}
            }
            if let Some(of) = side.checked.typed.mixed.get(&node) {
                let of = self.all[run].types.put_in(of);
                for code in mixing::methods(side.scoped, &of)? {
                    let method = Function {
                        code,
                        at: (node, TOP),
                    };
                    push(Some((code, self.run(method, at))));
                }
            }
            let binding = self.version.origins.binding(node);
            if !self.version.hands_on() {
                continue;
            }
            if asked == Asked::Reached {
                if let Some(binding) = binding.filter(|&of| self.shape(of) != Shape::Other) {
                    let bound = &side.scoped.bindings[binding];
                    let is_caught = matches!(side.scoped.roles[bound.expression], Role::Caught);
                    match self.given(binding, run) {
                        Some(value) => push(Some(value)),
                        // What stands in this text is compared with it.
                        None if within.contains(&bound.form()) => {}
                        None if is_caught => push(Some((bound.reads, run))),
                        None => push(None),
                    }
                }
                continue;
            }
            let is_one = side.checked.functions.get(&node) == Some(&true);
            // A name that a pattern gives is no expression.
            let is_given = self
                .version
                .binding_of(node)
                .is_some_and(|of| side.scoped.bindings[of].name == node);
            if is_one && !is_given && !matches!(role, Role::Fn { .. }) && self.is_taken(node) {
                match self.meant(at)? {
                    Meant::Functions(all) => {
                        for &function in all.iter() {
                            push(Some((function.code, self.run(function, at))));
                        }
                    }
                    Meant::Lost(_) => push(None),
                }
            }
        }
        Ok(out)
    }

    /// The number of what tells this run from others of the same code. An operator that calls itself with ever larger types
    /// comes to an end so, for only by their methods does the code differ.
    fn sort(&mut self, run: usize, deep: usize) -> Result<usize, &'static str> {
        if let Some(sort) = self.all[run].sort {
            return Ok(sort);
        }
        if deep > DEEPEST {
            return Err(FOLLOWED);
        }
        let scoped = self.version.side.scoped;
        let of = self.all[run].of;
        let types = told_apart(scoped, &self.all[run].types)?;
        // A default stands in the run for which it is the argument, but it sees no parameter of that (DEFOP-39).
        let itself = self.number_of((types.clone(), of.code, vec![Sort::Itself], 0));
        self.all[run].sort = Some(itself);
        let params = match &scoped.roles[of.code] {
            Role::Fn { params, .. } => params,
            &Role::Defop(operator) => &scoped.defops[operator].params,
            _ => &Vec::new(),
        };
        let mut sorts = Vec::new();
        for param in params {
            let binding = self.version.binding_of(*param);
            let binding = binding.filter(|&of| self.shape(of) != Shape::Other);
            let Some(value) = binding.and_then(|of| self.given(of, run)) else {
                sorts.push(Sort::Other);
                continue;
            };
            sorts.push(match self.meant_behind(value, HashSet::new(), deep + 1)? {
                Meant::Functions(all) if all.is_empty() => Sort::Other,
                Meant::Functions(all) => {
                    let mut sorts = Vec::new();
                    for &Function { code, at } in all.iter() {
                        let types = self.version.types_at(at.0, &self.all[at.1].types);
                        let around = match self.is_a_fn(code) {
                            true => self.sort(at.1, deep + 1)?,
                            false => 0,
                        };
                        sorts.push((code, around, told_apart(scoped, &types)?));
                    }
                    Sort::Functions(sorts)
                }
                Meant::Lost(Some((node, by))) => Sort::From(node, self.sort(by, deep + 1)?),
                Meant::Lost(None) => Sort::Lost,
            });
        }
        let around = match self.is_a_fn(of.code) {
            true => self.sort(of.at.1, deep + 1)?,
            false => 0,
        };
        let sort = self.number_of((types, of.code, sorts, around));
        self.all[run].sort = Some(sort);
        Ok(sort)
    }

    fn number_of(&mut self, of: Sorts) -> usize {
        let next = self.sorts.len() + 1;
        *self.sorts.entry(of).or_insert(next)
    }
}

/// The number of the text of a code of a version, as it is seen from a part of a body where these calls lead from there to
/// that run of the operator.
type TextOfARun<'a> = dyn FnMut(usize, usize, usize, &[usize]) -> u32 + 'a;

/// The texts of the runs of the operators that are apart.
pub(super) struct Apart<'a> {
    pub(super) text: &'a mut TextOfARun<'a>,
    /// Through how many calls the way of a hint leads.
    pub(super) longest: usize,
}

/// What two codes look like in two runs, with the calls on the way to both that a hint can follow.
#[derive(PartialEq, Eq, Hash)]
struct Looks {
    /// In the levels in which each lies, and in the outer one of these.
    texts: [[u32; 2]; 2],
    calls: [Vec<usize>; 2],
}

impl Looks {
    /// Whether the two texts are the same; none where they do not tell: where they lie in different levels, the numbers of
    /// the names do not say the same.
    fn are_one(&self) -> Option<bool> {
        let [seen, outer] = self.texts.map(|[old, new]| old == new);
        (seen == outer).then_some(seen)
    }
}

/// Whether the bodies of these two `every-when` are the same code, each where it runs in these calls, the outermost first:
/// each has the same text, and call by call the same code is called. None where that is open. Its names are those that
/// hints give in the innermost of these levels around it, of which the first is that of the `every-when` (SWAP-46). In the
/// operators that are apart a hint names something for some of their calls only, and each of their runs has a text of its
/// own.
pub(super) fn are_the_same(
    levels: &[Level<'_>],
    everies: [usize; 2],
    around: &[Vec<usize>; 2],
    apart: &mut Apart<'_>,
) -> Result<Option<bool>, &'static str> {
    let versions = &levels[0].reads.versions;
    let (old, before) = Runs::of(&versions[0], &around[0]);
    let (new, after) = Runs::of(&versions[1], &around[1]);
    let mut runs = [old, new];
    let [a, b] = [0, 1].map(|side| versions[side].body_of(everies[side]));
    if a.len() != b.len() {
        return Ok(Some(false));
    }
    let pairs = a.iter().zip(b);
    let bodies: Vec<[In; 2]> = pairs.map(|(&a, &b)| [(a, before), (b, after)]).collect();
    let are_same = compare(&mut runs, &bodies, Asked::Called, (levels, apart))?;
    if are_same.is_some() {
        return Ok(are_same);
    }
    let is_all_same = compare(&mut runs, &bodies, Asked::Reached, (levels, apart))?;
    Ok(is_all_same.filter(|&same| same))
}

fn looks(
    runs: [&Runs<'_, '_>; 2],
    codes: [In; 2],
    (levels, own): (&[Level<'_>], &mut Apart<'_>),
) -> Looks {
    let calls = [0, 1].map(|side| runs[side].calls_to(codes[side].1));
    let seen = [0, 1].map(|side| {
        let mut levels = levels.iter();
        let seen = levels.position(|level| calls[side].starts_with(&level.calls[side]));
        seen.expect("the last one is that of the island")
    });
    let mut text = |side: usize, level: usize| {
        let of = &levels[level];
        let Reads { versions, apart } = &of.reads;
        let (version, code) = (&versions[side], codes[side].0);
        let behind = &calls[side][of.calls[side].len()..];
        match version.side.home(code) {
            Start::Defop(operator) if !behind.is_empty() && apart[side].contains(&operator) => {
                (own.text)(side, of.part, code, behind)
            }
            _ => version.code.whole[code],
        }
    };
    let outer = [seen[0].max(seen[1]); 2];
    let texts = [seen, outer].map(|[old, new]| [text(0, old), text(1, new)]);
    let last = |calls: Vec<usize>| calls[calls.len().saturating_sub(own.longest + 1)..].to_vec();
    Looks {
        texts,
        calls: calls.map(last),
    }
}

/// Whether the codes of these bodies are the same, with all that is called in them. The model looks only at the first of the
/// runs that it takes for the same, whatever a hint names in another one (#1332): where only such a one differs, that is the
/// reason to stop. So it is where nothing differs, but a `fn` is an argument in one version only ([`Runs::calls_itself`]).
fn compare(
    runs: &mut [Runs<'_, '_>; 2],
    bodies: &[[In; 2]],
    asked: Asked,
    (levels, own): (&[Level<'_>], &mut Apart<'_>),
) -> Result<Option<bool>, &'static str> {
    // What is called first comes first: an operator that calls itself may hand on ever another function.
    let mut todo: VecDeque<[In; 2]> = bodies.iter().copied().collect();
    let mut seen = HashSet::new();
    let (mut is_open, mut is_told, mut differs, mut is_moved) = (false, true, false, false);
    let mut of_all = levels.iter().flat_map(|level| level.reads.apart.iter());
    let are_apart = of_all.any(|of| !of.is_empty());
    while let Some([a, b]) = todo.pop_front() {
        let [old, new] = runs;
        let sorts = [(a.0, old.sort(a.1, 0)?), (b.0, new.sort(b.1, 0)?)];
        if !are_apart && !seen.insert((sorts, None)) {
            continue;
        }
        let looks = looks([old, new], [a, b], (levels, own));
        let is_one = looks.are_one();
        if are_apart && !seen.insert((sorts, Some(looks))) {
            continue;
        }
        differs |= is_one == Some(false);
        match is_one {
            Some(false) if !are_apart => return Ok(Some(false)),
            Some(_) => {}
            None => is_told = false,
        }
        is_moved |= old.calls_itself(a.0) != new.calls_itself(b.0);
        let (called, others) = (old.called(a, asked)?, new.called(b, asked)?);
        let is_known = !called.iter().chain(&others).any(|of| of.1.is_none());
        is_open |= !is_known;
        if !(called.iter().map(|of| of.0)).eq(others.iter().map(|of| of.0)) {
            if is_known {
                return Ok(Some(false));
            }
            continue;
        }
        let both = called.into_iter().zip(others);
        todo.extend(both.filter_map(|((_, a), (_, b))| Some([a?, b?])));
    }
    if differs {
        return match does_the_first_differ(runs, bodies, asked, (levels, own))? {
            true => Ok(Some(false)),
            false => Err(FAULT),
        };
    }
    if is_moved && !is_open {
        return Err(FAULT);
    }
    match is_open || is_told {
        true => Ok((!is_open).then_some(true)),
        false => Err(HINTS),
    }
}

/// Whether the model finds two texts that differ: of all runs of a code that differ only by the calls on the way to them it
/// reads the first one, and what is called last comes first.
fn does_the_first_differ(
    [old, new]: &mut [Runs<'_, '_>; 2],
    bodies: &[[In; 2]],
    asked: Asked,
    (levels, own): (&[Level<'_>], &mut Apart<'_>),
) -> Result<bool, &'static str> {
    let mut todo = vec![bodies.to_vec()];
    let mut seen = HashSet::new();
    while let Some(pairs) = todo.pop() {
        for [a, b] in pairs {
            if !seen.insert([(a.0, old.sort(a.1, 0)?), (b.0, new.sort(b.1, 0)?)]) {
                continue;
            }
            match looks([old, new], [a, b], (levels, own)).are_one() {
                Some(true) => {}
                Some(false) => return Ok(true),
                None => return Ok(false),
            }
            let both = old.called(a, asked)?.into_iter().zip(new.called(b, asked)?);
            todo.push(both.filter_map(|((_, a), (_, b))| Some([a?, b?])).collect());
        }
    }
    Ok(false)
}
