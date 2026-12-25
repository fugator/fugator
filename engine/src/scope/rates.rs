//! The hint on what is not small and runs in every tick (`W-KOSTEN-02`, INCR-28 of `71-incremental`), by the
//! rates: how often what an expression reads may change (INCR-13).
//!
//! An expression has the rates of what it reads itself and of the names it reads: a name of a `let` that of its
//! expression, a binder that of its collection, a parameter that of the arguments its function is called with, a
//! `defop` that of its body (INCR-28); a port that of what is sent to it (INCR-36), a `Stored` that of what is
//! saved in it (INCR-37), the bit of a context that of what decides whether the context runs (INCR-38), and state
//! that of what begins it anew (INCR-39). The start value of a `prev` gives none (INCR-29). Of the rates that fit,
//! the least hold, so that a cell does not count its own value before.
//!
//! Where a parameter gets something that has a rate at one call and at another nothing, only an instance knows:
//! there the engine stops as the model does.

use std::collections::{HashMap, HashSet};
use std::ops::Range;

use super::purity::spread;
use super::small::{Small, is_a_word_for_a_loop};
use super::{Hole, Role, Scoped};
use crate::part;
use crate::read::Tree;
use crate::time::Moment;

/// The box of the model where only an instance knows whether something runs in every tick.
const RATES: &str = "rates";

/// The heads of what is another value in every tick, beside the name `now` (INCR-13, RAND-07).
const RATED: [&str; 4] = ["random", "random2", "random3", "new-id"];

/// The forms from whose third part on a context stands (ENTER-01).
const CONTEXTS: [&str; 8] = [
    "if",
    "when",
    "match",
    "xfade",
    "for-each",
    "every-when",
    "every",
    "reset-when",
];

/// Where a rate comes from, as bits.
type Rate = u8;
/// Something that changes in every tick.
const TICK: Rate = 1;
/// A value that only an instance knows.
const INSTANCE: Rate = 2;
/// Something that may be more than what is read: all the arguments of a call.
const OVER: Rate = 4;

/// Where a part computes, as bits (INCR-20, INCR-30).
type Runs = u8;
/// In the body of an `every-when` or in a start value.
const IN: Runs = 1;
/// Outside of all of them.
const OUT: Runs = 2;
/// In a function that goes on as a value.
const VALUE: Runs = 4;

/// What stands around a part and says where it computes.
#[derive(Clone, Copy)]
enum Around {
    Runs(Runs),
    /// The body of this function, a `fn` or a `defop`.
    Function(usize),
}

/// Something whose rate is asked for; the first are the nodes and the bindings.
type Cell = usize;

/// The rates of everything: which gives its rate to which.
struct Rates {
    cells: Vec<Rate>,
    /// From, to, and whether it may be more than what is read.
    ways: Vec<(Cell, Cell, bool)>,
}

impl Rates {
    fn cell(&mut self) -> Cell {
        self.cells.push(0);
        self.cells.len() - 1
    }

    fn give(&mut self, from: Cell, to: Cell) {
        self.ways.push((from, to, false));
    }

    /// The least rates that fit.
    fn settle(mut self) -> Vec<Rate> {
        self.ways.sort_unstable();
        self.ways.dedup();
        let first = |cell: Cell| self.ways.partition_point(|&(from, ..)| from < cell);
        let ways = |cell: Cell| -> Range<usize> { first(cell)..first(cell + 1) };
        let mut todo: Vec<Cell> = (0..self.cells.len())
            .filter(|&k| self.cells[k] != 0)
            .collect();
        while let Some(from) = todo.pop() {
            for &(_, to, is_over) in &self.ways[ways(from)] {
                let more = self.cells[from] | if is_over { OVER } else { 0 };
                if self.cells[to] | more != self.cells[to] {
                    self.cells[to] |= more;
                    todo.push(to);
                }
            }
        }
        self.cells
    }
}

/// What the model takes chains for against LET-11 and DEFOP-31.
#[derive(Clone, Copy, Default)]
struct Chains {
    /// Each form with `|>` at its head is one, so that a part of it reads the one before.
    is_any_form: bool,
    /// What a chain hands on names no island and no `Stored`: the call reads no port of it, and saves nothing in it.
    names_nothing: bool,
}

