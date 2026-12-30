//! Lets a control of a MIDI device move a Control (CUE-39), by a line `(Bind (midi-cc n) c)` in a `Bindings` of the program.

use std::ops::Range;

use super::draft::words;
use super::{Change, Refusal, Splice, new_error};
use crate::block;
use crate::desk::{Board, Does, Source};
use crate::graph::put::{before, behind, without};
use crate::links::{Link, links};
use crate::read::{self, Tree};
use crate::{Program, named};

/// What a new `Bindings` is called, unless something has the name.
const DESK: &str = "desk";

/// Writes that the control of this number moves the Control of this name from now on, or that none does. The two then belong
/// only to each other: another line with one of them goes, as two with the same control are an error (CUE-43). It stands in
/// the text as few signs away from what stood there as it can: the line of this Control gets the number, or that of the
/// control the name, or else a `Bindings` that sees the Control gets a line, and where there is none, one comes behind the
/// Controls of its module.
pub fn turned_by(text: &str, control: &str, number: Option<u8>) -> Result<Change, Refusal> {
    if !matches!(block::versions(text), Ok(None)) {
        return Err(Refusal::Several);
    }
    let tree = read::read(text).map_err(|_| Refusal::Unread)?;
    let links = links(text).ok_or(Refusal::Unread)?;
    let desk = Desk::of(text, &tree, &links, control)?;
    let own = |line: &&Line| line.moves.as_ref() == Some(&desk.control);
    let own: Vec<&Line> = desk.lines.iter().filter(own).collect();
    let Some(number) = number else {
        return Ok(desk.with(&own, None));
    };
    let has_it = |line: &&Line| line.number == number;
    let taken: Vec<&Line> = desk.lines.iter().filter(has_it).collect();
    let others = |of: &Line| {
        let all = desk.lines.iter();
        let is_another = |line: &&Line| line.whole != of.whole;
        let goes = |line: &&Line| own.contains(line) || taken.contains(line);
        all.filter(is_another).filter(goes).collect::<Vec<_>>()
    };
    // The one that says so already stays, or else the first of the Control.
    let stays = own.iter().find(|line| taken.contains(line)).or(own.first());
    if let Some(line) = stays {
        let is_new = line.number != number;
        let splice = is_new.then(|| Splice {
            range: line.digits.clone(),
            text: number.to_string(),
        });
        return Ok(desk.with(&others(line), splice));
    }
    if let Some(line) = taken.first() {
        let splice = Splice {
            range: line.word.clone(),
            text: control.to_string(),
        };
        let change = desk.with(&others(line), Some(splice));
        if desk.is_right(&change) {
            return Ok(change);
        }
    }
    let entry = format!("(Bind (midi-cc {number}) {control})");
    let places = desk.places().into_iter();
    let mut changes = places.map(|place| desk.with(&taken, Some(place.gets(text, &entry))));
    let change = changes.find(|change| desk.is_right(change));
    change.ok_or_else(|| Refusal::Reach(control.to_string()))
}

/// What the program says of the controls of MIDI, and the Control that one of them is to move.
struct Desk<'d, 't> {
    text: &'t str,
    tree: &'d Tree<'t>,
    /// Where the Control is declared, and its name there.
    form: usize,
    control: Range<usize>,
    /// Each `Bind` with a control of MIDI.
    lines: Vec<Line>,
}

/// A `(Bind (midi-cc n) c)`, all in bytes of the text.
#[derive(PartialEq)]
struct Line {
    whole: Range<usize>,
    number: u8,
    /// Where the number stands.
    digits: Range<usize>,
    /// Where the name stands of what it moves, and where that is declared, if it is.
    word: Range<usize>,
    moves: Option<Range<usize>>,
}

/// Where a new `Bind` can stand.
enum Place {
    /// Behind the last form in a `Bindings`: this, or its name.
    In(Range<usize>, bool),
    /// In a `Bindings` of this name, behind this form.
    New(String, Range<usize>),
}

