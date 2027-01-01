//! What each gesture cuts out of the text and puts into it.

use std::collections::{BTreeSet, HashMap};
use std::ops::Range;

use super::draft::{Draft, Key, Piece, in_a_let, words};
use super::{Change, Gesture, Input, Own, Place, Refusal};
use crate::block;
use crate::leaf::{self, Initial, Kind};
use crate::meaning::{Home, Meaning, Meanings, Slot, before_the_point, defines_an_operator};
use crate::module;
use crate::read::{self, Tree};
use crate::scope::CORE_FORMS;

/// Writes a gesture into a text.
pub(super) fn written(own: &Own<'_>, gesture: &Gesture) -> Result<Change, Refusal> {
    let tree = alone(own.text)?;
    let meanings = Meanings::among(&tree, &own.brought);
    let write = |takes_along: bool| {
        let mut draft = Draft::new(own, &meanings);
        draft.takes_along = takes_along;
        draft.gesture(gesture)?;
        draft.change()
    };
    match write(true) {
        // Around another expression a name would mean something else there, so the `let` stays where it is.
        Err(Refusal::Taken(_)) if matches!(gesture, Gesture::Delete { .. }) => write(false),
        written => written,
    }
}

/// What nodes read from outside, in the order they read it, and in whose place a call of a definition with them would stand.
pub(crate) struct ReadByThese {
    pub(crate) names: Vec<String>,
    /// Those of them of which only these nodes read the last value, and others the value.
    pub(crate) held: Vec<String>,
    pub(crate) call: Stands,
}

pub(crate) fn read_by_these(own: &Own<'_>, nodes: &[Place]) -> Result<ReadByThese, Refusal> {
    let tree = alone(own.text)?;
    let meanings = Meanings::among(&tree, &own.brought);
    let mut draft = Draft::new(own, &meanings);
    let of = draft.selected(nodes)?;
    let names = of.names.into_iter().map(|(name, _)| name);
    Ok(ReadByThese {
        names: names.collect(),
        held: of.held,
        call: draft.stands(of.node),
    })
}

/// Where a node stands, in bytes of the text.
pub(crate) struct Stands {
    pub(crate) node: Range<usize>,
    /// The expression in which it is, for something that can only stand around a whole one: of a stage the chain.
    pub(crate) whole: Range<usize>,
}

/// A call of a definition of the same text, for who has to know the types of what goes in and comes out. All are bytes of
/// the text.
pub(crate) struct Called {
    pub(crate) call: Stands,
    /// The definition.
    pub(crate) definition: Range<usize>,
    /// What stands for the call, once it is dissolved, stands here now.
    pub(crate) place: Range<usize>,
    /// The parameters that have a value, in the order of the signature.
    pub(crate) given: Vec<Given>,
    /// Whether one has none, or a hole, so that the call gives nothing yet.
    pub(crate) is_open: bool,
    /// The expression in the body that gives the value.
    pub(crate) result: Range<usize>,
}

/// What a parameter gets.
pub(crate) struct Given {
    /// The name of the parameter.
    pub(crate) name: Range<usize>,
    /// The expression, or the stage that gives it.
    pub(crate) value: Range<usize>,
    /// Whether the call gives it, and not the definition.
    pub(crate) is_given: bool,
    /// Whether it is a name at which only the definition looks back, by its parameter, and others read the value.
    pub(crate) is_held: bool,
}

/// What the call at this place gives the definition that it calls, and what that gives.
pub(crate) fn called(own: &Own<'_>, place: &Place) -> Result<Called, Refusal> {
    let tree = alone(own.text)?;
    let meanings = Meanings::among(&tree, &own.brought);
    let draft = Draft::new(own, &meanings);
    let call = draft.call(place)?;
    let (definition, body) = draft.definition_of(call)?;
    let given = draft.parameters(call, definition)?;
    let is_a_hole = |value: &Value| {
        let (Value::Given(node) | Value::Default(node)) = value;
        draft.tree.leaf(*node) == Some("_")
    };
    let is_open = |(_, _, value): &(_, _, Option<Value>)| value.as_ref().is_none_or(is_a_hole);
    let is_open = given.iter().any(is_open);
    let given = given.into_iter();
    let given = given.filter_map(|(binder, _, value)| {
        let (value, is_given) = match value? {
            Value::Given(value) => (value, true),
            Value::Default(value) => (value, false),
        };
        Some(Given {
            name: draft.range(binder),
            value: draft.range(value),
            is_given,
            is_held: is_given && draft.is_held(value, call, &draft.readers(binder)),
        })
    });
    Ok(Called {
        call: draft.stands(call),
        definition: draft.range(definition),
        place: draft.place_of_the_value(call),
        given: given.collect(),
        is_open,
        result: draft.range(body[body.len() - 1]),
    })
}

/// Whether the node at this place can stand outside of the one that reads it under a name: it gives a value, is neither an
/// effect nor a step of a `sequence`, no `xfade` reads its weights, no `prev` holds it over a `:reset`, and the name would
/// not stand in the same place.
pub(crate) fn can_have_a_name(own: &Own<'_>, place: &Place) -> Result<bool, Refusal> {
    let tree = alone(own.text)?;
    let meanings = Meanings::among(&tree, &own.brought);
    let draft = Draft::new(own, &meanings);
    let node = draft.whole(draft.expression(place)?);
    let is_weighed = draft.is_faded(node) && draft.reads_weights(node);
    let is_there = match draft.home(node) {
        Some(Home::Body { first, last }) => first == node && last == node,
        _ => false,
    };
    let is_held = is_there || draft.is_held_over_a_reset(node);
    Ok(!is_weighed && !is_held && !draft.is_an_effect(node) && !draft.gives_a_step(node))
}

/// What stands for a parameter: an expression of the call, or the default of the signature.
#[derive(Clone, Copy)]
enum Value {
    Given(usize),
    Default(usize),
}

/// A parameter, its type, and what it gets from a call; none where that leaves it open.
type Parameter = (usize, Option<usize>, Option<Value>);

/// Nodes that are to become a definition.
struct Selected {
    body: Vec<Piece>,
    /// The node that the call replaces.
    node: usize,
    /// The names that they read from outside, in the order they read them.
    names: Vec<(String, Key)>,
    /// Those of them of which only they read the last value, and others the value.
    held: Vec<String>,
}

/// Reads a text that is one module in one version.
pub(super) fn alone(text: &str) -> Result<Tree<'_>, Refusal> {
    let tree = read::read(text).map_err(|_| Refusal::Unread)?;
    let several = |line: &str| line.trim_start().starts_with(";; ===");
    if !block::separators(text).is_empty() || text.lines().any(several) {
        return Err(Refusal::Several);
    }
    Ok(tree)
}

/// The one expression of a text that a gesture brings along.
pub(super) fn one(text: &str) -> Result<Tree<'_>, Refusal> {
    let tree = read::read(text).ok().filter(|tree| tree.tops().len() == 1);
    tree.ok_or_else(|| Refusal::Text(text.to_string()))
}

/// A piece of new text that is one expression, without what stands around it.
fn typed(text: &str) -> Result<Piece, Refusal> {
    let tree = one(text)?;
    Ok(Piece::new(tree.nodes()[0].written()))
}

/// Whether a text can be a name that something binds.
pub(super) fn name(text: &str) -> Result<&str, Refusal> {
    let tree = one(text).map_err(|_| Refusal::Name(text.to_string()))?;
    let is_a_name = tree.leaf(0) == Some(text) && leaf::kind(text) == Kind::Name;
    // MOD: a name with `/` is one of another module. LET-10: a core form is never bound.
    let bound = is_a_name && !text.contains('/') && !CORE_FORMS.contains(&text);
    bound
        .then_some(text)
        .ok_or_else(|| Refusal::Name(text.to_string()))
}

/// Whether a text can be the name of a `defop` (DEFOP-12).
pub(super) fn name_of_a_definition(text: &str) -> Result<&str, Refusal> {
    let fits = leaf::initial(name(text)?) == Initial::Small && !text.starts_with("def");
    fits.then_some(text)
        .ok_or_else(|| Refusal::Name(text.to_string()))
}

/// The name that a form on the top level gives something, and whether it is that of a definition
/// (REC-14) or of an island or a declaration (MOD-15).
pub(crate) fn declared<'t>(tree: &Tree<'t>, top: usize) -> Option<(bool, &'t str)> {
    let head = tree.head(top)?;
    let defines =
        defines_an_operator(head) || matches!(head, "defrecord" | "defenum" | "definterface");
    let name = tree.name(*tree.children(top).get(1)?)?;
    (defines || head == "defisland" || declares(head)).then_some((defines, name))
}

/// Whether a form with this head on the top level declares something, as a control or a device (MOD-15).
pub(super) fn declares(head: &str) -> bool {
    module::declares(head) && !matches!(head, "Save" | "Keep" | "Moved")
}

