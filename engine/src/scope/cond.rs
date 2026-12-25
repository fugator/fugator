//! `cond` (`36-cond`): one that is written as COND-01 says stands for the `if` that [`Tree::rewritten`] writes out, any
//! other has its findings (COND-05).

use super::{Context, KERN_FORMS, Role, Scoped, Walk};
use crate::read::{Item, Tree};

/// The cases of a `cond` that lie side by side, read from the `if` it stands for (COND-04); of an `if` that stands for
/// itself its two branches.
#[derive(Clone, Debug)]
pub(crate) struct Cases {
    /// The condition of each but the last.
    pub(crate) conditions: Vec<usize>,
    /// The value of each, one more.
    pub(crate) values: Vec<usize>,
}

impl Cases {
    /// The value of the last case, which holds where no condition does.
    pub(crate) fn last(&self) -> usize {
        self.values[self.conditions.len()]
    }
}

impl Scoped {
    /// The cases of a `cond` from this `if` on.
    pub(crate) fn cases(&self, tree: &Tree<'_>, node: usize) -> Cases {
        let mut out = Cases {
            conditions: Vec::new(),
            values: Vec::new(),
        };
        let mut at = node;
        while let Role::If {
            condition,
            then,
            otherwise,
        } = self.roles[at]
        {
            out.conditions.push(condition);
            out.values.push(then);
            if !tree.goes_on(otherwise) {
                out.values.push(otherwise);
                break;
            }
            at = otherwise;
        }
        out
    }
}

impl Walk<'_, '_> {
    /// `(cond (condition value) … :else value)` (COND-01).
    pub(super) fn cond_form(&mut self, node: usize, context: Context) {
        let tree = self.tree;
        if let Some(cond) = tree.cond(node) {
            let cases = cond.cases.iter().flat_map(|&case| tree.children(case));
            let parts: Vec<usize> = cases.copied().chain([cond.last]).collect();
            return self.rewrite(node, &parts, context);
        }
        let parts = tree.parts_of_cond(node);
        let last = parts.iter().position(|part| tree.is_the_last_case(part));
        let (before, behind) = match last {
            Some(last) => (&parts[..last], &parts[last + 1..]),
            None => (&parts[..], &[][..]),
        };
        // What is no pair, and what stands behind the last case.
        let wrong = before.iter().filter(|part| !tree.is_a_case(part));
        for part in wrong.chain(behind) {
            self.found("E-FORM-03", self.line(part[0]));
        }
        // A case is missing: the last one, or every other.
        if last.is_none() || !before.iter().any(|part| tree.is_a_case(part)) {
            self.found("E-FORM-03", self.line(node));
        }
        let parts = self.expressions_in_cond(node);
        self.apart(node, &parts, context);
    }

    /// The expressions in a `cond` that is not written as it must be (FIND-09): those of each case, and what stands in
    /// a bracket that is no case. Its first name is none of them, for it may be the head of a call; but a form of the
    /// language is one as a whole, for its condition may be missing (COND-05), and so is what stands behind a word: there
    /// the model reads another thing ([`Tree::misread`]).
    pub(super) fn expressions_in_cond(&mut self, node: usize) -> Vec<usize> {
        let tree = self.tree;
        let mut out = Vec::new();
        for part in tree.parts_of_cond(node) {
            let is_a_case = tree.is_a_case(part);
            for &item in part {
                let Item::Seq { children, .. } = &tree.nodes()[item].item else {
                    out.push(item);
                    continue;
                };
                let is_behind_a_word = item != part[0];
                // `for-each` is a form, too, which only may be a stage of a chain.
                let is_a_form = tree
                    .head(item)
                    .is_some_and(|head| head == "for-each" || KERN_FORMS.contains(&head));
                if is_behind_a_word && !is_a_form {
                    self.out.misread.get_or_insert(item);
                }
                if !is_a_case && is_a_form || is_behind_a_word && !tree.misreads() {
                    out.push(item);
                } else if !is_a_case
                    && tree
                        .call_of(item)
                        .is_some_and(|of| self.name(of[0]).is_some())
                {
                    out.extend(&children[1..]);
                } else {
                    out.extend(children);
                }
            }
        }
        out.retain(|&part| tree.keyword(part).is_none());
        out
    }
}
