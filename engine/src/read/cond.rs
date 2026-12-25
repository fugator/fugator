//! How a `cond` is written (`36-cond`): what stands behind its head, part by part.

use super::Tree;

/// A `cond` that is written as COND-01 says.
pub(crate) struct Cond {
    /// The brackets of its cases, each with its condition and its value; there is one at least.
    pub(crate) cases: Vec<usize>,
    /// The value of the last case, behind `:else`.
    pub(crate) last: usize,
}

impl<'a> Tree<'a> {
    /// The parts behind the head: a word with what stands behind it, anything else alone (COND-05).
    pub(crate) fn parts_of_cond(&self, node: usize) -> Vec<&[usize]> {
        let mut rest = &self.children(node)[1..];
        let mut parts = Vec::new();
        while let Some(&first) = rest.first() {
            let size = 1 + usize::from(self.keyword(first).is_some());
            let (part, behind) = rest.split_at(size.min(rest.len()));
            parts.push(part);
            rest = behind;
        }
        parts
    }

    /// Whether a part is the pair `(condition value)`; a word such as `:else` is no condition.
    pub(crate) fn is_a_case(&self, part: &[usize]) -> bool {
        let pair = self.call_of(part[0]);
        pair.is_some_and(|pair| pair.len() == 2 && self.keyword(pair[0]).is_none())
    }

    /// Whether a part is `:else` with its value.
    pub(crate) fn is_the_last_case(&self, part: &[usize]) -> bool {
        part.len() == 2 && self.leaf(part[0]) == Some(":else")
    }

    /// The same program with each `cond` read as the model does it where that breaks a rule. Behind a word in one that is
    /// wrong, as in `(cond (a) :else (f x))`, the model reads what stands in the call, and not the call (against
    /// FIND-09). Behind a hole in one of the cases it may compare the types of the others with nothing (against TYPE-34).
    pub(crate) fn misread(self) -> Tree<'a> {
        Tree {
            misreads: true,
            ..self
        }
    }

    /// Whether it is read so.
    pub(crate) fn misreads(&self) -> bool {
        self.misreads
    }

    /// The cases of a `cond` that is written as COND-01 says.
    pub(crate) fn cond(&self, node: usize) -> Option<Cond> {
        let parts = self.parts_of_cond(node);
        let (last, cases) = parts.split_last()?;
        let is_one = !cases.is_empty()
            && cases.iter().all(|part| self.is_a_case(part))
            && self.is_the_last_case(last);
        is_one.then(|| Cond {
            cases: cases.iter().map(|part| part[0]).collect(),
            last: last[1],
        })
    }
}