impl Draft<'_, '_> {
    fn gesture(&mut self, gesture: &Gesture) -> Result<(), Refusal> {
        match gesture {
            Gesture::Set { input, text } => self.set(input, text),
            // The value stands there already, or goes back in where it was.
            Gesture::Connect { from, to } | Gesture::Move { at: from, to }
                if *to == Input::At(from.clone()) =>
            {
                Ok(())
            }
            Gesture::Connect { from, to } => {
                let wire = self.source(from, self.reader(to)?)?;
                self.put(to, wire)
            }
            Gesture::Move { at, to } => {
                let (node, reader) = (self.expression(at).ok(), self.reader(to)?);
                let wire = match node.filter(|&node| self.is_a_name(node)) {
                    // Also where it is all that another name stands for, which has a hole then.
                    Some(name) if self.value_for(name, reader) == name => {
                        self.name_as_a_wire(name, reader)?
                    }
                    _ => self.source(at, reader)?,
                };
                self.put(&Input::At(at.clone()), vec![Piece::new("_")])?;
                self.put(to, wire)
            }
            Gesture::Back { from, to, start } => {
                let mut wire = self.source(from, None)?;
                wire.insert(0, Piece::new("(prev "));
                wire.extend([Piece::new(" "), typed(start)?, Piece::new(")")]);
                self.put(to, wire)
            }
            Gesture::Disconnect { at } => self.put(&Input::At(at.clone()), vec![Piece::new("_")]),
            Gesture::Add { at, name, node } => {
                self.add(at, name.as_deref(), node, vec![typed(node)?])
            }
            Gesture::Grow {
                from,
                at,
                node,
                hole,
            } => self.grow(from, at, node, *hole),
            Gesture::Insert { at, node, hole } => self.insert(at, node, *hole),
            Gesture::Delete { node, through } => self.delete(node, *through),
            Gesture::Name { node, name } => self.rename(node, name),
            Gesture::Unname { node } => self.unname(node),
            Gesture::Pass { node } => self.pass(node),
            // What a wire from it would read is what it needs.
            Gesture::Apart { node } => self.source(node, None).map(drop),
            Gesture::Copy { node } => self.copy(node),
            Gesture::Parameter {
                definition,
                name,
                of,
                default,
            } => self.parameter(definition, name, of, default),
            Gesture::Group {
                nodes,
                name,
                types,
                result,
            } => self.group(nodes, name, types, result),
            Gesture::Dissolve { call } => self.dissolve(call),
            Gesture::Declare { text } => self.declare(text),
            Gesture::Remark { node, text } => self.remark(node, text),
        }
    }

    // Places.

    fn node(&self, place: &Place) -> Result<usize, Refusal> {
        self.tree.at(place).ok_or(Refusal::Place)
    }

    /// The expression at a place; at the name of a binding its value.
    pub(super) fn expression(&self, place: &Place) -> Result<usize, Refusal> {
        let node = self.node(place)?;
        if let Some((form, number)) = self.binding_of(node) {
            return Ok(self.pairs(form)[number].1);
        }
        let is_one = self.meanings.is_an_expression(node);
        is_one.then_some(node).ok_or(Refusal::Place)
    }

    /// A call at a place.
    fn call(&self, place: &Place) -> Result<usize, Refusal> {
        let node = self.expression(place)?;
        self.is_a_node(node).then_some(node).ok_or(Refusal::Place)
    }

    /// The leaves that mean the name bound here.
    fn readers(&self, binder: usize) -> Vec<usize> {
        let means =
            |&node: &usize| node != binder && self.meanings.means(node) == Meaning::Bound(binder);
        (0..self.tree.size()).filter(means).collect()
    }

    /// The leaves that mean a name of this binding, be it one or those of a pair.
    fn readers_of(&self, binding: usize) -> Vec<usize> {
        let names = self.meanings.names_in(binding);
        names.flat_map(|name| self.readers(name)).collect()
    }

    /// Where a leaf holds the name itself, without what stands behind its point.
    fn first_part(&self, node: usize) -> Range<usize> {
        let range = self.range(node);
        let length = before_the_point(&self.text[range.clone()]).len();
        range.start..range.start + length
    }

    /// A name or a field path as a wire: what it is known by is the name before its point. One that nothing binds is a
    /// copy, which may not mean anything else where it goes in.
    fn read_again(&self, node: usize) -> Piece {
        let range = self.range(node);
        match self.meanings.means(node) {
            Meaning::Bound(binder) => {
                Piece::Name(self.text[range].to_string(), self.range(binder).start)
            }
            _ => Piece::Copy(range, Vec::new()),
        }
    }

    // Wires.

    /// The node with this input, where that needs the value of this tick, so that the binding it reads comes before it.
    fn reader(&self, to: &Input) -> Result<Option<usize>, Refusal> {
        let (Input::At(end) | Input::Named { node: end, .. } | Input::Extra { node: end, .. }) = to;
        let node = self.node(end)?;
        // LET-03: a `prev` looks back at a later name, too.
        let is_back = matches!(to, Input::At(_)) && self.meanings.slot(node) == Slot::Back;
        Ok((!is_back).then_some(node))
    }

    /// What a wire from a node writes at its end; it gives the node a name where it has none. Where the node is said in
    /// which the end is, the binding is put before the one that reads it.
    fn source(&mut self, from: &Place, to: Option<usize>) -> Result<Vec<Piece>, Refusal> {
        let place = self.node(from)?;
        let node = match self.meanings.slot(place) {
            Slot::Binder => match self.binding_of(place) {
                Some((form, number)) => self.value_for(self.pairs(form)[number].1, to),
                // A parameter, an element, a name in a pattern or one that takes a pair apart.
                None => {
                    if let Some(to) = to
                        && let Some((form, number)) = self.binding_with(place)
                    {
                        self.before_its_reader(form, Some(number), place, to);
                    }
                    return Ok(vec![self.read_again(place)]);
                }
            },
            // What a `prev` looks back at is read here in this tick.
            Slot::Back if self.tree.leaf(place).map(leaf::kind) == Some(Kind::Name) => place,
            _ => self.whole(self.value_for(self.expression(from)?, to)),
        };
        let bound = self.meanings.slot(node) == Slot::Bound;
        if !bound && self.is_a_name(node) {
            return self.name_as_a_wire(node, to);
        }
        if !bound && self.is_faded(node) && self.reads_weights(node) {
            return Err(Refusal::Fades);
        }
        // STEP-03: as a value it stands only where the `sequence` takes it, such as in a binding.
        if self.gives_a_step(node) {
            return Err(Refusal::Step);
        }
        let (name, key) = self.name(node, None, None)?;
        if let Some(to) = to
            && let Some(Home::Let { form, binding }) = self.home(node)
        {
            self.before_its_reader(form, bound.then_some(binding), node, to);
        }
        Ok(vec![Piece::Name(name, key)])
    }

    /// Whether a name or a field path stands there.
    fn is_a_name(&self, node: usize) -> bool {
        let kind = self.tree.leaf(node).map(leaf::kind);
        matches!(kind, Some(Kind::Name | Kind::FieldPath))
    }

    /// What a name that stands somewhere writes at another end.
    fn name_as_a_wire(&mut self, node: usize, to: Option<usize>) -> Result<Vec<Piece>, Refusal> {
        if let Some(to) = to
            && let Meaning::Bound(binder) = self.meanings.means(node)
            && let Some((form, number)) = self.binding_with(binder)
        {
            self.before_its_reader(form, Some(number), node, to);
        }
        Ok(vec![self.read_again(node)])
    }

    /// Puts a binding, and those it needs, before the one in which the node stands that will read it. Where
    /// it needs that one itself, the wire closes a circle, and nothing is moved: the checker shows
    /// it (CYCLE-01). `number` is the binding of the node, where it has one of its own.
    fn before_its_reader(&mut self, form: usize, number: Option<usize>, node: usize, to: usize) {
        let Some(reader) = self.binding_around(form, to) else {
            return;
        };
        let mut needs = BTreeSet::new();
        let mut todo = Vec::new();
        match number {
            Some(number) if number < reader => return,
            Some(number) => {
                needs.insert(number);
                todo.push(self.pairs(form)[number].1);
            }
            None => todo.push(node),
        }
        while let Some(node) = todo.pop() {
            for leaf in node..self.tree.end(node) {
                // LET-03: a `prev` looks back at a later name, too.
                if self.meanings.slot(leaf) != Slot::Back
                    && let Meaning::Bound(binder) = self.meanings.means(leaf)
                    && let Some((own, number)) = self.binding_with(binder)
                    && own == form
                    && number >= reader
                    && needs.insert(number)
                {
                    todo.push(self.pairs(form)[number].1);
                }
            }
        }
        if needs.contains(&reader) {
            return;
        }
        let needs: Vec<usize> = needs.into_iter().collect();
        self.pull(form, &needs, reader);
        self.hoist_to(form, reader);
    }

    /// The binding of a `let` within which a node stands; none in its body and outside of it.
    fn binding_around(&self, form: usize, mut node: usize) -> Option<usize> {
        let vector = self.tree.children(form)[1];
        while let Some(around) = self.tree.around(node) {
            if around == vector {
                let number = self.tree.number(node) / 2;
                return (number < self.pairs(form).len()).then_some(number);
            }
            node = around;
        }
        None
    }

