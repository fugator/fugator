//! What the text says before anything is drawn: at which form a cell arises, and what each `defop`
//! reads, keeps and does, itself and in what it calls.

use std::collections::{BTreeSet, HashMap};

use crate::leaf::{Initial, Kind, initial, kind};
use crate::meaning::{
    ENTERED, KEEPERS, Meaning, Meanings, Slot, before_the_point, defines_an_operator,
};
use crate::read::Tree;

/// The names that stand for something from outside (PURE-49, TIME-22).
pub(super) const TIMES: [&str; 4] = ["now", "tick-dt", "tick-rate", "wall-clock"];

/// The forms that read something from outside by its name (PURE-49, FILE-41, FILE-76, MODEL-01, DEVICE-44,
/// DEVICE-46, LINE-38).
const BY_NAME: [&str; 13] = [
    "control", "fired?", "stored", "file", "model", "texture", "audio", "ended?", "duration",
    "ok?", "ready?", "age", "position",
];

/// The other forms that read something from outside, or of the place where they stand (PURE-49).
const READERS: [&str; 6] = ["port", ENTERED, "new-id", "random", "random2", "random3"];

/// The effects (EFFECT-01).
const EFFECTS: [&str; 4] = ["send", "output", "emit", "Save"];

/// The signs, all of whose arguments stand by their number: a keyword there is a value.
pub(super) const SIGNS: [&str; 13] = [
    "+", "-", "*", "/", "mod", "<", "=", "not", "and", "or", ">", ">=", "<=",
];

/// The others that take any number of arguments, and `hash` and its kin, whose arguments may be
/// keywords (DEFOP-26, RAND-01, RAND-05, ID-03, ID-04).
const OF_ANY_NUMBER: [&str; 14] = [
    "list",
    "format",
    "vec2",
    "vec3",
    "vec4",
    "ivec2",
    "ivec3",
    "hash",
    "hash-float",
    "random",
    "random2",
    "random3",
    "new-id",
    "id-of",
];

/// Whether a call with this head reads something from outside or of its place. A `texture` with a name that
/// the program binds only makes a picture of its value.
pub(super) fn reads_outside(tree: &Tree, meanings: &Meanings, call: usize, head: &str) -> bool {
    match head {
        // The name of an operator hides no source (MOD-15).
        "texture" => named_by(tree, call).is_some_and(|(of, _)| match meanings.means(of) {
            Meaning::Bound(binder) => names_an_operator(tree, binder),
            _ => true,
        }),
        head => BY_NAME.contains(&head) || READERS.contains(&head),
    }
}

/// Whether this node is the name of an operator that a form on the top level defines.
fn names_an_operator(tree: &Tree, binder: usize) -> bool {
    let is_defined = |&form: &usize| {
        let defines = tree.head(form).is_some_and(defines_an_operator);
        defines && tree.around(form).is_none() && tree.children(form).get(1) == Some(&binder)
    };
    tree.around(binder).filter(is_defined).is_some()
}

/// What stands behind the head of a call, where it is a name, or one of a part of a `Timeline`, and its text.
fn named_by<'a>(tree: &Tree<'a>, call: usize) -> Option<(usize, &'a str)> {
    let &of = tree.children(call).get(1)?;
    let text = tree.leaf(of)?;
    matches!(kind(text), Kind::Name | Kind::FieldPath).then_some((of, text))
}

/// Whether an operator of the library takes any number of arguments, so that a keyword among them is a
/// value.
pub(super) fn takes_any_number(name: &str) -> bool {
    SIGNS.contains(&name) || OF_ANY_NUMBER.contains(&name)
}

/// What is known of a `defop` without computing anything.
#[derive(Clone, Debug, Default)]
pub(super) struct Known {
    /// The names of its parameters that are given by their number.
    pub parameters: Vec<Option<String>>,
    /// What it reads from outside, itself or in what it calls, in the order in which the text
    /// names it first (PURE-51).
    pub reads: Vec<String>,
    /// Whether a cell arises in it, itself or in what it calls (DEFOP-19).
    pub state: bool,
    /// Whether an effect stands in it, itself or in what it calls (EFFECT-01).
    pub effect: bool,
    /// Whether it gives `Unit`.
    pub unit: bool,
}

