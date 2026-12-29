//! Nodes that become a definition of their own, and a call that becomes what its definition says.
//!
//! The gestures behind both know no types (`edit`), so the checker is asked for them, and again whether the program has an
//! error afterwards that it did not have.

use std::collections::BTreeSet;
use std::ops::Range;

use super::hand::{Module, module, written};
use super::{End, Graph, Kind, Node, Wire};
use crate::edit::{self, Beside, Called, Change, Gesture, Place, Refusal, change_at, new_error};
use crate::leaf;
use crate::part::HOLES;
use crate::unfinished::Expected;
use crate::{Finding, Program, Stopped, findings_and_types, findings_of, named, named_or_stops};

/// What comes of nodes that one groups.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Grouped {
    /// It puts in the call that stands for them, under the number 0.
    pub change: Change,
    /// Where in the new text the call has the name that the tool has given the definition.
    pub name: Range<usize>,
    /// What changes beside it.
    pub beside: Vec<Beside>,
}

impl Graph {
    /// Puts these nodes into a definition of their own, and a call of it in their place. What stands in one of them and is not
    /// among them stays outside, under a name that the tool gives it, and goes in by a parameter, as all that they read
    /// from outside. The program is that of the graph.
    pub fn group(&self, program: &Program<'_>, nodes: &[usize]) -> Result<Grouped, Refusal> {
        let nodes: BTreeSet<usize> = nodes.iter().copied().collect();
        let is_one = |&node: &usize| !matches!(self.nodes[node].kind, Kind::Main | Kind::Branch);
        let region = nodes.first().and_then(|&node| self.nodes[node].parent);
        let is_beside = |&node: &usize| self.nodes[node].parent == region;
        if region.is_none() || !nodes.iter().all(|node| is_one(node) && is_beside(node)) {
            return Err(Refusal::Bodies);
        }
        // A node without a name stands in the one that reads it.
        let has_none = |node: &usize| self.nodes[*node].named_at.is_empty();
        let is_in_one = |node: &usize| {
            let reads = |wire: &Wire| match (wire.from, wire.to) {
                (End::Output(from), End::Input(to, _)) => from == *node && nodes.contains(&to),
                _ => false,
            };
            has_none(node) && self.wires.iter().any(reads)
        };
        let tops: Vec<usize> = nodes.iter().copied().filter(|of| !is_in_one(of)).collect();
        // A step of a `sequence` and an effect give nothing that could go in: they go along.
        let can_go_in = |node: &usize| {
            let at = &self.nodes[*node].range;
            module(program.text, at).and_then(|module| {
                let place = module.place(at)?;
                edit::gives_a_value(&program.text[module.range.clone()], &place)
            })
        };
        let mut apart = Vec::new();
        for node in 0..self.nodes.len() {
            let is_one = !nodes.contains(&node) && is_beside(&node) && is_in_one(&node);
            if is_one && can_go_in(&node)? {
                apart.push(node);
            }
        }
        if tops.len() > 1 {
            apart.extend(tops.iter().filter(|node| has_none(node)));
        }
        // What is nested in another one before that.
        apart.sort_by_key(|&node| self.nodes[node].range.end);
        let mut change = Change::none(program.text);
        let now = |change: &Change, node: usize| {
            let of = &self.nodes[node].range;
            change.place_of(of).ok_or(Refusal::Place)
        };
        for node in apart {
            let at = now(&change, node)?;
            let next = written(&change.text, &at, |module| {
                let node = module.place(&at)?;
                Ok(Gesture::Apart { node })
            })?;
            change = change.then(next);
        }
        let places = tops.iter().map(|&node| now(&change, node));
        let places = places.collect::<Result<Vec<_>, _>>()?;
        let of_it = Program {
            text: &change.text,
            ..*program
        };
        let (next, name, others) = grouped(&of_it, &places)?;
        let mut change = change.then(next);
        // Nothing else of the text holds the name.
        let call = change.text.find(&format!("({name}"));
        let call = call.ok_or(Refusal::Place)?;
        let name = call + 1..call + 1 + name.len();
        let call = module(&change.text, &name)?.expression_at(call);
        change.put = vec![(0, call.ok_or(Refusal::Place)?)];
        let mut beside = beside(program, None, &change.text)?;
        beside.extend(others);
        Ok(Grouped {
            change,
            name,
            beside,
        })
    }