    /// Writes pieces at an input. What was nested there stays as a node that nobody reads, but for a step.
    fn put(&mut self, input: &Input, pieces: Vec<Piece>) -> Result<(), Refusal> {
        let Some(node) = self.there(input)? else {
            return self.append(input, pieces);
        };
        let node = self.whole(node);
        if self.meanings.slot(node) == Slot::Bound && self.is_a_node(node) {
            // The value of a name is the node itself, not an input of one.
            return Err(Refusal::Place);
        }
        if self.meanings.slot(node) == Slot::Back {
            // LET-03: nothing else than a name can stand there.
            let is_a_name = |text: &str| text == "_" || leaf::kind(text) == Kind::Name;
            let text = match &pieces[..] {
                [Piece::Name(text, _) | Piece::New(text)] => text,
                [Piece::Copy(range, _)] => &self.text[range.clone()],
                _ => return Err(Refusal::Place),
            };
            if !is_a_name(text) {
                return Err(Refusal::Name(text.to_string()));
            }
        }
        if self.stands_as_a_step(node) {
            // What a wire brings is none.
            return Err(Refusal::Step);
        }
        if self.gives_a_step(node) {
            // That waits for what a `match` or a condition asks, and has a place only in the `sequence` (STEP-05): only what
            // it reads stays.
            let nested = self.tree.call_of(node).map(<[usize]>::to_vec);
            self.leave(&nested.unwrap_or_default(), self.meanings.home(node))?;
            self.cut(self.wire(node), pieces);
        } else if self.holds_a_node(node) || self.got_a_name(node) {
            self.name(node, None, Some(pieces))?;
        } else {
            self.cut(self.wire(node), pieces);
        }
        Ok(())
    }

    fn set(&mut self, input: &Input, text: &str) -> Result<(), Refusal> {
        let piece = typed(text)?;
        if let Input::At(place) = input {
            let node = self.node(place)?;
            let is_a_word = self.meanings.slot(node) == Slot::Head && one(text)?.leaf(0).is_some();
            if !is_a_word && !self.meanings.is_an_expression(node) {
                return Err(Refusal::Place);
            }
            self.cut(self.range(node), vec![piece]);
            return Ok(());
        }
        match self.there(input)? {
            Some(node) => self.cut(self.wire(node), vec![piece]),
            None => self.append(input, vec![piece])?,
        }
        Ok(())
    }

    /// The expression at an input; none where the input is not written yet.
    fn there(&self, input: &Input) -> Result<Option<usize>, Refusal> {
        match input {
            Input::At(place) => {
                let node = self.node(place)?;
                let is_one =
                    self.meanings.is_an_expression(node) || self.meanings.slot(node) == Slot::Back;
                is_one.then_some(Some(node)).ok_or(Refusal::Place)
            }
            Input::Named { node, word } => {
                if leaf::kind(word) != Kind::Keyword || one(word)?.leaf(0) != Some(word) {
                    return Err(Refusal::Text(word.clone()));
                }
                let children = self.tree.children(self.call(node)?);
                let named = children
                    .iter()
                    .position(|&k| self.tree.leaf(k) == Some(word));
                let given = named.map(|k| children.get(k + 1).copied().ok_or(Refusal::Place));
                given.transpose()
            }
            Input::Extra { node, number } => {
                let count = self.tree.children(self.call(node)?).len();
                match (1..=count).contains(number) {
                    true => Ok(None),
                    false => Err(Refusal::Place),
                }
            }
        }
    }

    /// Writes pieces at an input that is not written yet.
    fn append(&mut self, input: &Input, mut pieces: Vec<Piece>) -> Result<(), Refusal> {
        let (node, number, word) = match input {
            Input::At(_) => return Err(Refusal::Place),
            Input::Named { node, word } => (node, None, Some(word)),
            Input::Extra { node, number } => (node, Some(*number), None),
        };
        let children = self.tree.children(self.call(node)?);
        if let Some(&next) = number.and_then(|number| children.get(number)) {
            let at = self.range(next).start;
            pieces.push(Piece::new(" "));
            self.cut(at..at, pieces);
            return Ok(());
        }
        let at = self.range(children[children.len() - 1]).end;
        pieces.insert(
            0,
            Piece::new(word.map_or(" ".to_string(), |word| format!(" {word} "))),
        );
        self.cut(at..at, pieces);
        Ok(())
    }

    // Nodes.

    /// A new node of this text, which goes into it as these pieces.
    fn add(
        &mut self,
        at: &Place,
        wanted: Option<&str>,
        text: &str,
        pieces: Vec<Piece>,
    ) -> Result<(), Refusal> {
        let new = one(text)?;
        self.words.extend(words(&new));
        let home = self.home_at(at)?;
        let body = self.in_the_body_of(home)?;
        if self.will_do_something(text, body) {
            if wanted.is_some() {
                return Err(Refusal::Effect);
            }
            return self.act(body, false, pieces);
        }
        // A node that nobody reads yet comes last: it can read all the others.
        let home = match home {
            Home::Let { form, .. } => Home::Let {
                form,
                binding: self.pairs(form).len(),
            },
            home => home,
        };
        let name = match wanted {
            Some(wanted) => name(wanted)?.to_string(),
            None => self.name_for(&new, 0),
        };
        let key = self.key();
        self.bind(home, Piece::Name(name, key), pieces)
    }

    /// The bytes of the hole with this number in a new node that sees what this one sees, where a wire goes in, and what it is
    /// there. A node that is nothing but a hole has none.
    fn hole(
        &self,
        text: &str,
        tree: &Tree<'_>,
        number: usize,
        from: usize,
    ) -> Result<(Range<usize>, usize), Refusal> {
        let wrong = || Refusal::Text(text.to_string());
        let within = in_a_let(text);
        let within = read::read(&within).map_err(|_| wrong())?;
        let meanings = self.meanings.coming_in(&within, self.brought, Some(from));
        let first = within.size() - tree.size();
        let is_one = |&k: &usize| tree.leaf(k) == Some("_") && meanings.is_an_expression(first + k);
        let hole = (1..tree.size()).filter(is_one).nth(number);
        let hole = hole.ok_or_else(wrong)?;
        Ok((tree.nodes()[hole].range(), hole))
    }

    fn grow(&mut self, from: &Place, at: &Place, text: &str, number: usize) -> Result<(), Refusal> {
        let new = one(text)?;
        // What it reads is bound before the body in which it goes.
        let reader = self.in_the_body_of(self.home_at(at)?)?;
        let (at_hole, _) = self.hole(text, &new, number, reader)?;
        let own = new.nodes()[0].range();
        self.words.extend(words(&new));
        let mut pieces = vec![Piece::new(&text[own.start..at_hole.start])];
        pieces.extend(self.source(from, Some(reader))?);
        pieces.push(Piece::new(&text[at_hole.end..own.end]));
        self.add(at, None, text, pieces)
    }

    /// Where a new node goes: into this `let`, or into the body in which this expression stands.
    pub(super) fn home_at(&self, at: &Place) -> Result<Home, Refusal> {
        let form = self.node(at)?;
        if self.meanings.is_a_let(form) {
            return Ok(Home::Let { form, binding: 0 });
        }
        self.meanings
            .home(self.expression(at)?)
            .ok_or(Refusal::Fixed)
    }

    /// The last expression of a body.
    pub(super) fn in_the_body_of(&self, home: Home) -> Result<usize, Refusal> {
        match home {
            Home::Let { form, .. } => self
                .tree
                .children(form)
                .last()
                .copied()
                .ok_or(Refusal::Fixed),
            Home::Body { last, .. } => Ok(last),
        }
    }

    fn insert(&mut self, at: &Place, text: &str, number: usize) -> Result<(), Refusal> {
        let node = self.expression(at)?;
        let new = one(text)?;
        let (hole_at, hole) = self.hole(text, &new, number, node)?;
        let own = new.nodes()[0].range();
        let is_first = new.around(hole) == Some(0) && new.number(hole) == 1;
        if self.is_a_stage(node) && self.whole(node) == node && is_first {
            // DEFOP-29: a stage gets the value before it as its first argument.
            let head = new.nodes()[new.children(0)[0]].range();
            let stage = format!(
                " {}{}",
                &text[own.start..head.end],
                &text[hole_at.end..own.end]
            );
            let at = self.range(node).end;
            self.cut(at..at, vec![Piece::New(stage)]);
            return Ok(());
        }
        let node = self.whole(node);
        let mut pieces = vec![Piece::new(&text[own.start..hole_at.start])];
        pieces.extend(self.value(node));
        pieces.push(Piece::new(&text[hole_at.end..own.end]));
        self.cut(self.wire(node), pieces);
        Ok(())
    }