impl<'d, 't> Desk<'d, 't> {
    fn of(
        text: &'t str,
        tree: &'d Tree<'t>,
        links: &[Link],
        control: &str,
    ) -> Result<Desk<'d, 't>, Refusal> {
        let range = |node: usize| tree.nodes()[node].range();
        let is_it = |&&top: &&usize| {
            let (children, name) = (tree.children(top), tree.children(top).get(1));
            let declares = match tree.head(top) {
                Some("|>") => children.last().and_then(|&last| tree.head(last)),
                head => head,
            };
            declares == Some("Control") && name.and_then(|&name| tree.leaf(name)) == Some(control)
        };
        let form = tree.tops().iter().find(is_it);
        let &form = form.ok_or_else(|| Refusal::Definition(control.to_string()))?;
        let mut board = Board::default();
        for &top in tree.tops() {
            if tree.head(top) == Some("Bindings") {
                board.add(tree, top);
            }
        }
        let lines = board.binds.iter().filter_map(|bind| {
            let Source::Turns(number) = bind.source else {
                return None;
            };
            let word = match &bind.does {
                Does::Else(does) => range(*does),
                Does::Action(action) => range(action.node),
            };
            let source = tree.children(bind.node)[1];
            let link = links.iter().find(|link| link.word == word);
            Some(Line {
                whole: range(bind.node),
                number,
                digits: range(tree.children(source)[1]),
                word,
                moves: link.map(|link| link.to.clone()),
            })
        });
        Ok(Desk {
            text,
            tree,
            form,
            control: range(tree.children(form)[1]),
            lines: lines.collect(),
        })
    }

    /// The text without these lines, and with this piece.
    fn with(&self, gone: &[&Line], piece: Option<Splice>) -> Change {
        let gone = gone.iter();
        let gone = gone.map(|line| without(self.text, line.whole.clone()));
        let mut splices: Vec<Splice> = gone.chain(piece).collect();
        splices.sort_by_key(|of| (of.range.start, of.range.end));
        // What comes behind a line that goes stands where that ends.
        let mut end = 0;
        for of in &mut splices {
            of.range.start = of.range.start.max(end);
            of.range.end = of.range.end.max(of.range.start);
            end = of.range.end;
        }
        Change::replacing(self.text, splices)
    }

    /// Where a new line can stand, the best place first: beside others of the module in which the Control is declared, then
    /// of another one, and last in a `Bindings` of its own.
    fn places(&self) -> Vec<Place> {
        let (tree, tops) = (self.tree, self.tree.tops());
        let own = self.module(self.form);
        let desks = tops.iter().copied();
        let desks = desks.filter(|&top| tree.head(top) == Some("Bindings"));
        let (here, elsewhere): (Vec<usize>, Vec<usize>) =
            desks.partition(|&top| self.module(top) == own);
        let range = |node: usize| tree.nodes()[node].range();
        let places = here.into_iter().chain(elsewhere).filter_map(|top| {
            let children = tree.children(top);
            Some(Place::In(range(*children.last()?), children.len() == 2))
        });
        let mut places: Vec<Place> = places.collect();
        let mut controls = tops.iter().copied().filter(|&top| {
            let is_one = tree.head(top) == Some("Control") || top == self.form;
            is_one && self.module(top) == own
        });
        let last = controls.next_back().unwrap_or(self.form);
        let known: Vec<String> = words(tree).collect();
        let names = (2..).map(|k| format!("{DESK}-{k}"));
        let mut names = std::iter::once(DESK.to_string()).chain(names);
        let name = names.find(|name| !known.contains(name));
        places.extend(name.map(|name| Place::New(name, range(last))));
        places
    }

    /// Which of the forms with the head `module` stands before a form.
    fn module(&self, top: usize) -> Option<usize> {
        let tops = self.tree.tops().iter().copied();
        let before = tops.take_while(|&of| of <= top);
        before
            .filter(|&of| self.tree.head(of) == Some("module"))
            .last()
    }

    /// Whether in the text behind this change a control moves the Control, and the checker finds nothing new in it.
    fn is_right(&self, change: &Change) -> bool {
        let Some(control) = change.place_of(&self.control) else {
            return false;
        };
        let Ok(tree) = read::read(&change.text) else {
            return false;
        };
        let name = &self.text[self.control.clone()];
        let links = links(&change.text).unwrap_or_default();
        let desk = Desk::of(&change.text, &tree, &links, name);
        let moves = |line: &Line| line.moves.as_ref() == Some(&control);
        if !desk.is_ok_and(|desk| desk.lines.iter().any(moves)) {
            return false;
        }
        let known = |text: &str| named(&Program::new(text));
        match (known(self.text), known(&change.text)) {
            (Some(before), Some(after)) => new_error(before.errors(), &after).is_none(),
            (before, after) => before.is_none() && after.is_none(),
        }
    }
}

impl Place {
    /// The piece of the text with which this entry stands there.
    fn gets(&self, text: &str, entry: &str) -> Splice {
        match self {
            Place::In(last, is_the_name) => {
                let apart = match is_the_name {
                    true => "\n  ",
                    false => before(text, last.start),
                };
                behind(text, last, apart, entry)
            }
            Place::New(name, last) => {
                behind(text, last, "\n", &format!("(Bindings {name}\n  {entry})"))
            }
        }
    }
}
