//! Text in a picture (`96-lettering`): how `layout` and `hud` are written, and that behind `:font` stands the name of a
//! `Font`. What `text` and `draw-text` take stands with what else draws (`draw.rs`).

use super::{Context, Given, Role, Walk};
use crate::lettering::{ALIGN, ANCHOR, Choice, DIGITS};
use crate::part;

/// The word behind which stands the name of a declaration, and no expression (LETTER-06).
const FONT: &str = ":font";

/// How a text is set, by what stands behind an option of `layout` or `text`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Sets {
    /// `:size` (LETTER-09).
    Size,
    /// `:width` (LETTER-12).
    Width,
    /// `:align` (LETTER-17).
    Align,
    /// `:anchor` (LETTER-18).
    Anchor,
    /// `:line` (LETTER-20).
    Line,
    /// `:digits` (LETTER-23).
    Digits,
}

impl Sets {
    pub(crate) fn of(word: &str) -> Option<Sets> {
        Some(match word {
            ":size" => Sets::Size,
            ":width" => Sets::Width,
            ":align" => Sets::Align,
            ":anchor" => Sets::Anchor,
            ":line" => Sets::Line,
            ":digits" => Sets::Digits,
            _ => return None,
        })
    }

    /// The keywords that may stand there, where it is no number (LETTER-21), and what the error says where the run gives
    /// another (LETTER-65).
    pub(crate) fn choice(self) -> Option<(&'static Choice, &'static str)> {
        Some(match self {
            Sets::Align => (ALIGN, "align"),
            Sets::Anchor => (ANCHOR, "anchor"),
            Sets::Digits => (DIGITS, "digits"),
            Sets::Size | Sets::Width | Sets::Line => return None,
        })
    }
}

/// A call of `layout` that takes what it is called with.
#[derive(Clone, Debug)]
pub(crate) struct Lettering {
    pub(crate) text: usize,
    /// Each option with its value, in the order of the text.
    pub(crate) options: Vec<(Sets, usize)>,
}

impl Lettering {
    /// The text and what stands behind the words, in the order in which they are written.
    pub(crate) fn parts(&self) -> Vec<usize> {
        let values = self.options.iter().map(|&(_, value)| value);
        std::iter::once(self.text).chain(values).collect()
    }
}

impl Walk<'_, '_> {
    /// `(layout s :font f :size x …)` (LETTER-08).
    pub(super) fn layout_form(&mut self, node: usize, children: &[usize], context: Context) {
        let given = &children[1..];
        self.holes_for_a_font(given);
        let parts = self
            .tree
            .options_apart(given)
            .and_then(|(args, mut options)| {
                self.takes_the_font(node, &mut options);
                let options = options.into_iter();
                let options =
                    options.map(|(word, value)| Some((Sets::of(self.leaf(word)?)?, value)));
                match args[..] {
                    [text] => Some((text, options.collect::<Option<Vec<_>>>()?)),
                    _ => None,
                }
            });
        let Some((text, options)) = parts else {
            let given = self.without_the_font(given);
            return self.called_wrong(node, &given, Given::Layout, false, context);
        };
        let of = Lettering { text, options };
        self.children(node, &of.parts(), context);
        self.out.roles[node] = Role::Layout(of);
    }

    /// `(hud b s)` (LETTER-43). It takes no word, and one is a value like any other.
    pub(super) fn hud_form(&mut self, node: usize, children: &[usize], context: Context) {
        let given = &children[1..];
        let &[picture, text] = given else {
            return self.called_wrong(node, given, Given::Picture, false, context);
        };
        self.children(node, given, context);
        self.out.roles[node] = Role::Hud { picture, text };
    }

    /// Takes the `:font` out of the options of a call, which reads a declaration there: it must be a `Font`, or a hole
    /// where nothing is wrong yet.
    pub(super) fn takes_the_font(&mut self, node: usize, options: &mut Vec<(usize, usize)>) {
        let is_it = |&(word, _): &(usize, usize)| self.leaf(word) == Some(FONT);
        let Some(place) = options.iter().position(is_it) else {
            return;
        };
        let (_, name) = options.remove(place);
        let source = self.leaf(name).unwrap_or_default();
        let devices = &self.out.outside.sources.devices;
        let font = devices.iter().position(|of| of.name == source);
        let font = font.filter(|&of| devices[of].kind.name == "Font");
        self.out.fonts.insert(node, font);
        if self.is_a_hole(name) {
            self.open_at(node, part::LIBRARY);
        } else if font.is_none() {
            self.is_no_source(node, name, source);
        }
    }

    /// What stands in a call but for what stands behind `:font`, which is no expression there either.
    pub(super) fn without_the_font(&self, given: &[usize]) -> Vec<usize> {
        let there = (0..given.len()).filter(|&k| !self.is_a_font(given, k));
        there.map(|k| given[k]).collect()
    }

    /// Whether what a call holds at this place names its font.
    fn is_a_font(&self, given: &[usize], at: usize) -> bool {
        at > 0 && self.leaf(given[at - 1]) == Some(FONT)
    }

    /// The holes that stand where a call names its font: something is missing there too (HOLE-02), though no value.
    pub(super) fn holes_for_a_font(&mut self, given: &[usize]) {
        for at in 0..given.len() {
            if self.is_a_font(given, at) && self.is_a_hole(given[at]) {
                self.out.blanks.insert(given[at]);
            }
        }
    }
}