/// What is read of the program for the rates.
struct Program<'x, 'a> {
    small: &'x Small<'x, 'a>,
    /// The brackets to take for calls, though they are none.
    misread: &'x [usize],
    chains: Chains,
    /// For each node whether it stands in a start value.
    starts: Vec<bool>,
    /// For each node the innermost `fn` or `defop` around it.
    functions: Vec<Option<usize>>,
    /// The binding of each leaf of a name.
    bindings: HashMap<usize, usize>,
    /// For each node the form around it that says where it computes.
    around: Vec<Around>,
    /// For each `defop` whether the bit of a context is read in it or in one that it names.
    asks: Vec<bool>,
}

impl<'x, 'a> Program<'x, 'a> {
    fn new(small: &'x Small<'x, 'a>, misread: &'x [usize], chains: Chains) -> Self {
        let (tree, out) = (small.tree, small.out);
        let count = tree.nodes().len();
        let mut starts = vec![false; count];
        let mut functions = vec![None; count];
        let mut around = vec![Around::Runs(OUT); count];
        // A node comes before what stands in it.
        for node in 0..count {
            if let Role::Prev {
                start: Some(start), ..
            } = out.roles[node]
            {
                starts[start] = true;
            }
            let head = tree.head(node);
            for (k, &child) in tree.children(node).iter().enumerate() {
                starts[child] |= starts[node];
                functions[child] = functions[node];
                around[child] = match head {
                    _ if starts[child] => Around::Runs(IN),
                    Some("every-when" | "every") if k >= 2 => Around::Runs(IN),
                    Some("instance") => Around::Runs(VALUE),
                    Some("fn" | "defop") => {
                        functions[child] = Some(node);
                        Around::Function(node)
                    }
                    _ => around[node],
                };
            }
        }
        let bindings = out.uses.iter().map(|used| (used.node, used.binding));
        let mut program = Program {
            small,
            misread,
            chains,
            starts,
            functions,
            bindings: bindings.collect(),
            around,
            asks: Vec::new(),
        };
        program.asks = program.asks();
        program
    }

    fn asks(&self) -> Vec<bool> {
        let out = self.small.out;
        let mut asks = vec![false; out.defops.len()];
        let mut names = vec![Vec::new(); asks.len()];
        for (at, defop) in out.defops.iter().enumerate() {
            for role in &out.roles[defop.node..out.ends[defop.node]] {
                match *role {
                    Role::Entered { .. } => asks[at] = true,
                    Role::Call { defop, .. } | Role::Bare { defop, .. } => names[at].push(defop),
                    _ => {}
                }
            }
        }
        spread(&names, &mut asks);
        asks
    }

    /// What may not be small: a list or a map, but not one that stands directly in another (INCR-06), a form that
    /// goes over a collection (INCR-17) and a call of a `defop` (INCR-18).
    fn is_costly(&self, node: usize) -> bool {
        let (tree, out) = (self.small.tree, self.small.out);
        let is_written_out = |node: usize| {
            matches!(out.roles[node], Role::List(_) | Role::Map(_)) && tree.call_of(node).is_none()
        };
        match &out.roles[node] {
            _ if is_written_out(node) => !tree.parent(node).is_some_and(is_written_out),
            Role::Call { defop, .. } => out.defops[*defop].method.is_none(),
            _ => self.small.is_a_loop(node) || self.is_misread_as_a_loop(node),
        }
    }

    fn is_misread_as_a_loop(&self, node: usize) -> bool {
        let is_one = self.small.tree.head(node).is_some_and(goes_over_something);
        is_one && self.misread.binary_search(&node).is_ok()
    }

    /// The call that runs the function named at this place, and whether the name stands at its head: else a form
    /// over a collection gets it. None where it goes on as a value.
    fn calling(&self, place: usize) -> Option<(usize, bool)> {
        let holder = self.small.tree.parent(place)?;
        let items = self.small.tree.call_of(holder)?;
        if items[0] == place {
            return Some((holder, true));
        }
        self.small
            .runs_a_function(holder)
            .then_some((holder, false))
    }

