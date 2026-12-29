//! What is unfinished in a program, as `check` lists it (HOLE-02): each hole with the type that its place expects, and
//! each case for which a form with patterns has no branch (MATCH-06, FADE-12).
//!
//! For the findings a hole may be of any type, and what stands beside it stays open with it (TYPE-06, TYPE-35). For the
//! list the checker looks at the program once more: there a hole takes the type that its place expects, as a `raise` does
//! (FAIL-16), and nothing is left to the expression that is still to come.

use std::collections::{BTreeMap, HashMap};

use super::matching::MOST_LOOKED_AT;
use super::types::{Name, Type, Types};
use super::{Checker, Fault, LARGE_TYPES, Loops};
use crate::leaf::{self, Kind};
use crate::module::without_a_number;
use crate::part::FAULT;
use crate::port::Owner;
use crate::read::Tree;
use crate::scope::{Declared, Role, Scoped};
use crate::unfinished::{Expected, Lacking, Unfinished, Written};

/// How deep and how long a type may be that the engine writes out.
const DEEPEST: usize = 64;
const LONGEST: usize = 4096;

/// How many patterns inside one another the engine follows to the cases that none fits.
const DEEPEST_PATTERN: usize = 256;

/// What such a look finds.
#[derive(Default)]
pub(super) struct Listed {
    /// The type of each hole, and of each call with one at its head (HOLE-03).
    pub(super) holes: HashMap<usize, Type>,
    /// For each form with patterns that lacks a branch a pattern for each case that none fits; none where the engine does
    /// not follow them to their end.
    cases: BTreeMap<usize, Option<Vec<String>>>,
    /// The expressions of which one asks for the type.
    asked: Vec<usize>,
    /// Of those among them whose type stays open in the first round what the program says of it. In the next one a cell
    /// brings the type that the checker has taken for its start value.
    open: HashMap<usize, Expected>,
}

impl Listed {
    /// What the next round begins with.
    pub(super) fn anew(self) -> Listed {
        Listed {
            asked: self.asked,
            open: self.open,
            ..Listed::default()
        }
    }
}

/// What is unfinished in a program, the holes first, in the order of the text; or why the engine cannot say it.
pub(crate) fn unfinished(
    tree: &Tree<'_>,
    scoped: &Scoped,
) -> Result<Vec<Unfinished>, &'static str> {
    let reads_main = scoped.outside.reads.iter().any(|read| {
        let of = read.output.map(|of| scoped.outside.outputs[of].owner);
        of == Some(Owner::Main)
    });
    let look = |fault: Option<(Fault, Loops)>| {
        let anew = || match &fault {
            Some((fault, there)) => Checker::other_look(tree, scoped, *fault, there.clone()),
            None => Checker::new(tree, scoped, None, Types::new(), HashMap::new()),
        };
        // The outputs of `main` whose type the sends leave open to the findings are so here, too.
        let before = reads_main.then(|| anew().rounds());
        let checker = Checker {
            listed: Some(Listed::default()),
            open_outputs: before.and_then(|of| of.open_outputs),
            ..anew()
        };
        let mut checker = checker.rounds();
        let listed = checker.listed.take().unwrap_or_default();
        (checker, listed)
    };
    let (checker, listed) = look(None);
    if checker.types.is_large() {
        return Err(LARGE_TYPES);
    }
    let fields = scoped.blank_fields.difference(&scoped.blanks);
    let fields = fields.map(|&hole| match checker.is_passed_over(hole) {
        true => (hole, checker.missing_at(hole, &listed.holes)),
        false => (hole, Lacking::Field),
    });
    let holes = scoped.blanks.iter();
    let mut holes: Vec<(usize, Lacking)> = holes
        .map(|&hole| (hole, checker.missing_at(hole, &listed.holes)))
        .chain(fields)
        .collect();
    // Where a fault of the model makes a difference to what a place expects, the engine does not say it.
    for (fault, loops) in checker.felt.clone() {
        let (other, others) = look(Some((fault, loops)));
        if other.types.is_large() || others.cases != listed.cases {
            return Err(FAULT);
        }
        for (hole, what) in &mut holes {
            let is_the_same =
                *what == Lacking::Field || *what == other.missing_at(*hole, &others.holes);
            if !is_the_same {
                *what = Lacking::Expression(Expected::Unsaid(FAULT.to_string()));
            }
        }
    }
    holes.sort_by_key(|of| of.0);
    let holes = holes.into_iter().map(|(hole, what)| Unfinished {
        line: checker.line(hole),
        what,
    });
    let mut found: Vec<Unfinished> = holes.collect();
    for (form, cases) in listed.cases {
        let name = tree.head(form).unwrap_or_default();
        found.push(Unfinished {
            line: checker.line(form),
            what: Lacking::Branches {
                form: name.to_string(),
                cases: cases.ok_or(LARGE_TYPES)?,
            },
        });
    }
    Ok(found)
}