/// What a `defop` reads, keeps and does, as far as it is found.
#[derive(Clone, Debug, Default, PartialEq)]
struct Facts {
    /// The numbers of what it reads among all that the text reads, but for `(entered?)`.
    reads: BTreeSet<usize>,
    state: bool,
    effect: bool,
    /// Whether it reads `(entered?)` at its call (DEFOP-17).
    enters: bool,
}

impl Facts {
    /// Takes in what a call brings, which may stand in a branch of its own there (DEFOP-18).
    fn call(&mut self, of: &Facts, apart: bool) {
        self.reads.extend(&of.reads);
        self.effect |= of.effect;
        self.state |= of.state || of.enters && apart;
        self.enters |= of.enters && !apart;
    }
}

/// What the operators of a text read, each with a number, in the order in which the text names it.
#[derive(Default)]
struct Reads {
    all: Vec<String>,
    numbers: HashMap<String, usize>,
}

impl Reads {
    fn number(&mut self, read: String) -> usize {
        if let Some(&number) = self.numbers.get(&read) {
            return number;
        }
        self.all.push(read.clone());
        self.numbers.insert(read, self.all.len() - 1);
        self.all.len() - 1
    }
}

/// What the text says of its forms.
pub(super) struct Text<'a> {
    /// For each node whether a cell arises at it, itself or in the operator it calls.
    cells: Vec<bool>,
    /// For each node whether it is an effect, itself or through the operator it calls.
    effects: Vec<bool>,
    /// The operators of the text, by the node that names them.
    named: HashMap<usize, &'a str>,
    /// What is known of the operators of a name: of a sign there may be several, and which of them
    /// a call means only the types say (DEFOP-40). So here stands what any of them does.
    operators: HashMap<&'a str, Known>,
    /// What is known of the `defop` at a node.
    definitions: HashMap<usize, Known>,
    /// The records and the cases that the text defines, these with the names of their fields.
    built: HashMap<&'a str, Option<Vec<Option<String>>>>,
}

impl<'a> Text<'a> {
    pub(super) fn of(tree: &Tree<'a>, meanings: &Meanings<'_, 'a>) -> Self {
        let mut out = Text {
            cells: vec![false; tree.size()],
            effects: vec![false; tree.size()],
            named: HashMap::new(),
            operators: HashMap::new(),
            definitions: HashMap::new(),
            built: HashMap::new(),
        };
        let mut forms = Vec::new();
        for &top in tree.tops() {
            let children = tree.children(top);
            let Some((&binder, name)) = children.get(1).and_then(|k| Some((k, tree.leaf(*k)?)))
            else {
                continue;
            };
            match tree.head(top) {
                Some(head) if defines_an_operator(head) => {
                    out.named.insert(binder, name);
                    forms.push((top, name));
                }
                // REC-01: it is built by the names of its fields.
                Some("defrecord") => {
                    out.built.insert(name, None);
                }
                Some("defenum") => {
                    for &case in &children[2..] {
                        if let Some(head) = tree.head(case) {
                            let fields = names_of(tree, &tree.children(case)[1..]);
                            out.built.insert(head, Some(fields));
                        }
                    }
                }
                _ => {}
            }
        }
        out.know(tree, meanings, &forms);
        out
    }

    /// Whether a name is that of a `defop`.
    pub(super) fn is_a_definition(&self, binder: usize) -> bool {
        self.named.contains_key(&binder)
    }

    /// What is known of the operators that a name means.
    pub(super) fn operator(&self, meaning: Meaning) -> Option<&Known> {
        match meaning {
            Meaning::Bound(binder) => self.operators.get(self.named.get(&binder)?),
            _ => None,
        }
    }

    /// What is known of the `defop` that stands at this node.
    pub(super) fn definition(&self, form: usize) -> Option<&Known> {
        self.definitions.get(&form)
    }

    /// The names of the fields of a case that the text defines, where they have one (ENUM-01).
    pub(super) fn fields(&self, name: &str) -> Option<&Vec<Option<String>>> {
        self.built.get(name)?.as_ref()
    }

    /// Whether a cell arises at this form, or in the operator that it calls.
    pub(super) fn keeps(&self, form: usize) -> bool {
        self.cells[form]
    }

    /// Whether this form is an effect, or the operator that it calls does one.
    pub(super) fn does(&self, form: usize) -> bool {
        self.effects[form]
    }

    /// Whether this head is that of an effect: a case of the program may have the same name.
    pub(super) fn is_an_effect(&self, head: &str) -> bool {
        EFFECTS.contains(&head) && !self.built.contains_key(head)
    }

