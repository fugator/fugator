//! What a program says for the desk of a show (`99-cues`): its presets, its lists of cues, and what the keys
//! and the controls of the desk do. How that runs, `desk/run.rs` says.
//!
//! An entry that is not written as its chapter says is none (box `library`); those beside it are read.

mod run;

pub(crate) use run::{Around, Desk, Sent, To};

use crate::leaf::{self, Kind};
use crate::module;
use crate::read::Tree;

/// The heads of the declarations for the desk.
pub(crate) fn is_of_the_desk(head: &str) -> bool {
    matches!(head, "Presets" | "Cues" | "Bindings")
}

/// What the declarations of a program say for the desk, each kind in the order of the text.
#[derive(Debug, Default)]
pub(crate) struct Board {
    pub(crate) presets: Vec<Preset>,
    pub(crate) lists: Vec<CueList>,
    pub(crate) binds: Vec<Bind>,
    /// The entries that are written otherwise.
    pub(crate) unread: Vec<usize>,
    /// What stands behind a control of the desk and may be the name of something in a module that is not there.
    pub(crate) from_elsewhere: Vec<usize>,
    /// Whether it has a declaration with cues or with bindings.
    pub(crate) has_a_desk: bool,
}

/// The name of a Control and the expression of its value, each a node.
pub(crate) type Pair = (usize, usize);

/// `(Preset p {c v …})` (CUE-01).
#[derive(Debug)]
pub(crate) struct Preset {
    pub(crate) node: usize,
    pub(crate) name: String,
    /// None where it is written otherwise.
    pub(crate) pairs: Option<Vec<Pair>>,
}

/// `(Cues l :update-fade t …)` (CUE-02, CUE-53).
#[derive(Debug)]
pub(crate) struct CueList {
    pub(crate) name: String,
    pub(crate) update: Option<usize>,
    pub(crate) cues: Vec<Cue>,
    /// Each entry `Cue` with a name or a number, also one that is written otherwise, and how it is called.
    pub(crate) keys: Vec<(usize, String)>,
}

/// `(Cue k "title" words…)` (CUE-02, CUE-03).
#[derive(Debug)]
pub(crate) struct Cue {
    pub(crate) node: usize,
    pub(crate) key: String,
    /// What stands behind that as its title (CUE-03).
    pub(crate) title: Option<usize>,
    /// The name of a preset.
    pub(crate) recall: Option<usize>,
    pub(crate) set: Vec<Pair>,
    pub(crate) fade: Option<usize>,
    pub(crate) at_once: Vec<Action>,
    pub(crate) after: Vec<Action>,
}

/// `(Bind source does)` (CUE-39, CUE-41).
#[derive(Debug)]
pub(crate) struct Bind {
    pub(crate) node: usize,
    pub(crate) source: Source,
    pub(crate) does: Does,
}

/// Where something of the desk comes from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Source {
    /// The control of this number.
    Turns(u8),
    /// The key of this name, a keyword.
    Key(String),
}

/// What stands behind the source of a `Bind`.
#[derive(Debug)]
pub(crate) enum Does {
    Action(Action),
    /// Something else, such as the name of a Control or of a trigger.
    Else(usize),
}

/// What a cue or a key lets happen (CUE-33, CUE-46).
#[derive(Clone, Debug)]
pub(crate) struct Action {
    pub(crate) node: usize,
    pub(crate) what: What,
}

/// What an action does, each part a node.
#[derive(Clone, Copy, Debug)]
pub(crate) enum What {
    /// `(Send i p v)` to an input of an island, `(Send g v)` to a device.
    Send {
        target: usize,
        port: Option<usize>,
        value: usize,
    },
    /// `(Go l)` and `(Go l :cue k)`.
    Go {
        list: usize,
        cue: Option<usize>,
    },
    Panic,
}

