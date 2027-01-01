//! What `show` keeps for the desk while a program runs, and what a `Go`, a key and `Panic` do. A cue is a hand
//! at the faders (CUE-23): it lets them stand somewhere else, and `show` sends what comes of that as always.
//!
//! A swap takes all of it over by the names of the lists, the cues and the Controls (CUE-51); so nothing in a
//! [`Stand`] rests on the version of the program that has set it.

use std::collections::{BTreeMap, HashMap};

use super::{Action, Board, Cue, CueList, Does, What};
use crate::Value;
use crate::carried::same;
use crate::compute::{self, ToMix};
use crate::finite;
use crate::island::Clock;
use crate::library::BuiltIn;
use crate::part::FAULT;
use crate::play::OnCue;
use crate::port::to_input;
use crate::read::Tree;
use crate::reading::mixed;
use crate::scope::{Common, Declared, Scoped};
use crate::session::Version;
use crate::source::Fader;
use crate::time::in_seconds;

/// How long what a swap changes takes where the list does not say it, in seconds (CUE-53).
const UPDATE: f32 = 0.5;

/// What the desk works with in a tick of `show`.
pub(crate) struct Around<'t, 'v> {
    pub(crate) version: &'t Version<'v>,
    pub(crate) faders: &'t mut [Fader],
    pub(crate) k: u64,
}

/// What `show` keeps for the desk.
#[derive(Clone, Default)]
pub(crate) struct Desk {
    /// What each list has set that has had a `Go`, in the order of the last `Go` of each.
    stands: Vec<Stand>,
    /// The faders on their way, by the number of their Control.
    blends: BTreeMap<usize, Blend>,
    /// Of each Control with an enum that a cue has moved, the cases that have a weight.
    weights: BTreeMap<usize, Weights>,
    /// What still waits behind a `:then`, in the order of the `Go` before it.
    waiting: Vec<Waits>,
    /// Whether `Panic` is on (CUE-46).
    is_dark: bool,
    /// The program is another one since the last tick (CUE-52).
    is_after_a_swap: bool,
    /// The values of the program that the host has computed, by their nodes, none where one fails: they are always the
    /// same (CUE-12).
    known: HashMap<usize, Option<Value>>,
    /// The expressions that have dropped out since [`Desk::dropped`] was asked last (CUE-65).
    dropped: Vec<usize>,
}

/// What a cue brings a Control to. Where that fails, or is a number that is not finite, its expression, with which nothing
/// happens to the fader (CUE-62); none where the program is another one since.
type Goal = Result<Value, Option<usize>>;

/// What a list has set at its active cue (CUE-20).
#[derive(Clone)]
struct Stand {
    list: String,
    cue: String,
    /// The cues that came after it in the program that set it (CUE-55).
    after: Vec<String>,
    /// For each Control the cue from which its value comes, and the value.
    values: BTreeMap<String, (String, Goal)>,
    /// The tick of `show` of its last `Go`, and how many seconds what that has moved is on its way; none where nothing is.
    since: u64,
    lasts: f32,
}

/// The cases of an enum with their weights: of each case the value that it has.
type Weights = Vec<(Value, f32)>;

/// A fader on its way.
#[derive(Clone)]
struct Blend {
    from: Start,
    goal: Value,
    /// The tick of `show` in which it has begun, and how many seconds it lasts.
    since: u64,
    lasts: f32,
}

/// Where a way begins.
#[derive(Clone)]
enum Start {
    /// At a value that can be mixed (CUE-24).
    Value(Value),
    /// At these weights of the cases of an enum (CUE-28).
    Cases(Weights),
}

/// The actions behind a `:then`, and when their time is over (CUE-35).
#[derive(Clone)]
struct Waits {
    list: String,
    actions: Vec<Action>,
    since: u64,
    lasts: f32,
}

/// How the fader of a Control goes from one value to another.
enum Way<'t> {
    /// Its case jumps, and the weights of the cases go (CUE-27).
    Cases,
    /// It takes each value between them, as `lerp` gives it (CUE-24).
    Mixed(&'t Declared),
    /// It is there at once (CUE-26).
    Jump,
}

