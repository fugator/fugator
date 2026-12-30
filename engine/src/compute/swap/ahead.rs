//! What a swap finds in the texts of two versions, whatever the old one holds. That is most of its work, and so it is done
//! only once for all islands, and for a version that waits for its tick before that ([`Ahead::of`]).

use std::collections::HashMap;
use std::sync::Arc;

use super::body::{Body, Branches, Led};
use super::code::{Code, Codes};
use super::forms::{Found, Tables, VersionOf};
use super::hints::said;
use super::steps::Both;
use super::{NEW, OLD, Roots, SideOf, Whose, code_of, has_a_bit, reaching};
use crate::scope::Role;

/// It, once something asks for it.
#[derive(Default)]
pub(crate) struct Ahead<'t> {
    texts: Option<Texts<'t>>,
}

/// What is not found here yet, a swap finds by itself.
pub(super) struct Texts<'t> {
    pub(super) codes: Codes,
    pub(super) branches: Branches,
    /// The code of each version as it is written, and what is gathered of it.
    written: [(Arc<Code>, Arc<Tables>); 2],
    /// What is found again in two bodies, where no hint names anything.
    pub(super) found: HashMap<Bodies, Arc<Found<'t>>>,
}

/// Two bodies, by the code that they are; of islands also by the nodes of these.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(super) struct Bodies {
    codes: [Whose; 2],
    islands: [Option<usize>; 2],
}

impl Bodies {
    pub(super) fn of(codes: [Whose; 2], roots: [Roots<'_>; 2]) -> Bodies {
        Bodies {
            codes,
            islands: match codes {
                [Whose::Island, Whose::Island] => roots.map(|of| of.head),
                _ => [None; 2],
            },
        }
    }
}

impl<'t> Ahead<'t> {
    /// All of it that a swap from the first of these versions to the second one can ask for, in these islands that both
    /// have.
    pub(crate) fn of(sides: [SideOf<'_, 't>; 2], islands: &[[Roots<'_>; 2]]) -> Ahead<'t> {
        let mut out = Ahead::default();
        // What hints name takes no part in what is found else, in each body of the calls around it another way.
        let is_led = said(sides).map_or(true, |said| !said.hints.are_none());
        let texts = out.texts(sides);
        if !is_led {
            let versions = texts.versions(sides);
            for &roots in islands {
                texts.find(versions.each_ref(), roots);
            }
        }
        out
    }

    /// What is known of these two versions.
    pub(super) fn texts(&mut self, sides: [SideOf<'_, '_>; 2]) -> &mut Texts<'t> {
        self.texts.get_or_insert_with(|| {
            let mut codes = Codes::default();
            let nothing = HashMap::new();
            let written = sides.map(|side| {
                let tables = Tables::of(side);
                let code = code_of(side, &mut codes, &tables.steps, &nothing);
                (Arc::new(code), Arc::new(tables))
            });
            Texts {
                codes,
                branches: Branches::default(),
                written,
                found: HashMap::new(),
            }
        })
    }
}

impl<'t> Texts<'t> {
    /// The two versions as they are written.
    pub(super) fn versions<'v, 'u>(&self, sides: [SideOf<'v, 'u>; 2]) -> [VersionOf<'v, 'u>; 2] {
        [OLD, NEW].map(|k| {
            let (code, tables) = &self.written[k];
            VersionOf::new(sides[k], Arc::clone(code), Arc::clone(tables))
        })
    }

    /// Finds again what lies in these two islands and in all that they call with state.
    fn find(&mut self, versions: [&VersionOf<'_, 't>; 2], roots: [Roots<'_>; 2]) {
        let mut bodies: [HashMap<Whose, Arc<Body<'t>>>; 2] = Default::default();
        let bits = reaching(versions[OLD].side.scoped, has_a_bit);
        let mut todo = vec![[Whose::Island; 2]];
        while let Some(codes) = todo.pop() {
            let of = Bodies::of(codes, roots);
            if self.found.contains_key(&of) {
                continue;
            }
            let bodies = [OLD, NEW].map(|k| {
                let body = bodies[k].entry(codes[k]).or_insert_with(|| {
                    let walker = versions[k].walker(codes[k], &mut self.branches, Led::default());
                    Arc::new(versions[k].body(roots[k], codes[k], walker))
                });
                Arc::clone(body)
            });
            let found = Found::new(
                &mut self.codes,
                versions,
                bodies,
                None,
                matches!(codes[OLD], Whose::Sequence(_)),
            );
            behind(&found, versions, &bits, codes[OLD], &mut todo);
            self.found.insert(of, Arc::new(found));
        }
    }
}

/// The bodies that a swap looks at behind these; a branch or a `for-each` stands in the operators of the old version with
/// `bits`.
fn behind<'t>(
    found: &Found<'t>,
    versions: [&VersionOf<'_, 't>; 2],
    bits: &[bool],
    of: Whose,
    todo: &mut Vec<[Whose; 2]>,
) {
    let scoped = versions.map(|version| version.side.scoped);
    let calls = found.calls_with_state(versions[OLD], bits);
    todo.extend(calls.filter_map(|calls| Whose::called(scoped, calls)));
    if matches!(of, Whose::Sequence(_)) {
        return;
    }
    for sequence in &scoped[OLD].sequences.all {
        let place = found.bodies[OLD].place_of(sequence.node);
        let there = place.and_then(|place| found.state(versions, place).ok()?);
        let Some(there) = there else { continue };
        let pair = [sequence.node, found.bodies[NEW].places[there].node];
        let mut both = scoped.iter().zip(pair);
        if !both.all(|(scoped, node)| matches!(scoped.roles[node], Role::Sequence(_))) {
            continue;
        }
        todo.push(pair.map(Whose::Sequence));
        let both = Both::new(versions, pair);
        let steps = sequence.steps.iter().map(|&(step, _)| step);
        let steps = steps.filter(|step| versions[OLD].steps.contains(step));
        let steps = steps.filter_map(|step| Some([step, both.partner(step)?]));
        todo.extend(steps.map(|steps| steps.map(Whose::Step)));
    }
}
