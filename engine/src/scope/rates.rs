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

use std::collections::hash_map::Entry;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::ops::Range;

use super::names::circles;
use super::purity::spread;
use super::small::Small;
use super::{Defop, Hole, Role};
use crate::check::Side;
use crate::part;
use crate::read::Tree;
use crate::time::Moment;

/// The box of the model where only an instance knows whether something runs in every tick.
const RATES: &str = "rates";

/// Beside a hole: how many ways of calls to a function, by the functions with a hole or on a circle that they go through, are
/// looked at, one for each function of the program aside.
const MOST_WAYS: usize = 1 << 12;

/// The same where each step looks ahead: how many functions are looked at.
const MOST_AHEAD: usize = 1 << 19;

/// The heads of what is another value in every tick, beside the name `now` (INCR-13, RAND-07).
const RATED: [&str; 4] = ["random", "random2", "random3", "new-id"];

/// The forms of the core language from whose third part on a context stands (ENTER-01). The other forms with one may
/// be the name of something else ([`in_a_context`]).
const CONTEXTS: [&str; 4] = ["if", "for-each", "every-when", "reset-when"];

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

/// What is read of the program for the rates.
struct Program<'x, 'a> {
    small: &'x Small<'x, 'a>,
    /// The side whose rates are asked for: what comes to a parameter on the one does not count on the other (INCR-43).
    side: Side,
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
    fn new(small: &'x Small<'x, 'a>, side: Side) -> Program<'x, 'a> {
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
            for (k, child) in tree.inside(node).enumerate() {
                starts[child] |= starts[node];
                functions[child] = functions[node];
                around[child] = match head {
                    _ if starts[child] => Around::Runs(IN),
                    _ if matches!(out.roles[node], Role::EveryWhen { .. }) && k >= 2 => {
                        Around::Runs(IN)
                    }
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
            side,
            starts,
            functions,
            bindings: bindings.collect(),
            around,
            asks: Vec::new(),
        };
        program.asks = program.asks();
        program
    }

    /// Where this function is named on this side.
    fn named(&self, function: usize) -> &'x [usize] {
        self.small.named_on(function, self.side)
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
    /// goes over a collection (INCR-17), a call of a `defop` or a method and what mixes with an instance (INCR-18).
    fn is_costly(&self, node: usize) -> bool {
        let (tree, out) = (self.small.tree, self.small.out);
        let is_written_out = |node: usize| {
            matches!(out.roles[node], Role::List(_) | Role::Map(_)) && tree.call_of(node).is_none()
        };
        match &out.roles[node] {
            _ if is_written_out(node) => !tree.parent(node).is_some_and(is_written_out),
            Role::Call { defop, .. } if out.defops[*defop].method.is_none() => true,
            _ => self.small.is_a_loop(node) || self.small.leads_to_a_method(node),
        }
    }

    /// The call that runs the function named at this place, and whether the name stands at its head: else a form
    /// over a collection gets it. None where it goes on as a value.
    fn calling(&self, place: usize) -> Option<(usize, bool)> {
        let holder = self.small.tree.parent(place)?;
        let items = self.small.tree.call_of(holder)?;
        if items[0] == place {
            return Some((holder, true));
        }
        let runs_it = self.small.runs_a_function(holder) || self.small.runs_it_once(holder);
        runs_it.then_some((holder, false))
    }

    /// Where each function computes: where it is called.
    fn runs(&self) -> HashMap<usize, Runs> {
        let mut runs: HashMap<usize, Runs> = HashMap::new();
        let mut callers: HashMap<usize, Vec<usize>> = HashMap::new();
        let mut todo = Vec::new();
        let functions = self.small.out.roles.iter().enumerate();
        let functions =
            functions.filter(|(_, role)| matches!(role, Role::Fn { .. } | Role::Defop(_)));
        for (function, _) in functions {
            let places = self.named(function);
            // One that nothing calls computes as it is written.
            let mut here = if places.is_empty() { OUT } else { 0 };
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

    /// The functions on a circle of calls.
    fn in_circles(&self) -> HashSet<usize> {
        let functions = self.small.out.roles.iter().enumerate();
        let functions = functions
            .filter(|(_, role)| matches!(role, Role::Fn { .. } | Role::Defop(_)))
            .map(|(function, _)| function);
        let functions: Vec<usize> = functions.collect();
        let at = |function: usize| functions.binary_search(&function).ok();
        let callers = |&function: &usize| self.callers(function).filter_map(at).collect();
        let callers: Vec<Vec<usize>> = functions.iter().map(callers).collect();
        let found = functions.iter().zip(circles(&callers));
        let found = found.filter(|(_, circle)| circle.is_some());
        found.map(|(&function, _)| function).collect()
    }

    /// The functions that call this one or hand it to a form over a collection.
    fn callers(&self, function: usize) -> impl Iterator<Item = usize> {
        let places = self.named(function).iter();
        places.filter_map(|&place| match self.around[self.calling(place)?.0] {
            Around::Function(caller) => Some(caller),
            Around::Runs(_) => None,
        })
    }

    /// The same for one function where holes stand that may call another one (FIND-17): one that nothing calls computes as
    /// it is written only where no hole outside of it and of those it was reached through may call it. None where
    /// more ways lead there than `most`. No way goes through a function twice.
    fn runs_beside_holes(
        &self,
        function: usize,
        in_circles: &HashSet<usize>,
        most: usize,
    ) -> Option<Runs> {
        let (mut todo, mut met) = (vec![function], HashSet::from([function]));
        let mut here = 0;
        // Those that nothing calls, each with the holes that may.
        let mut firsts: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
        while let Some(of) = todo.pop() {
            let places = self.named(of);
            if places.is_empty() {
                firsts.insert(of, self.small.calling_holes(of, &[]));
            }
            for &place in places {
                match self.calling(place).map(|(call, _)| self.around[call]) {
                    Some(Around::Runs(runs)) => here |= runs,
                    Some(Around::Function(_)) => {}
                    None => here |= VALUE,
                }
            }
            todo.extend(self.callers(of).filter(|&caller| met.insert(caller)));
        }
        // For each hole the functions on the way that hold it.
        let mut holders: HashMap<usize, Vec<usize>> = HashMap::new();
        for &hole in firsts.values().flatten() {
            holders.entry(hole).or_insert_with(|| {
                let around = self.small.out.functions_around(self.small.tree, hole);
                around.filter(|of| met.contains(of)).collect()
            });
        }
        firsts.retain(|_, holes| holes.iter().all(|hole| !holders[hole].is_empty()));
        if firsts.values().any(Vec::is_empty) {
            return Some(here | OUT);
        }
        let holding = firsts.values().flatten().flat_map(|hole| &holders[hole]);
        let holding: HashSet<usize> = holding.copied().collect();
        // Where not even a way that goes through a function twice meets all holes, none does.
        let has_circles = met.iter().any(|of| in_circles.contains(of));
        let ways = Ways { firsts, holders };
        let is_met = !ways.firsts.is_empty()
            && self.meets_the_holes(function, &ways, &holding, most)?
            && (!has_circles || {
                let once = holding.union(in_circles).copied().collect();
                self.meets_the_holes(function, &ways, &once, most)?
            });
        Some(if is_met { here | OUT } else { here })
    }

    /// Whether a way of calls leads from this function to one of the first ones through functions that hold all its holes.
    /// It goes through none of the functions `once` twice. None where it is not found in `most` steps, nor with a look ahead
    /// at each, which takes longer.
    fn meets_the_holes(
        &self,
        function: usize,
        ways: &Ways,
        once: &HashSet<usize>,
        most: usize,
    ) -> Option<bool> {
        let quick = self.finds_a_way(function, ways, once, most, false);
        quick.or_else(|| self.finds_a_way(function, ways, once, MOST_AHEAD, true))
    }

    fn finds_a_way(
        &self,
        function: usize,
        ways: &Ways,
        once: &HashSet<usize>,
        most: usize,
        looks_ahead: bool,
    ) -> Option<bool> {
        let mut todo: Vec<(usize, Vec<usize>)> = vec![(function, Vec::new())];
        let mut seen: HashSet<(usize, Vec<usize>)> = todo.iter().cloned().collect();
        let mut left = most;
        while let Some((of, mut through)) = todo.pop() {
            left = left.checked_sub(1)?;
            let holes = ways.firsts.get(&of);
            if holes.is_some_and(|holes| holes.iter().all(|hole| ways.is_met(hole, &through))) {
                return Some(true);
            }
            if once.contains(&of) {
                through.push(of);
                through.sort_unstable();
                if looks_ahead && !self.can_go_on(of, &through, ways, &mut left)? {
                    continue;
                }
            }
            for caller in self.callers(of) {
                let next = (caller, through.clone());
                if !through.contains(&caller) && seen.insert(next.clone()) {
                    todo.push(next);
                }
            }
        }
        Some(false)
    }

    /// Whether a first one can still be reached from here by none of the functions gone `through`, and by one that holds it
    /// each hole that is not met yet: else no way leads on. None where more than what is `left` is looked at.
    fn can_go_on(
        &self,
        of: usize,
        through: &[usize],
        ways: &Ways,
        left: &mut usize,
    ) -> Option<bool> {
        let ahead = self.ahead(of, through, left)?;
        let mut behind: HashMap<usize, HashSet<usize>> = HashMap::new();
        'firsts: for (first, holes) in &ways.firsts {
            if !ahead.contains(first) {
                continue;
            }
            for hole in holes.iter().filter(|hole| !ways.is_met(hole, through)) {
                let mut leads_on = false;
                for &holder in ways.holders[hole].iter().filter(|of| ahead.contains(of)) {
                    let behind = match behind.entry(holder) {
                        Entry::Occupied(known) => known.into_mut(),
                        Entry::Vacant(new) => new.insert(self.ahead(holder, through, left)?),
                    };
                    leads_on |= behind.contains(first);
                }
                if !leads_on {
                    continue 'firsts;
                }
            }
            return Some(true);
        }
        Some(false)
    }

    /// The functions that lead to this one by calls, but for those gone `through`.
    fn ahead(&self, of: usize, through: &[usize], left: &mut usize) -> Option<HashSet<usize>> {
        let (mut ahead, mut next) = (HashSet::new(), vec![of]);
        while let Some(of) = next.pop() {
            *left = left.checked_sub(1)?;
            let callers = self.callers(of);
            next.extend(callers.filter(|of| !through.contains(of) && ahead.insert(*of)));
        }
        Some(ahead)
    }

    /// Whether a hole may call one of the `fn`s or the `defop`s around this node.
    fn may_be_called_by_a_hole(&self, node: usize) -> bool {
        let mut functions = self.small.out.functions_around(self.small.tree, node);
        functions.any(|of| !self.small.calling_holes(of, &[]).is_empty())
    }

    /// The rates of the nodes. `joined`, a parameter has those that its arguments have at any call; else it has
    /// none, nor has what only a call decides. `is_misread`, the bit of a context hangs on what the model takes for that
    /// ([`Program::deciding_in_the_model`]).
    fn rates(&self, joined: bool, is_misread: bool) -> Vec<Rate> {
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

        // For each node what decides whether its contexts run, whether the innermost of them begins, which is the bit
        // that an `(entered?)` reads there, and what begins its state anew. For that bit the conditions of a `cond`
        // before the one in which the node stands decide nothing: its context is the one around the `cond` (COND-03).
        let nothing = rates.cell();
        let (mut deciding, mut renewing) = (vec![nothing; count], vec![nothing; count]);
        let mut entering = vec![nothing; count];
        for node in 0..count {
            let head = tree.head(node);
            let is_a_defop = matches!(out.roles[node], Role::Defop(_)) && head == Some("defop");
            if is_a_defop && joined {
                (deciding[node], renewing[node]) = (rates.cell(), rates.cell());
                entering[node] = rates.cell();
            }
            let children = tree.children(node);
            let is_inside = |k: usize| in_a_context(self.small, node, k);
            let inside = (0..children.len()).any(is_inside).then(|| {
                let inside = rates.cell();
                rates.give(deciding[node], inside);
                rates.give(children.get(1).copied().unwrap_or(node), inside);
                inside
            });
            for (k, child) in tree.inside(node).enumerate() {
                (deciding[child], renewing[child]) = (deciding[node], renewing[node]);
                entering[child] = entering[node];
                if let Some(inside) = inside.filter(|_| is_inside(k)) {
                    deciding[child] = inside;
                    if !tree.goes_on(child) {
                        entering[child] = inside;
                    }
                }
            }
            let begins_anew = match &out.roles[node] {
                Role::Fade {
                    resets: true,
                    branches,
                    ..
                } => inside.map(|inside| (inside, branches.clone())),
                // Another state begins what stands in the groups anew, and what stands there decides on it.
                Role::States { start, groups, .. } => {
                    Some((node, [&[*start], &groups[..]].concat()))
                }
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
                for &place in self.named(defop.node) {
                    rates.give(deciding[place], deciding[defop.node]);
                    rates.give(entering[place], entering[defop.node]);
                    rates.give(renewing[place], renewing[defop.node]);
                }
            }
        }
        if is_misread {
            for (node, role) in out.roles.iter().enumerate() {
                let reads_a_bit = match *role {
                    Role::Entered { .. } => true,
                    Role::Call { defop, .. } | Role::Bare { defop, .. } => self.asks[defop],
                    _ => false,
                };
                if reads_a_bit {
                    entering[node] = rates.cell();
                    for decides in self.deciding_in_the_model(node) {
                        rates.give(decides, entering[node]);
                    }
                }
            }
        }

        // What is sent to each port of an island and saved in each `Stored`.
        let mut ports: HashMap<(&str, &str), Cell> = HashMap::new();
        let mut stored: HashMap<&str, Cell> = HashMap::new();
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
                Role::Save { value, .. } => {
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
            let word = |k: usize| items.get(k).and_then(|&item| tree.leaf(item));
            let mut read = |from: Cell, bound_by: Option<usize>, is_a_site: bool| {
                rates.give(from, node);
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
            if ticks(self.small, node) {
                read(tick, None, false);
            }
            match role {
                Role::Call { defop: index, .. } | Role::Bare { defop: index, .. } => {
                    let index = *index;
                    let defop = &out.defops[index];
                    // A method reads nothing but its parameters (PURE-22).
                    if defop.method.is_none() {
                        read(defop.node, None, false);
                    }
                    if self.asks[index] {
                        read(entering[node], None, true);
                    }
                    if defop.stateful {
                        read(renewing[node], None, true);
                    }
                }
                Role::Entered { .. } => read(entering[node], None, true),
                Role::Prev { .. } | Role::EveryWhen { .. } => read(renewing[node], None, true),
                Role::Read(_) if word(0) == Some("port") => {
                    let from = word(1).zip(word(2));
                    if let Some(&cell) = from.and_then(|from| ports.get(&from)) {
                        read(cell, None, false);
                    }
                }
                Role::Content { .. } => {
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
                // The state that holds and an event of the `states` say it.
                Role::Group { .. } | Role::Line(_) => rates.give(of.reads, to),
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
                    self.arguments(form, index, instance, to, &mut rates);
                }
                _ => rates.give(instance, to),
            }
        }
        rates.settle()
    }

    /// What decides on the bit that is read in this place as the model finds it. It walks over the forms around the
    /// place and then over those around each place that names its `defop`, one after another. Once it has come to a
    /// context, the conditions before that of a `cond` decide as well, also around a place that it comes to later: by
    /// the rules they never do for a condition that lies in no other context (INCR-38, COND-03).
    fn deciding_in_the_model(&self, place: usize) -> Vec<usize> {
        let (tree, out) = (self.small.tree, self.small.out);
        let (mut todo, mut been, mut found) = (vec![place], HashSet::new(), Vec::new());
        while let Some(mut at) = todo.pop() {
            while let Some(form) = tree.around(at) {
                let items = tree.children(form);
                let place = items.iter().position(|&item| item == at);
                let is_inside = place.is_some_and(|k| in_a_context(self.small, form, k));
                if is_inside && (!found.is_empty() || !tree.goes_on(at)) {
                    found.push(items[1]);
                }
                at = form;
            }
            let is_a_defop =
                matches!(out.roles[at], Role::Defop(_)) && tree.head(at) == Some("defop");
            // A second walk through it finds nothing else, but where only the first one had come to no context yet.
            if is_a_defop && been.insert((at, found.is_empty())) {
                todo.extend(self.named(at).iter().rev());
            }
        }
        found
    }

    /// What a call gives the parameter of a `defop` with this number: its argument, also behind a keyword, or its default
    /// (DEFOP-24, DEFOP-33); as far as that is written in a call that does not fit, too.
    fn argument_of(&self, call: usize, defop: &Defop, index: usize) -> Option<usize> {
        let tree = self.small.tree;
        let written = &tree.children(call)[1..];
        let positional = defop.positional();
        if index < positional {
            return written.get(index).copied();
        }
        let rest = written.get(positional..).unwrap_or_default();
        let is_it = |word: usize| defop.number_of(tree.keyword(word)?);
        let (pairs, _) = rest.as_chunks::<2>();
        let named = pairs.iter().rfind(|pair| is_it(pair[0]) == Some(index));
        named.map(|pair| pair[1]).or(defop.defaults[index])
    }

    /// Gives a parameter of a function, the one with this number, the rates of what the calls of it pass there.
    /// Where the form over a collection does not say which argument that is, the parameter gets those of all, more than it
    /// must, and so does that of a clip from the form that reads its track.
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
        let defop = match out.roles[function] {
            Role::Defop(defop) => Some(&out.defops[defop]),
            _ => None,
        };
        for &place in self.named(function) {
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
                    | "removed" | "group-by" | "sort-by",
                ) => &[&[0]],
                // Nothing gives the number of the step a rate.
                Some("iterate" | "iterate-all") => &[&[0, 2], &[]],
                Some("iterate-until") => &[&[0, 1], &[]],
                _ => &[],
            };
            if let Some(given) = given.get(index) {
                for &arg in given.iter().filter_map(|&k| arguments.get(k)) {
                    rates.give(arg, to);
                }
            } else if !is_at_the_head {
                let all = tree.inside(call).skip(1);
                rates.ways.extend(all.map(|arg| (arg, to, true)));
            } else {
                let given = match defop {
                    Some(defop) => self.argument_of(call, defop, index),
                    None => arguments.get(index).copied(),
                };
                if let Some(arg) = given {
                    rates.give(arg, to);
                }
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

/// Whether this word gives another value in every tick by itself (INCR-13).
fn is_rated(word: Option<&str>) -> bool {
    word.is_some_and(|word| RATED.contains(&word))
}

/// Whether this part of a form, the one with this number, stands in a context that the form makes (ENTER-01).
fn in_a_context(small: &Small<'_, '_>, form: usize, k: usize) -> bool {
    let is_of_the_core = small
        .tree
        .head(form)
        .is_some_and(|head| CONTEXTS.contains(&head));
    match &small.out.roles[form] {
        _ if k < 2 => false,
        _ if is_of_the_core => true,
        Role::EveryWhen { .. } | Role::Match { .. } => true,
        Role::If { then, .. } => small.tree.children(form)[k] == *then,
        Role::Fade { branches, .. } => branches.contains(&small.tree.children(form)[k]),
        _ => false,
    }
}

/// Whether the value here is another in every tick (INCR-13).
fn ticks(small: &Small<'_, '_>, node: usize) -> bool {
    let tree = small.tree;
    match &small.out.roles[node] {
        Role::Moment(Moment::Now) => true,
        Role::Make(_) | Role::Miscalled { .. } => is_rated(tree.head(node)),
        Role::Hole {
            of: Hole::Anything | Hole::Method,
            ..
        } if tree.leaf(node).is_some() => is_rated(tree.leaf(node)),
        // Its uses want different numbers of arguments, or it would be a call by now (LIB-63).
        Role::BareOperator => is_rated(tree.leaf(node)),
        _ => false,
    }
}

/// Whether anything in the program has another value in every tick.
pub(super) fn something_ticks(small: &Small<'_, '_>) -> bool {
    (0..small.out.roles.len()).any(|node| ticks(small, node))
}

/// What is not small and runs in every tick.
#[derive(Default)]
pub(crate) struct EveryTick {
    /// The lines of the hints on it (INCR-28).
    pub(crate) lines: Vec<u32>,
    /// Why the model is not determined, each with the expression.
    pub(crate) open: Vec<(usize, &'static str)>,
    /// The first of which the model says something else than its rules.
    pub(crate) misread: Option<usize>,
    /// Too many ways lead to a function to say it of all.
    pub(crate) is_large: bool,
    /// What has a hint in the `fn` of a clip: by its line and its text the place where it is written.
    of_clips: HashMap<(u32, String), usize>,
}

impl EveryTick {
    /// Whether this place in the `fn` of a clip has its hint already: it stands beside each form that reads the track, and what
    /// it costs is said at its line once (LINE-41). The model says it once, too, of two such places in a line that have the
    /// same text.
    fn is_told_of_a_clip(&mut self, tree: &Tree<'_>, node: usize) -> bool {
        if !tree.is_beside(node) {
            return false;
        }
        let of = &tree.nodes()[node];
        match self.of_clips.entry((of.line, tree.text(node))) {
            Entry::Vacant(entry) => {
                entry.insert(of.range().start);
                false
            }
            Entry::Occupied(told) => {
                if *told.get() != of.range().start {
                    self.misread.get_or_insert(node);
                }
                true
            }
        }
    }
}

/// The functions that nothing calls, each with the holes outside of it that may call it, and for each of these the
/// functions that hold it.
struct Ways {
    firsts: BTreeMap<usize, Vec<usize>>,
    holders: HashMap<usize, Vec<usize>>,
}

impl Ways {
    fn is_met(&self, hole: &usize, through: &[usize]) -> bool {
        self.holders[hole].iter().any(|of| through.contains(of))
    }
}

/// What is not small and runs in every tick by the rates, outside of the body of an `every-when` (INCR-30), each on the sides
/// where it computes (INCR-43).
pub(crate) fn every_tick(small: &Small<'_, '_>) -> EveryTick {
    let out = small.out;
    let mut found = EveryTick::default();
    let mut nodes = 0..out.roles.len();
    if !something_ticks(small) {
        return found;
    }
    let program = Program::new(small, Side::Cpu);
    let is_of_a_clip = out.is_of_a_clip();
    let costly = nodes.clone();
    let costly = costly.filter(|&node| program.is_costly(node) && !is_of_a_clip(node));
    let mut costly: Vec<usize> = costly.collect();
    if costly.is_empty() || !nodes.any(|node| ticks(small, node) && !program.starts[node]) {
        return found;
    }
    for side in [Side::Cpu, Side::Gpu] {
        let here = |&&node: &&usize| small.sides.of(node).contains(&side);
        let here: Vec<usize> = costly.iter().filter(here).copied().collect();
        if here.is_empty() {
            continue;
        }
        let program = Program::new(small, side);
        let told = every_tick_on(&program, &here, &mut found);
        if found.is_large {
            return found;
        }
        // Once is enough.
        costly.retain(|node| !told.contains(node));
    }
    found
}

/// The same of these nodes on one side: those that have a hint now.
fn every_tick_on(
    program: &Program<'_, '_>,
    costly: &[usize],
    found: &mut EveryTick,
) -> HashSet<usize> {
    let small = program.small;
    let (tree, out) = (small.tree, small.out);
    let mut told = HashSet::new();
    let (joined, alone) = (program.rates(true, false), program.rates(false, false));
    let has_a_cond = (0..out.roles.len()).any(|node| tree.goes_on(node));
    let misread = has_a_cond.then(|| program.rates(true, true));
    let runs = program.runs();
    let is_a_function = |role: &&Role| matches!(role, Role::Fn { .. } | Role::Defop(_));
    let most = MOST_WAYS + out.roles.iter().filter(is_a_function).count();
    let in_circles = match out.blanks.is_empty() {
        true => HashSet::new(),
        false => program.in_circles(),
    };
    let mut beside_holes: HashMap<usize, Option<Runs>> = HashMap::new();
    let mut runs_of = |node: usize| {
        let runs = match program.around[node] {
            Around::Runs(runs) => return Some(runs),
            Around::Function(of) if !out.blanks.is_empty() => {
                let runs = beside_holes.entry(of);
                (*runs.or_insert_with(|| program.runs_beside_holes(of, &in_circles, most)))?
            }
            Around::Function(of) => runs.get(&of).copied().unwrap_or_default(),
        };
        Some(match runs {
            0 if program.may_be_called_by_a_hole(node) => IN,
            // One that only calls itself.
            0 => OUT,
            runs => runs,
        })
    };
    // The model takes a branch, a method, a port or a parameter of this name for a function (MATCH-09, INCR-28).
    let is_taken_for_a_function = |node: usize| {
        tree.head(node) == Some("fn")
            && matches!(
                out.roles[node],
                Role::Other
                    | Role::Definition
                    | Role::Defop(_)
                    | Role::Branch { .. }
                    | Role::Pattern { .. }
            )
    };
    let taken = (0..out.roles.len()).filter(|&of| is_taken_for_a_function(of));
    let taken: Vec<usize> = taken.collect();
    for &node in costly {
        if taken.iter().any(|&of| (of..out.ends[of]).contains(&node)) {
            found.open.push((node, part::FAULT));
            continue;
        }
        let Some(runs) = runs_of(node) else {
            found.is_large = true;
            return told;
        };
        let is_over = |joined: &[Rate]| {
            let is_exact = runs == OUT && joined[node] & (INSTANCE | OVER) == 0;
            alone[node] & TICK != 0 && runs & OUT != 0 || joined[node] & TICK != 0 && is_exact
        };
        let is_sure = is_over(&joined);
        let is_told = |joined: &[Rate]| joined[node] != 0 && runs != IN;
        let differs = misread.as_ref().is_some_and(|misread| {
            is_told(misread) != is_told(&joined) || is_over(misread) != is_sure
        });
        if !is_told(&joined) && !differs {
            continue;
        }
        match small.is_one_not_small(node, program.side) {
            Ok(true) => {}
            Ok(false) => continue,
            Err(reason) => {
                found.open.push((node, reason));
                continue;
            }
        }
        match is_sure {
            _ if differs => _ = found.misread.get_or_insert(node),
            true => {
                told.insert(node);
                if !found.is_told_of_a_clip(tree, node) {
                    found.lines.push(tree.nodes()[node].line);
                }
            }
            false => found.open.push((node, RATES)),
        }
    }
    told
}