    /// Where each function computes: where it is called.
    fn runs(&self) -> HashMap<usize, Runs> {
        let mut runs: HashMap<usize, Runs> = HashMap::new();
        let mut callers: HashMap<usize, Vec<usize>> = HashMap::new();
        let mut todo = Vec::new();
        let functions = self.small.out.roles.iter().enumerate();
        let functions =
            functions.filter(|(_, role)| matches!(role, Role::Fn { .. } | Role::Defop(_)));
        for (function, role) in functions {
            let places = self.small.named(function);
            let is_called_fn = || self.small.tree.head(function) == Some("fn");
            let mut here = match role {
                _ if !places.is_empty() => 0,
                // A method, like one of any other name.
                Role::Defop(_) if is_called_fn() => VALUE,
                // One that nothing calls computes as it is written.
                _ => OUT,
            };
            for &place in places {
                match self.calling(place).map(|(call, _)| self.around[call]) {
                    Some(Around::Runs(runs)) => here |= runs,
                    Some(Around::Function(of)) => callers.entry(of).or_default().push(function),
                    None => here |= VALUE,
                }
            }
            runs.insert(function, here);
            todo.push(function);
        }
        while let Some(function) = todo.pop() {
            let here = runs[&function];
            for &called in callers.get(&function).into_iter().flatten() {
                let there = runs.get_mut(&called).expect("a function");
                if *there | here != *there {
                    *there |= here;
                    todo.push(called);
                }
            }
        }
        runs
    }