    fn delete(&mut self, place: &Place, through: Option<usize>) -> Result<(), Refusal> {
        let mut node = self.expression(place)?;
        // What a chain gives is what its last stage gives.
        while self.meanings.form(node) == Some("|>")
            && let &[_, _, .., last] = self.tree.children(node)
        {
            node = last;
        }
        let children = match self.tree.call_of(node) {
            Some(children) => children.to_vec(),
            None => Vec::new(),
        };
        let stage = self.is_a_stage(node);
        let through = match through {
            None => None,
            Some(_)
                if self.is_an_effect(self.whole(node)) || self.gives_a_step(self.whole(node)) =>
            {
                return Err(Refusal::Effect);
            }
            // The first input of a stage is the value before it.
            Some(1) if stage => {
                return self.delete_stage(node, children.get(1..).unwrap_or(&[]));
            }
            Some(_) if stage => return Err(Refusal::Chain),
            Some(number) => {
                let kept = children
                    .get(number)
                    .copied()
                    .filter(|&child| number > 0 && self.meanings.is_an_expression(child));
                // A `sequence` can have a value, and its steps have a place only in it.
                if kept.is_some_and(|child| self.is_a_step(child)) {
                    return Err(Refusal::Effect);
                }
                Some(kept.ok_or(Refusal::Place)?)
            }
        };
        let whole = self.whole(node);
        // What is nested goes into such a `let` as always, and that around another expression.
        let around = through.is_none().then(|| self.goes_with(whole)).flatten();
        let is_beside_others = through.is_none() && self.body_of(whole).len() > 1;
        let other = is_beside_others.then(|| self.other_home(whole)).flatten();
        let home = other.or_else(|| self.meanings.home(whole));
        if stage {
            let chain = self.tree.around(node).ok_or(Refusal::Chain)?;
            let before = self.tree.children(chain)[self.tree.number(node) - 1];
            if self.holds_a_node(before) {
                let is_gone = is_beside_others && self.is_an_effect(whole);
                match home.filter(|_| is_gone || other.is_some()) {
                    Some(home) => self.name_at(home, before, None, None)?,
                    None => self.name(before, None, None)?,
                };
            }
        }
        let nested = self.tree.children(node).iter().copied();
        let others = nested.filter(|&child| Some(child) != through);
        self.leave(&others.collect::<Vec<_>>(), home)?;
        if let Some(kept) = through {
            self.cut(self.range(node), self.value(kept));
        } else if let Some((form, number)) = self.binding_of(whole) {
            let (binder, _) = self.pairs(form)[number];
            for reader in self.readers_of(binder) {
                self.cut(self.range(reader), vec![Piece::new("_")]);
            }
            self.unbind(form, number);
        } else if let Some((form, last)) = around {
            self.put_around(last, form, whole);
            self.stop(form);
        } else if !self.is_an_effect(whole) || !self.stop(whole) {
            self.cut(self.wire(whole), vec![Piece::new("_")]);
        }
        Ok(())
    }

    /// The body for what is nested in an expression that goes from beside others, where that is a body itself: a step of a
    /// `sequence` (STEP-05), and each expression on the top level (TICK-06). There it is the last one that stays.
    fn other_home(&self, whole: usize) -> Option<Home> {
        if let Some(steps) = self.tree.around(whole).filter(|&k| self.holds_steps(k)) {
            return self.meanings.home(steps);
        }
        if self.meanings.slot(whole) != Slot::Top || !self.is_an_effect(whole) {
            return None;
        }
        let last = self.last_beside(whole)?;
        let hides = |node: usize| {
            let name = self.tree.leaf(node).map(before_the_point);
            name.is_some_and(|name| self.binds(last, name))
        };
        let is_free = self.meanings.is_a_let(last) && !(whole..self.tree.end(whole)).any(hides);
        Some(match is_free {
            true => Home::Let {
                form: last,
                binding: self.pairs(last).len(),
            },
            false => Home::Body { first: last, last },
        })
    }

    fn last_beside(&self, gone: usize) -> Option<usize> {
        self.body_of(gone).into_iter().rfind(|&k| k != gone)
    }

    /// The outermost of the `let`s in which an expression is all there is, where it stands on the top level beside others and
    /// nobody reads what it gives, and the last one of these: without the expression the `let` goes around that.
    fn goes_with(&self, whole: usize) -> Option<(usize, usize)> {
        let mut form = whole;
        while self.meanings.slot(form) == Slot::Result && self.body_of(form).len() == 1 {
            form = self.tree.around(form)?;
        }
        let is_on_the_top_level = self.meanings.slot(form) == Slot::Top && self.is_an_effect(form);
        let is_one = self.takes_along && form != whole && is_on_the_top_level;
        let last = self.last_beside(form).filter(|_| is_one)?;
        Some((form, last))
    }

    /// Keeps the nodes nested in one that goes. A function without a name is there only for the call it is given to, an
    /// effect only for the body that it stands in, and a step only for its `sequence` (STEP-05).
    /// They get their names in this body, or in the one that they stand in.
    fn leave(&mut self, inputs: &[usize], home: Option<Home>) -> Result<(), Refusal> {
        for &child in inputs {
            let is_its_own = self.meanings.form(child) == Some("fn")
                || self.is_an_effect(self.whole(child))
                || self.is_a_step(child)
                || self.gives_a_step(child);
            let around = self.tree.around(child).and_then(|k| self.meanings.form(k));
            // A step that waits has a context of its own (STEP-37), and still one input.
            let is_an_input = self.meanings.slot(child) == Slot::Value
                || matches!(around, Some("wait" | "wait-for" | "stay"));
            if is_its_own || !is_an_input || !self.holds_a_node(child) {
                continue;
            }
            let child = self.whole(child);
            match home.filter(|_| !self.got_a_name(child)) {
                Some(home) => self.name_at(home, child, None, None)?,
                None => self.name(child, None, None)?,
            };
        }
        Ok(())
    }

    /// Whether a step of a `sequence` stands there, also in a branch or a body with steps (STEP-05).
    pub(super) fn gives_a_step(&self, node: usize) -> bool {
        self.is_where(node, |of| self.is_a_step(of))
    }

    /// Whether only a step can stand there: a value waits elsewhere, too, such as in a `match` (STEP-14).
    fn stands_as_a_step(&self, node: usize) -> bool {
        self.is_where(node, |of| self.stands_among_steps(of))
    }

    /// Whether such a step stands there, also in a branch or a body with steps (STEP-05).
    fn is_where(&self, mut node: usize, such: impl Fn(usize) -> bool) -> bool {
        loop {
            if self.binding_of(node).is_some() {
                return false;
            }
            if such(node) {
                return true;
            }
            let Some(mut around) = self.tree.around(node) else {
                return false;
            };
            if self.meanings.slot(around) == Slot::Part {
                around = self.tree.around(around).unwrap_or(around);
            }
            let form = self.meanings.form(around);
            let is_one = match self.meanings.slot(node) {
                Slot::Result => true,
                Slot::Body { .. } => matches!(form, Some("if" | "when" | "cond" | "match")),
                _ => form == Some("do"),
            };
            if !is_one {
                return false;
            }
            node = around;
        }
    }

    /// Takes a stage out of its chain.
    fn delete_stage(&mut self, node: usize, inputs: &[usize]) -> Result<(), Refusal> {
        let chain = self.tree.around(node).ok_or(Refusal::Chain)?;
        self.leave(inputs, None)?;
        let items = self.tree.children(chain);
        if items.len() == 3 {
            self.cut(self.range(chain), vec![Piece::Old(self.range(items[1]))]);
        } else {
            let before = self.range(items[self.tree.number(node) - 1]).end;
            self.cut(before..self.range(node).end, Vec::new());
        }
        Ok(())
    }

    fn copy(&mut self, place: &Place) -> Result<(), Refusal> {
        let node = self.whole(self.expression(place)?);
        let home = self.home(node).ok_or(Refusal::Fixed)?;
        if self.is_an_effect(node) {
            return self.act(node, true, vec![Piece::Copy(self.range(node), Vec::new())]);
        }
        let key = self.key();
        let mut others = Vec::new();
        let (home, name) = match (home, self.binding_of(node)) {
            (Home::Let { form, binding }, Some((_, number))) => {
                let (binder, value) = self.pairs(form)[number];
                // The copy of a pair that is taken apart has one name, and what looks back at one
                // of its parts would need two.
                let within = value..self.tree.end(value);
                let is_a_pair = self.tree.takes_apart(binder);
                if is_a_pair && self.readers_of(binder).iter().any(|k| within.contains(k)) {
                    return Err(Refusal::Place);
                }
                let name = match self.tree.name(binder) {
                    Some(name) => {
                        let base = name.trim_end_matches(|c: char| c.is_ascii_digit());
                        self.free_name(base.trim_end_matches('-'), 2)
                    }
                    None => self.name_for(self.tree, node),
                };
                // What looks back at the node itself looks back at the copy in the copy.
                for reader in self.readers(binder) {
                    if (value..self.tree.end(value)).contains(&reader) {
                        others.push((self.first_part(reader), Piece::Name(name.clone(), key)));
                    }
                }
                let binding = binding + 1;
                (Home::Let { form, binding }, name)
            }
            (home, _) => (home, self.name_for(self.tree, node)),
        };
        let copy = Piece::Copy(self.wire(node), others);
        let value = match self.is_a_stage(node) {
            true => vec![Piece::new("(|> "), copy, Piece::new(")")],
            false => vec![copy],
        };
        self.bind(home, Piece::Name(name, key), value)
    }

