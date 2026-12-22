//! A kernel: the steps of one computation that every lane goes through. It says nothing about the
//! text of a program; a later part of the engine builds it from one.

use crate::lanes::Kind;
use crate::wgsl;

/// The steps of a computation, each with the type of its value. The last one is the result.
#[derive(Clone, Debug, Default)]
pub struct Kernel {
    pub(crate) steps: Vec<(What, Kind)>,
    /// The type of each input.
    pub(crate) inputs: Vec<Kind>,
}

/// A step of the kernel that gave it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Step(usize);

#[derive(Clone, Debug)]
pub(crate) enum What {
    /// The value of an input in this lane.
    Input(usize),
    /// WGSL over the steps before.
    Computed(String),
}

impl Kernel {
    pub fn new() -> Kernel {
        Kernel::default()
    }

    /// One more input with values of this type.
    pub fn input(&mut self, kind: Kind) -> Step {
        self.inputs.push(kind);
        self.push(What::Input(self.inputs.len() - 1), kind)
    }

    /// The call of one of the eight operators, by its name in a program, over steps of this kernel;
    /// none where the operator does not take arguments of these types or this number.
    pub fn call(&mut self, head: &str, arguments: &[Step]) -> Option<Step> {
        let kinds: Vec<Kind> = arguments.iter().map(|&Step(k)| self.steps[k].1).collect();
        let names: Vec<String> = arguments.iter().map(|&Step(k)| wgsl::name(k)).collect();
        let (text, kind) = wgsl::operator(head, &kinds, &names)?;
        Some(self.push(What::Computed(text), kind))
    }

    /// The type of the result; none for a kernel without a step.
    pub(crate) fn result(&self) -> Option<Kind> {
        self.steps.last().map(|&(_, kind)| kind)
    }

    fn push(&mut self, what: What, kind: Kind) -> Step {
        self.steps.push((what, kind));
        Step(self.steps.len() - 1)
    }
}
