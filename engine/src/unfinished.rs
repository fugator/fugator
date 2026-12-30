//! What is unfinished in a program (`88-failure`, HOLE-02): each hole with what its place expects, and each `match` and
//! each `xfade` with the cases that it has no branch for (MATCH-06, FADE-12). None of it is an error or a hint: what does
//! not need a value from there computes.

use std::fmt;

use crate::{Program, apart, block, check, module, part, read_as_far, resolved};

/// Something in a program that is not there yet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unfinished {
    /// The line of the program, counted from 1.
    pub line: u32,
    pub what: Lacking,
}

/// What is not there.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Lacking {
    /// An expression: a hole stands in its place, which expects this.
    Expression(Expected),
    /// The operator of a call: a hole stands at its head (HOLE-03), and the place of the call expects this.
    Operator(Expected),
    /// A part of a declaration that is no expression, such as its name or the number behind `:port`.
    Field,
    /// Branches of a form with patterns.
    Branches {
        /// `match` or `xfade`.
        form: String,
        /// A pattern for each case that no branch fits.
        cases: Vec<String>,
    },
}

/// What the place of a hole expects.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Expected {
    /// Nothing says which type: any fits.
    Anything,
    /// An expression of this type, as a program writes it, with a `?` for each part of which nothing says what it is.
    Type(String),
    /// Something that must stand in the text of the program (HOLE-05).
    Written(Written),
    /// The size of an island, with two axes (RASTER-67).
    Size,
    /// The checker does not come to it, as in a method of an interface that does not exist.
    Unknown,
    /// The engine does not say it, for this reason.
    Unsaid(String),
}

/// What a call wants written in the text of the program.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Written {
    Int,
    Float,
    String,
    /// The name of a type.
    Type,
    /// One of a few words, such as `:wrap`.
    Word,
}

impl fmt::Display for Lacking {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Lacking::Expression(of) => write!(out, "_, {of}"),
            Lacking::Operator(of) => write!(out, "_ at the head of a call, for the call {of}"),
            Lacking::Field => write!(out, "_, a part of a declaration"),
            Lacking::Branches { form, cases } => write!(out, "{form} lacks {}", cases.join(", ")),
        }
    }
}

impl fmt::Display for Expected {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        let written = match self {
            Expected::Anything => return write!(out, "expected: any type"),
            Expected::Type(of) => return write!(out, "expected: {of}"),
            Expected::Unsaid(why) => {
                return write!(
                    out,
                    "of which the engine does not say what is expected: {why}"
                );
            }
            Expected::Size => return write!(out, "expected: a size with two axes"),
            Expected::Unknown => return write!(out, "at which the engine does not look"),
            Expected::Written(Written::Int) => "an Int",
            Expected::Written(Written::Float) => "a Float",
            Expected::Written(Written::String) => "a String",
            Expected::Written(Written::Type) => "the name of a type",
            Expected::Written(Written::Word) => "a word",
        };
        write!(out, "expected: {written} written in the text")
    }
}

/// What is unfinished in each version of a program, by its line; or why the engine cannot say it. Of a version that
/// cannot be read there is nothing to say: that is a finding.
pub fn unfinished(program: &Program<'_>) -> Result<Vec<Unfinished>, String> {
    let mut found = match block::versions(program.text) {
        Err((_, reason)) => return Err(reason.to_string()),
        Ok(None) => of_a_version(program.text, program)?,
        Ok(Some(block::Versions { texts, .. })) => {
            let each = texts.iter().map(|text| of_a_version(text, program));
            each.collect::<Result<Vec<_>, _>>()?.concat()
        }
    };
    found.sort_by_key(|of| of.line);
    Ok(found)
}

fn of_a_version(text: &str, program: &Program<'_>) -> Result<Vec<Unfinished>, &'static str> {
    let Ok(tree) = read_as_far(text)? else {
        return Ok(Vec::new());
    };
    let pairs = apart::Names::of(&tree);
    let tree = tree.with_pairs_apart(&pairs);
    let written = module::read(text, &tree, None)?;
    let (tree, scoped) = resolved(written.tree(&tree), &written.modules, program.size)?;
    // Of a part of the language that the engine does not know yet it does not know the holes either.
    let is_unknown = |&reason: &&str| reason != part::FAULT || scoped.misreads_an_interface;
    match scoped.unstated.filter(is_unknown) {
        Some(reason) => Err(reason),
        None => check::unfinished(&tree, &scoped),
    }
}