    // Names.

    fn rename(&mut self, place: &Place, to: &str) -> Result<(), Refusal> {
        let node = self.node(place)?;
        let slot = self.meanings.slot(node);
        let binder = if slot == Slot::Binder {
            node
        } else if self.tree.head(node).is_some_and(defines_an_operator) && slot == Slot::Form {
            let name = self.tree.children(node).get(1).copied();
            let is_bound = |&name: &usize| self.meanings.slot(name) == Slot::Binder;
            name.filter(is_bound).ok_or(Refusal::Place)?
        } else {
            let node = self.whole(self.expression(place)?);
            match self.binding_of(node) {
                Some((form, number)) if self.tree.name(self.pairs(form)[number].0).is_some() => {
                    self.pairs(form)[number].0
                }
                _ => {
                    self.name(node, Some(name(to)?), None)?;
                    return Ok(());
                }
            }
        };
        let around = self.tree.around(binder).ok_or(Refusal::Place)?;
        if self.meanings.slot(around) == Slot::Form && self.tree.number(binder) == 1 {
            name_of_a_definition(to)?;
            if self.words.contains(to) {
                return Err(Refusal::Taken(to.to_string()));
            }
        }
        // Others reach a port of an island by its name, and by it `:from` finds what comes in.
        let entry = self.tree.call_of(around).and(self.tree.around(around));
        let form = entry.and_then(|vector| self.tree.around(vector));
        if form.is_some_and(|form| self.tree.head(form) == Some("defisland")) {
            return Err(Refusal::Place);
        }
        name(to)?;
        if self.is_bound_beside(binder, to) {
            return Err(Refusal::Taken(to.to_string()));
        }
        let own = self.range(binder);
        let key = own.start;
        if let Some((form, number)) = self.binding_of(binder) {
            let value = self.range(self.pairs(form)[number].1).start;
            let blank = &self.text[own.end..value];
            // The value stays in its column where there is room.
            if !blank.is_empty() && blank.trim_matches(' ').is_empty() {
                let space = self.space(form, number, to);
                self.cut(own.end..value, vec![Piece::New(space)]);
            }
        }
        self.cut(own, vec![Piece::Name(to.to_string(), key)]);
        for reader in self.readers(binder) {
            self.cut(
                self.first_part(reader),
                vec![Piece::Name(to.to_string(), key)],
            );
        }
        self.rename_keyword(around, to);
        if self.meanings.slot(around) == Slot::Form {
            self.rename_in_the_module(binder, to);
        }
        Ok(())
    }

    /// The `module` can say of a definition that it is private.
    fn rename_in_the_module(&mut self, binder: usize, to: &str) {
        let name = self.tree.leaf(binder);
        for &top in self.tree.tops() {
            if self.tree.head(top) != Some("module") {
                continue;
            }
            for &given in self.tree.children(top) {
                for &word in self.tree.square(given).unwrap_or(&[]) {
                    if self.tree.leaf(word) == name {
                        self.cut(self.range(word), vec![Piece::new(to)]);
                    }
                }
            }
        }
    }

    /// Whether the form that binds a name binds the other one as well.
    fn is_bound_beside(&self, binder: usize, other: &str) -> bool {
        // The brackets between a name and its form: the vector, an entry of a signature, a pattern.
        let mut form = binder;
        while let Some(around) = self.tree.around(form)
            && matches!(
                self.meanings.slot(form),
                Slot::Binder | Slot::Part | Slot::Pattern
            )
        {
            form = around;
        }
        let first = self.tree.children(form).first().copied().unwrap_or(form);
        let mut node = first;
        while node < self.tree.end(form) {
            match self.meanings.slot(node) {
                Slot::Binder if self.tree.leaf(node) == Some(other) => return true,
                Slot::Binder | Slot::Part | Slot::Pattern | Slot::Word => node += 1,
                _ => node = self.tree.end(node),
            }
        }
        false
    }

    /// TYPE-12: a named parameter is called as its keyword, here and in each call.
    fn rename_keyword(&mut self, entry: usize, to: &str) {
        let Some(vector) = self.tree.around(entry) else {
            return;
        };
        let Some(before) = self.tree.number(entry).checked_sub(1) else {
            return;
        };
        let word = self.tree.children(vector)[before];
        let Some(text) = self.tree.keyword(word) else {
            return;
        };
        let Some(definition) = self.tree.around(vector) else {
            return;
        };
        let is_an_operator = self.tree.head(definition).is_some_and(defines_an_operator);
        if self.meanings.slot(entry) != Slot::Part || !is_an_operator {
            return;
        }
        let new = || vec![Piece::New(format!(":{to}"))];
        self.cut(self.range(word), new());
        for head in self.readers(self.tree.children(definition)[1]) {
            if let Some(call) = self
                .tree
                .around(head)
                .filter(|_| self.tree.number(head) == 0)
            {
                for &child in self.tree.children(call) {
                    if self.tree.leaf(child) == Some(text) {
                        self.cut(self.range(child), new());
                    }
                }
            }
        }
    }

    fn unname(&mut self, place: &Place) -> Result<(), Refusal> {
        let node = self.expression(place)?;
        let (form, number) = self.binding_of(node).ok_or(Refusal::Place)?;
        let (binder, value) = self.pairs(form)[number];
        if self.meanings.slot(binder) != Slot::Binder {
            return Err(Refusal::Place);
        }
        let readers = self.readers(binder);
        let [reader] = readers[..] else {
            return Err(Refusal::Readers(readers.len()));
        };
        let nests = self.tree.name(reader).is_some()
            && self.meanings.is_an_expression(reader)
            && !(value..self.tree.end(value)).contains(&reader)
            && !(self.is_faded(reader) && self.reads_weights(value))
            && self.body(reader) == self.body(value);
        if !nests {
            return Err(Refusal::Nested);
        }
        self.cut(self.range(reader), self.value(value));
        self.unbind(form, number);
        Ok(())
    }

    fn pass(&mut self, place: &Place) -> Result<(), Refusal> {
        let node = self.expression(place)?;
        let (form, number) = self.binding_of(node).ok_or(Refusal::Place)?;
        let (binder, value) = self.pairs(form)[number];
        if self.meanings.slot(binder) != Slot::Binder || !self.is_a_name(value) {
            return Err(Refusal::Place);
        }
        let is_a_path = self.tree.name(value).is_none();
        let readers = self.readers(binder);
        // A `prev` looks back at a name, and one stands at the head of a call.
        let is_no_expression = |&reader: &usize| !self.meanings.is_an_expression(reader);
        if is_a_path && readers.iter().any(is_no_expression) {
            return Err(Refusal::Nested);
        }
        for reader in readers {
            self.cut(self.first_part(reader), vec![self.read_again(value)]);
        }
        self.unbind(form, number);
        Ok(())
    }

    /// The first expression of the body with a context of its own in which a node stands, over
    /// every `let` in it.
    fn body(&self, mut node: usize) -> Option<usize> {
        loop {
            if let Some(apart) = self.apart(node) {
                return Some(apart);
            }
            match self.meanings.home(node)? {
                Home::Let { form, .. } => node = form,
                Home::Body { first, .. } => return Some(first),
            }
        }
    }

    /// Whether a name that a node sees is computed whenever that is, as it is bound in the same body and in none around it.
    fn are_together(&self, binder: usize, node: usize) -> bool {
        let body = self.body(node);
        if let Some(apart) = body.filter(|&body| self.apart(body) == Some(body)) {
            return (apart..self.tree.end(apart)).contains(&binder);
        }
        let Some(form) = body.and_then(|body| self.tree.around(body)) else {
            // No body is around that of the top level.
            return true;
        };
        let mut around = std::iter::successors(Some(binder), |&of| self.tree.around(of));
        around.any(|of| of == form)
    }

    // Definitions.

    fn parameter(
        &mut self,
        definition: &Place,
        wanted: &str,
        of: &str,
        default: &str,
    ) -> Result<(), Refusal> {
        let node = self.node(definition)?;
        let vector = self.tree.children(node).get(2).copied();
        let is_one =
            self.tree.head(node) == Some("defop") && self.meanings.slot(node) == Slot::Form;
        let vector = vector.filter(|&v| is_one && self.tree.square(v).is_some());
        let vector = vector.ok_or(Refusal::Place)?;
        let wanted = name(wanted)?;
        let entries = self.tree.children(vector);
        let twice = |&entry: &usize| {
            let name = self.tree.children(entry).first();
            name.is_some_and(|&name| self.tree.leaf(name) == Some(wanted))
        };
        if entries.iter().any(twice) {
            return Err(Refusal::Taken(wanted.to_string()));
        }
        let key = self.key();
        let at = match entries.last() {
            Some(&last) => self.range(last).end,
            None => self.range(vector).start + 1,
        };
        let space = if entries.is_empty() { "" } else { " " };
        let pieces = vec![
            Piece::New(format!("{space}:{wanted} (")),
            Piece::Name(wanted.to_string(), key),
            Piece::new(" "),
            typed(of)?,
            Piece::new(" :default "),
            typed(default)?,
            Piece::new(")"),
        ];
        self.cut(at..at, pieces);
        Ok(())
    }