    /// The rates of the nodes. `joined`, a parameter has those that its arguments have at any call; else it has
    /// none, nor has what only a call decides.
    fn rates(&self, joined: bool) -> Vec<Rate> {
        let (tree, out) = (self.small.tree, self.small.out);
        let count = out.roles.len();
        let mut rates = Rates {
            cells: vec![0; count + out.bindings.len()],
            ways: Vec::new(),
        };
        let binding = |of: usize| count + of;
        let (tick, instance) = (rates.cell(), rates.cell());
        rates.cells[tick] = TICK;
        rates.cells[instance] = if joined { INSTANCE } else { 0 };
        // What a bracket that is no call reads, without the names that it binds itself.
        let misread = self.misread.iter().copied();
        let misread: Vec<(usize, Cell)> = misread.map(|node| (node, rates.cell())).collect();

        // For each node what decides whether its contexts run, and what begins its state anew.
        let nothing = rates.cell();
        let (mut deciding, mut renewing) = (vec![nothing; count], vec![nothing; count]);
        for node in 0..count {
            let head = tree.head(node);
            let is_a_defop = matches!(out.roles[node], Role::Defop(_)) && head == Some("defop");
            if is_a_defop && joined {
                (deciding[node], renewing[node]) = (rates.cell(), rates.cell());
            }
            let children = tree.children(node);
            let is_a_context = head.is_some_and(|head| CONTEXTS.contains(&head));
            let inside = is_a_context.then(|| {
                let inside = rates.cell();
                rates.give(deciding[node], inside);
                rates.give(children.get(1).copied().unwrap_or(node), inside);
                inside
            });
            for (k, &child) in children.iter().enumerate() {
                (deciding[child], renewing[child]) = (deciding[node], renewing[node]);
                if let Some(inside) = inside.filter(|_| k >= 2) {
                    deciding[child] = inside;
                }
            }
            let begins_anew = match &out.roles[node] {
                Role::Fade {
                    resets: true,
                    branches,
                    ..
                } => inside.map(|inside| (inside, branches.clone())),
                _ if head == Some("reset-when") && children.len() > 2 => {
                    Some((children[1], children[2..].to_vec()))
                }
                _ => None,
            };
            if let Some((what, inside)) = begins_anew {
                let cell = rates.cell();
                rates.give(renewing[node], cell);
                rates.give(what, cell);
                for child in inside {
                    renewing[child] = cell;
                }
            }
        }
        if joined {
            for defop in out
                .defops
                .iter()
                .filter(|defop| tree.head(defop.node) == Some("defop"))
            {
                for &place in self.small.named(defop.node) {
                    rates.give(deciding[place], deciding[defop.node]);
                    rates.give(renewing[place], renewing[defop.node]);
                }
            }
        }

        // What is sent to each port of an island and saved in each `Stored`.
        let mut ports: HashMap<(&str, &str), Cell> = HashMap::new();
        let mut stored: HashMap<&str, Cell> = HashMap::new();
        let names_one =
            |node: usize| !self.chains.names_nothing || !is_handed_its_name(tree, out, node);
        for (node, role) in out.roles.iter().enumerate() {
            let items = tree.children(node);
            match *role {
                Role::Send { value, .. } => {
                    let Some(island) = self.sender(node) else {
                        continue;
                    };
                    let port = items.get(3).and_then(|&k| tree.leaf(k)).unwrap_or_default();
                    let cell = *ports.entry((island, port)).or_insert_with(|| rates.cell());
                    rates.give(value, cell);
                    rates.give(deciding[node], cell);
                }
                Role::Save { value, .. } if names_one(node) => {
                    let name = items.get(1).and_then(|&k| tree.leaf(k)).unwrap_or_default();
                    let cell = *stored.entry(name).or_insert_with(|| rates.cell());
                    rates.give(value, cell);
                    rates.give(deciding[node], cell);
                }
                _ => {}
            }
        }

        // What each node reads itself, and what stands in it.
        let mut seen = HashSet::new();
        for (node, role) in out.roles.iter().enumerate() {
            if self.starts[node] {
                continue;
            }
            if let Some(up) = tree.parent(node)
                && !matches!(tree.head(up), Some("fn" | "defop"))
            {
                rates.give(node, up);
            }
            let items = tree.children(node);
            if self.chains.is_any_form && tree.head(node) == Some("|>") {
                let cell_of = |node: usize| match self.misread.binary_search(&node) {
                    Ok(k) => misread[k].1,
                    Err(_) => node,
                };
                let stages = items[1..].windows(2);
                stages.for_each(|of| rates.give(cell_of(of[0]), cell_of(of[1])));
            }
            let word = |k: usize| items.get(k).and_then(|&item| tree.leaf(item));
            let is_misread = self.misread.binary_search(&node).is_ok();
            let mut read = |from: Cell, bound_by: Option<usize>, is_a_site: bool| {
                rates.give(from, node);
                for &(form, cell) in &misread {
                    let inside = form..out.ends[form];
                    if inside.contains(&node) && !bound_by.is_some_and(|by| inside.contains(&by)) {
                        rates.give(from, cell);
                    }
                }
                let mut function = self.functions[node];
                while let Some(of) = function {
                    let is_inside = bound_by.is_some_and(|form| of <= form && form < out.ends[of]);
                    let is_a_defop = tree.head(of) == Some("defop");
                    // What the text of a `defop` reads by its contexts, each call of it reads.
                    if is_inside || is_a_site && is_a_defop || !seen.insert((from, of)) {
                        break;
                    }
                    rates.give(from, of);
                    function = self.functions[of];
                }
            };
            if let Some(&of) = self.bindings.get(&node) {
                read(binding(of), Some(out.bindings[of].form()), false);
            }
            if ticks(self.small, self.misread, node) {
                read(tick, None, false);
            }
            match role {
                Role::Call { defop: index, .. } | Role::Bare { defop: index, .. } => {
                    let index = *index;
                    let defop = &out.defops[index];
                    match defop.method {
                        Some(_) => read(instance, None, false),
                        None => read(defop.node, None, false),
                    }
                    if self.asks[index] {
                        read(deciding[node], None, true);
                    }
                    if defop.stateful {
                        read(renewing[node], None, true);
                    }
                }
                Role::Entered { .. } => read(deciding[node], None, true),
                Role::Prev { .. } | Role::EveryWhen { .. } => read(renewing[node], None, true),
                role if (matches!(role, Role::Read(_)) || is_misread)
                    && word(0) == Some("port")
                    && names_one(node) =>
                {
                    let from = word(1).zip(word(2));
                    if let Some(&cell) = from.and_then(|from| ports.get(&from)) {
                        read(cell, None, false);
                    }
                }
                role if matches!(role, Role::Content { .. }) && names_one(node)
                    || is_misread && word(0) == Some("stored") =>
                {
                    if let Some(&cell) = word(1).and_then(|name| stored.get(name)) {
                        read(cell, None, false);
                    }
                }
                role if role.cells() > 0 => read(renewing[node], None, true),
                _ => {}
            }
        }

        // What gives each name its value.
        for (k, of) in out.bindings.iter().enumerate() {
            let (form, to) = (of.form(), binding(k));
            match &out.roles[form] {
                Role::Body { .. } => rates.give(of.expression, to),
                Role::ForEach { pairs, .. } => match out.value_of(k) {
                    Some(collection) => rates.give(collection, to),
                    None => pairs.iter().for_each(|&(_, of)| rates.give(of, to)),
                },
                Role::Branch { value, .. } => rates.give(*value, to),
                Role::Island => {
                    let mut inputs = out.outside.islands.iter().flat_map(|island| &island.inputs);
                    let input = inputs
                        .find(|entry| entry.name == of.name)
                        .expect("an input");
                    if let Some(init) = input.init {
                        rates.give(init, to);
                    }
                    let from = input.from.and_then(|from| tree.leaf(from));
                    let port = from.and_then(|from| ports.get(&(from, &*input.word)));
                    if let Some(&cell) = port {
                        rates.give(cell, to);
                    }
                }
                Role::Fn { params, .. } if joined => {
                    let index = params.iter().position(|&param| param == of.name);
                    self.arguments(form, index, instance, to, &mut rates);
                }
                Role::Defop(defop) if joined && tree.head(form) == Some("defop") => {
                    let defop = &out.defops[*defop];
                    let index = defop.params.iter().position(|&param| param == of.name);
                    // Before each named parameter stands its keyword.
                    let index = index.map(|k| k + (k + 1).saturating_sub(defop.positional()));
                    self.arguments(form, index, instance, to, &mut rates);
                }
                _ => rates.give(instance, to),
            }
        }
        let mut rates = rates.settle();
        for (form, cell) in misread {
            rates[form] = rates[cell];
        }
        rates
    }

