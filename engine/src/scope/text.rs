//! The functions over text and `format` (`82-text`): what their calls say in the text of the program.

use super::{Context, Role, Walk};
use crate::leaf::{self, Kind};
use crate::text::{self, Text};
use crate::unfinished::Written;

impl Walk<'_, '_> {
    /// Whether a call with this head at `node` is one of those functions, whose arguments the walk reads like
    /// those of an operator.
    pub(super) fn is_of_a_text(&mut self, node: usize, head: &str) -> bool {
        let of = Text::of(head);
        if let Some(of) = of {
            self.out.roles[node] = Role::Text(of);
        }
        of.is_some()
    }

    /// `(format pattern a …)`. The pattern is a string in the text of the program (TEXT-13), and each brace in it
    /// stands in one of the ways of TEXT-14; else nobody knows how many arguments it takes, and each is looked at
    /// for itself.
    pub(super) fn format_form(&mut self, node: usize, children: &[usize], context: Context) {
        let parts = match children.get(1) {
            Some(&pattern) => {
                let written = self.leaf(pattern);
                let written = written.filter(|text| leaf::kind(text) == Kind::String);
                match written.and_then(|text| text::pattern(&leaf::string_of(text))) {
                    Some(parts) => parts,
                    None => {
                        if !self.is_to_come(pattern, Some(Written::String)) {
                            self.found("E-FORM-03", self.line(pattern));
                        }
                        return self.apart(node, &children[1..], context);
                    }
                }
            }
            // Without a pattern it lacks an argument.
            None => Vec::new(),
        };
        self.out.roles[node] = Role::Format(parts);
        self.children(node, &children[1..], context);
    }
}
