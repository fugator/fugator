//! Which nodes fit where a new one is to go.
//!
//! The checker says it of each of them, with the node in the program: one fits if no error comes with it. It is asked
//! only of those whose types can go there, and of many at once first ([`Together`]). What a node takes and gives it says of
//! its call with a hole at each input.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;
use std::panic::resume_unwind;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

use super::beside::Brings;
use super::{Item, Offer, Spot, library};
use crate::check::TypeAt;
use crate::edit::{Change, Refusal};
use crate::graph::wrong::{Wrong, judged};
use crate::leaf::{self, Initial, initial};
use crate::read::{self, Tree};
use crate::unfinished::Expected;
use crate::{Program, Size, findings_and_types};

/// How many nodes stand in one text at most. What the checker does with holes takes longer the more of them there are.
const AT_ONCE: usize = 16;

/// On how many threads at most. Half of what the computer has stays for the program that performs meanwhile.
const THREADS: usize = 8;

/// How the codes of errors begin that say something of a type.
const OF_A_TYPE: &str = "E-TYP-";

/// The name of what stands in the program only for a question to the checker.
const PROBE: &str = "probe";

/// The nodes of the library, with the types of what they take and give.
pub(super) fn library() -> &'static [Item] {
    static LIBRARY: OnceLock<Vec<Item>> = OnceLock::new();
    LIBRARY.get_or_init(|| {
        let topics = library::TOPICS.iter();
        let lines = topics.flat_map(|&(topic, lines)| lines.lines().map(move |line| (topic, line)));
        let items = lines.map(|(topic, line)| Item::of_the_library(topic, line));
        let mut items: Vec<Item> = items.collect();
        find_types(&mut items, Size::Unknown, PROBE, |node| {
            Some(node.to_string())
        });
        items
    })
}

/// Writes to each of these nodes what the checker knows of the types of its inputs and of what it gives. `put` gives the
/// text of a program with a node in it.
fn find_types(
    items: &mut [Item],
    size: Size,
    name: &str,
    put: impl Fn(&str) -> Option<String> + Sync,
) {
    let known = {
        let parts: Vec<&[Item]> = items.chunks(AT_ONCE).collect();
        on_threads(parts.len(), |k| types(parts[k], size, name, &put))
    };
    for (items, known) in items.chunks_mut(AT_ONCE).zip(known) {
        let known = known.unwrap_or_default();
        let mut known = known
            .into_iter()
            .map(|of| of.and_then(|of| written(of.taken)));
        for item in items {
            let gives = known.next().flatten();
            item.gives = item.gives.take().or(gives);
            let needs = item.needs.iter_mut().map(|need| &mut need.input);
            for input in needs.chain(item.more.iter_mut().map(|more| &mut more.0)) {
                let of = known.next().flatten();
                input.of = input.of.take().or(of);
            }
        }
    }
}

/// The types of these nodes, all of them in one text: of each what it gives, and what goes into it.
fn types(
    items: &[Item],
    size: Size,
    name: &str,
    put: impl Fn(&str) -> Option<String>,
) -> Option<Vec<Option<TypeAt>>> {
    let mut node = "(let [".to_string();
    let mut places = Vec::new();
    for (k, item) in items.iter().enumerate() {
        let (text, holes) = item.with_all();
        node += &format!("{name}-{k} ");
        let at = node.len();
        places.push(at..at + text.len());
        places.extend(holes.into_iter().map(|hole| at + hole..at + hole + 1));
        node += &format!("{text} ");
    }
    node += "] 0)";
    let text = put(&node)?;
    let begin = text.find(&node)?;
    let places = places.iter();
    let places = places.map(|of| of.start + begin..of.end + begin);
    let mut types = Vec::new();
    let program = Program { text: &text, size };
    findings_and_types(&program, |_| (places.collect(), &mut types))?;
    Some(types)
}

fn written(of: Expected) -> Option<String> {
    match of {
        Expected::Type(of) if of != "?" => Some(of),
        _ => None,
    }
}

/// The nodes that fit there, in the order of the list: the own ones of the program, those of modules beside it, and those
/// of the library. `put` writes a node there whose hole of this number gets the wire.
pub(super) fn fitting(
    program: &Program<'_>,
    mut own: Vec<Item>,
    beside: Vec<Item>,
    spot: Spot,
    put: impl Fn(&str, Option<usize>, Option<&Brings>) -> Result<Change, Refusal> + Sync,
    is_wanted: impl Fn() -> bool + Sync,
) -> Result<Vec<Offer>, Refusal> {
    let mut name = PROBE.to_string();
    while program.text.contains(&name) {
        name += PROBE;
    }
    let size = program.size;
    find_types(&mut own, size, &name, |node| {
        Some(put(node, None, None).ok()?.text)
    });
    let of_the_library = library().iter();
    let of_the_library = of_the_library.filter(|of| own.iter().all(|own| own.name != of.name));
    let items: Vec<Item> = own
        .iter()
        .chain(&beside)
        .chain(of_the_library)
        .cloned()
        .collect();
    let asked = Asked {
        items: &items,
        at_once: AT_ONCE,
    };
    of_these(program, asked, spot, &name, put, is_wanted)
}