    /// Gives a parameter of a function, the one with this number, the rates of what the calls of it pass there.
    /// Where neither the place of an argument nor the form over a collection says which it is, the parameter gets
    /// those of all arguments and defaults, more than it must.
    fn arguments(
        &self,
        function: usize,
        index: Option<usize>,
        instance: Cell,
        to: Cell,
        rates: &mut Rates,
    ) {
        let (tree, out) = (self.small.tree, self.small.out);
        let index = index.expect("a parameter of the function");
        let (defaults, has_names) = match out.roles[function] {
            Role::Defop(defop) => {
                let defop = &out.defops[defop];
                (&defop.defaults[..], !defop.named.is_empty())
            }
            _ => (&[][..], false),
        };
        for &place in self.small.named(function) {
            let Some((call, is_at_the_head)) = self.calling(place) else {
                rates.give(instance, to);
                continue;
            };
            let arguments = &tree.children(call)[1..];
            // Which arguments the parameters of a delegate get their values from, as far as the form says it.
            let given: &[&[usize]] = match tree.head(call) {
                _ if is_at_the_head => &[],
                Some("fold") => &[&[0, 1, 2], &[1]],
                Some(
                    "filter" | "find" | "find-last" | "remove-where" | "update-where" | "added"
                    | "removed" | "group-by",
                ) => &[&[0]],
                _ => &[],
            };
            let has_a_keyword = || arguments.iter().any(|&arg| tree.keyword(arg).is_some());
            if let Some(given) = given.get(index) {
                for &arg in given.iter().filter_map(|&k| arguments.get(k)) {
                    rates.give(arg, to);
                }
            } else if !is_at_the_head || has_names || has_a_keyword() {
                let all = arguments.iter().chain(defaults.iter().flatten());
                rates.ways.extend(all.map(|&arg| (arg, to, true)));
            } else if let Some(&arg) = arguments.get(index) {
                rates.give(arg, to);
            }
        }
    }

    /// The island whose `send` this is; none in a definition (EFFECT-20).
    fn sender(&self, node: usize) -> Option<&'a str> {
        let tree = self.small.tree;
        let after = tree.tops().partition_point(|&top| top <= node);
        let top = after.checked_sub(1).map(|k| tree.tops()[k])?;
        match self.small.out.roles[top] {
            Role::Island => tree.leaf(tree.children(top)[1]),
            Role::Defop(_) | Role::Definition => None,
            _ => Some("main"),
        }
    }
}