/// What the checker knows of an expression: of a hole what its place expects, of any other its type.
pub(crate) struct TypeAt {
    /// Where the program leaves it open, as with `(* 2.0 _)`, this is the one of several that the checker takes.
    pub(crate) taken: Expected,
    /// What the program says of it.
    pub(crate) said: Expected,
}

/// What the checker knows of these expressions.
pub(crate) fn types_at(tree: &Tree<'_>, scoped: &Scoped, nodes: &[usize]) -> Vec<TypeAt> {
    let checker = Checker {
        listed: Some(Listed {
            asked: nodes.to_vec(),
            ..Listed::default()
        }),
        ..Checker::new(tree, scoped, None, Types::new(), HashMap::new())
    };
    let mut checker = checker.rounds();
    let Listed { holes, open, .. } = checker.listed.take().unwrap_or_default();
    let is_large = checker.types.is_large();
    let at = |&node: &usize| {
        let taken = match checker.missing_at(node, &holes) {
            _ if is_large => Expected::Unsaid(LARGE_TYPES.to_string()),
            Lacking::Expression(of) if scoped.blanks.contains(&node) => of,
            _ => checker.expected(checker.typ(node)),
        };
        TypeAt {
            said: open.get(&node).unwrap_or(&taken).clone(),
            taken,
        }
    };
    nodes.iter().map(at).collect()
}

impl Checker<'_, '_> {
    /// Notes the types that are still open where all that reads an expression has said what it takes. A number of which
    /// one does not know whether it is an `Int` or a `Float` is none of them.
    pub(super) fn note_what_is_open(&mut self) {
        let asked = self.listed.as_ref().map(|of| of.asked.clone());
        for node in asked.unwrap_or_default() {
            let of = self.typ(node);
            if self.types.open_but_numbers(of).is_empty() {
                continue;
            }
            let expected = self.expected(of);
            if let Some(listed) = &mut self.listed {
                listed.open.entry(node).or_insert(expected);
            }
        }
    }

    /// What is missing where this `_` stands, with the types of the holes.
    fn missing_at(&self, hole: usize, types: &HashMap<usize, Type>) -> Lacking {
        let tree = self.tree;
        if let Some(wanted) = self.wanted_in_the_text(hole) {
            return Lacking::Expression(Expected::Written(wanted));
        }
        if self.is_passed_over(hole) {
            return Lacking::Expression(Expected::Unsaid(FAULT.to_string()));
        }
        let expected = |node: usize| {
            let of = types.get(&node);
            of.map_or(Expected::Anything, |&of| self.expected(of))
        };
        if let Some(call) = tree.headed_by(hole) {
            // The model says that of the calls alone that its checker comes to, not in a method of an interface that it does not
            // know.
            return match types.contains_key(&call) {
                true => Lacking::Operator(expected(call)),
                false => Lacking::Operator(Expected::Unsaid(FAULT.to_string())),
            };
        }
        // An argument of a call with a hole at its head may be of any type (HOLE-03). The model says of it what the place of
        // the call expects.
        let around = tree.parent(hole).and_then(|call| tree.head(call));
        if around.is_some_and(|head| leaf::kind(head) == Kind::Blank) {
            return Lacking::Expression(Expected::Unsaid(FAULT.to_string()));
        }
        Lacking::Expression(expected(hole))
    }