    /// Finds out what the operators and the forms read, keep and do.
    fn know(&mut self, tree: &Tree<'a>, meanings: &Meanings<'_, 'a>, forms: &[(usize, &'a str)]) {
        let apart = self.stand_apart(tree, meanings);
        let mut by_name: HashMap<&str, Vec<usize>> = HashMap::new();
        for (k, &(_, name)) in forms.iter().enumerate() {
            by_name.entry(name).or_default().push(k);
        }
        // The operators that a node names where it is computed: its head, or itself.
        let called = |node: usize| -> &[usize] {
            let is_named = meanings.is_an_expression(node) || meanings.slot(node) == Slot::Head;
            let name = match meanings.means(node) {
                Meaning::Bound(binder) if is_named => self.named.get(&binder),
                _ => None,
            };
            name.map_or(&[], |name| &by_name[name])
        };
        // What each brings by itself, and which others it calls, each once for a place apart.
        let mut reads = Reads::default();
        let mut facts = vec![Facts::default(); forms.len()];
        let mut calls: Vec<Vec<(usize, bool)>> = vec![Vec::new(); forms.len()];
        for (k, &(form, _)) in forms.iter().enumerate() {
            // NATIVE-26: only with these words it keeps state.
            let mut options = tree.children(form).windows(2);
            facts[k].state = tree.head(form) == Some("defnative")
                && options.any(|of| {
                    tree.keyword(of[0]) == Some(":state") && tree.keyword(of[1]) == Some(":opaque")
                });
            let within = apart.iter().enumerate();
            for (node, &apart) in within.take(tree.end(form)).skip(form) {
                if tree.leaf(node).is_some() {
                    calls[k].extend(called(node).iter().map(|&other| (other, apart)));
                }
                if let Some(head) = form_of(meanings, node) {
                    facts[k].effect |= self.is_an_effect(head);
                    facts[k].enters |= head == ENTERED && !apart;
                    facts[k].state |= is_a_cell(tree, meanings, node, head, self, apart);
                }
                if let Some(read) = reading(tree, meanings, node) {
                    let is_a_bit = read == ENTERED;
                    let number = reads.number(read);
                    if !is_a_bit {
                        facts[k].reads.insert(number);
                    }
                }
            }
            calls[k].sort_unstable();
            calls[k].dedup();
        }
        with_what_they_call(&mut facts, &calls);
        for (node, &apart) in apart.iter().enumerate() {
            let own = form_of(meanings, node);
            if let Some(head) = own {
                self.effects[node] = self.is_an_effect(head);
                self.cells[node] = is_a_cell(tree, meanings, node, head, self, apart);
            } else if let Some(&[head, ..]) = tree.call_of(node) {
                let others = called(head).iter().map(|&k| &facts[k]);
                self.effects[node] = others.clone().any(|of| of.effect);
                self.cells[node] = others.clone().any(|of| of.state || of.enters && apart);
            }
        }
        self.each_with_state(tree, meanings);
        for (k, &(form, name)) in forms.iter().enumerate() {
            if facts[k].enters {
                let number = reads.number(ENTERED.to_string());
                facts[k].reads.insert(number);
            }
            let is_one = by_name[name].len() == 1 && !SIGNS.contains(&name);
            let (parameters, unit) = signature(tree, form);
            let known = Known {
                parameters: if is_one { parameters } else { Vec::new() },
                reads: facts[k]
                    .reads
                    .iter()
                    .map(|&n| reads.all[n].clone())
                    .collect(),
                state: facts[k].state,
                effect: facts[k].effect,
                unit,
            };
            let merged = self.operators.entry(name).or_insert_with(|| known.clone());
            merged.state |= known.state;
            merged.effect |= known.effect;
            merged.unit &= known.unit;
            if !is_one {
                let new = known.reads.iter().filter(|r| !merged.reads.contains(r));
                let new: Vec<String> = new.cloned().collect();
                merged.reads.extend(new);
            }
            self.definitions.insert(form, known);
        }
    }

    /// For each node whether it stands in a branch of its own or in the body of a `for-each`, where
    /// `(entered?)` is a cell (PURE-01, EACH-39), also with a `fn` between (FN-12).
    fn stand_apart(&self, tree: &Tree<'a>, meanings: &Meanings<'_, 'a>) -> Vec<bool> {
        let mut apart = vec![false; tree.size()];
        for node in 0..tree.size() {
            let Some(around) = tree.around(node) else {
                continue;
            };
            // STEP-37: whatever a `sequence` arrives at is a context.
            let is_a_step = form_of(meanings, around) == Some("sequence");
            let is_a_branch = match tree.around(around) {
                // A branch of a `match` is a bracket of its form, and so is a case of a `cond` (COND-03).
                Some(form) if meanings.slot(around) == Slot::Part => {
                    matches!(meanings.form(form), Some("match" | "xfade" | "cond"))
                }
                // EFFECT-18: `when` is an `if`.
                _ => matches!(
                    meanings.form(around),
                    Some("if" | "cond" | "for-each" | "when" | "hold-when")
                ),
            };
            let is_a_body = matches!(meanings.slot(node), Slot::Body { .. });
            apart[node] = apart[around] || is_a_step || is_a_body && is_a_branch;
        }
        apart
    }

    /// PURE-01: a `for-each` keeps state where a cell arises in its body. That of a `prev` belongs
    /// to the name it looks back at, and lies where this is bound (DEFOP-16).
    fn each_with_state(&mut self, tree: &Tree<'a>, meanings: &Meanings<'_, 'a>) {
        // For each node the last place in the text to which a cell in it belongs.
        let mut last: Vec<Option<usize>> = vec![None; tree.size()];
        for node in (0..tree.size()).rev() {
            if self.cells[node] {
                let back = tree.children(node).get(1).copied();
                let back = back.filter(|&k| meanings.slot(k) == Slot::Back);
                let place = match back.map(|back| meanings.means(back)) {
                    // A name that is bound later stands in a `let` around it all.
                    Some(Meaning::Bound(binder)) if binder < node => binder,
                    Some(Meaning::Bound(binder)) => tree.around(binder).unwrap_or(node),
                    _ => node,
                };
                last[node] = last[node].max(Some(place));
            }
            if meanings.form(node) == Some("for-each") {
                let body = tree.children(node).iter().skip(2);
                self.cells[node] = body.filter_map(|&k| last[k]).any(|place| place >= node);
            }
            if let Some(around) = tree.around(node) {
                last[around] = last[around].max(last[node]);
            }
        }
    }
}