/// Where `show` sends something.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum To {
    /// An output of its own: this one of [`Outside::outputs`](crate::port::Outside).
    Output(usize),
    /// A device that takes messages: this one of [`Outside::sinks`](crate::port::Outside).
    Device(usize),
}

/// What `show` sends by an action.
pub(crate) type Sent = (To, Value);

impl Around<'_, '_> {
    fn board(&self) -> &Board {
        &self.version.scoped.outside.sources.board
    }

    fn control(&self, name: &str) -> Option<usize> {
        let mut controls = self.version.scoped.outside.sources.controls.iter();
        controls.position(|control| control.name == name)
    }

    /// The time since this tick of `show`, in seconds.
    fn seconds_since(&self, k: u64) -> f32 {
        in_seconds(Clock::SHOW.time(self.k - k))
    }

    fn way_of(&self, control: usize) -> Way<'_> {
        let Version {
            scoped, checked, ..
        } = self.version;
        let output = scoped.outside.sources.controls[control].output;
        // Without a `:default` a Control that nobody reads has no type.
        match checked.elements[output].as_ref() {
            Some(of) if cases_of(scoped, of).is_some() => Way::Cases,
            Some(of) if scoped.has(Common::Lerp, of) => Way::Mixed(of),
            _ => Way::Jump,
        }
    }
}

/// The names of the cases of an enum in their order; none for another type.
fn cases_of<'t>(scoped: &'t Scoped, of: &Declared) -> Option<Vec<&'t str>> {
    match of {
        // LIB-44.
        Declared::Option(_) => Some(vec!["Some", "None"]),
        Declared::Edit(_) => {
            let edit = &scoped.types[scoped.built_in(BuiltIn::Edit)];
            Some(edit.names.parts.iter().map(String::as_str).collect())
        }
        Declared::Named(of) if scoped.types[*of].is_an_enum() => {
            let parts = scoped.types[*of].names.parts.iter();
            Some(parts.map(String::as_str).collect())
        }
        _ => None,
    }
}

fn case(value: &Value) -> Option<&str> {
    match value {
        Value::Case { name, .. } => Some(name),
        _ => None,
    }
}