    /// Whether it stands behind `:resize` (RASTER-70) or behind `:size` at the head of an island (RASTER-67). There the
    /// checker of the model does not look at the types, and says that any fits.
    fn is_passed_over(&self, hole: usize) -> bool {
        let scoped = self.scoped;
        let sizes = scoped.outside.islands.iter().filter_map(|of| of.size);
        let mut unseen = scoped.resizes.values().copied().chain(sizes);
        unseen.any(|of| (of..scoped.ends[of]).contains(&hole))
    }

    /// What the call around a hole wants written in its place in the text (HOLE-05), also where the call is not written as
    /// its chapter says; none where it takes any expression there, and where the program binds its name itself.
    fn wanted_in_the_text(&self, hole: usize) -> Option<Written> {
        let tree = self.tree;
        let call = tree.parent(hole)?;
        let role = &self.scoped.roles[call];
        let is_broken = matches!(
            role,
            Role::Apart(_) | Role::Miscalled { .. } | Role::Prev { .. }
        );
        if !is_broken && !self.scoped.unfinished.contains(&call) {
            return None;
        }
        let parts = tree.call_of(call)?;
        let place = parts.iter().position(|&part| part == hole)?;
        let option = tree.keyword(parts[place.checked_sub(1)?]);
        Some(match (tree.head(call)?, place, option) {
            ("every" | "pulse-every", 1, _)
            | ("pulse-every", _, Some(":phase"))
            | ("history", _, Some(":depth"))
            | ("readback", _, Some(":delay")) => Written::Int,
            ("delay", _, Some(":max")) => Written::Float,
            ("delay", 2, _) if parts.iter().all(|&k| tree.leaf(k) != Some(":max")) => {
                Written::Float
            }
            ("format", 1, _) | ("format-time", 2, _) => Written::String,
            ("pool", 1, _) => Written::Type,
            ("port" | "control", _, Some(":read"))
            | ("pool", _, Some(":domain" | ":overflow"))
            | ("at" | "texel" | "sample", _, Some(":edge"))
            | ("sample", _, Some(":filter")) => Written::Word,
            _ => return None,
        })
    }

    fn expected(&self, of: Type) -> Expected {
        if self.types.name(of).is_none_or(|name| name == Name::Any) {
            return Expected::Anything;
        }
        let mut out = String::new();
        match self.write_type(of, 0, &mut out) {
            Some(()) => Expected::Type(out),
            None => Expected::Unsaid(LARGE_TYPES.to_string()),
        }
    }

    /// Writes a type as a program does, with a `?` for what nothing says of it; none where that gets too long.
    fn write_type(&self, of: Type, depth: usize, out: &mut String) -> Option<()> {
        if depth > DEEPEST || out.len() > LONGEST {
            return None;
        }
        let types = &self.types;
        let Some(name) = types.name(of) else {
            // It may be a raster of these texels, or it is a list or events with these elements.
            if let Some(texel) = types.open_texel(of) {
                return self.write_type(texel, depth + 1, out);
            }
            match types.open_elements(of) {
                Some(element) => return self.write_with("List", &[element], depth, out),
                None => out.push('?'),
            }
            return Some(());
        };
        let args = types.args(of);
        let word = match name {
            Name::Function => {
                let (result, params) = args.split_last()?;
                out.push_str("(Fn [");
                self.write_types(params, depth, out)?;
                out.push_str("] ");
                self.write_type(*result, depth + 1, out)?;
                out.push(')');
                return Some(());
            }
            Name::Defined(of) => without_a_number(&self.scoped.types[of].names.name),
            Name::Rigid(of) => self.scoped.variables[of].name.as_str().into(),
            name => name.word().into(),
        };
        if args.is_empty() {
            out.push_str(&word);
            return Some(());
        }
        self.write_with(&word, args, depth, out)
    }

