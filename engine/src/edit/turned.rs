//! Lets a control of a MIDI device move a Control (CUE-39), by a line `(Bind (midi-cc n) c)` in a `Bindings` of the program.

use std::cell::OnceCell;
use std::ops::Range;

use super::draft::words;
use super::{Change, Refusal, Splice, new_error};
use crate::block;
use crate::desk::{Board, Does, Source, source_of};
use crate::graph::put::{before, behind, without};
use crate::module::{Declares, of_the_program, without_a_prefix, written_out};
use crate::read::{self, Tree};
use crate::{Named, Program, named};

/// What a new `Bindings` is called, unless something has the name.
const DESK: &str = "desk";

/// Writes that the control of this number moves the Control of this name from now on, or that none does. The two then belong
/// only to each other: another line with one of them goes, as two with the same control are an error (CUE-43). It stands in
/// the text as few signs away from what stood there as it can: the line of this Control gets the number, or that of the
/// control the name, or else a `Bindings` that sees the Control gets a line, and where there is none, one comes behind the
/// Controls of its module. Only the modules that belong to the program count (MOD-33). Where all of that brings another
/// error, or a line of a script names what goes, nothing is written.
pub fn turned_by(text: &str, control: &str, number: Option<u8>) -> Result<Change, Refusal> {
    if !matches!(block::versions(text), Ok(None)) {
        return Err(Refusal::Several);
    }
    let read = read::read(text).map_err(|_| Refusal::Unread)?;
    // Where a chain cannot be written out, it stays one.
    let tree = written_out(text, read.clone(), None).unwrap_or_else(|_| read.clone());
    let desk = Desk::of(text, &read, &tree)?;
    let module = desk.declares(control)?;
    let goes = |of: &&Line| of.moves == control || Some(of.number) == number;
    let goes: Vec<&Line> = desk.lines.iter().filter(goes).collect();
    let others = |of: &Line| -> Vec<&Line> {
        let all = goes.iter().copied();
        all.filter(|line| line.word != of.word).collect()
    };
    let Some(number) = number else {
        return desk.right(desk.with(&goes, None), control, None);
    };
    let has_it = |line: &&&Line| line.number == number;
    let mut own = goes.iter().filter(|line| line.moves == control);
    // The one that says so already stays, or else the first of the Control.
    let own = own.clone().find(has_it).or(own.next()).map(|line| {
        let splice = Splice {
            range: line.digits.clone(),
            text: number.to_string(),
        };
        (others(line), (line.number != number).then_some(splice))
    });
    let taken = goes.iter().find(has_it).into_iter().flat_map(|line| {
        let words = desk.words(line.module, control).into_iter();
        let splice = |text: String| Splice {
            range: line.word.clone(),
            text,
        };
        words.map(move |word| (others(line), Some(splice(word))))
    });
    let new = desk.places(module).into_iter().flat_map(|place| {
        let words = desk.words(place.module, control).into_iter();
        let entries = words.map(|word| format!("(Bind (midi-cc {number}) {word})"));
        let pieces: Vec<Splice> = entries.map(|entry| place.gets(text, &entry)).collect();
        let goes = &goes;
        pieces.into_iter().map(|piece| (goes.clone(), Some(piece)))
    });
    let mut why = Refusal::Reach(control.to_string());
    for (goes, piece) in own.into_iter().chain(taken).chain(new) {
        match desk.right(desk.with(&goes, piece), control, Some(number)) {
            Ok(change) => return Ok(change),
            Err(of) => why = of,
        }
    }
    Err(why)
}

/// What the program says of the controls of MIDI.
struct Desk<'d, 't> {
    text: &'t str,
    /// The text as it stands there, and with each chain as the calls that it stands for (DEFOP-31).
    read: &'d Tree<'t>,
    tree: &'d Tree<'t>,
    modules: Vec<Declares<'t>>,
    /// Each `Bind` with a control of MIDI.
    lines: Vec<Line<'t>>,
    /// What the checker finds, once someone asks; none where the engine cannot say it.
    finds: OnceCell<Option<Named>>,
}