impl Board {
    /// Notes a declaration for the desk, if it has a name.
    pub(crate) fn add(&mut self, tree: &Tree<'_>, declaration: usize) {
        let &[_, name, ref entries @ ..] = tree.children(declaration) else {
            return;
        };
        let (Some(head), Some(name)) = (tree.head(declaration), tree.name(name)) else {
            return;
        };
        match head {
            "Presets" => {
                for &node in entries {
                    let preset = preset_of(tree, node);
                    if preset.as_ref().is_none_or(|of| of.pairs.is_none()) {
                        self.unread.push(node);
                    }
                    self.presets.extend(preset);
                }
            }
            "Cues" => {
                self.has_a_desk = true;
                let update = match *entries {
                    [word, fade, ..] if tree.leaf(word) == Some(":update-fade") => Some(fade),
                    _ => None,
                };
                let written = &entries[if update.is_some() { 2 } else { 0 }..];
                let mut cues = Vec::new();
                for &node in written {
                    match cue_of(tree, node) {
                        Some(cue) => cues.push(cue),
                        None => self.unread.push(node),
                    }
                }
                let keys = entries.iter();
                let keys = keys.filter_map(|&node| Some((node, key_of(tree, node)?.to_string())));
                self.lists.push(CueList {
                    name: name.to_string(),
                    update,
                    cues,
                    keys: keys.collect(),
                });
            }
            "Bindings" => {
                self.has_a_desk = true;
                for &node in entries {
                    match bind_of(tree, node) {
                        Some(bind) => self.binds.push(bind),
                        None => self.unread.push(node),
                    }
                }
            }
            _ => {}
        }
    }

    /// The list of this name, of two the first.
    pub(crate) fn list(&self, name: &str) -> Option<&CueList> {
        self.lists.iter().find(|list| list.name == name)
    }

    /// The numbers of the list and the cue that a `Go` names; none where one of them is not there.
    pub(crate) fn named(
        &self,
        tree: &Tree<'_>,
        (list, cue): (usize, Option<usize>),
    ) -> Option<(usize, Option<usize>)> {
        let name = tree.leaf(list)?;
        let list = self.lists.iter().position(|of| of.name == name)?;
        let Some(cue) = cue else {
            return Some((list, None));
        };
        let key = tree.leaf(cue)?;
        let cue = self.lists[list].cues.iter().position(|of| of.key == key)?;
        Some((list, Some(cue)))
    }

    pub(crate) fn cues(&self) -> impl Iterator<Item = &Cue> {
        self.lists.iter().flat_map(|list| &list.cues)
    }

    /// Each action of the program.
    pub(crate) fn actions(&self) -> impl Iterator<Item = &Action> {
        let of_cues = self
            .cues()
            .flat_map(|cue| cue.at_once.iter().chain(&cue.after));
        of_cues.chain(self.binds.iter().filter_map(Bind::action))
    }

    /// Each value that a preset or a `:set` writes, with the name of its Control.
    pub(crate) fn pairs(&self) -> impl Iterator<Item = Pair> {
        let of_presets = self.presets.iter().filter_map(|of| of.pairs.as_ref());
        let of_cues = self.cues().map(|cue| &cue.set);
        of_presets.chain(of_cues).flatten().copied()
    }

    /// What stands behind each `:fade` and `:update-fade`.
    pub(crate) fn fades(&self) -> impl Iterator<Item = usize> {
        let of_cues = self.cues().filter_map(|cue| cue.fade);
        of_cues.chain(self.lists.iter().filter_map(|list| list.update))
    }

    /// The expressions that the host computes (CUE-12).
    pub(crate) fn computed(&self) -> impl Iterator<Item = usize> {
        let values = self.pairs().map(|pair| pair.1);
        let sent = self.actions().filter_map(|action| match action.what {
            What::Send { value, .. } => Some(value),
            What::Go { .. } | What::Panic => None,
        });
        values.chain(self.fades()).chain(sent)
    }