impl Desk {
    /// The values of these expressions, which the host computes outside of any tick (CUE-12); none where one fails.
    fn values(
        &mut self,
        version: &Version<'_>,
        nodes: &[usize],
    ) -> Result<Vec<Option<Value>>, &'static str> {
        let known = &self.known;
        let new = nodes.iter().filter(|node| !known.contains_key(node));
        let new: Vec<usize> = new.copied().collect();
        if !new.is_empty() {
            let Version {
                tree,
                scoped,
                checked,
                ..
            } = version;
            let values = compute::each_alone(tree, scoped, &checked.typed, &new)?;
            for (node, value) in new.into_iter().zip(values) {
                self.known.insert(node, value?.ok());
            }
        }
        Ok(nodes.iter().map(|node| self.known[node].clone()).collect())
    }

    /// The seconds behind a `:fade` or an `:update-fade`; none where they fail or are not finite, as though nothing stood
    /// there (CUE-63).
    fn seconds(
        &mut self,
        version: &Version<'_>,
        node: Option<usize>,
    ) -> Result<Option<f32>, &'static str> {
        let Some(node) = node else {
            return Ok(None);
        };
        match self.values(version, &[node])?.remove(0) {
            Some(Value::Float(seconds)) if seconds.is_finite() => Ok(Some(seconds)),
            Some(Value::Float(_)) | None => {
                self.drops(node);
                Ok(None)
            }
            Some(_) => Err(FAULT),
        }
    }

    /// What this expression gives drops out (CUE-65).
    pub(crate) fn drops(&mut self, node: usize) {
        self.dropped.push(node);
    }

    /// What has dropped out since this was asked last.
    pub(crate) fn dropped(&mut self) -> Vec<usize> {
        std::mem::take(&mut self.dropped)
    }

    /// Before anything else in a tick each fader on its way goes on (CUE-24), and then what a swap has changed
    /// begins (CUE-52).
    pub(crate) fn goes_on(&mut self, around: &mut Around<'_, '_>) -> Result<(), &'static str> {
        let moving: Vec<usize> = self.blends.keys().copied().collect();
        self.go_their_ways(around, &moving)?;
        if std::mem::take(&mut self.is_after_a_swap) {
            self.stands_anew(around)?;
        }
        Ok(())
    }

    /// A `Go`: to this cue of a list, both by their numbers, or to the next one (CUE-15 to CUE-17). Where there is
    /// none, nothing happens.
    pub(crate) fn go(
        &mut self,
        around: &mut Around<'_, '_>,
        (list, cue): (usize, Option<usize>),
    ) -> Result<Vec<Sent>, &'static str> {
        let version = around.version;
        let list = &version.scoped.outside.sources.board.lists[list];
        let before = self.stands.iter().position(|of| of.list == list.name);
        let next = || match before {
            Some(k) => next_after(list, &self.stands[k]),
            None => (!list.cues.is_empty()).then_some(0),
        };
        let Some(cue) = cue.or_else(next) else {
            return Ok(Vec::new());
        };
        let mut now = self.stand_at(version, list, cue)?;
        // CUE-36.
        self.waiting.retain(|of| of.list != list.name);
        let before = before.map(|k| self.stands.remove(k).values);
        let before = before.unwrap_or_default();
        let cue = &list.cues[cue];
        let lasts = self.seconds(version, cue.fade)?.unwrap_or(0.0);
        (now.since, now.lasts) = (around.k, lasts);
        // CUE-21.
        let moves = |(control, (by, goal)): &(&String, &(String, Goal))| match before.get(*control)
        {
            Some((last_by, last)) => *by == cue.key || last_by != by || !is_the_same(last, goal),
            None => true,
        };
        let moved = now.values.iter().filter(moves);
        let moved = moved.map(|(control, (_, goal))| (control.clone(), goal.clone()));
        let mut goals: Vec<(String, Goal)> = moved.collect();
        self.stands.push(now);
        goals.extend(self.let_go(around, &list.name, &before)?);
        for (control, goal) in goals {
            let control = around.control(&control).ok_or(FAULT)?;
            self.bring(around, control, goal, lasts)?;
        }
        if !cue.after.is_empty() {
            self.waiting.push(Waits {
                list: list.name.clone(),
                actions: cue.after.clone(),
                since: around.k,
                lasts,
            });
        }
        self.send_all(around, &cue.at_once)
    }

    /// What a list has set at this one of its cues: each earlier cue has set something, too (CUE-20).
    fn stand_at(
        &mut self,
        version: &Version<'_>,
        list: &CueList,
        cue: usize,
    ) -> Result<Stand, &'static str> {
        let (tree, board) = (&version.tree, &version.scoped.outside.sources.board);
        let (here, after) = list.cues.split_at(cue + 1);
        let mut set: Vec<(&str, &Cue)> = Vec::new();
        let mut nodes = Vec::new();
        for cue in here {
            for (control, value) in board.set_by(tree, cue) {
                if !version.checked.typed.functions_of_cues.contains(&value) {
                    set.push((control, cue));
                    nodes.push(value);
                }
            }
        }
        let values = self.values(version, &nodes)?.into_iter().zip(nodes);
        let goals = values.map(|(value, node)| value.filter(finite::is_finite).ok_or(Some(node)));
        let goals = set.into_iter().zip(goals);
        Ok(Stand {
            list: list.name.clone(),
            cue: list.cues[cue].key.clone(),
            after: after.iter().map(|cue| cue.key.clone()).collect(),
            values: goals
                .map(|((control, by), goal)| (control.to_string(), (by.key.clone(), goal)))
                .collect(),
            since: 0,
            lasts: 0.0,
        })
    }

    /// What this list had set before and does not any more: such a Control goes to where another list holds it, the
    /// last one that had a `Go`, or else to its `:default` (CUE-22). One without either stays, and so does one whose
    /// goal fails (CUE-62).
    fn let_go(
        &mut self,
        around: &Around<'_, '_>,
        list: &str,
        before: &BTreeMap<String, (String, Goal)>,
    ) -> Result<Vec<(String, Goal)>, &'static str> {
        let now = self.stands.iter().find(|of| of.list == list).ok_or(FAULT)?;
        let others = self.stands.iter().rev().filter(|of| of.list != list);
        let mut goals = Vec::new();
        for name in before.keys().filter(|&of| !now.values.contains_key(of)) {
            let Some(control) = around.control(name) else {
                continue;
            };
            let held = others.clone().find_map(|of| of.values.get(name));
            let goal = match held {
                Some((_, goal)) => Some(goal.clone()),
                None => {
                    let default = around.version.scoped.outside.sources.controls[control].default;
                    let start = around.faders[control].start().cloned();
                    default.map(|node| start.ok_or(Some(node)))
                }
            };
            goals.extend(goal.map(|goal| (name.clone(), goal)));
        }
        Ok(goals)
    }

    /// A cue brings a fader to this value in so many seconds (CUE-24, CUE-25).
    fn bring(
        &mut self,
        around: &mut Around<'_, '_>,
        control: usize,
        goal: Goal,
        lasts: f32,
    ) -> Result<(), &'static str> {
        let goal = match goal {
            Ok(goal) => goal,
            Err(node) => {
                self.dropped.extend(node);
                return Ok(());
            }
        };
        let start = around.faders[control].stands()?.filter(|_| lasts > 0.0);
        let from = match start {
            None => None,
            Some(start) => match around.way_of(control) {
                Way::Jump => None,
                Way::Mixed(_) => Some(Start::Value(start)),
                Way::Cases => {
                    let weights = self.weights.get(&control).cloned();
                    Some(Start::Cases(weights.unwrap_or(vec![(start, 1.0)])))
                }
            },
        };
        // Where the first mix has no value, the fader is still where it was (CUE-66).
        let first = match &from {
            Some(Start::Value(start)) => start.clone(),
            Some(Start::Cases(_)) | None => goal.clone(),
        };
        self.by_hand(&mut around.faders[control], control, first, None);
        if let Some(from) = from {
            let blend = Blend {
                from,
                goal,
                since: around.k,
                lasts,
            };
            self.blends.insert(control, blend);
            self.go_their_ways(around, &[control])?;
        }
        Ok(())
    }

    /// A hand moves a fader to this value: whatever a cue did with it is over (CUE-23, CUE-32). The number is that of
    /// the line that says so.
    pub(crate) fn by_hand(
        &mut self,
        fader: &mut Fader,
        control: usize,
        value: Value,
        line: Option<usize>,
    ) {
        self.blends.remove(&control);
        if let Some(weights) = self.weights.get_mut(&control) {
            *weights = vec![(value.clone(), 1.0)];
        }
        fader.put(value, line);
    }

    /// These faders on their way go to where they stand in this tick; at its goal the way of one is over (CUE-24). One
    /// whose `lerp` has no value now, or none that is finite, stays where it is (CUE-66).
    fn go_their_ways(
        &mut self,
        around: &mut Around<'_, '_>,
        controls: &[usize],
    ) -> Result<(), &'static str> {
        let Version {
            tree,
            scoped,
            checked,
            ..
        } = around.version;
        let (mut there, mut mixing, mut mixes) = (Vec::new(), Vec::new(), Vec::new());
        for &control in controls {
            let blend = &self.blends[&control];
            let seconds = around.seconds_since(blend.since);
            // A swap can take the `Lerp` of its type away (CUE-26).
            let way = around.way_of(control);
            if seconds >= blend.lasts || matches!(way, Way::Jump) {
                there.push((control, blend.goal.clone()));
                continue;
            }
            let share = seconds / blend.lasts;
            match &blend.from {
                Start::Cases(from) => {
                    let weights = weights_at(from, &blend.goal, share);
                    self.weights.insert(control, weights);
                }
                Start::Value(from) => {
                    let Way::Mixed(of) = way else {
                        return Err(FAULT);
                    };
                    mixing.push(control);
                    mixes.push(ToMix {
                        of,
                        node: scoped.outside.sources.controls[control].node,
                        values: [from, &blend.goal],
                        share,
                    });
                }
            }
        }
        let mixed = compute::mixed_alone((tree, scoped, &checked.typed), &mixes)?;
        for (control, value) in mixing.into_iter().zip(mixed) {
            if let Some(value) = value.filter(finite::is_finite) {
                around.faders[control].put(value, None);
            }
        }
        for (control, goal) in there {
            self.by_hand(&mut around.faders[control], control, goal, None);
        }
        Ok(())
    }

    /// What a key does that is bound to something, by the number of the `Bind` (CUE-41).
    pub(crate) fn press(
        &mut self,
        around: &mut Around<'_, '_>,
        bind: usize,
    ) -> Result<Vec<Sent>, &'static str> {
        let version = around.version;
        let sources = &version.scoped.outside.sources;
        match &sources.board.binds[bind].does {
            Does::Action(action) => self.does(around, action),
            Does::Else(trigger) => {
                let name = version.tree.leaf(*trigger).unwrap_or_default();
                let output = sources.triggers.get(name).copied().ok_or(FAULT)?;
                Ok(vec![(To::Output(output), Value::Unit)])
            }
        }
    }

    fn does(
        &mut self,
        around: &mut Around<'_, '_>,
        action: &Action,
    ) -> Result<Vec<Sent>, &'static str> {
        match action.what {
            What::Send { .. } => self.send_all(around, std::slice::from_ref(action)),
            What::Panic => {
                self.panic();
                Ok(Vec::new())
            }
            What::Go { list, cue } => {
                let named = around.board().named(&around.version.tree, (list, cue));
                self.go(around, named.ok_or(FAULT)?)
            }
        }
    }

    /// `Panic` goes on, and nothing moves or waits any more, or it goes off (CUE-46 to CUE-48).
    pub(crate) fn panic(&mut self) {
        if !self.is_dark {
            self.blends.clear();
            self.waiting.clear();
            self.stands.iter_mut().for_each(|of| of.lasts = 0.0);
        }
        self.is_dark = !self.is_dark;
    }

    /// Takes over what the host has computed while something was tried with this one, a copy of it.
    pub(crate) fn learn(&mut self, tried: Desk) {
        self.known = tried.known;
    }

    pub(crate) fn is_dark(&self) -> bool {
        self.is_dark
    }

    /// How each list of the program stands behind this tick of `show`, in the order of the text.
    pub(crate) fn on_cues(&self, board: &Board, k: u64) -> Vec<OnCue> {
        let lists = board.lists.iter().map(|list| {
            let stand = self.stands.iter().find(|of| of.list == list.name);
            let next = match stand {
                Some(stand) => next_after(list, stand),
                None => (!list.cues.is_empty()).then_some(0),
            };
            let on_its_way = stand.and_then(|of| {
                let is_over = in_seconds(Clock::SHOW.time(k.saturating_sub(of.since)));
                (is_over < of.lasts).then_some([is_over, of.lasts])
            });
            OnCue {
                list: list.name.clone(),
                cue: stand.map(|of| of.cue.clone()),
                next: next.map(|cue| list.cues[cue].key.clone()),
                on_its_way,
            }
        });
        lists.collect()
    }

    /// What the actions behind a `:then` send whose time is over in this tick (CUE-35).
    pub(crate) fn what_follows(
        &mut self,
        around: &mut Around<'_, '_>,
    ) -> Result<Vec<Sent>, &'static str> {
        let is_over = |of: &mut Waits| around.seconds_since(of.since) >= of.lasts;
        let over: Vec<Waits> = self.waiting.extract_if(.., is_over).collect();
        let mut sent = Vec::new();
        for of in over {
            sent.extend(self.send_all(around, &of.actions)?);
        }
        Ok(sent)
    }

    /// What these actions send, each a `Send` (CUE-33); one whose value fails sends nothing (CUE-64).
    fn send_all(
        &mut self,
        around: &Around<'_, '_>,
        actions: &[Action],
    ) -> Result<Vec<Sent>, &'static str> {
        let (tree, outside) = (&around.version.tree, &around.version.scoped.outside);
        let mut sent = Vec::new();
        for action in actions {
            let What::Send {
                target,
                port,
                value,
            } = action.what
            else {
                return Err(FAULT);
            };
            let node = value;
            let value = self.values(around.version, &[node])?.remove(0);
            // What is not finite no port takes, and no message goes out with it (CUE-65).
            if !value.as_ref().is_some_and(finite::is_finite) {
                self.drops(node);
            }
            let Some(value) = value else {
                continue;
            };
            let target = tree.leaf(target).ok_or(FAULT)?;
            let to = match port {
                Some(port) => {
                    let port = to_input(target, tree.leaf(port).ok_or(FAULT)?);
                    outside.output("show", &port).map(To::Output)
                }
                None => outside.sink(target).map(To::Device),
            };
            sent.push((to.ok_or(FAULT)?, value));
        }
        Ok(sent)
    }

    /// After a swap each list whose active cue is still there moves what is another value in its stand (CUE-52 to
    /// CUE-54).
    fn stands_anew(&mut self, around: &mut Around<'_, '_>) -> Result<(), &'static str> {
        let version = around.version;
        let board = &version.scoped.outside.sources.board;
        let mut changed = Vec::new();
        for k in 0..self.stands.len() {
            let Some((list, cue)) = active(board, &self.stands[k]) else {
                continue;
            };
            let mut now = self.stand_at(version, list, cue)?;
            (now.since, now.lasts) = (self.stands[k].since, self.stands[k].lasts);
            changed.push((list, std::mem::replace(&mut self.stands[k], now)));
        }
        for (list, before) in changed {
            let now = self.stands.iter().find(|of| of.list == list.name);
            let values = now.ok_or(FAULT)?.values.iter();
            let is_another = |(control, (_, goal)): &(&String, &(String, Goal))| {
                let last = before.values.get(*control);
                last.is_none_or(|(_, last)| !is_the_same(last, goal))
            };
            let moved = values.filter(is_another);
            let moved = moved.map(|(control, (_, goal))| (control.clone(), goal.clone()));
            let mut goals: Vec<(String, Goal)> = moved.collect();
            goals.extend(self.let_go(around, &list.name, &before.values)?);
            let moves = goals.iter().any(|(_, goal)| goal.is_ok());
            let update = list.update.filter(|_| moves);
            let lasts = self.seconds(version, update)?.unwrap_or(UPDATE);
            for (control, goal) in goals {
                let control = around.control(&control).ok_or(FAULT)?;
                self.bring(around, control, goal, lasts)?;
            }
        }
        Ok(())
    }

    /// What goes on in another version of the program: the stands of the lists that it still has, and what is on its
    /// way at the Controls that it still has (CUE-51, CUE-57). `kept` gives for the number of a Control before the
    /// one that it has now.
    pub(crate) fn after_a_swap(
        &self,
        [from, to]: [&Version<'_>; 2],
        kept: impl Fn(usize) -> Option<usize>,
    ) -> Desk {
        let board = &to.scoped.outside.sources.board;
        let stands = self.stands.iter();
        let stands = stands.filter(|of| board.list(&of.list).is_some());
        let mut stands: Vec<Stand> = stands.cloned().collect();
        for (_, goal) in stands.iter_mut().flat_map(|of| of.values.values_mut()) {
            *goal = goal.clone().map_err(|_| None);
        }
        let waiting = self.waiting.iter().filter_map(|waits| {
            let stand = stands.iter().find(|of| of.list == waits.list)?;
            let after = active(board, stand).map(|(list, cue)| &list.cues[cue].after);
            Some(Waits {
                actions: still_there(&from.tree, &waits.actions, &to.tree, after?),
                ..waits.clone()
            })
        });
        let blends = self.blends.iter();
        let weights = self.weights.iter();
        Desk {
            waiting: waiting.collect(),
            blends: blends
                .filter_map(|(&control, of)| Some((kept(control)?, of.clone())))
                .collect(),
            weights: weights
                .filter_map(|(&control, of)| Some((kept(control)?, of.clone())))
                .collect(),
            stands,
            is_dark: self.is_dark,
            is_after_a_swap: true,
            known: HashMap::new(),
            dropped: Vec::new(),
        }
    }

    /// For each Control that a cue has moved from one case of an enum to another, the weights of its cases, in the
    /// order of the enum (CUE-27).
    pub(crate) fn weights(
        &self,
        version: &Version<'_>,
    ) -> Result<Vec<(usize, Value)>, &'static str> {
        let Version {
            scoped, checked, ..
        } = version;
        let weights = self.weights.iter().map(|(&control, weights)| {
            let output = scoped.outside.sources.controls[control].output;
            let of = checked.elements[output].as_ref().ok_or(FAULT)?;
            let cases = cases_of(scoped, of).ok_or(FAULT)?;
            let mut placed = Vec::new();
            for (value, weight) in weights {
                let place = cases.iter().position(|of| Some(*of) == case(value));
                placed.push((place.ok_or(FAULT)?, value, *weight));
            }
            placed.sort_by_key(|of| of.0);
            let each = placed.into_iter().map(|(_, value, weight)| {
                Value::Pair(Box::new([value.clone(), Value::Float(weight)]))
            });
            Ok((output, Value::List(each.collect())))
        });
        weights.collect()
    }
}