/// Of which nodes one asks, and of how many of them at once.
struct Asked<'t> {
    items: &'t [Item],
    at_once: usize,
}

/// Those of these nodes that fit there, as far as that is wanted.
fn of_these(
    program: &Program<'_>,
    Asked { items, at_once }: Asked<'_>,
    spot: Spot,
    name: &str,
    put: impl Fn(&str, Option<usize>, Option<&Brings>) -> Result<Change, Refusal> + Sync,
    is_wanted: impl Fn() -> bool + Sync,
) -> Result<Vec<Offer>, Refusal> {
    let size = program.size;
    let place = Place::of(program, spot, name, &put)?;
    let Some(before) = judged(program) else {
        // The engine does not know all of the program, and so not what fits.
        let offers = items.iter().filter_map(|item| match spot {
            Spot::Free(_) => Some(item.offer(None)),
            _ => Some(item.offer(Some(*item.takes().first()?))),
        });
        return Ok(offers.collect());
    };
    let before = counted(&before.errors);
    let is_right = |offer: &Offer| {
        let change = put(&offer.node, offer.hole, offer.brings.as_deref()).ok()?;
        let text = &change.text;
        let then = judged(&Program { text, size })?;
        let in_it = InIt::of(offer, &change, &then.expressions);
        let is_in_it = then.errors.iter().any(|of| in_it.has(of, &place.own));
        let is_new =
            |(code, count): (&&str, &usize)| before.get(code).is_none_or(|had| had < count);
        (!is_in_it && !counted(&then.errors).iter().any(is_new)).then_some(())
    };
    let mut together = Together {
        is_heard: false,
        place: &place,
        before: &before,
        size,
        name,
        is_read: matches!(spot, Spot::Before(_)),
        put: &|node, hole| put(node, hole, None),
    };
    together.is_heard = together.can_be_asked();
    let known = together.of(items, at_once, &is_wanted);
    let offers = on_threads(items.len(), |k| {
        let tries = place.tries(&items[k]).into_iter().zip(&known[k]);
        let tries = tries.filter(|(_, fits)| **fits != Some(false));
        let mut offers = tries.map(|(wire, fits)| (items[k].offer(wire), *fits));
        let is_right =
            |offer: &Offer, fits: Option<bool>| fits == Some(true) || is_right(offer).is_some();
        let offer = offers.find(|(offer, fits)| is_wanted() && is_right(offer, *fits))?;
        Some(place.with_types(offer.0))
    });
    Ok(offers.into_iter().flatten().collect())
}

/// Many nodes in one text, of which none sees another one.
///
/// Where the checker says nothing new of such a text, each of them fits as far as it goes by itself; that is all where nobody
/// reads a new node, as on free ground and behind a wire. And where the wire has the wrong type for a node, that one does not
/// fit there. Of all others nothing is known. Nor is it where one node could say something for another one, or the checker says
/// less of a node that stands alone:
///
/// - where the type of the wire is still open, or no operator of the program can take it: one stands before all the nodes, so
///   that none of them says first what the wire is (`x` in a `(fn [x] …)` is what the first of its readers takes);
/// - where the node binds a name that the wire has;
/// - where the node is read and the program has an error, which can hide another one around it.
struct Together<'t> {
    /// Whether the checker is asked about many at once.
    is_heard: bool,
    place: &'t Place,
    before: &'t BTreeMap<&'t str, usize>,
    size: Size,
    name: &'t str,
    /// Something goes on from the new node.
    is_read: bool,
    put: &'t Put<'t>,
}

/// What brings a node into the program, with the wire at this hole.
type Put<'t> = dyn Fn(&str, Option<usize>) -> Result<Change, Refusal> + Sync + 't;