    /// Whether a node calls a definition, of which this graph has one with that name.
    pub fn calls_a_definition(&self, node: usize) -> bool {
        let of = &self.nodes[node];
        let is_it = |other: &Node| {
            let name = other.title.strip_prefix("defop ");
            other.kind == Kind::Definition && name == Some(&of.title)
        };
        of.parent.is_some() && self.nodes.iter().any(is_it)
    }

    /// Writes what a definition does in place of a call of it. Where that takes or gives a `Float` that is an `Int` beside
    /// it, `float` makes one of it, so that all comes to the same values. The definition stays.
    pub fn dissolve(
        &self,
        program: &Program<'_>,
        node: usize,
    ) -> Result<(Change, Vec<Beside>), Refusal> {
        let text = program.text;
        let at = &self.nodes[node].range;
        let (of, by) = called(text, at)?;
        let types = Types::of(program, &of, by).ok_or(Refusal::Gives)?;
        let mut change = Change::none(text);
        // What goes to another place, and the type that it is to have there.
        let mut goes = Vec::new();
        let mut is_held = false;
        for (given, (is, needs)) in of.given.iter().zip(types.given) {
            is_held |= given.is_held && is.as_deref().is_none_or(can_be_another);
            let name = || Refusal::Type(text[moved(&given.name, by)].to_string());
            let value = moved(&given.value, by);
            if fits(&text[value.clone()], is.clone(), needs, name)? {
                let is_one = given.is_given && text[value.clone()].starts_with(['(', '[', '{']);
                goes.extend(is.filter(|_| is_one).map(|is| (value, is)));
                continue;
            }
            if !given.is_given {
                // What the signature says goes to every call.
                return Err(wider());
            }
            let at = change.place_of(&value).ok_or(Refusal::Place)?;
            let next = as_a_float(&change.text, &at)?;
            change = change.then(next);
        }
        let (is, gives) = types.result;
        let result = &text[moved(&of.result, by)];
        let is_right = fits(result, is, gives.clone(), || Refusal::Gives)?;
        let now = change.place_of(at).ok_or(Refusal::Place)?;
        let place = change.place_of(&moved(&of.place, by));
        let place = place.ok_or(Refusal::Place)?;
        let next = written(&change.text, &now, |module| {
            let call = module.place(&now)?;
            Ok(Gesture::Dissolve { call })
        })?;
        let stands = next.instead_of(&place).ok_or(Refusal::Place)?;
        change = change.then(next);
        let goes = goes.into_iter();
        let mut goes: Vec<(Range<usize>, String)> = goes
            .filter_map(|(at, of)| Some((change.place_of(&at)?, of)))
            .collect();
        if is_right {
            // A name in the body can be that of a number.
            let is_one = !is_a_literal(&change.text[stands.clone()]);
            goes.extend(gives.filter(|_| is_one).map(|of| (stands, of)));
        } else {
            let next = as_a_float(&change.text, &stands)?;
            goes.retain_mut(|(at, _)| next.place_of(at).map(|now| *at = now).is_some());
            change = change.then(next);
        }
        keep_their_types(program, at, &change)?;
        // Of a call that gives nothing yet nothing can become another value.
        if !of.is_open {
            let text = &change.text;
            have_these_types(&Program { text, ..*program }, goes)?;
        }
        // The definition stays, with the errors that stand in it, and here they stand once more.
        let mut beside = beside(program, Some(&moved(&of.definition, by)), &change.text)?;
        beside.extend(is_held.then_some(Beside::Finite));
        let given = of.given.iter().filter(|given| given.is_given);
        let values = given.map(|given| &text[moved(&given.value, by)]);
        if can_be_missing(program, &moved(&of.call.whole, by), values) {
            beside.push(Beside::Missing);
        }
        Ok((change, beside))
    }
}

/// Refuses where one of these expressions has another type than this one: the numbers in it can be others where something
/// else is needed (NUM-08).
fn have_these_types(
    program: &Program<'_>,
    expressions: Vec<(Range<usize>, String)>,
) -> Result<(), Refusal> {
    if expressions.is_empty() {
        return Ok(());
    }
    let places: Vec<Range<usize>> = expressions.iter().map(|(at, _)| at.clone()).collect();
    let (_, there) = Probes::of(program).types(&places).ok_or(Refusal::Gives)?;
    for ((_, needs), is) in expressions.into_iter().zip(there) {
        let is = is.ok_or(Refusal::Gives)?;
        if is != needs {
            return Err(Refusal::Becomes(is, needs));
        }
    }
    Ok(())
}