/// A `(Bind (midi-cc n) c)`, all in bytes of the text.
struct Line<'t> {
    /// The number of its module, and the name of the `Bindings`.
    module: usize,
    desk: &'t str,
    whole: Range<usize>,
    number: u8,
    /// Where the number stands.
    digits: Range<usize>,
    /// Where the name stands of what it moves, and that name without a prefix. No other declaration has the same one (MOD-15).
    word: Range<usize>,
    moves: String,
}

/// Where a new `Bind` can stand.
struct Place {
    module: usize,
    /// It stands behind this.
    last: Range<usize>,
    is: Is,
}

enum Is {
    /// The last form in a `Bindings`.
    Entry,
    /// The name of a `Bindings` without any.
    Name,
    /// The last Control of the module: a `Bindings` of this name comes behind it.
    Control(String),
}

impl<'d, 't> Desk<'d, 't> {
    fn of(text: &'t str, read: &'d Tree<'t>, tree: &'d Tree<'t>) -> Result<Desk<'d, 't>, Refusal> {
        let modules = of_the_program(text, tree).ok_or(Refusal::Unread)?;
        let range = |node: usize| tree.nodes()[node].range();
        let mut lines = Vec::new();
        let forms = modules.iter().enumerate();
        let forms = forms.flat_map(|(module, of)| of.forms.iter().map(move |&form| (module, form)));
        for (module, form) in forms {
            let top = tree.tops()[form];
            let mut board = Board::default();
            if tree.head(top) == Some("Bindings") {
                board.add(tree, top);
            }
            lines.extend(board.binds.iter().filter_map(|bind| {
                let Source::Turns(number) = bind.source else {
                    return None;
                };
                let does = match &bind.does {
                    Does::Else(does) => *does,
                    Does::Action(action) => action.node,
                };
                let source = tree.children(bind.node)[1];
                Some(Line {
                    module,
                    desk: tree.name(tree.children(top)[1])?,
                    whole: range(bind.node),
                    number,
                    digits: range(tree.children(source)[1]),
                    word: range(does),
                    moves: without_a_prefix(tree.leaf(does).unwrap_or_default()).to_string(),
                })
            }));
        }
        Ok(Desk {
            text,
            read,
            tree,
            modules,
            lines,
            finds: OnceCell::new(),
        })
    }

    /// The number of the module that declares this Control.
    fn declares(&self, control: &str) -> Result<usize, Refusal> {
        let is_it = |form: &usize| {
            let top = self.tree.tops()[*form];
            let name = self.tree.children(top).get(1);
            self.is_a_control(*form) && name.and_then(|&of| self.tree.leaf(of)) == Some(control)
        };
        let mut modules = self.modules.iter();
        let module = modules.position(|of| of.forms.iter().any(is_it));
        module.ok_or_else(|| Refusal::Definition(control.to_string()))
    }

    fn is_a_control(&self, form: usize) -> bool {
        self.tree.head(self.tree.tops()[form]) == Some("Control")
    }

