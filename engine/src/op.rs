//! The eight operators of `docs/spec/20-expressions.md`, "Operatoren", and how many arguments each
//! takes; beside them the names of the library that are called like one (`library.rs`).

use crate::library::Head;

/// An operator, by the name at the head of its call.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Op {
    /// `+`
    Add,
    /// `-`, of one argument or more
    Subtract,
    /// `*`
    Multiply,
    /// `/`
    Divide,
    /// `mod`
    Modulo,
    /// `<`
    Less,
    /// `=`
    Equal,
    /// `not`
    Not,
    /// A name of the library.
    Library(Head),
}

impl Op {
    /// The operator this name calls, where no binding of the program hides it.
    pub fn of(head: &str) -> Option<Op> {
        Some(match head {
            "+" => Op::Add,
            "-" => Op::Subtract,
            "*" => Op::Multiply,
            "/" => Op::Divide,
            "mod" => Op::Modulo,
            "<" => Op::Less,
            "=" => Op::Equal,
            "not" => Op::Not,
            _ => return Head::of(head).map(Op::Library),
        })
    }

    /// Whether the operator takes this many arguments: `+`, `*` and `/` two or more (LIB-03), `-`
    /// one or more (LIB-07), `mod`, `<` and `=` two, `not` one, as ADR-0088 sets them "Beim
    /// Eintrag" and the prose of LIB-03 quotes. Another number is `E-AUFRUF-01` (DEFOP-34).
    pub(crate) fn takes(self, count: usize) -> bool {
        match self {
            Op::Add | Op::Multiply | Op::Divide => count >= 2,
            Op::Subtract => count >= 1,
            Op::Modulo | Op::Less | Op::Equal => count == 2,
            Op::Not => count == 1,
            Op::Library(head) => head.takes(count),
        }
    }

    /// Whether what it gives is a `Bool`, whatever its arguments are (NUM-06, NUM-07).
    pub(crate) fn gives_a_bool(self) -> bool {
        matches!(self, Op::Less | Op::Equal | Op::Not)
    }
}