    /// What a cue sets itself (CUE-19): each Control with the expression of its value, in the order in which
    /// it is first named.
    pub(crate) fn set_by<'t>(&self, tree: &Tree<'t>, cue: &Cue) -> Vec<(&'t str, usize)> {
        let name = cue.recall.and_then(|name| tree.leaf(name));
        let looks = self.presets.iter().filter(|of| Some(&*of.name) == name);
        let look = looks.filter_map(|of| of.pairs.as_ref()).flatten();
        let mut set: Vec<(&str, usize)> = Vec::new();
        for &(control, value) in look.chain(&cue.set) {
            let control = tree.leaf(control).unwrap_or_default();
            match set.iter_mut().find(|of| of.0 == control) {
                Some(of) => of.1 = value,
                None => set.push((control, value)),
            }
        }
        set
    }

    /// The words of a declaration that name something of the desk itself, and those that name a Control, a
    /// trigger, a list of cues, an island or a device (MOD-14).
    pub(crate) fn words(tree: &Tree<'_>, declaration: usize) -> (Vec<usize>, Vec<usize>) {
        let mut board = Board::default();
        board.add(tree, declaration);
        let (mut own, mut named) = (Vec::new(), board.pairs().map(|of| of.0).collect::<Vec<_>>());
        if !board.has_a_desk && board.presets.is_empty() && board.unread.is_empty() {
            return (own, named);
        }
        let first = usize::from(board.lists.iter().any(|list| list.update.is_some())) * 2;
        for &entry in tree.children(declaration).iter().skip(2 + first) {
            // Its head and its name, its key or its source.
            own.extend(tree.children(entry).iter().take(2));
        }
        own.extend(board.cues().filter_map(|cue| cue.recall));
        for action in board.actions() {
            own.extend(tree.children(action.node).first());
            match action.what {
                What::Send { target, port, .. } => {
                    named.push(target);
                    own.extend(port);
                }
                What::Go { list, cue } => {
                    named.push(list);
                    own.extend(cue);
                }
                What::Panic => {}
            }
        }
        named.extend(board.binds.iter().filter_map(|bind| match bind.does {
            Does::Else(node) => tree.name(node).map(|_| node),
            Does::Action(_) => None,
        }));
        (own, named)
    }
}

impl Bind {
    pub(crate) fn action(&self) -> Option<&Action> {
        match &self.does {
            Does::Action(action) => Some(action),
            Does::Else(_) => None,
        }
    }

    /// Whether it turns `Panic` on and off.
    pub(crate) fn is_for_panic(&self) -> bool {
        self.action()
            .is_some_and(|of| matches!(of.what, What::Panic))
    }
}

/// What stands in a call with this head behind it.
fn behind<'t>(tree: &'t Tree<'_>, node: usize, head: &str) -> Option<&'t [usize]> {
    (tree.head(node) == Some(head)).then(|| &tree.children(node)[1..])
}

/// A preset, also one whose values are written otherwise, if it has a name.
fn preset_of(tree: &Tree<'_>, node: usize) -> Option<Preset> {
    let parts = behind(tree, node, "Preset")?;
    let name = tree.name(*parts.first()?)?;
    let pairs = match *parts {
        [_, values] => braces(tree, values),
        _ => None,
    };
    Some(Preset {
        node,
        name: name.to_string(),
        pairs,
    })
}

/// The pairs of `{c v …}`, in which each Control stands once.
fn braces(tree: &Tree<'_>, node: usize) -> Option<Vec<Pair>> {
    let items = tree.children(node);
    if tree.bracket(node) != Some("{") || !items.len().is_multiple_of(2) {
        return None;
    }
    let pairs: Vec<Pair> = items.chunks(2).map(|pair| (pair[0], pair[1])).collect();
    let is_named = |k: usize| {
        let name = tree.name(pairs[k].0);
        name.is_some() && pairs[..k].iter().all(|before| tree.leaf(before.0) != name)
    };
    (0..pairs.len()).all(is_named).then_some(pairs)
}

/// How a cue is called: a name or a number.
fn name_of_a_cue<'a>(tree: &Tree<'a>, node: usize) -> Option<&'a str> {
    let text = tree.leaf(node)?;
    matches!(leaf::kind(text), Kind::Name | Kind::Number).then_some(text)
}

/// How an entry `Cue` is called, however it goes on.
fn key_of<'a>(tree: &Tree<'a>, node: usize) -> Option<&'a str> {
    name_of_a_cue(tree, *behind(tree, node, "Cue")?.first()?)
}