    fn selected(&mut self, places: &[Place]) -> Result<Selected, Refusal> {
        let nodes = places.iter().map(|place| self.expression(place));
        let nodes = nodes.collect::<Result<BTreeSet<_>, _>>()?;
        let nodes: Vec<usize> = nodes.into_iter().collect();
        // A node that looks back at itself goes with its name.
        let looks_back = |node: usize| {
            let binding = self.binding_of(node);
            let binder = binding.map(|(form, number)| self.pairs(form)[number].0);
            let readers = binder.map_or(Vec::new(), |binder| self.readers_of(binder));
            let within = node..self.tree.end(node);
            readers.iter().any(|reader| within.contains(reader))
        };
        let (body, node, named) = match nodes[..] {
            [] => return Err(Refusal::Place),
            [node] if !looks_back(node) => {
                let (body, node) = self.group_one(node)?;
                (body, node, false)
            }
            _ => {
                let (body, node) = self.group_bindings(&nodes)?;
                (body, node, true)
            }
        };
        let within = |at: usize| {
            let holds = |&node: &usize| self.wire(node).contains(&at);
            nodes.iter().any(holds)
        };
        // What the selection reads from outside becomes its parameters, in the order it reads them.
        let mut names: Vec<(String, Key)> = Vec::new();
        let mut held = Vec::new();
        for leaf in 0..self.tree.size() {
            if !within(self.range(leaf).start) || self.meanings.slot(leaf) == Slot::Binder {
                continue;
            }
            let Meaning::Bound(binder) = self.meanings.means(leaf) else {
                continue;
            };
            let own = self
                .binding_with(binder)
                .map(|(form, number)| self.pairs(form)[number].1);
            let inside = within(self.range(binder).start)
                || named && own.is_some_and(|value| nodes.contains(&value));
            let around = self
                .tree
                .around(binder)
                .map(|around| self.meanings.slot(around));
            if inside || around == Some(Slot::Form) {
                continue;
            }
            let text = &self.text[self.range(binder)];
            // What only a `prev` sees, because it is bound later or by what the selection stands
            // in, cannot be given to a call.
            if self.meanings.seen_from(node, text, false) != Meaning::Bound(binder)
                || own.is_some_and(|value| self.tree.end(value) > node)
            {
                return Err(Refusal::Reach(text.to_string()));
            }
            // A parameter is what it was when the call was computed last, and not a tick before.
            if self.meanings.slot(leaf) == Slot::Back && !self.are_together(binder, node) {
                return Err(Refusal::Before(text.to_string()));
            }
            if self.meanings.slot(leaf) == Slot::Back && !held.contains(&text) {
                let readers = self.readers_of(binder).into_iter();
                let mut others = readers.filter(|&k| !within(self.range(k).start)).peekable();
                let is_read = others.peek().is_some();
                if is_read && others.all(|k| self.meanings.slot(k) != Slot::Back) {
                    held.push(text);
                }
            }
            let named = (text.to_string(), self.range(binder).start);
            if !names.contains(&named) {
                names.push(named);
            }
        }
        Ok(Selected {
            body,
            node,
            names,
            held: held.into_iter().map(str::to_string).collect(),
        })
    }

    fn group(
        &mut self,
        places: &[Place],
        wanted: &str,
        types: &[(String, String)],
        result: &str,
    ) -> Result<(), Refusal> {
        name_of_a_definition(wanted)?;
        if self.words.contains(wanted) {
            return Err(Refusal::Taken(wanted.to_string()));
        }
        let key = self.key();
        let selected = self.selected(places)?;
        let Selected {
            body, node, names, ..
        } = selected;
        let mut pieces = vec![
            Piece::new("(defop "),
            Piece::Name(wanted.to_string(), key),
            Piece::new(" ["),
        ];
        let mut call = vec![Piece::new("("), Piece::Name(wanted.to_string(), key)];
        for (k, (name, known)) in names.iter().enumerate() {
            let of = types.iter().find(|(of, _)| of == name);
            let (_, of) = of.ok_or_else(|| Refusal::Type(name.clone()))?;
            pieces.extend([
                Piece::new(if k > 0 { " (" } else { "(" }),
                Piece::Name(name.clone(), *known),
                Piece::new(" "),
                typed(of)?,
                Piece::new(")"),
            ]);
            call.extend([Piece::new(" "), Piece::Name(name.clone(), *known)]);
        }
        call.push(Piece::new(")"));
        pieces.extend([Piece::new("] -> "), typed(result)?]);
        pieces.extend(body);
        pieces.extend([Piece::new(")"), Piece::Line(0), Piece::Line(0)]);
        let mut top = node;
        while let Some(around) = self.tree.around(top) {
            top = around;
        }
        if self.meanings.home(node).is_none() {
            return Err(Refusal::Fixed);
        }
        let at = self.above(self.range(top).start);
        self.cut(at..at, pieces);
        self.cut(self.wire(node), call);
        Ok(())
    }

    /// One expression as the body of a definition, and the node that the call replaces.
    fn group_one(&self, node: usize) -> Result<(Vec<Piece>, usize), Refusal> {
        let node = self.whole(node);
        if self.is_faded(node) && self.reads_weights(node) {
            return Err(Refusal::Fades);
        }
        let mut body = vec![match self.is_broken(self.wire(node)) {
            true => Piece::Line(2),
            false => Piece::new(" "),
        }];
        body.extend(self.value(node));
        Ok((body, node))
    }

    /// Several bindings of one `let` as the body of a definition, and the value of the one that
    /// gives its result. It is the only one that is read outside of the selection.
    fn group_bindings(&mut self, nodes: &[usize]) -> Result<(Vec<Piece>, usize), Refusal> {
        let bindings = nodes
            .iter()
            .map(|&node| self.binding_of(node).ok_or(Refusal::Place));
        let bindings = bindings.collect::<Result<Vec<_>, _>>()?;
        let form = bindings[0].0;
        if bindings.iter().any(|&(own, _)| own != form) {
            return Err(Refusal::Bodies);
        }
        let numbers: Vec<usize> = bindings.iter().map(|&(_, number)| number).collect();
        let pairs = self.pairs(form);
        let is_read = |&number: &usize| {
            let readers = self.readers_of(pairs[number].0);
            let mut outside = readers.iter().filter(|&&reader| {
                let within = self.binding_around(form, reader);
                !within.is_some_and(|within| numbers.contains(&within))
            });
            outside.next().is_some()
        };
        let read: Vec<usize> = numbers.iter().copied().filter(is_read).collect();
        let result = match read[..] {
            [] => numbers[numbers.len() - 1],
            [result] => result,
            _ => {
                let names = read
                    .iter()
                    .map(|&k| self.text[self.range(pairs[k].0)].to_string());
                return Err(Refusal::Results(names.collect()));
            }
        };
        let binder = pairs[result].0;
        if self.tree.name(binder).is_none() {
            return Err(Refusal::Place);
        }
        let mut body = vec![Piece::Line(2), Piece::new("(let [")];
        let mut open = false;
        for (k, &number) in numbers.iter().enumerate() {
            if k > 0 {
                body.push(Piece::Line(8));
            }
            let (name, value) = (self.range(pairs[number].0), self.range(pairs[number].1));
            open = false;
            if number == result {
                // Its name and its comments stay where it was; the definition has the name, too.
                body.push(Piece::Name(self.text[name.clone()].to_string(), name.start));
                let space = &self.text[name.end..value.start];
                let blank = !space.is_empty() && space.trim_matches(' ').is_empty();
                body.push(Piece::new(if blank { space } else { " " }));
                body.push(Piece::Old(value));
            } else {
                let extent = self.above(name.start)..self.behind(value.end);
                open = extent.end > value.end;
                body.push(Piece::Old(extent));
            }
        }
        let others: Vec<usize> = numbers.into_iter().filter(|&k| k != result).collect();
        self.take(form, &others);
        if open {
            body.push(Piece::Line(8));
        }
        let name = self.text[self.range(binder)].to_string();
        let key = self.range(binder).start;
        body.extend([
            Piece::new("]"),
            Piece::Line(4),
            Piece::Name(name, key),
            Piece::new(")"),
        ]);
        Ok((body, pairs[result].1))
    }