    /// How a module can write the name of a Control: also behind each prefix that it has (MOD-20).
    fn words(&self, module: usize, control: &str) -> Vec<String> {
        let prefixes = self.modules[module].prefixes.iter();
        let prefixed = prefixes.map(|of| format!("{of}/{control}"));
        std::iter::once(control.to_string())
            .chain(prefixed)
            .collect()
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

    /// Where a new line can stand, the best place first: beside others of the module that declares the Control, then of
    /// another one, and last in a `Bindings` of its own.
    fn places(&self, own: usize) -> Vec<Place> {
        let tree = self.tree;
        let range = |node: usize| tree.nodes()[node].range();
        let mut numbers: Vec<usize> = (0..self.modules.len()).collect();
        numbers.sort_by_key(|&module| module != own);
        let mut places = Vec::new();
        for module in numbers {
            for &form in &self.modules[module].forms {
                let top = tree.tops()[form];
                let children = tree.children(top);
                if let (Some("Bindings"), Some(&last)) = (tree.head(top), children.last()) {
                    let is = match children.len() {
                        2 => Is::Name,
                        _ => Is::Entry,
                    };
                    let last = range(last);
                    places.push(Place { module, last, is });
                }
            }
        }
        let mut controls = self.modules[own].forms.iter();
        let last = controls.rfind(|&&form| self.is_a_control(form));
        let known: Vec<String> = words(tree).collect();
        let names = (2..).map(|k| format!("{DESK}-{k}"));
        let mut names = std::iter::once(DESK.to_string()).chain(names);
        let name = names.find(|name| !known.contains(name));
        places.extend(last.zip(name).map(|(&form, name)| Place {
            module: own,
            last: self.read.nodes()[self.read.tops()[form]].range(),
            is: Is::Control(name),
        }));
        places
    }

    fn finds(&self) -> &Option<Named> {
        self.finds.get_or_init(|| named(&Program::new(self.text)))
    }

    /// A change behind which this control moves the Control, or none does, no other line has one of the two, and the checker
    /// finds nothing new; else why it is none.
    fn right(&self, change: Change, control: &str, number: Option<u8>) -> Result<Change, Refusal> {
        let text = change.text.as_str();
        // Nor may one of a comment come to be a line of a script.
        let parts = |text: &str| (block::separators(text).len(), block::script(text).count());
        if parts(text) != parts(self.text) || !matches!(block::versions(text), Ok(None)) {
            return Err(Refusal::Divides);
        }
        let read = read::read(text).map_err(|_| Refusal::Beside)?;
        let tree = written_out(text, read.clone(), None).unwrap_or_else(|_| read.clone());
        let desk = Desk::of(text, &read, &tree)?;
        let is_of_one = |line: &&Line| line.moves == control || Some(line.number) == number;
        let left = desk.lines.iter().filter(is_of_one);
        let left: Vec<(&str, u8)> = left.map(|of| (of.moves.as_str(), of.number)).collect();
        let expected = number.map(|number| (control, number));
        if left != Vec::from_iter(expected) {
            return Err(Refusal::Beside);
        }
        let has = |desk: &Desk, of: (&str, u8)| {
            let mut lines = desk.lines.iter();
            lines.any(|line| (line.desk, line.number) == of)
        };
        for (_, said) in block::said_in_a_script(self.text) {
            if let Some((name, number)) = turns(said)
                && has(self, (&name, number))
                && !has(&desk, (&name, number))
            {
                return Err(Refusal::Read(format!("{name} (midi-cc {number})")));
            }
        }
        match (self.finds(), desk.finds()) {
            (Some(before), Some(after)) => {
                if let Some(of) = new_error(before.errors(), after) {
                    return Err(Refusal::Finds(of.code.to_string()));
                }
            }
            (None, None) => {}
            _ => return Err(Refusal::Beside),
        }
        Ok(change)
    }
}

/// Which control of MIDI a line of a script turns, `Desk (midi-cc 7) 0.5`, and in which `Bindings`.
fn turns(said: &str) -> Option<(String, u8)> {
    let tree = read::read(said).ok()?;
    let &[name, source, ..] = tree.tops() else {
        return None;
    };
    match source_of(&tree, source)? {
        Source::Turns(number) => Some((tree.leaf(name)?.to_string(), number)),
        Source::Key(_) => None,
    }
}

impl Place {
    /// The piece of the text with which this entry stands there.
    fn gets(&self, text: &str, entry: &str) -> Splice {
        let last = &self.last;
        match &self.is {
            Is::Entry => behind(text, last, before(text, last.start), entry),
            Is::Name => behind(text, last, "\n  ", entry),
            Is::Control(name) => behind(text, last, "\n", &format!("(Bindings {name}\n  {entry})")),
        }
    }
}