fn cue_of(tree: &Tree<'_>, node: usize) -> Option<Cue> {
    let parts = behind(tree, node, "Cue")?;
    let is_a_title = |&node: &usize| {
        let text = tree.leaf(node);
        text.is_some_and(|text| leaf::kind(text) == Kind::String)
    };
    let key = key_of(tree, node)?.to_string();
    let title = parts.get(1).filter(|&node| is_a_title(node));
    let words = tree.pairs(&parts[1 + usize::from(title.is_some())..])?;
    let is_twice = |k: usize| words[..k].iter().any(|before| before.0 == words[k].0);
    if (0..words.len()).any(is_twice) {
        return None;
    }
    let mut cue = Cue {
        node,
        key,
        title: title.copied(),
        recall: None,
        set: Vec::new(),
        fade: None,
        at_once: Vec::new(),
        after: Vec::new(),
    };
    for (word, value) in words {
        match word {
            ":recall" => cue.recall = Some(tree.name(value).map(|_| value)?),
            ":set" => cue.set = braces(tree, value)?,
            ":fade" => cue.fade = Some(value),
            ":do" => cue.at_once = sends_of(tree, value)?,
            ":then" => cue.after = sends_of(tree, value)?,
            _ => return None,
        }
    }
    Some(cue)
}

/// The actions of a vector in which each is a `Send`.
fn sends_of(tree: &Tree<'_>, node: usize) -> Option<Vec<Action>> {
    let actions = tree.square(node)?.iter().map(|&node| {
        let what = send_of(tree, node)?;
        Some(Action { node, what })
    });
    actions.collect()
}

fn send_of(tree: &Tree<'_>, node: usize) -> Option<What> {
    let named = |node: usize| tree.name(node).map(|_| node);
    match *behind(tree, node, "Send")? {
        [target, value] => Some(What::Send {
            target: named(target)?,
            port: None,
            value,
        }),
        [target, port, value] => Some(What::Send {
            target: named(target)?,
            port: Some(named(port)?),
            value,
        }),
        _ => None,
    }
}

/// `(Go l)` and `(Go l :cue k)`.
pub(crate) fn go_of(tree: &Tree<'_>, node: usize) -> Option<(usize, Option<usize>)> {
    let (list, cue) = match *behind(tree, node, "Go")? {
        [list] => (list, None),
        [list, word, cue] if tree.leaf(word) == Some(":cue") => {
            (list, Some(name_of_a_cue(tree, cue).map(|_| cue)?))
        }
        _ => return None,
    };
    tree.name(list).map(|_| (list, cue))
}

fn action_of(tree: &Tree<'_>, node: usize) -> Option<Action> {
    let what = if let Some((list, cue)) = go_of(tree, node) {
        What::Go { list, cue }
    } else if behind(tree, node, "Panic").is_some_and(<[usize]>::is_empty) {
        What::Panic
    } else {
        send_of(tree, node)?
    };
    Some(Action { node, what })
}

/// `(midi-cc n)` with the number of a control, 0 to 127, and `(key :t)`.
pub(crate) fn source_of(tree: &Tree<'_>, node: usize) -> Option<Source> {
    if let Some(&[number]) = behind(tree, node, "midi-cc") {
        let digits = tree.leaf(number)?;
        let is_whole = digits.bytes().all(|b| b.is_ascii_digit());
        let digits = digits.trim_start_matches('0');
        let number = match digits {
            "" => Some(0),
            _ => digits.parse().ok(),
        };
        return number
            .filter(|&number| is_whole && number < 128)
            .map(Source::Turns);
    }
    match *behind(tree, node, "key")? {
        [key] => Some(Source::Key(tree.keyword(key)?.to_string())),
        _ => None,
    }
}

fn bind_of(tree: &Tree<'_>, node: usize) -> Option<Bind> {
    let &[source, does] = behind(tree, node, "Bind")? else {
        return None;
    };
    let source = source_of(tree, source)?;
    let does = match action_of(tree, does) {
        Some(action) => Does::Action(action),
        None => {
            let is_a_hole = tree.leaf(does) == Some("_");
            let is_unknown =
                matches!(source, Source::Key(_)) && module::is_a_declaration(tree, does);
            if is_a_hole || is_unknown {
                return None;
            }
            Does::Else(does)
        }
    };
    Some(Bind { node, source, does })
}
