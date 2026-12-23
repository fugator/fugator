//! `send`, `emit`, `output`, `(nothing)` and `when` (`62-effects`): what they take, and the type of an
//! output of `main` (PORT-34).

use std::collections::{HashMap, HashSet};

use super::types::Type;
use super::{Checker, Given, LINE_OF_A_FINDING, NUMBER_OF_FINDINGS, Node, UNSEEN, span, within};
use crate::effect::{Goal, head_of, target_of};
use crate::read::Item;
use crate::scope::{Declared, Role};

/// The reason to stop where a program sends a function: no rule says what shows of it.
const FUNCTION_SENT: &str = "function as a message";

/// What the checker keeps of the messages of a program.
#[derive(Default)]
pub(super) struct Sent<'a> {
    /// What the messages to each output of `main` have in common (PORT-34).
    outputs: HashMap<&'a str, Node>,
    /// The outputs with a finding after which no rule says what the others give.
    unclear: HashSet<&'a str>,
    /// The type of each message, by the expression that is sent.
    messages: Vec<(usize, Given)>,
}

impl Checker<'_, '_> {
    /// An expression of the type `Unit` over these parts.
    fn unit_over(&self, parts: &[usize]) -> Node {
        let mut node = Node {
            given: Given::Typed(Type::Unit),
            ..UNSEEN
        };
        for &part in parts {
            node.take(self.known[part]);
        }
        node
    }

    /// `(nothing)` or an effect: its type is `Unit` (EFFECT-03, EFFECT-19), whatever stands in it.
    pub(super) fn check_act(&mut self, id: usize) -> Node {
        let tree = self.tree;
        let Item::Seq { children, .. } = &tree.nodes()[id].item else {
            // The `(nothing)` of a `when` (EFFECT-18).
            return self.unit_over(&[]);
        };
        let line = self.line(id);
        if let Role::Send { value, goal } = self.scoped.roles[id] {
            self.message(id, value, goal);
            return self.unit_over(&[value]);
        }
        let args = &children[1..];
        let takes = match head_of(tree, id) {
            Some("nothing") => 0,
            Some("emit") => 1,
            Some("when") => 2,
            _ => args.len(),
        };
        if args.len() != takes {
            self.fault("E-AUFRUF-01", line);
            if args.iter().any(|&k| self.line(k) != line) {
                self.unstated(LINE_OF_A_FINDING);
            }
            // Whether what stands where a condition should is a finding here, too, no rule says.
            let mut types = args.iter().take(2).zip([Type::Bool, Type::Unit]);
            if takes == 2
                && types.any(|(&k, wanted)| {
                    let of = self.now(self.known[k].given).any_type();
                    of.is_some_and(|of| of != wanted)
                })
            {
                self.unstated(NUMBER_OF_FINDINGS);
            }
        }
        self.unit_over(args)
    }

    /// `(when c k)`: `c` is a `Bool` and `k` an effect (EFFECT-18); each finding stands in the
    /// line of what it is about.
    pub(super) fn check_when(&mut self, condition: usize, effect: usize) -> Node {
        for (part, declared) in [(condition, Declared::Bool), (effect, Declared::Unit)] {
            let (line, of) = (self.line(part), self.known[part]);
            if of.tainted {
                self.unstated(NUMBER_OF_FINDINGS);
            }
            let wanted = self.declared(&declared);
            self.expected(line, of, wanted, within(of.names, line));
        }
        self.unit_over(&[condition, effect])
    }

    /// An output of `main` has the type of the first message to it; the others are compared with
    /// it (PORT-34).
    fn message(&mut self, id: usize, value: usize, goal: Goal) {
        let of = self.known[value];
        if of.tainted {
            self.unstated(NUMBER_OF_FINDINGS);
        }
        // An island sends what its port takes; a tick sees that.
        if matches!(goal, Goal::Own(_)) {
            return;
        }
        self.sent.messages.push((value, of.given));
        let main = matches!(goal, Goal::Main(_));
        let Some(target) = target_of(self.tree, id).filter(|_| main) else {
            return;
        };
        let Some(&before) = self.sent.outputs.get(target) else {
            self.sent.outputs.insert(target, of);
            return;
        };
        // What follows from the first finding, no rule says.
        if self.sent.unclear.contains(target) {
            self.unstated(NUMBER_OF_FINDINGS);
            return;
        }
        let line = self.line(id);
        let findings = (self.faults.len(), self.torn.len());
        let holds = Node {
            given: Given::Typed(Type::Bool),
            ..UNSEEN
        };
        let given = self.condition(line, holds, before, of, true);
        let names = span(before.names, of.names);
        if (self.faults.len(), self.torn.len()) != findings {
            // Where a name is sent, the model gives the finding in the line of a use of it.
            if self.line(value) != line || !within(names, line) {
                self.unstated(LINE_OF_A_FINDING);
            }
            let number =
                |of: Node| matches!(of.given.any_type(), Some(Type::Number(_) | Type::Var(_)));
            if names.is_some() || number(before) || number(of) {
                self.sent.unclear.insert(target);
            }
            return;
        }
        let both = Node {
            given,
            anchor: before.anchor.or(of.anchor),
            names,
            outer: before.outer.min(of.outer),
            pointed: before.pointed || of.pointed,
            ..before
        };
        self.sent.outputs.insert(target, both);
    }

    /// The reason to stop where a message is a function.
    pub(super) fn functions_sent(&mut self) -> Option<&'static str> {
        let messages = self.sent.messages.clone();
        let mut functions = messages.into_iter().filter(|&(_, of)| {
            let of = self.now(of).any_type();
            of.is_some_and(|of| self.types.is_function(of))
        });
        functions.next().map(|_| FUNCTION_SENT)
    }

    /// The messages that are values on the GPU, by the expression that is sent.
    pub(super) fn sent_from_the_gpu(&mut self) -> Vec<usize> {
        let mut messages = std::mem::take(&mut self.sent.messages);
        messages.retain(|&(_, of)| self.is_on_the_gpu(of));
        messages.into_iter().map(|(value, _)| value).collect()
    }
}