    fn dissolve(&mut self, place: &Place) -> Result<(), Refusal> {
        let call = self.call(place)?;
        let home = self.home(call).ok_or(Refusal::Fixed)?;
        let (definition, body) = self.definition_of(call)?;
        let (first, last) = (body[0], body[body.len() - 1]);
        let place = self.place_of_the_value(call);
        self.dissolved = Some(call);
        // The names of the copy that something at the call, or in it, is called as well.
        let within = |node: usize, out: &mut BTreeSet<String>| {
            for leaf in node..self.tree.end(node) {
                out.extend(
                    self.tree
                        .leaf(leaf)
                        .map(|text| before_the_point(text).to_string()),
                );
            }
        };
        let mut near = BTreeSet::new();
        let mut top = call;
        while let Some(around) = self.tree.around(top) {
            top = around;
        }
        within(top, &mut near);
        let mut others = self.arguments(call, definition, home, &body)?;
        let own = |k: &usize| self.meanings.slot(*k) == Slot::Binder;
        let binders: Vec<usize> = (first..self.tree.end(last)).filter(own).collect();
        for binder in binders {
            let text = &self.text[self.range(binder)];
            if near.contains(text) {
                let base = text.trim_end_matches(|c: char| c.is_ascii_digit());
                let new = self.free_name(base.trim_end_matches('-'), 2);
                let key = self.range(binder).start;
                others.push((self.range(binder), Piece::Name(new.clone(), key)));
                for reader in self.readers(binder) {
                    others.push((self.first_part(reader), Piece::Name(new.clone(), key)));
                }
            }
        }
        others.sort_by_key(|(range, _)| range.start);
        let of = self.type_of_what_it_gives(definition);
        let gives = match self.meanings.form(last) == Some("let") {
            true => *self.tree.children(last).last().unwrap_or(&last),
            false => last,
        };
        if self.is_faded(self.whole(call)) && self.reads_weights(gives) {
            return Err(Refusal::Fades);
        }
        let copy = |range: Range<usize>| Piece::Copy(range, others.clone());
        // A `let` as the whole body: its bindings go to those at the call.
        if first == last
            && self.meanings.form(first) == Some("let")
            && let &[_, _, result] = self.tree.children(first)
        {
            for (binder, value) in self.pairs(first) {
                let at = self.range(binder);
                let new = others.iter().find(|(range, _)| *range == at);
                let name = match new {
                    Some((_, piece)) => piece.clone(),
                    None if self.tree.name(binder).is_some() => {
                        Piece::Name(self.text[at.clone()].to_string(), at.start)
                    }
                    None if self.tree.takes_apart(binder) => copy(at),
                    None => Piece::new(&self.text[at]),
                };
                self.bind(home, name, vec![copy(self.range(value))])?;
            }
            let result = self.copied(result, of, &others);
            self.looks_back_at(call, &result)?;
            self.cut(place, vec![result]);
            return Ok(());
        }
        let pieces = match first == last {
            true => {
                let result = self.copied(first, of, &others);
                self.looks_back_at(call, &result)?;
                vec![result]
            }
            false => vec![
                Piece::new("(do "),
                copy(self.range(first).start..self.range(last).end),
                Piece::new(")"),
            ],
        };
        self.cut(place, pieces);
        Ok(())
    }

    /// Refuses a name in place of a call at which a `prev` looks back: that holds what the call gave when it was computed last
    /// itself, and of a name what that was a tick before (PREV-01).
    fn looks_back_at(&self, call: usize, result: &Piece) -> Result<(), Refusal> {
        let call = self.whole(call);
        let by = match self.chain_of(call) {
            Some((chain, number)) => self.tree.children(chain).get(number + 1).copied(),
            None => self
                .tree
                .around(call)
                .filter(|_| self.tree.number(call) == 1),
        };
        let looks_back =
            by.is_some_and(|by| matches!(self.meanings.form(by), Some("prev" | "readback")));
        let text = match result {
            Piece::Name(text, _) | Piece::New(text) => text,
            Piece::Copy(range, _) | Piece::Old(range) | Piece::Around(range) => {
                &self.text[range.clone()]
            }
            _ => return Ok(()),
        };
        let is_a_name = matches!(leaf::kind(text), Kind::Name | Kind::FieldPath);
        match looks_back && is_a_name {
            true => Err(Refusal::Before(text.to_string())),
            false => Ok(()),
        }
    }

    fn stands(&self, node: usize) -> Stands {
        let around = std::iter::successors(Some(node), |&of| self.chain_of(of).map(|(of, _)| of));
        Stands {
            node: self.range(node),
            whole: self.range(around.last().unwrap_or(node)),
        }
    }

    /// What gives the value of a node, and nothing else: of the last stage the chain, of another one the chain up to it.
    fn place_of_the_value(&self, node: usize) -> Range<usize> {
        let whole = self.whole(node);
        match whole == node {
            true => self.wire(node),
            false => self.range(whole),
        }
    }

    /// The definition that a call calls, and the expressions of its body, at least one.
    fn definition_of(&self, call: usize) -> Result<(usize, Vec<usize>), Refusal> {
        let head = self.tree.children(call)[0];
        let name = self.tree.name(head).ok_or(Refusal::Place)?;
        let definition = match self.meanings.means(head) {
            Meaning::Bound(name) => self.tree.around(name),
            _ => None,
        };
        let definition = definition.filter(|&form| self.meanings.slot(form) == Slot::Form);
        let definition = definition.ok_or_else(|| Refusal::Definition(name.to_string()))?;
        let is_body = |&k: &usize| matches!(self.meanings.slot(k), Slot::Body { .. });
        let parts = self.tree.children(definition).iter().copied();
        let body: Vec<usize> = parts.filter(is_body).collect();
        let is_one = !body.is_empty();
        is_one
            .then_some((definition, body))
            .ok_or(Refusal::Arguments)
    }

    /// What stands behind the arrow of a definition.
    fn type_of_what_it_gives(&self, definition: usize) -> Option<usize> {
        let parts = self.tree.children(definition);
        let arrow = parts.iter().position(|&k| self.tree.leaf(k) == Some("->"));
        parts.get(arrow? + 1).copied()
    }

    /// The last expression of a definition in a copy, which gives a value of this type; a bare name
    /// is replaced as a whole.
    fn copied(&self, node: usize, of: Option<usize>, others: &[(Range<usize>, Piece)]) -> Piece {
        let range = self.range(node);
        let whole = others.iter().find(|(own, _)| *own == range);
        match whole {
            Some((_, piece)) => piece.clone(),
            None if self.tree.leaf(node).is_some() => self.literal(node, of),
            None => Piece::Copy(range, others.to_vec()),
        }
    }

    /// A value that a signature gives this type. A number without a point is a `Float` there and
    /// could be an `Int` where the copy stands (NUM-08).
    fn literal(&self, node: usize, of: Option<usize>) -> Piece {
        let text = &self.text[self.range(node)];
        let is_an_int = leaf::kind(text) == Kind::Number && !text.contains('.');
        match of.and_then(|of| self.tree.leaf(of)) {
            Some("Float") if is_an_int && text.trim_matches(['-', '0']).is_empty() => {
                Piece::new("0.0")
            }
            Some("Float") if is_an_int => Piece::new(format!("{text}.0")),
            _ => Piece::Copy(self.range(node), Vec::new()),
        }
    }

    /// The parameters of a definition, for a call of it.
    fn parameters(&self, call: usize, definition: usize) -> Result<Vec<Parameter>, Refusal> {
        let entries = self.tree.children(self.tree.children(definition)[2]);
        // The first input of a stage is what the chain gives before it.
        let before = self.chain_of(call).filter(|&(_, number)| number > 1);
        let before = before.map(|(chain, number)| self.tree.children(chain)[number - 1]);
        let args = before.into_iter();
        let args: Vec<usize> = args
            .chain(self.tree.children(call)[1..].iter().copied())
            .collect();
        let mut positional = Vec::new();
        let mut named = HashMap::new();
        let mut k = 0;
        while k < entries.len() {
            match self.tree.keyword(entries[k]) {
                Some(word) => {
                    named.insert(word, *entries.get(k + 1).ok_or(Refusal::Arguments)?);
                    k += 2;
                }
                None => {
                    positional.push(entries[k]);
                    k += 1;
                }
            }
        }
        let count = positional.len().min(args.len());
        let mut given: HashMap<usize, usize> = HashMap::new();
        given.extend(positional.iter().copied().zip(args.iter().copied()));
        for pair in args[count..].chunks(2) {
            let &[word, value] = pair else {
                return Err(Refusal::Arguments);
            };
            let entry = self.tree.keyword(word).and_then(|word| named.get(word));
            if given
                .insert(*entry.ok_or(Refusal::Arguments)?, value)
                .is_some()
            {
                return Err(Refusal::Arguments);
            }
        }
        let entries = entries.iter();
        let entries = entries.filter(|&&entry| self.tree.keyword(entry).is_none());
        let of = |&entry: &usize| {
            let parts = self.tree.call_of(entry).ok_or(Refusal::Arguments)?;
            let default = parts
                .iter()
                .position(|&k| self.tree.leaf(k) == Some(":default"));
            let default = default.and_then(|k| parts.get(k + 1)).copied();
            let value = given.get(&entry).copied().map(Value::Given);
            let value = value.or(default.map(Value::Default));
            Ok((parts[0], parts.get(1).copied(), value))
        };
        entries.map(of).collect()
    }