/// Whether a cue would do the same with both.
fn is_the_same(a: &Goal, b: &Goal) -> bool {
    match (a, b) {
        (Ok(a), Ok(b)) => same(a, b),
        (Err(_), Err(_)) => true,
        _ => false,
    }
}

/// The weights when this share of the way to a value is over (CUE-28): one that is gone falls away.
fn weights_at(from: &Weights, goal: &Value, share: f32) -> Weights {
    let is_the_goal = |value: &Value| case(value) == case(goal);
    let mut weights = from.clone();
    if !weights.iter().any(|(value, _)| is_the_goal(value)) {
        weights.push((goal.clone(), 0.0));
    }
    for (value, weight) in &mut weights {
        let end = match is_the_goal(value) {
            true => {
                *value = goal.clone();
                1.0
            }
            false => 0.0,
        };
        *weight = mixed(*weight, end, share);
    }
    weights.retain(|of| of.1 > 0.0);
    weights
}

/// The number of the cue after the active one; where that is gone, the first one that came after it and is still
/// there (CUE-15, CUE-55).
fn next_after(list: &CueList, stand: &Stand) -> Option<usize> {
    let place = |key: &String| list.cues.iter().position(|cue| cue.key == *key);
    match place(&stand.cue) {
        Some(active) => (active + 1 < list.cues.len()).then_some(active + 1),
        None => stand.after.iter().find_map(place),
    }
}

/// The list of a stand and the number of its active cue, as far as the program has them.
fn active<'b>(board: &'b Board, stand: &Stand) -> Option<(&'b CueList, usize)> {
    let list = board.list(&stand.list)?;
    let cue = list.cues.iter().position(|cue| cue.key == stand.cue)?;
    Some((list, cue))
}

/// Those of these actions of the new version that waited in the one before (CUE-56).
fn still_there(
    before: &Tree<'_>,
    waiting: &[Action],
    tree: &Tree<'_>,
    actions: &[Action],
) -> Vec<Action> {
    let mut waiting: Vec<String> = waiting.iter().map(|of| before.text(of.node)).collect();
    let stays = |action: &&Action| {
        let text = tree.text(action.node);
        let place = waiting.iter().position(|of| *of == text);
        place.map(|place| waiting.remove(place)).is_some()
    };
    actions.iter().filter(stays).cloned().collect()
}