impl Together<'_> {
    fn can_be_asked(&self) -> bool {
        self.place.is_settled
            && (!self.is_read || self.before.is_empty())
            && (!self.place.has_a_wire || self.wrong_among(&[], &[]).is_some())
    }

    /// For each of these nodes and each input that the wire can go into, in the order of [`Place::tries`]: whether it fits, as
    /// far as that is known now.
    fn of(
        &self,
        items: &[Item],
        at_once: usize,
        is_wanted: impl Fn() -> bool + Sync,
    ) -> Vec<Vec<Option<bool>>> {
        let mut known: Vec<Vec<Option<bool>>> = Vec::new();
        let mut asked = Vec::new();
        for (k, item) in items.iter().enumerate() {
            let tries = self.place.tries(item);
            known.push(vec![None; tries.len()]);
            // What comes into the program with a node is there for it alone.
            if self.is_heard && item.brings.is_none() {
                let tries = tries.into_iter().enumerate();
                asked.extend(tries.filter_map(|(n, wire)| Some((k, n, self.written(item, wire)?))));
            }
        }
        // A hole can hide an error anywhere in the program (FIND-17), so none stands beside a node that has none, but for one in a
        // function.
        let (open, whole): (Vec<_>, Vec<_>) =
            asked.into_iter().partition(|(_, _, node)| has_a_hole(node));
        let parts: Vec<_> = whole.chunks(at_once).chain(open.chunks(at_once)).collect();
        let found = on_threads(parts.len(), |part| {
            let nodes: Vec<&str> = parts[part].iter().map(|(_, _, node)| &**node).collect();
            let mut fits = vec![None; nodes.len()];
            self.asks(&nodes, (0..nodes.len()).collect(), &mut fits, &is_wanted);
            fits
        });
        for ((k, n, _), fits) in parts.into_iter().flatten().zip(found.into_iter().flatten()) {
            known[*k][*n] = fits;
        }
        known
    }

    /// The text of a node with the wire at this input; none if one has to ask of it alone.
    fn written(&self, item: &Item, wire: Option<usize>) -> Option<String> {
        let Some((mut node, at)) = wire.map(|of| item.with(of)) else {
            // Only of a wire one hears where the node is read.
            return (!self.is_read).then(|| item.node.clone());
        };
        let bound = node[..at].rsplit_once(']').map_or("", |of| of.0);
        if words(bound).any(|name| words(&self.place.wire).any(|of| of == name)) {
            return None;
        }
        node.replace_range(at..at + 1, self.name);
        Some(node)
    }

    /// Asks the checker about those of the nodes with these numbers, until it has said something of each of them. What it
    /// would say of one alone it is asked later, and so it is of each that is read: of those only one question says which of
    /// them the wire has the wrong type for.
    fn asks(
        &self,
        nodes: &[&str],
        mut left: Vec<usize>,
        fits: &mut [Option<bool>],
        is_wanted: &impl Fn() -> bool,
    ) {
        while left.len() > 1 && is_wanted() {
            let wrong = self.wrong_among(nodes, &left);
            let surely = wrong
                .iter()
                .flatten()
                .filter(|(_, is_the_wire)| **is_the_wire);
            surely.for_each(|(&k, _)| fits[k] = Some(false));
            if self.is_read {
                return;
            }
            match wrong {
                Some(wrong) if wrong.is_empty() => {
                    left.iter().for_each(|&k| fits[k] = Some(true));
                    return;
                }
                Some(wrong) => left.retain(|k| !wrong.contains_key(k)),
                // One of them is enough for that.
                None => {
                    let others = left.split_off(left.len() / 2);
                    self.asks(nodes, others, fits, is_wanted);
                }
            }
        }
    }

    /// Those of these nodes in which the checker finds an error where they stand together in the program, and whether it is the
    /// wire that has the wrong type for them, wherever they stand; none if there is an error elsewhere that was not there before.
    /// No node sees another one, so that no hole in it says what is open there (TYPE-35).
    fn wrong_among(&self, nodes: &[&str], among: &[usize]) -> Option<BTreeMap<usize, bool>> {
        let name = self.name;
        let (mut text, hole) = match self.place.has_a_wire {
            true => (
                format!("(let [{name} _ {name}-is ({name}-takes {name})"),
                Some(0),
            ),
            false => ("(let [".to_string(), None),
        };
        let mut places = Vec::new();
        for &k in among {
            text += &format!(" {name}-{k} (let [{name}-{k} ");
            places.push((k, text.len()..text.len() + nodes[k].len()));
            text += &format!("{}] 0)", nodes[k]);
        }
        text += &format!("] {}", if self.place.has_a_wire { name } else { "0" });
        // The hole for the wire is the only one that the text has before its first node.
        let there = (self.put)(&(text.clone() + ")"), hole).ok()?.text;
        let first = match self.place.has_a_wire {
            true => format!(" {name}-is "),
            false => format!(" {name}-{} ", among.first()?),
        };
        let there = match &self.place.fits_by {
            Some(of) if self.place.has_a_wire => {
                let takes = format!("(defop {name}-takes [(x {of})] -> Int 0)\n");
                before_the_form(&there, there.find(&first)?, &takes)?
            }
            _ => there,
        };
        let then = judged(&Program {
            text: &there,
            size: self.size,
        })?;
        let begin = there.find(&first)? as isize - text.find(&first)? as isize;
        let place_of = |at: usize| {
            let at = usize::try_from(at as isize - begin).ok()?;
            places
                .iter()
                .find(|(_, of)| of.contains(&at))
                .map(|of| of.0)
        };
        let (mut wrong, mut others) = (BTreeMap::new(), Vec::new());
        for of in then.errors {
            match place_of(of.range.start) {
                Some(k) => {
                    let is_the_wire = there.get(of.range) == Some(name);
                    let one = wrong.entry(k).or_insert(false);
                    *one |= is_the_wire && of.code.starts_with(OF_A_TYPE);
                }
                None => others.push(of),
            }
        }
        let is_new =
            |(code, count): (&&str, &usize)| self.before.get(code).is_none_or(|had| had < count);
        (!counted(&others).iter().any(is_new)).then_some(wrong)
    }
}