/// The head of a form that is an expression: a parameter and a pattern are brackets, too.
fn form_of<'a>(meanings: &Meanings<'_, 'a>, node: usize) -> Option<&'a str> {
    let head = meanings.form(node);
    head.filter(|_| meanings.is_an_expression(node))
}

/// Whether a cell arises at the form itself.
fn is_a_cell(
    tree: &Tree,
    meanings: &Meanings,
    form: usize,
    head: &str,
    text: &Text,
    apart: bool,
) -> bool {
    let children = tree.children(form);
    let says = |word: &str, value: Option<&str>| {
        let words = children.iter().enumerate();
        let mut words = words.filter(|&(_, &k)| tree.keyword(k) == Some(word));
        words.any(|(k, _)| {
            let given = children.get(k + 1).and_then(|&k| tree.leaf(k));
            value.is_none() || given == value
        })
    };
    match head {
        // DEFOP-15, DEFOP-20: on a name that nothing here binds, or that of an operator, it only reads.
        "prev" => match children.get(1) {
            // HOLE-04.
            Some(&back) if tree.leaf(back) == Some("_") => false,
            Some(&back) if meanings.slot(back) == Slot::Back => match meanings.means(back) {
                Meaning::Bound(binder) => !text.is_a_definition(binder),
                Meaning::Free => false,
                Meaning::Doubt => true,
            },
            _ => true,
        },
        ENTERED => apart,
        // FADE-25, FADE-30.
        "xfade" => says(":time", None) || says(":inactive", Some(":reset")),
        "port" => says(":read", Some(":interpolated")),
        "try" => says(":hold", None),
        head => KEEPERS.contains(&head),
    }
}

