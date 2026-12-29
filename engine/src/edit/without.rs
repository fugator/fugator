//! Takes a form on the top level out of a program.

use std::ops::Range;

use super::{Change, Refusal, Splice};
use crate::block;
use crate::lexed::{Sort, pieces};
use crate::links::links;
use crate::module::without_fields;
use crate::read;

/// The forms of which no name says who would miss them.
const STAY: [&str; 3] = ["module", "use", "instance"];

/// Takes the form that stands at these bytes out of a program: a definition, an island or a declaration of which nothing
/// else in the program reads a name. What is said beside it goes with it: a comment behind it, and those in the lines
/// directly above, unless the file begins with them.
pub fn without(text: &str, form: &Range<usize>) -> Result<Change, Refusal> {
    if !matches!(block::versions(text), Ok(None)) {
        return Err(Refusal::Several);
    }
    let tree = read::read(text).map_err(|_| Refusal::Unread)?;
    let mut tops = tree.tops().iter().copied();
    let top = tops.find(|&top| tree.nodes()[top].range() == *form);
    let head = top.and_then(|top| tree.head(top)).ok_or(Refusal::Place)?;
    if STAY.contains(&head) {
        return Err(Refusal::Stays(head.to_string()));
    }
    let links = links(text).ok_or(Refusal::Unread)?;
    let is_in = |of: &Range<usize>| form.contains(&of.start);
    let given = links.iter().filter(|link| is_in(&link.to));
    if let Some(link) = given.clone().find(|link| !is_in(&link.at)) {
        return Err(Refusal::Read(text[link.at.clone()].to_string()));
    }
    let names: Vec<&str> = given.map(|link| &text[link.to.clone()]).collect();
    for (_, said) in block::said_in_a_script(text) {
        for (piece, sort) in pieces(said) {
            let word = without_fields(&said[piece]);
            if !matches!(sort, Sort::Comment | Sort::String) && names.contains(&word) {
                return Err(Refusal::Read(word.to_string()));
            }
        }
    }
    let range = with_what_is_said(text, form);
    let gone = Splice {
        range,
        text: String::new(),
    };
    Ok(Change::replacing(text, vec![gone]))
}

/// The bytes of a form with its comments and the end of its line, and with the empty lines behind it, if one stands before it.
fn with_what_is_said(text: &str, form: &Range<usize>) -> Range<usize> {
    let line = |at: usize| text[..at].rfind('\n').map_or(0, |end| end + 1);
    let is_blank = |of: &str| of.trim().is_empty();
    let begins = line(form.start);
    let rest = text[form.end..].split('\n').next().unwrap_or_default();
    let is_said = is_blank(rest) || rest.trim_start().starts_with(';');
    let mut end = form.end;
    if is_said {
        end += rest.len();
    } else {
        end += rest.len() - rest.trim_start().len();
    }
    if !is_blank(&text[begins..form.start]) || !is_said {
        // Something else stands in its line.
        return form.start..end;
    }
    end = (end + 1).min(text.len());
    let mut start = begins;
    while start > 0 {
        let above = line(start - 1);
        let said = &text[above..start];
        if !said.trim_start().starts_with(';') || block::divides(said) {
            break;
        }
        start = above;
    }
    if start == 0
        || text[..start].ends_with('\n') && block::divides(&text[line(start - 1)..start - 1])
    {
        start = begins;
    }
    let is_after_a_blank = start == 0 || is_blank(&text[line(start - 1)..start]);
    while is_after_a_blank && end < text.len() {
        let next = text[end..].split_inclusive('\n').next().unwrap_or_default();
        if !is_blank(next) {
            break;
        }
        end += next.len();
    }
    start..end
}