/// Refuses where something that stays has another type than before: a number that has a name takes the type which all need
/// that read it, and the signature of the call at these bytes needs none any more (NUM-08).
fn keep_their_types(
    program: &Program<'_>,
    call: &Range<usize>,
    change: &Change,
) -> Result<(), Refusal> {
    let (mut before, mut after) = (Vec::new(), Vec::new());
    for at in module(program.text, call)?.expressions_around(call) {
        if let Some(now) = change.place_of(&at) {
            before.push(at);
            after.push(now);
        }
    }
    let types = |text: &str, places: &[Range<usize>]| {
        let known = Probes::of(&Program { text, ..*program }).types(places);
        Ok(known.ok_or(Refusal::Gives)?.1)
    };
    let was = types(program.text, &before)?;
    let is = types(&change.text, &after)?;
    for (was, is) in was.into_iter().zip(is) {
        if let Some(was) = was.filter(|was| is.as_ref() != Some(was)) {
            return Err(is.map_or(Refusal::Gives, |is| Refusal::Becomes(is, was)));
        }
    }
    Ok(())
}

/// Puts the nodes at these places into a definition, and says its name and what changes beside it.
fn grouped(
    program: &Program<'_>,
    places: &[Range<usize>],
) -> Result<(Change, String, Vec<Beside>), Refusal> {
    let text = program.text;
    let module = module(text, places.first().ok_or(Refusal::Place)?)?;
    let by = module.range.start;
    let nodes = places.iter().map(|at| module.place(at));
    let nodes = nodes.collect::<Result<Vec<Place>, _>>()?;
    let read = edit::read_by_these(&text[module.range.clone()], &nodes)?;
    let (names, call) = (read.names, read.call);
    let mut probes = Probes::of(program);
    probes.stand(moved(&call.whole, by), names.clone());
    let asked = [moved(&call.node, by)];
    let (types, result) = probes.types(&asked).ok_or(Refusal::Gives)?;
    let types = names.into_iter().zip(types.into_iter().flatten());
    let types = types.map(|(name, of)| match of {
        Some(of) => Ok((name, of)),
        None => Err(Refusal::Type(name)),
    });
    let types = types.collect::<Result<Vec<_>, _>>()?;
    let is_held = |(name, of): &(String, String)| read.held.contains(name) && can_be_another(of);
    let finite = types.iter().any(is_held).then_some(Beside::Finite);
    let values = types.iter().map(|(name, _)| &**name);
    let missing = can_be_missing(program, &moved(&call.whole, by), values);
    let beside = finite.into_iter().chain(missing.then_some(Beside::Missing));
    let beside = beside.collect();
    let result = result.into_iter().next().flatten();
    let result = result.ok_or(Refusal::Gives)?;
    let name = free("group", text);
    let gesture = Gesture::Group {
        nodes,
        name: name.clone(),
        types,
        result,
    };
    Ok((change_at(text, places[0].start, &gesture)?, name, beside))
}

/// Whether a value of this type can hold a number that is not finite.
fn can_be_another(of: &str) -> bool {
    !["Int", "Bool", "String", "Keyword"].contains(&of)
}

/// Whether one of these values, which this expression sees, can be missing in a tick (FAIL-38). The checker is asked for the
/// hint on a `catch` that has nothing to catch.
fn can_be_missing<'v>(
    program: &Program<'_>,
    around: &Range<usize>,
    values: impl Iterator<Item = &'v str>,
) -> bool {
    let text = program.text;
    let name = free("probe", text);
    let mut new = format!("{}(let [", &text[..around.start]);
    let mut lines = Vec::new();
    // A number is never missing: where the hint fails there, too, the checker gives none for this program.
    for (number, value) in values.chain(["0"]).enumerate() {
        new += "\n";
        lines.push(1 + new.matches('\n').count());
        new += &format!("{name}-{number} (catch {value})");
    }
    new += &format!("]\n{})", &text[around.clone()]);
    new += &text[around.end..];
    let program = Program {
        text: &new,
        ..*program
    };
    let Some(findings) = findings_of(&program) else {
        return true;
    };
    let has_a_hint = |line: &usize| {
        let there = |of: &&Finding| usize::try_from(of.line) == Ok(*line);
        let mut there = findings.iter().filter(there);
        there.any(|of| of.code == "W-HINWEIS-31")
    };
    lines.last().is_some_and(has_a_hint) && !lines.iter().all(has_a_hint)
}