/// The words of a text, each part of a field path as one of its own.
fn words(text: &str) -> impl Iterator<Item = &str> {
    let is_between = |of: char| of.is_whitespace() || "()[]{}.".contains(of);
    text.split(is_between).filter(|word| !word.is_empty())
}

/// Whether something can still come into this node that the program does at once, so not in a function.
fn has_a_hole(node: &str) -> bool {
    let Ok(tree) = read::read(node) else {
        return true;
    };
    let functions = (0..tree.size()).filter(|&of| tree.head(of) == Some("fn"));
    let functions: Vec<_> = functions.map(|of| of..tree.end(of)).collect();
    let mut holes = (0..tree.size()).filter(|&of| tree.leaf(of) == Some("_"));
    holes.any(|hole| !functions.iter().any(|of| of.contains(&hole)))
}

/// The text with this before the form of the top level in which the byte `at` stands.
fn before_the_form(text: &str, at: usize, new: &str) -> Option<String> {
    let tree = read::read(text).ok()?;
    let mut ranges = tree.tops().iter().map(|&top| tree.nodes()[top].range());
    let begin = ranges.find(|of| of.contains(&at))?.start;
    Some(format!("{}{new}{}", &text[..begin], &text[begin..]))
}

/// Where the new node goes.
struct Place {
    /// Whether a wire has to go into the node.
    has_a_wire: bool,
    /// What stands there for the wire, as text.
    wire: String,
    /// Whether the node can come in the place of what stands there.
    gives_way: bool,
    /// The type of what the wire carries, as far as it is known.
    carries: Option<String>,
    /// The same as far as the program says it, where it leaves several types open: only by that a node can be left out
    /// before the checker is asked.
    fits_by: Option<String>,
    /// The codes of the errors that this has itself, wherever it goes.
    own: BTreeSet<String>,
    /// Whether there is no wire, or nothing is open in the type of what it carries.
    is_settled: bool,
}

impl Place {
    fn of(
        program: &Program<'_>,
        spot: Spot,
        name: &str,
        put: impl Fn(&str, Option<usize>, Option<&Brings>) -> Result<Change, Refusal>,
    ) -> Result<Place, Refusal> {
        if matches!(spot, Spot::Free(_)) {
            // In some regions no node can stand, whatever it is.
            put("(let [] _)", None, None)?;
            return Ok(Place {
                has_a_wire: false,
                wire: String::new(),
                gives_way: true,
                carries: None,
                fits_by: None,
                own: BTreeSet::new(),
                is_settled: true,
            });
        }
        let front = format!("(let [{name} ");
        let back = format!("] \"{name}\")");
        let text = put(&format!("{front}_{back}"), Some(0), None)?.text;
        let begin = text.find(&front).ok_or(Refusal::Place)? + front.len();
        let end = begin + text[begin..].find(&back).ok_or(Refusal::Place)?;
        // Behind a comment stands a line break.
        let end = begin + text[begin..end].trim_end().len();
        let mut types = Vec::new();
        let size = program.size;
        // Of its type nothing is said by what goes on from here: a new node can give any other.
        let on = text.replacen(&back, "] _)", 1);
        findings_and_types(&Program { text: &on, size }, |_| {
            (Vec::from_iter(Some(begin..end)), &mut types)
        });
        let known: Option<TypeAt> = types.into_iter().next().flatten();
        let fits_by = known.as_ref().and_then(|of| written(of.said.clone()));
        // A number of the text can be of more than one type.
        let is_a_value = leaf::is_value(&text[begin..end]);
        let known = known.filter(|_| !is_a_value);
        let carries = known.and_then(|of| written(of.taken));
        let errors = judged(&Program { text: &text, size }).map_or(Vec::new(), |of| of.errors);
        let own = errors.into_iter().filter(|of| of.range == (begin..end));
        let own: BTreeSet<String> = own.map(|of| of.code).collect();
        // An `Int` may be a number that can be a `Float`, too.
        let is_settled = |of: &String| !of.contains('?') && !of.contains("Int");
        let is_before = matches!(spot, Spot::Before(_));
        let is_a_hole = &text[begin..end] == "_";
        Ok(Place {
            has_a_wire: !is_a_hole,
            wire: text[begin..end].to_string(),
            gives_way: is_before && (is_a_value || is_a_hole),
            is_settled: own.is_empty() && (is_a_hole || fits_by.as_ref().is_some_and(is_settled)),
            carries,
            fits_by,
            own,
        })
    }

    /// The inputs of a node into which the wire can go by its type, in the order in which they are tried; none among them
    /// is the node without a wire.
    fn tries(&self, item: &Item) -> Vec<Option<usize>> {
        let takes = item.takes().into_iter().filter(|_| self.has_a_wire);
        let takes = takes.filter(|&input| can_be(&self.fits_by, &item.input(input).of));
        let without = self.gives_way.then_some(None);
        takes.map(Some).chain(without).collect()
    }