/// What this node reads from outside, as one says it at a call: the name of the Control, the port,
/// the time.
pub(super) fn reading(tree: &Tree, meanings: &Meanings, node: usize) -> Option<String> {
    if let Some(text) = tree.leaf(node) {
        // DEFOP-20: a `prev` on a name that nothing here binds reads it.
        let is_read = match meanings.slot(node) {
            Slot::Back => true,
            _ => meanings.is_an_expression(node) && TIMES.contains(&before_the_point(text)),
        };
        let is_free = || meanings.means(node) == Meaning::Free;
        return (is_read && is_free()).then(|| before_the_point(text).to_string());
    }
    let head = form_of(meanings, node)?;
    let words = tree.children(node)[1..].iter();
    let words: Vec<&str> = words.map_while(|&k| tree.name(k)).collect();
    // It does where it has one of these options, or where it needs none.
    let counts = |options: &[&str]| {
        let mut words = tree.children(node).iter().filter_map(|&k| tree.keyword(k));
        let does = options.is_empty() || words.any(|word| options.contains(&word));
        does.then(|| TIMES[1].to_string())
    };
    match head {
        head if BY_NAME.contains(&head) && reads_outside(tree, meanings, node, head) => {
            named_by(tree, node).map(|(_, name)| name.to_string())
        }
        "port" => (words.len() > 1).then(|| words[..2].join(".")),
        "layout" | "text" => {
            // The font that it names (LETTER-06).
            let mut children = tree.children(node).iter();
            children.find(|&&k| tree.keyword(k) == Some(":font"))?;
            tree.name(*children.next()?).map(str::to_string)
        }
        "rel" => Some(head.to_string()),
        // FADE-32, FADE-44, STEP-09, STEP-13, STEP-15: what blends or waits counts its time.
        "xfade" => counts(&[":time"]),
        "stay" | "wait-for" => counts(&[":for", ":timeout"]),
        // LINE-21.
        "retain" | "wait" | "playhead" | "passed?" => counts(&[]),
        head => READERS.contains(&head).then(|| head.to_string()),
    }
}

/// The names of the entries `(name T)`; one that is a type has none, as `(List T)`.
fn names_of(tree: &Tree, entries: &[usize]) -> Vec<Option<String>> {
    let is_a_type = |name: &str| initial(name) == Initial::Capital;
    let name = |&entry| tree.head(entry).filter(|name| !is_a_type(name));
    let names = entries.iter().map(name);
    names.map(|name| name.map(str::to_string)).collect()
}

/// The names of the parameters of a `defop` that are given by their number, and whether it gives
/// `Unit`.
fn signature(tree: &Tree, form: usize) -> (Vec<Option<String>>, bool) {
    let children = tree.children(form);
    let entries = children.get(2).and_then(|&k| tree.square(k)).unwrap_or(&[]);
    // Neither a keyword nor what follows one.
    let is_a_word = |k: usize| tree.keyword(entries[k]).is_some();
    let by_number = |&k: &usize| !is_a_word(k) && (k == 0 || !is_a_word(k - 1));
    let numbered = (0..entries.len()).filter(by_number).map(|k| entries[k]);
    let numbered: Vec<usize> = numbered.collect();
    let arrow = children.iter().position(|&k| tree.leaf(k) == Some("->"));
    let gives = arrow.and_then(|k| children.get(k + 1));
    let unit = gives.is_some_and(|&k| tree.leaf(k) == Some("Unit"));
    (names_of(tree, &numbered), unit)
}

/// What an operator reads, keeps and does, those read, keep and do that call it.
fn with_what_they_call(facts: &mut [Facts], calls: &[Vec<(usize, bool)>]) {
    // Each comes after those it calls, so that only circles need another round.
    let order = callees_first(calls);
    loop {
        let mut changed = false;
        for &k in &order {
            let mut new = facts[k].clone();
            for &(other, apart) in &calls[k] {
                new.call(&facts[other], apart);
            }
            changed |= new != facts[k];
            facts[k] = new;
        }
        if !changed {
            break;
        }
    }
}

/// The numbers of all, each after those it calls where no circle leads back to it.
fn callees_first(calls: &[Vec<(usize, bool)>]) -> Vec<usize> {
    let mut order = Vec::with_capacity(calls.len());
    let mut met = vec![false; calls.len()];
    for start in 0..calls.len() {
        let mut way = vec![(start, 0)];
        while let Some((at, k)) = way.pop() {
            if k == 0 && std::mem::replace(&mut met[at], true) {
                continue;
            }
            match calls[at].get(k) {
                None => order.push(at),
                Some(&(to, _)) => {
                    way.push((at, k + 1));
                    if !met[to] {
                        way.push((to, 0));
                    }
                }
            }
        }
    }
    order
}