/// The first of these names with a number that no word of the text holds.
fn free(name: &str, text: &str) -> String {
    let names = (1..).map(|k| format!("{name}{k}"));
    let mut names = names.filter(|of| !text.contains(of));
    names.next().expect("numbers do not end")
}

fn moved(range: &Range<usize>, by: usize) -> Range<usize> {
    range.start + by..range.end + by
}

/// The call that stands at these bytes, in bytes of its module, and where that begins.
fn called(text: &str, at: &Range<usize>) -> Result<(Called, usize), Refusal> {
    let module: Module<'_> = module(text, at)?;
    let of = edit::called(&text[module.range.clone()], &module.place(at)?)?;
    Ok((of, module.range.start))
}

/// Makes a `Float` of the `Int` that an expression gives.
fn as_a_float(text: &str, at: &Range<usize>) -> Result<Change, Refusal> {
    written(text, at, |module| {
        Ok(Gesture::Insert {
            at: module.place(at)?,
            node: "(float _)".to_string(),
            hole: 0,
        })
    })
}

/// Whether an expression has the type that is needed where it stands; else it is an `Int` for a `Float`. A number gets a
/// point where it needs one (`Gesture::Dissolve`).
fn fits(
    text: &str,
    is: Option<String>,
    needs: Option<String>,
    unknown: impl Fn() -> Refusal,
) -> Result<bool, Refusal> {
    if text == "_" {
        return Ok(true);
    }
    let (is, needs) = is.zip(needs).ok_or_else(unknown)?;
    let is_wider = is == "Int" && needs == "Float";
    if is == needs || is_wider && leaf::kind(text) == leaf::Kind::Number {
        return Ok(true);
    }
    is_wider.then_some(false).ok_or(Refusal::Becomes(is, needs))
}

fn wider() -> Refusal {
    Refusal::Becomes("Int".to_string(), "Float".to_string())
}

/// Whether it is a number, a hole or another value of one word, and no name and no expression of several words.
fn is_a_literal(text: &str) -> bool {
    let is_a_name = matches!(leaf::kind(text), leaf::Kind::Name | leaf::Kind::FieldPath);
    !is_a_name && !text.starts_with(['(', '[', '{'])
}

/// What the checker knows of what goes into a call and comes out of it: the type that something has, and the one that is
/// needed there.
struct Types {
    /// Of each parameter that has a value.
    given: Vec<(Option<String>, Option<String>)>,
    /// Of what the body gives.
    result: (Option<String>, Option<String>),
}

impl Types {
    fn of(program: &Program<'_>, of: &Called, by: usize) -> Option<Types> {
        let words = |at: &Range<usize>| program.text[moved(at, by)].to_string();
        let mut inside = Vec::new();
        for given in &of.given {
            inside.push(words(&given.name));
            if !given.is_given {
                inside.push(words(&given.value));
            }
        }
        let mut probes = Probes::of(program);
        probes.stand(moved(&of.result, by), inside);
        let mut there = vec![moved(&of.call.node, by), moved(&of.result, by)];
        let given = of.given.iter().filter(|given| given.is_given);
        there.extend(given.map(|given| moved(&given.value, by)));
        let (inside, there) = probes.types(&there)?;
        let mut inside = inside.into_iter().flatten();
        let mut there = there.into_iter();
        let (gives, is) = (there.next()?, there.next()?);
        // Each call says anew what a type variable is.
        let known = |of: Option<String>, there: &Option<String>| match of {
            Some(of) if has_a_variable(&of) => there.clone(),
            of => of,
        };
        let mut given = Vec::new();
        for of in &of.given {
            let needs = inside.next()?;
            let is = match of.is_given {
                true => there.next()?,
                false => inside.next()?,
            };
            let needs = known(needs, &is);
            given.push((is, needs));
        }
        Some(Types {
            given,
            result: (known(is, &gives), gives),
        })
    }
}

/// Whether a type holds a variable, which has a small first letter (TYPE-08).
fn has_a_variable(of: &str) -> bool {
    let mut words = of.split(|c: char| !c.is_alphanumeric() && c != '-');
    words.any(|word| word.starts_with(char::is_lowercase))
}