    /// An offer with what is known of the types only here.
    fn with_types(&self, mut offer: Offer) -> Offer {
        if let Some(wire) = offer.wire {
            let of = &mut offer.inputs[wire].of;
            *of = of.take().or(self.carries.clone());
        }
        offer
    }
}

/// How often each error is there.
fn counted(errors: &[Wrong]) -> BTreeMap<&str, usize> {
    let mut counted = BTreeMap::new();
    for of in errors {
        *counted.entry(of.code.as_str()).or_default() += 1;
    }
    counted
}

/// The new node in the text.
struct InIt<'c> {
    change: &'c Change,
    /// Its bytes; none where they are not found.
    range: Range<usize>,
    /// Where the value begins that the wire carries into it.
    wire: Option<usize>,
}

impl InIt<'_> {
    fn of<'c>(offer: &Offer, change: &'c Change, expressions: &[Range<usize>]) -> InIt<'c> {
        // A stage of a chain lacks the hole behind its head.
        let head = offer.node.split([' ', ')']).next().unwrap_or_default();
        let mut found = InIt {
            change,
            range: 0..0,
            wire: None,
        };
        let mut begins = change.text.match_indices(head).map(|(at, _)| at);
        if let Some(begin) = begins.find(|&at| found.is_new(at)) {
            let ends = expressions.iter().filter(|of| of.start == begin);
            found.range = begin..ends.map(|of| of.end).max().unwrap_or(begin);
            found.wire = offer.at.map(|at| begin + at);
        }
        found
    }

    /// Whether this byte was not in the text before.
    fn is_new(&self, at: usize) -> bool {
        let mut kept = self.change.kept.iter();
        !kept.any(|of| (of.to..of.to + of.from.len()).contains(&at))
    }

    /// Whether an error is one of the node, or of what it takes: where a wire was wrong before, the program can have no
    /// more errors than it had. What the wire carries can be wrong itself, with these codes.
    fn has(&self, of: &Wrong, own: &BTreeSet<String>) -> bool {
        let Wrong { code, range } = of;
        let is_the_wire = self.wire == Some(range.start) && !own.contains(code);
        self.range.contains(&range.start) && (is_the_wire || self.is_new(range.start))
    }
}

/// What a function gives for each number up to this one, some of them at once.
fn on_threads<T: Send>(count: usize, of: impl Fn(usize) -> T + Sync) -> Vec<T> {
    let next = AtomicUsize::new(0);
    let work = || {
        let numbers = std::iter::repeat_with(|| next.fetch_add(1, Ordering::Relaxed));
        let own = numbers.take_while(|&k| k < count).map(|k| (k, of(k)));
        own.collect::<Vec<_>>()
    };
    let threads = thread::available_parallelism().map_or(1, |of| of.get());
    let threads = (threads / 2).clamp(1, THREADS).min(count);
    let mut found = thread::scope(|scope| {
        let others: Vec<_> = (1..threads).map(|_| scope.spawn(work)).collect();
        let mut found = work();
        for other in others {
            match other.join() {
                Ok(of) => found.extend(of),
                Err(panic) => resume_unwind(panic),
            }
        }
        found
    });
    found.sort_by_key(|of| of.0);
    found.into_iter().map(|of| of.1).collect()
}

/// Whether a value of the one type may go where the other is taken, before the checker says it. What is not known may be
/// any, and so may a `?`, a variable of a signature, and an `Error`, which a `Result` has only where nothing else is
/// said. A node can take a picture and a list where it takes one of their values. An `Int` and a `Float` can be each other:
/// of a number that can still be both the checker says `Int` where a function without its end stands in the program.
fn can_be(a: &Option<String>, b: &Option<String>) -> bool {
    let (Some(a), Some(b)) = (a, b) else {
        return true;
    };
    let (Ok(a), Ok(b)) = (read::read(a), read::read(b)) else {
        return true;
    };
    at_its_core(&a, 0, &b, 0)
}

/// The types that hold values of another one.
const HOLDS: [&str; 6] = ["GpuValue", "Texture", "Volume", "List", "Events", "Option"];

