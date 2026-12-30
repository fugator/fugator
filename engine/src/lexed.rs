//! The pieces of a text by what they are, also of one that nobody can read just now, as while somebody types it. Who
//! shows the text gives each its colour by that.

use std::ops::Range;

use crate::leaf::{self, Initial, Kind, initial};
use crate::read::{is_in_an_atom, is_space};

/// What a piece is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sort {
    /// From a `;` to the end of its line.
    Comment,
    String,
    /// A number or what else is written as a value of its own, such as `true`, `12:30` or `_`.
    Value,
    /// A word that begins with `:`.
    Keyword,
    /// The first word behind an opening bracket `(`.
    Head,
    /// A name that begins with a capital, as that of a type.
    Capital,
    /// Any other word.
    Name,
    /// A bracket, one character.
    Bracket,
}

/// Whether a piece is a name, wherever that stands.
pub fn is_a_name(sort: Sort) -> bool {
    matches!(sort, Sort::Capital | Sort::Head | Sort::Name)
}

/// The pieces of a text in their order, with their bytes. White space is none. A string without its end is one up to the
/// end of its line, so that it does not take what is behind it as long as it is typed.
pub fn pieces(text: &str) -> Vec<(Range<usize>, Sort)> {
    let mut found = Vec::new();
    let mut at = 0;
    let mut is_head = false;
    while let Some(c) = text[at..].chars().next() {
        let rest = &text[at..];
        let line = || rest.lines().next().map_or(0, str::len);
        let (long, sort) = match c {
            c if is_space(c) => {
                at += c.len_utf8();
                continue;
            }
            ';' => (line(), Sort::Comment),
            '(' | ')' | '[' | ']' | '{' | '}' => (1, Sort::Bracket),
            '"' => (string(rest).unwrap_or_else(line), Sort::String),
            _ => {
                let long = rest.find(|c| !is_in_an_atom(c)).unwrap_or(rest.len());
                let word = &rest[..long];
                let sort = match leaf::kind(word) {
                    Kind::Keyword => Sort::Keyword,
                    Kind::Name | Kind::FieldPath if is_head => Sort::Head,
                    Kind::Name | Kind::FieldPath if initial(word) == Initial::Capital => {
                        Sort::Capital
                    }
                    Kind::Name | Kind::FieldPath => Sort::Name,
                    _ => Sort::Value,
                };
                (long, sort)
            }
        };
        is_head = c == '(' || (is_head && sort == Sort::Comment);
        found.push((at..at + long, sort));
        at += long;
    }
    found
}

/// Whether a word can have this sign in it.
pub fn is_in_a_word(c: char) -> bool {
    is_in_an_atom(c)
}

/// How long the string is with which a text begins; none where it has no end.
fn string(text: &str) -> Option<usize> {
    let mut is_escaped = true;
    let end = text.char_indices().find(|&(_, c)| {
        let is_end = c == '"' && !is_escaped;
        is_escaped = c == '\\' && !is_escaped;
        is_end
    });
    end.map(|(at, _)| at + 1)
}

/// The bracket that belongs to the one at this byte, by the pieces of the text, whatever kind it is; none where none
/// stands there or it has no other one.
pub fn partner(text: &str, pieces: &[(Range<usize>, Sort)], at: usize) -> Option<usize> {
    let own = pieces.partition_point(|(of, _)| of.start < at);
    let is_open = |of: &Range<usize>| matches!(&text[of.clone()], "(" | "[" | "{");
    let (range, _) = pieces.get(own).filter(|of| of.0.start == at)?;
    let is_bracket = |of: &&(Range<usize>, Sort)| of.1 == Sort::Bracket;
    let mut depth = 0_usize;
    let mut ends = |(of, _): &(Range<usize>, Sort), opens: bool| {
        match is_open(of) == opens {
            true => depth += 1,
            false => depth -= 1,
        }
        depth == 0
    };
    let brackets = || pieces.iter().filter(is_bracket);
    let found = match is_open(range) {
        _ if !is_bracket(&&pieces[own]) => None,
        true => brackets()
            .skip_while(|of| of.0.start < at)
            .find(|of| ends(of, true)),
        false => brackets()
            .rev()
            .skip_while(|of| of.0.start > at)
            .find(|of| ends(of, false)),
    };
    found.map(|of| of.0.start)
}

#[cfg(test)]
mod tests {
    use super::{Sort, partner, pieces};
    use crate::read::{comments, is_space, read};

    const TEXT: &str = "\
; Ein Kopf mit \"Wort\" und (Klammer
(defop hell [(x Float) :um (um Float :default 0.1)] -> Float ; dahinter
  (* x um 2 -3.5 12:30 2026-12-27 _ true)) ;
(let [wort \"eins \\\" ; (zwei \\\\\" (Punkt x y) {a 1}
      ä (; vor dem Kopf
         sin p.uv.x)] ; \"
  [wort ä])
\"über
zwei Zeilen\"";

    /// What can be read has the same leaves and comments, and nothing else but brackets and white space.
    #[test]
    fn a_text_that_can_be_read_falls_into_its_leaves() {
        for text in [TEXT, &TEXT.replace('\n', "\r\n")] {
            let tree = read(text).unwrap();
            let pieces = pieces(text);
            let of = |is_one: &dyn Fn(Sort) -> bool| -> Vec<_> {
                let found = pieces.iter().filter(|of| is_one(of.1));
                found.map(|of| of.0.clone()).collect()
            };
            let leaves = (0..tree.size()).filter(|&node| tree.leaf(node).is_some());
            let leaves: Vec<_> = leaves.map(|node| tree.nodes()[node].range()).collect();
            let is_leaf = |of| !matches!(of, Sort::Bracket | Sort::Comment);
            assert_eq!(of(&is_leaf), leaves);
            assert_eq!(of(&|of| of == Sort::Comment), comments(text, &tree));
            for node in (0..tree.size()).filter(|&node| tree.leaf(node).is_none()) {
                let range = tree.nodes()[node].range();
                let (open, close) = (range.start, range.end - 1);
                assert_eq!(partner(text, &pieces, open), Some(close));
                assert_eq!(partner(text, &pieces, close), Some(open));
            }
        }
    }

    /// Wherever a text ends or begins, as while one types it, its pieces follow one another, and between them is only white
    /// space.
    #[test]
    fn a_text_that_cannot_be_read_has_its_pieces_too() {
        for (cut, _) in TEXT.char_indices() {
            for text in [&TEXT[..cut], &TEXT[cut..]] {
                let mut at = 0;
                let pieces = pieces(text);
                for (range, sort) in &pieces {
                    assert!(at <= range.start && range.start < range.end, "{text}");
                    assert!(text[at..range.start].chars().all(is_space), "{text}");
                    if *sort == Sort::Bracket {
                        let other = partner(text, &pieces, range.start);
                        let back = other.and_then(|at| partner(text, &pieces, at));
                        assert!(other.is_none() || back == Some(range.start), "{text}");
                    }
                    at = range.end;
                }
                assert!(text[at..].chars().all(is_space), "{text}");
            }
        }
    }
}