/// Expressions that are put into a program only to ask the checker for their types.
struct Probes<'p> {
    program: Program<'p>,
    /// Around which expressions of the text they stand.
    around: Vec<(Range<usize>, Vec<String>)>,
}

/// Of each some that are put in, and of each that stood there; none where the checker does not know it.
type Known = (Vec<Vec<Option<String>>>, Vec<Option<String>>);

impl<'p> Probes<'p> {
    fn of(program: &Program<'p>) -> Probes<'p> {
        Probes {
            program: *program,
            around: Vec::new(),
        }
    }

    /// Puts these in where this expression stands, which sees the same names.
    fn stand(&mut self, around: Range<usize>, expressions: Vec<String>) {
        self.around.push((around, expressions));
    }

    /// The types of those that were put in, for each place in which some were, and of these that stood there before; none
    /// where the engine cannot say all of the program.
    fn types(&self, there: &[Range<usize>]) -> Option<Known> {
        let text = self.program.text;
        let name = free("probe", text);
        let mut order: Vec<usize> = (0..self.around.len()).collect();
        order.sort_by_key(|&k| self.around[k].0.start);
        let (mut new, mut at) = (String::new(), 0);
        let mut places = vec![Vec::new(); order.len()];
        // Where in the old text a piece begins, and where in the new one.
        let mut pieces = vec![(0, 0)];
        for k in order {
            let (around, expressions) = &self.around[k];
            new += &text[at..around.start];
            new += "(let [";
            for (number, of) in expressions.iter().enumerate() {
                new += &format!("{name}-{number} ");
                places[k].push(new.len()..new.len() + of.len());
                new += &format!("{of} ");
            }
            new += "] ";
            pieces.push((around.start, new.len()));
            new += &text[around.clone()];
            new.push(')');
            at = around.end;
            pieces.push((at, new.len()));
        }
        new += &text[at..];
        let now = |of: &Range<usize>| {
            let piece = pieces.partition_point(|(old, _)| *old <= of.start) - 1;
            let (old, new) = pieces[piece];
            of.start - old + new..of.end - old + new
        };
        let asked = places
            .iter()
            .flatten()
            .cloned()
            .chain(there.iter().map(now));
        let asked = asked.map(|of| module(&new, &of).ok()?.computed_at(&of));
        let asked = asked.collect::<Option<Vec<_>>>()?;
        let mut types = Vec::new();
        let program = Program {
            text: &new,
            ..self.program
        };
        findings_and_types(&program, |_| (asked, &mut types))?;
        let mut types = types.into_iter().map(|of| match of?.taken {
            Expected::Type(of) if !of.contains('?') => Some(of),
            _ => None,
        });
        let places = places.iter();
        let alone = places.map(|of| types.by_ref().take(of.len()).collect());
        let alone = alone.collect();
        Some((alone, types.collect()))
    }
}

/// What changes beside a gesture, by which these bytes of the text stand there twice; refused where the checker finds an
/// error that was not there.
fn beside(
    of: &Program<'_>,
    twice: Option<&Range<usize>>,
    new: &str,
) -> Result<Vec<Beside>, Refusal> {
    let text = of.text;
    let line = |at: usize| 1 + text[..at].matches('\n').count();
    let twice = twice.map(|of| line(of.start)..=line(of.end));
    let after = named_or_stops(&Program { text: new, ..*of });
    let is_twice = |of: &&Finding| {
        let line = usize::try_from(of.line).unwrap_or_default();
        twice.as_ref().is_some_and(|twice| twice.contains(&line))
    };
    let Some(before) = named(of) else {
        return Ok(vec![Beside::Unknown]);
    };
    let stops = |why: &Stopped| Refusal::Stops(why.said());
    let after = after.map_err(|why| stops(&why))?;
    let again = before.errors().filter(is_twice);
    if let Some(of) = new_error(before.errors().chain(again), &after) {
        return Err(Refusal::Finds(of.code.clone()));
    }
    match (&before.open, &after.open) {
        (None, Some(why)) if why.reason == HOLES => return Ok(vec![Beside::Unknown]),
        (None, Some(why)) => return Err(stops(why)),
        _ => {}
    }
    let is_other = before.places != after.places;
    Ok(is_other.then_some(Beside::Random).into_iter().collect())
}