/// Whether a call with this head has a rate that no name in it shows: what it reads may be another value in
/// every tick (INCR-13), a port (INCR-36) or a `Stored` (INCR-37).
pub(super) fn has_its_own_rate(head: Option<&str>) -> bool {
    is_rated(head) || matches!(head, Some("port" | "stored"))
}

/// Whether this word gives another value in every tick by itself (INCR-13).
pub(super) fn is_rated(word: Option<&str>) -> bool {
    word.is_some_and(|word| RATED.contains(&word))
}

/// Whether the value here is another in every tick (INCR-13), where these brackets count as calls.
fn ticks(small: &Small<'_, '_>, misread: &[usize], node: usize) -> bool {
    let tree = small.tree;
    match &small.out.roles[node] {
        Role::Moment(Moment::Now) => true,
        Role::Make(_) | Role::Miscalled { .. } => is_rated(tree.head(node)),
        Role::Hole {
            of: Hole::Anything | Hole::Method,
            ..
        } if tree.leaf(node).is_some() => is_rated(tree.leaf(node)),
        _ => is_rated(tree.head(node)) && misread.binary_search(&node).is_ok(),
    }
}

/// What is not small and runs in every tick.
#[derive(Default)]
pub(crate) struct EveryTick {
    /// The lines of the hints on it (INCR-28).
    pub(crate) lines: Vec<u32>,
    /// Why the model is not determined.
    pub(crate) open: Vec<&'static str>,
}

/// What is not small and runs in every tick by the rates, outside of the body of an `every-when` (INCR-30); none
/// where the model finds something else because it takes the bracket of a branch, a parameter or a method for a call,
/// or a bracket of `|>` for a chain that is none (`part::FAULT`): one of `count` for a loop, one of `random` for a
/// value that is another in every tick, one of `fn` for a function that nobody calls, one of `draw` with something
/// random in it for a picture that is another one (DRAW-71).
pub(crate) fn every_tick(small: &Small<'_, '_>) -> Option<EveryTick> {
    let mut found = every_tick_beside(small, &[], Chains::default());
    let (tree, out) = (small.tree, small.out);
    // The model looks, too, where a chain hands something to a form that the checker does not read (DEFOP-31).
    let is_looked_at = |&node: &usize| {
        is_looked_at_by_the_model(tree, out, node) || out.handed_on.binary_search(&node).is_ok()
    };
    let mut draws = misread(tree, out, is_a_drawing);
    draws.retain(is_looked_at);
    let is_random = |id: usize| tree.head(id).is_some_and(|head| RATED.contains(&head));
    let mut drawn = draws.iter().flat_map(|&id| id..out.ends[id]);
    if drawn.any(is_random) {
        return None;
    }
    let mut misread = misread(tree, out, |head| {
        goes_over_something(head)
            || RATED.contains(&head)
            || matches!(head, "port" | "stored" | "fn")
    });
    misread.retain(is_looked_at);
    // One of `|>` that is still there is no chain: what stands in it hands nothing on.
    let mut nodes = 0..out.roles.len();
    let chains = Chains {
        is_any_form: nodes.clone().any(|node| tree.head(node) == Some("|>")),
        names_nothing: nodes.any(|node| is_handed_its_name(tree, out, node)),
    };
    if !misread.is_empty() || chains.is_any_form || chains.names_nothing {
        let other = every_tick_beside(small, &misread, chains);
        if other.lines != found.lines {
            return None;
        }
        if found.open.is_empty() && !other.open.is_empty() {
            found.open.push(part::FAULT);
        }
    }
    Some(found)
}

pub(super) fn is_a_drawing(head: &str) -> bool {
    matches!(head, "draw" | "draw-strokes")
}

/// Whether a form with this head goes over a collection, the texels of a raster or a text, `for-each` among them.
fn goes_over_something(head: &str) -> bool {
    head == "for-each" || is_a_word_for_a_loop(head)
}