    /// What stands in a copy of the body of a definition for its parameters: a value or a name of
    /// the call itself; a node of it where one place reads it; else a new name for that node.
    fn arguments(
        &mut self,
        call: usize,
        definition: usize,
        home: Home,
        body: &[usize],
    ) -> Result<Vec<(Range<usize>, Piece)>, Refusal> {
        // The names that the body binds itself.
        let (first, last) = (body[0], body[body.len() - 1]);
        let within = first..self.tree.end(last);
        let binders = within.filter(|&k| self.meanings.slot(k) == Slot::Binder);
        let bound: BTreeSet<&str> = binders.filter_map(|k| self.tree.leaf(k)).collect();
        let mut out = Vec::new();
        for (binder, of, value) in self.parameters(call, definition)? {
            let Some(value) = value else {
                // The input is open.
                for reader in self.readers(binder) {
                    out.push((self.range(reader), Piece::new("_")));
                }
                continue;
            };
            let (value, arg) = match value {
                Value::Given(value) => (value, Some(value)),
                Value::Default(value) => (value, None),
            };
            let readers = self.readers(binder);
            let is_a_path = |&reader: &usize| self.tree.name(reader).is_none();
            let weighs = self.reads_weights(value);
            let needs_a_name = readers.iter().any(|&reader| {
                is_a_path(&reader)
                    || !self.meanings.is_an_expression(reader)
                    || weighs && self.is_faded(reader)
            });
            let kind = self.tree.leaf(value).map(leaf::kind);
            let is_a_name = matches!(kind, Some(Kind::Name | Kind::FieldPath));
            let is_apart = arg.is_some_and(|arg| self.is_apart(arg, call, &readers));
            // Computed in another context, as a branch, it would be something else there.
            let is_elsewhere = |&reader: &usize| self.body(reader) != body.first().copied();
            let hangs = || self.hangs_on_its_context(value, &mut BTreeSet::new());
            let is_kept = is_a_name && readers.iter().any(is_elsewhere) && hangs();
            if is_a_name && !is_apart && !is_kept {
                for &reader in &readers {
                    let piece = match arg {
                        Some(_) => self.read_again(value),
                        None => Piece::Copy(self.range(value), Vec::new()),
                    };
                    out.push((self.first_part(reader), piece));
                }
                continue;
            }
            let hole = kind == Some(Kind::Blank);
            if kind.is_some() && !is_a_name && (hole || !needs_a_name) {
                for &reader in &readers {
                    out.push((self.range(reader), self.literal(value, of)));
                }
                continue;
            }
            let moved = match arg {
                Some(_) if kind.is_none() => self.value(value),
                _ => vec![self.literal(value, of)],
            };
            if let &[reader] = &readers[..]
                && !needs_a_name
                && self.body(reader) == body.first().copied()
                && let [piece] = &moved[..]
            {
                out.push((self.range(reader), piece.clone()));
                continue;
            }
            let text = self.text[self.range(binder)].to_string();
            let is_bound = self.words_of(call).contains(&text) || bound.contains(&&*text);
            let name = match is_bound || leaf::kind(&text) != Kind::Name {
                true if leaf::kind(&text) == Kind::Name => self.free_name(&text, 2),
                true => self.name_for(self.tree, value),
                false => text,
            };
            let key = self.key();
            self.bind(home, Piece::Name(name.clone(), key), moved)?;
            for &reader in &readers {
                out.push((self.first_part(reader), Piece::Name(name.clone(), key)));
            }
        }
        Ok(out)
    }

    /// Whether these look back at a parameter that gets a name which is computed in other ticks than the call: what the
    /// parameter was in the tick before is what the call got last.
    fn is_apart(&self, arg: usize, call: usize, readers: &[usize]) -> bool {
        let looks_back = |&reader: &usize| self.meanings.slot(reader) == Slot::Back;
        readers.iter().any(looks_back)
            && match self.meanings.means(arg) {
                Meaning::Bound(name) => !self.are_together(name, call),
                _ => false,
            }
    }

    /// Whether these look back at a parameter that gets a name at which nobody else does, and of which others read the value:
    /// where the copy looks back at the name itself, a number that is not finite counts for them, too (FINITE-16).
    fn is_held(&self, arg: usize, call: usize, readers: &[usize]) -> bool {
        let looks_back = |&reader: &usize| self.meanings.slot(reader) == Slot::Back;
        let Meaning::Bound(name) = self.meanings.means(arg) else {
            return false;
        };
        let mut others = self.readers(name);
        others.retain(|&reader| reader != arg);
        readers.iter().any(looks_back)
            && !self.is_apart(arg, call, readers)
            && !others.is_empty()
            && !others.iter().any(looks_back)
    }

    /// The words of the form on the top level in which a node stands.
    fn words_of(&self, mut node: usize) -> BTreeSet<String> {
        while let Some(around) = self.tree.around(node) {
            node = around;
        }
        let leaves = (node..self.tree.end(node)).filter_map(|leaf| self.tree.leaf(leaf));
        leaves
            .map(|text| before_the_point(text).to_string())
            .collect()
    }

    // The top level.

    fn declare(&mut self, text: &str) -> Result<(), Refusal> {
        self.declares(text, |own| Piece::new(&text[own]))
    }

    /// Puts forms on the top level, whose words `piece` gives for the bytes of them.
    pub(super) fn declares(
        &mut self,
        text: &str,
        piece: impl FnOnce(Range<usize>) -> Piece,
    ) -> Result<(), Refusal> {
        let wrong = || Refusal::Text(text.to_string());
        let new = read::read(text).map_err(|_| wrong())?;
        let meanings = self.meanings.coming_in(&new, self.brought, None);
        let (Some(&first), Some(&last)) = (new.tops().first(), new.tops().last()) else {
            return Err(wrong());
        };
        if new
            .tops()
            .iter()
            .any(|&top| meanings.slot(top) != Slot::Form)
        {
            return Err(wrong());
        }
        let tops = self.tree.tops();
        for (k, &top) in new.tops().iter().enumerate() {
            let taken = declared(&new, top).filter(|is| {
                let before = new.tops()[..k].iter().map(|&top| declared(&new, top));
                let mut others = before.chain(tops.iter().map(|&top| declared(self.tree, top)));
                others.any(|other| other.as_ref() == Some(is))
            });
            if let Some((_, name)) = taken {
                return Err(Refusal::Taken(name.to_string()));
            }
        }
        let own = new.nodes()[first].range().start..new.nodes()[last].range().end;
        let own = piece(own);
        let head = new.head(first);
        let alike = tops.iter().rfind(|&&top| self.tree.head(top) == head);
        let defines = head.is_some_and(|head| head.starts_with("def"));
        if let Some(&last) = alike.filter(|_| !defines) {
            let at = self.behind(self.range(last).end);
            self.cut(at..at, vec![Piece::Line(0), own]);
            return Ok(());
        }
        // A definition stands before what is computed, a declaration before the definitions.
        let before = tops.iter().find(|&&top| match self.meanings.slot(top) {
            Slot::Top => true,
            _ => !defines && !matches!(self.tree.head(top), Some("module" | "use")),
        });
        let (at, pieces) = match before {
            Some(&top) => {
                let at = self.above(self.range(top).start);
                (at, vec![own, Piece::Line(0), Piece::Line(0)])
            }
            None => match tops.last() {
                Some(&last) => {
                    let at = self.behind(self.range(last).end);
                    (at, vec![Piece::Line(0), Piece::Line(0), own])
                }
                None => (self.text.len(), vec![Piece::Line(0), own]),
            },
        };
        self.cut(at..at, pieces);
        Ok(())
    }

    fn remark(&mut self, place: &Place, text: &str) -> Result<(), Refusal> {
        if text.contains(['\n', '\r']) {
            return Err(Refusal::Text(text.to_string()));
        }
        let end = self.range(self.node(place)?).end;
        let line = self.text[end..]
            .find('\n')
            .map_or(self.text.len(), |k| end + k);
        let line = end + self.text[end..line].trim_end_matches('\r').len();
        let comment = self
            .comments
            .iter()
            .find(|c| c.start >= end && c.end == line);
        let Some(comment) = comment.cloned() else {
            // A string can go on behind the end of the line.
            let holds = |node: usize| {
                let range = self.range(node);
                self.tree.leaf(node).is_some() && range.start < line && line < range.end
            };
            if (0..self.tree.size()).any(holds) {
                return Err(Refusal::Place);
            }
            if !text.is_empty() {
                let at = end + self.text[end..line].trim_end().len();
                self.cut(at..at, vec![Piece::New(format!("  ; {text}"))]);
            }
            return Ok(());
        };
        self.dropped.push(comment.start);
        let own = &self.text[comment.clone()];
        let sign = own.len() - own.trim_start_matches(';').trim_start_matches(' ').len();
        if text.is_empty() {
            let before = self.text[..comment.start]
                .trim_end_matches([' ', '\t'])
                .len();
            self.cut(before..comment.end, Vec::new());
        } else {
            self.cut(comment.start + sign..comment.end, vec![Piece::new(text)]);
        }
        Ok(())
    }
}