    fn write_with(&self, word: &str, args: &[Type], depth: usize, out: &mut String) -> Option<()> {
        out.push('(');
        out.push_str(word);
        out.push(' ');
        self.write_types(args, depth, out)?;
        out.push(')');
        Some(())
    }

    fn write_types(&self, types: &[Type], depth: usize, out: &mut String) -> Option<()> {
        for (k, &of) in types.iter().enumerate() {
            if k > 0 {
                out.push(' ');
            }
            self.write_type(of, depth + 1, out)?;
        }
        Some(())
    }

    /// Notes the cases of a value of this type that none of the patterns of a form fits, if this look is for the list.
    pub(super) fn list_cases(&mut self, form: usize, patterns: &[usize], of: &Declared) {
        if self.listed.is_none() || self.is_trying() {
            return;
        }
        let rows = patterns.iter().map(|&of| vec![self.case_at(of)]).collect();
        let mut looked_at = 0;
        let cases = self.uncovered(rows, std::slice::from_ref(of), &[], &mut looked_at);
        let cases = cases.map(|rows| rows.into_iter().flatten().collect());
        if let Some(listed) = &mut self.listed {
            listed.cases.insert(form, cases);
        }
    }

    /// The values of these types that no row of patterns fits, column by column, as patterns; none where that takes too
    /// long to tell. A name and `_` fit every value of their type, and so each part of each of its cases. Without rows, an
    /// enum that is met again on the way down stands for all of its values.
    fn uncovered(
        &self,
        rows: Vec<Vec<Option<usize>>>,
        types: &[Declared],
        met: &[usize],
        looked_at: &mut usize,
    ) -> Option<Vec<Vec<String>>> {
        *looked_at += 1 + rows.len() * types.len() + met.len();
        if *looked_at > MOST_LOOKED_AT || met.len() > DEEPEST_PATTERN {
            return None;
        }
        let any = |count: usize| vec!["_".to_string(); count];
        let Some((first, others)) = types.split_first() else {
            return Some(if rows.is_empty() {
                vec![Vec::new()]
            } else {
                Vec::new()
            });
        };
        let is_any = |row: &&Vec<Option<usize>>| row[0].is_none();
        let all_are = !rows.is_empty() && rows.iter().all(|row| is_any(&row));
        let Some(of) = self.enum_of(first).filter(|_| !all_are) else {
            let rows = rows.iter().filter(is_any).map(|row| row[1..].to_vec());
            let found = self.uncovered(rows.collect(), others, met, looked_at)?;
            let found = found.into_iter().map(|row| [any(1), row].concat());
            return Some(found.collect());
        };
        if rows.is_empty() && met.contains(&of) {
            return Some(vec![any(types.len())]);
        }
        let met = [met, &[of]].concat();
        let mut found = Vec::new();
        let names = &self.scoped.types[of].names.parts;
        for (number, payload) in self.payloads(first, of).iter().enumerate() {
            // One that is defined twice (E-NAME-02) is one case.
            if names[..number].contains(&names[number]) {
                continue;
            }
            let fitting = rows.iter().filter_map(|row| {
                let mut parts = match row[0] {
                    None => vec![None; payload.len()],
                    Some(node) => self.cases_in(node, (of, number), payload.len())?,
                };
                parts.extend(&row[1..]);
                Some(parts)
            });
            let types: Vec<Declared> = payload.iter().chain(others).cloned().collect();
            let name = without_a_number(&names[number]);
            for row in self.uncovered(fitting.collect(), &types, &met, looked_at)? {
                let (parts, others) = row.split_at(payload.len());
                let mut words = vec![name.as_ref()];
                words.extend(parts.iter().map(String::as_str));
                let case = format!("({})", words.join(" "));
                found.push([&[case], others].concat());
            }
        }
        let is_whole = rows.is_empty() && !found.is_empty();
        Some(if is_whole {
            vec![any(types.len())]
        } else {
            found
        })
    }
}