fn at_its_core(a: &Tree<'_>, mut x: usize, b: &Tree<'_>, mut y: usize) -> bool {
    for (tree, node) in [(a, &mut x), (b, &mut y)] {
        while tree.head(*node).is_some_and(|head| HOLDS.contains(&head)) {
            *node = tree.children(*node)[1];
        }
    }
    let is_any = |of: &str| {
        let is_a_variable = initial(of) != Initial::Capital;
        is_a_variable || of == "Error"
    };
    let is_a_number = |of: &str| matches!(of, "Int" | "Float");
    // Another module can have a prefix before the name.
    let own = |of: &str| of.rsplit('/').next().unwrap_or(of).to_string();
    // Which function goes there the checker says.
    if (a.head(x), b.head(y)) == (Some("Fn"), Some("Fn")) {
        return true;
    }
    match (a.leaf(x).map(own), b.leaf(y).map(own)) {
        (Some(of), _) | (_, Some(of)) if is_any(&of) => true,
        (Some(x), Some(y)) => x == y || is_a_number(&x) && is_a_number(&y),
        (None, None) => {
            let (x, y) = (a.children(x), b.children(y));
            let mut both = x.iter().zip(y);
            x.len() == y.len() && both.all(|(&x, &y)| at_its_core(a, x, b, y))
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Spot, own};
    use super::{Asked, Item, PROBE, counted, judged, library, of_these};
    use crate::edit::Change;
    use crate::graph::{End, Entry, Graph, of_text, same, wrong};
    use crate::{Program, Size};

    /// Programs with wires of many types: numbers, a colour, pictures, lists, state, a body on the GPU, an operator of the
    /// program with a variable, a record and events.
    const PROGRAMS: [&str; 3] = [
        "(Control hell :default 0.5)
(defop heller [(b Color) :um (um Float :default 0.1)] -> Color (over b (rgba 1.0 1.0 1.0 um)))
(let [w (* 2 (control hell))
      p (vec2 w (smooth 0.5 w))]
  (generate (rel 1.0) (fn [q] (heller (rgb (length p) q.uv.x _)))))",
        "(defrecord Punkt (ort Vec2) (kraft Float))
(defop erstes [(xs (List t)) (sonst t)] -> t (or-else (first xs) sonst))
(let [punkte (for-each [k (range 5)] (Punkt :ort (vec2 (float k) 0.5) :kraft (random k)))
      stark (filter punkte (fn [p] (> p.kraft 0.5)))
      einer (erstes stark (Punkt :ort (vec2 0.0 0.0) :kraft 1.0))]
  (+ einer.kraft (mean (for-each [p punkte] p.kraft))))",
        "(let [bild (fill (px 8 8) (rgb 0.1 0.2 0.3))
      alt (prev bild (fill (px 8 8) (rgb 0.0 0.0 0.0)))
      takt (every 0.5 (seconds now))]
  (over (fade alt 0.9) (shift-hue bild 0.1)))",
    ];

    /// The names in the list before the input or behind the output of the node with this title.
    fn names(text: &str, title: &str, input: Option<usize>) -> Vec<String> {
        let graph = of_text(text).unwrap();
        let node = graph.nodes.iter().position(|of| of.title == title).unwrap();
        let region = graph.nodes[node].parent.unwrap();
        let spot = match input {
            Some(input) => Spot::Before(End::Input(node, input)),
            None => Spot::Behind(End::Output(node), region),
        };
        let offers = graph.offers(text, Size::Unknown, spot).unwrap();
        offers.into_iter().map(|of| of.name).collect()
    }

    /// Whether no error comes with this node there, and the engine still knows the program.
    fn is_right(text: &str, size: Size, change: &Change) -> bool {
        let errors = |text: &str| judged(&Program { text, size }).map(|of| of.errors);
        let (Some(before), Some(then)) = (errors(text), errors(&change.text)) else {
            return false;
        };
        let (before, then) = (counted(&before), counted(&then));
        then.iter()
            .all(|(code, count)| before.get(code).is_some_and(|had| had >= count))
    }

    /// An error that is there already hides nothing that fits, and lets nothing in that does not: not in the same line,
    /// nor at the wire itself.
    #[test]
    fn an_error_before_changes_nothing() {
        let beside = "(let [a (sin 0.5)]\n  (+ (upper 1.0)\n    (floor a)))";
        let one_line = "(let [a (sin 0.5)] (+ (upper 1.0) (floor a)))";
        let right = names("(let [a (sin 0.5)] (+ 1.0 (floor a)))", "floor", Some(0));
        assert!(!right.is_empty() && right.len() < library().len() / 2);
        assert_eq!(names(one_line, "floor", Some(0)), right);
        assert_eq!(names(beside, "floor", Some(0)), right);
        // The nodes get a name each, and with it the errors a line of their own.
        let two = "(+ (upper 1.0) (lower 2.0))";
        for title in ["upper", "lower"] {
            let alone = format!("(let [a ({title} \"x\")] 1.0)");
            let right = names(&alone, title, None);
            assert!(!right.is_empty() && right.len() < library().len() / 2);
            assert_eq!(names(two, title, None), right);
        }
        // Here the wire is wrong itself, and only what makes it right fits.
        let text = "(let [a (upper \"x\")] (floor a))";
        let graph = of_text(text).unwrap();
        let node = graph.nodes.iter().position(|of| of.title == "floor");
        let spot = Spot::Before(End::Input(node.unwrap(), 0));
        let offers = graph.offers(text, Size::Unknown, spot).unwrap();
        assert!(!offers.is_empty());
        for offer in offers {
            let text = graph.take(text, spot, &offer).unwrap().text;
            let program = Program {
                text: &text,
                size: Size::Unknown,
            };
            assert_eq!(wrong(&program), Vec::new(), "{text}");
        }
    }

    /// An operator that would call the one in which it is to go is not in the list, but one is that only has a name in it
    /// that is called so.
    #[test]
    fn what_leads_back_is_no_offer() {
        let text = "(defop hell [(x Float)] -> Float (floor x))
(defop malen [(hell Float)] -> Float (* hell 2.0))
(defop doppelt [(x Float)] -> Float (* 2.0 (hell x)))
(malen (doppelt 1.0))";
        let names = names(text, "floor", Some(0));
        assert!(names.iter().any(|name| name == "malen"), "{names:?}");
        assert!(
            !names.iter().any(|name| name == "hell" || name == "doppelt"),
            "{names:?}"
        );
    }

    /// The operators that the list has are those with which no error comes, by their calls with a wire into the first hole,
    /// and so is what it reads: each module has its own names, some are used by a prefix, and of one module only some.
    #[test]
    fn each_module_has_its_own_names() {
        let text = "(use licht :only [glow])
(use licht :as l)
(use raum)
(defop malen [(x Float)] -> Float (floor x))
(malen 1.0)
;; ---
(module licht)
(defop malen [(x Float)] -> Float (* x 2.0))
(defop glow [(x Float)] -> Float (malen x))
(defop still [(x Float)] -> Float (sin x))
(Control hell :default 0.5)
;; ---
(module raum)
(defop still [(x Float)] -> Float (cos x))
(defop weit [(x Float)] -> Float (* 0.5 (still x)))
(Control dunkel :default 0.5)";
        let graph = of_text(text).unwrap();
        let node = graph.nodes.iter().position(|of| of.title == "floor");
        let spot = Spot::Before(End::Input(node.unwrap(), 0));
        let names = names(text, "floor", Some(0));
        // Its own `malen` would call itself there.
        let calls = ["glow", "still", "weit", "l/malen", "l/glow", "l/still"];
        for call in calls {
            let put = graph.put(text, spot, &format!("({call} _)"), Some(0));
            let is_there = names.iter().any(|name| name == call);
            let is_right = is_right(text, Size::Unknown, &put.unwrap());
            assert_eq!(is_there, is_right, "{call} in {names:?}");
        }
        let main = graph.nodes.iter().position(|of| of.title == "main");
        let of_the_body = graph.nodes[node.unwrap()].parent;
        for region in [main, of_the_body] {
            let spot = Spot::Free(region.unwrap());
            let offers = graph.offers(text, Size::Unknown, spot).unwrap();
            for reads in ["control hell", "control l/hell", "control dunkel"] {
                let put = graph.put(text, spot, &format!("({reads})"), None).unwrap();
                let is_there = offers.iter().any(|of| of.name == reads);
                assert_eq!(is_there, is_right(text, Size::Unknown, &put), "{reads}");
            }
        }
    }

    /// A new node goes into the region on whose ground it is put, or that has no place for one.
    #[test]
    fn a_node_goes_into_its_region() {
        let regions = "(defop heller [(x Float)] -> Float (if (> x 0.5) (abs (sqrt x)) (cos (sqrt x))))
(let [a (sin 0.5)
      ys (for-each [x (range 3)] (+ a 1.0))
      zs (filter ys (fn [y] (> (floor y) a)))
      bild (generate (px 8 8) (fn [q] (rgb a a (floor q.uv.x))))
      b (match (first zs) ((Some x) (heller x)) ((None) (reset-when (every 0.5 (seconds now)) (smooth 0.5 a))))]
  (fade bild b))";
        let (mut there, mut refused) = (0, 0);
        for text in PROGRAMS.into_iter().chain([regions]) {
            let graph = of_text(text).unwrap();
            for (region, _) in graph.nodes.iter().enumerate().filter(|(_, of)| of.region) {
                let Ok(change) = graph.put(text, Spot::Free(region), "(max _ _)", None) else {
                    refused += 1;
                    continue;
                };
                let after = of_text(&change.text).unwrap();
                let same = same(&graph, &after, &change);
                let is_new =
                    |node: &usize| same[*node].is_none() && after.nodes[*node].title == "max";
                let mut nodes = 0..after.nodes.len();
                let around = after.nodes[nodes.find(is_new).unwrap()].parent;
                assert_eq!(same[around.unwrap()], Some(region), "{}", change.text);
                there += 1;
            }
        }
        assert!(there > 9 && refused > 3, "{there} {refused}");
    }

    fn spots(graph: &Graph) -> Vec<Spot> {
        let mut spots = Vec::new();
        for (k, node) in graph.nodes.iter().enumerate() {
            spots.extend(node.region.then_some(Spot::Free(k)));
            let inputs = node.inputs.iter().enumerate();
            let inputs = inputs.filter(|(_, of)| matches!(of.of, Entry::Hole | Entry::Value));
            spots.extend(inputs.map(|(n, _)| Spot::Before(End::Input(k, n))));
        }
        for wire in &graph.wires {
            let region = graph.region_of(wire).expect("a wire lies in a region");
            spots.push(Spot::Behind(wire.from, region));
            spots.extend(graph.takes_a_node(wire.to).then_some(Spot::Before(wire.to)));
        }
        spots
    }

    /// Without the types the list has the same nodes at every so many of the spots of these programs, and how many it has.
    /// The names in it are those of the nodes with which no error comes, as each of them is asked for by itself here; of some it
    /// is asked again when one has taken them.
    fn without_types(programs: &[&str], step: usize) -> usize {
        let mut found = 0;
        for &text in programs {
            let (program, graph) = (
                Program {
                    text,
                    size: Size::Unknown,
                },
                of_text(text).unwrap(),
            );
            // A value can be a word that no node can stand for, such as the name of a Control; into a wire that is to have a
            // list one goes.
            for spot in spots(&graph).into_iter().step_by(step) {
                let is_a_wire = !matches!(spot, Spot::Before(to) if graph.wire_into(to).is_none());
                let offers = match graph.offers(text, Size::Unknown, spot) {
                    Ok(offers) => offers,
                    Err(why) if is_a_wire => panic!("{spot:?}: {why} in\n{text}"),
                    Err(_) => continue,
                };
                let at = graph.at(spot).unwrap().start;
                let mut items = own::items(text, at);
                items.extend_from_slice(library());
                let without = |of: &mut Item| {
                    of.gives = None;
                    of.needs.iter_mut().for_each(|need| need.input.of = None);
                    of.more.iter_mut().for_each(|more| more.0.of = None);
                };
                items.iter_mut().for_each(without);
                let put = |node: &str, hole: Option<usize>, _: Option<&super::Brings>| {
                    graph.put(text, spot, node, hole)
                };
                let asked = Asked {
                    items: &items,
                    at_once: 1,
                };
                let all = of_these(&program, asked, spot, PROBE, put, || true).unwrap();
                let names = |of: &[super::Offer]| -> Vec<(String, Option<usize>)> {
                    of.iter().map(|of| (of.name.clone(), of.wire)).collect()
                };
                assert_eq!(names(&offers), names(&all), "{spot:?} in\n{text}");
                for offer in offers.iter().skip(found % 7).step_by(7) {
                    let change = graph.take(text, spot, offer).unwrap();
                    let is_right = is_right(text, Size::Unknown, &change);
                    assert!(is_right, "{} in\n{}", offer.name, change.text);
                }
                found += offers.len();
            }
        }
        found
    }

    /// The types and the many in one text only spare the checker questions.
    #[test]
    fn the_types_hide_nothing() {
        // Without the types each spot asks the checker about every node, so not all of them do.
        let found = without_types(&PROGRAMS, 3);
        assert!(found > 700, "{found}");
    }

    /// Where the program leaves open what a wire carries, the checker takes one type of several, and a node that needs
    /// another one of them fits as well.
    #[test]
    fn what_is_open_hides_nothing() {
        let programs = [
            "(let [wahl (or-else _ _) paar (if _ wahl wahl)] (* 2.0 _))",
            "(for-each [x [_] y [1 2]] (+ x y))",
            "(let [a (* 2.0 _)] (prev a a))",
            "(let [a (* 2.0 _) c (if _ a a)] (prev c a))",
        ];
        let found = without_types(&programs, 1);
        assert!(found > 700, "{found}");
    }

    /// Nor does what stands with others in one text: a name that a node binds and the wire has, an error beside the wire, and a
    /// node that says what the wire is.
    #[test]
    fn what_stands_beside_hides_nothing() {
        let programs = [
            "(let [w 0.5] (* 2.0 w))",
            "(let [x [0.5 1.0]] (first! x))",
            "(defrecord Karte (pos Vec2)) (let [k _ m (Karte :pos k.pos)] (+ k.pos m.weg))",
            // Only what stands behind the body says what the parameter is.
            "(let [f (fn [x] (+ x x))] (f 1.5))",
        ];
        let found = without_types(&programs, 1);
        assert!(found > 400, "{found}");
    }

    /// As many operators, with nodes of the library behind them, that one of these with a hole comes to stand beside one that
    /// needs a size of reference (RASTER-17), which a hole hides (FIND-17).
    #[test]
    fn a_hole_beside_hides_nothing() {
        let own = |k| format!("(defop f{k} [(xs (List Strich))] -> Int (count xs))\n");
        let own: String = (0..13).map(own).collect();
        let strokes = format!(
            "(defrecord Strich (curve (Curve Vec2)) (width Float) (color Color))\n{own}\
             (let [xs [(Strich :curve (curve [(vec2 0.0 0.0) (vec2 1.0 1.0)]) :width 0.1 :color (rgb 1.0 0.5 0.2))]] xs)"
        );
        let found = without_types(&[&strokes], 1);
        assert!(found > 0, "{found}");
    }
}