/// The brackets that are no calls but begin with such a word, for instance one for a loop, for what is another value
/// in every tick or for what an island gives or saves: they compute nothing by themselves (MATCH-02, FADE-22,
/// FIND-10), and the model takes them for calls.
pub(super) fn misread(tree: &Tree<'_>, out: &Scoped, is_word: impl Fn(&str) -> bool) -> Vec<usize> {
    let is_bound = |call: usize| {
        let head = tree.children(call).first();
        out.uses.iter().any(|used| Some(&used.node) == head)
    };
    let is_one = |&node: &usize| {
        let is_no_call = match out.roles[node] {
            Role::Other | Role::Definition | Role::Branch { .. } | Role::Pattern { .. } => true,
            // The pattern of a case that nobody knows.
            Role::Hole { of, .. } => matches!(of, Hole::Anything | Hole::Method) && !is_bound(node),
            Role::Defop(_) => tree.head(node) != Some("defop"),
            _ => false,
        };
        is_no_call && tree.head(node).is_some_and(&is_word)
    };
    (0..out.roles.len()).filter(is_one).collect()
}

/// Whether the checker looks at the place where this bracket stands (FIND-02, FIND-10).
pub(super) fn is_looked_at(tree: &Tree<'_>, out: &Scoped, node: usize) -> bool {
    let mut top = node;
    while let Some(up) = tree.parent(top) {
        top = up;
        if let Role::Apart(parts) = &out.roles[up]
            && !parts
                .iter()
                .any(|&part| (part..out.ends[part]).contains(&node))
        {
            return false;
        }
    }
    !matches!(out.roles[top], Role::Other)
}

/// Whether the model looks at the place where this bracket stands: also into a `use` or a `module` below the top level,
/// though that is like a hole (FIND-12).
pub(super) fn is_looked_at_by_the_model(tree: &Tree<'_>, out: &Scoped, node: usize) -> bool {
    let around = std::iter::successors(tree.parent(node), |&node| tree.parent(node));
    let outermost = around.filter(|&of| out.is_a_nested_module(tree, of)).last();
    is_looked_at(tree, out, outermost.unwrap_or(node))
}

/// Whether this is a call that reads a port or a `Stored` or saves in one, whose name a chain hands to it.
fn is_handed_its_name(tree: &Tree<'_>, out: &Scoped, node: usize) -> bool {
    matches!(
        out.roles[node],
        Role::Read(_) | Role::Content { .. } | Role::Save { .. }
    ) && tree.nodes()[node].chain().is_some()
}

/// The same where these brackets count as calls, and chains are what the model takes for them.
fn every_tick_beside(small: &Small<'_, '_>, misread: &[usize], chains: Chains) -> EveryTick {
    let (tree, out) = (small.tree, small.out);
    let mut found = EveryTick::default();
    let ticks = |node: usize| ticks(small, misread, node);
    let mut nodes = 0..out.roles.len();
    if !nodes.clone().any(ticks) {
        return found;
    }
    let program = Program::new(small, misread, chains);
    let costly = nodes.clone().filter(|&node| program.is_costly(node));
    let costly: Vec<usize> = costly.collect();
    if costly.is_empty() || !nodes.any(|node| ticks(node) && !program.starts[node]) {
        return found;
    }
    let (joined, alone) = (program.rates(true), program.rates(false));
    let runs = program.runs();
    // Where nobody reads the `let` around it, no name stands for the function, so nothing calls it.
    let is_bound = |function: usize| {
        let around = tree.parent(function).and_then(|names| {
            let form = tree.parent(names)?;
            (tree.children(form).get(1) == Some(&names)).then_some(form)
        });
        around.is_some_and(|form| tree.head(form) == Some("let"))
    };
    let runs_of = |node: usize| match program.around[node] {
        Around::Runs(runs) => runs,
        Around::Function(of) => match runs.get(&of) {
            None if misread.binary_search(&of).is_ok() && !is_bound(of) => VALUE,
            // One that only calls itself.
            None | Some(0) => OUT,
            Some(&runs) => runs,
        },
    };
    for node in costly {
        let runs = runs_of(node);
        if joined[node] == 0 || runs == IN {
            continue;
        }
        match small.is_one_not_small(node) {
            Ok(true) => {}
            Ok(false) => continue,
            Err(reason) => {
                found.open.push(reason);
                continue;
            }
        }
        let is_exact = runs == OUT && joined[node] & (INSTANCE | OVER) == 0;
        let is_sure =
            alone[node] & TICK != 0 && runs & OUT != 0 || joined[node] & TICK != 0 && is_exact;
        match is_sure {
            true => found.lines.push(tree.nodes()[node].line),
            false => found.open.push(RATES),
        }
    }
    found
}
