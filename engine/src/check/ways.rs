//! Which operators compute where a name stands, once the types are known: of a method the one of the instance for
//! the type there (IFACE-11), and where the library mixes values of the program those of the instances of `Lerp` that
//! compute there (IFACE-28, FADE-52). In a `defop` with type variables that type comes from its calls, each of which
//! can give another one.

use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::Arc;

use super::Checker;
use super::types::{Name, Type};
use crate::calls;
use crate::hints::hints;
use crate::meant::Meant;
use crate::part::FAULT;
use crate::scope::{Common, Declared, Role, Scoped, circles};

/// How many calls the engine follows to find the types that they give, before it stops.
const MOST_FOLLOWED: usize = 1 << 16;

/// One way that a name can go.
#[derive(Clone, Debug)]
pub(crate) struct Way {
    /// The forms of the operators that compute: one, or none or several where the library mixes.
    pub(crate) forms: Vec<usize>,
    /// The calls of the operators around it that give the type, from the inside out.
    pub(crate) calls: Vec<usize>,
    /// The library mixes texel by texel there: a raster without an instance of its own, or in a call that is lifted.
    by_texel: bool,
}

/// Where the name of one method stands, or a form with which the library mixes.
#[derive(Debug, Default)]
struct Use {
    /// The methods that it can mean.
    forms: Vec<usize>,
    /// Those that it can mean by the type at its own place alone, whatever the calls around it give.
    by_its_place: Vec<usize>,
    ways: Vec<Way>,
    /// The same as far as the types say it, also where only one method has the name.
    by_types: Vec<Way>,
    /// A hole leaves open which instance it is where these calls give the type: then it leads to none (HOLE-03).
    open: Vec<Vec<usize>>,
    /// The type at its own place leaves it open.
    is_open_there: bool,
    /// It is a form with which the library mixes: no instance has to compute there.
    mixes: bool,
}

impl Use {
    /// Each that it may mean where no type says one; none where a hole leaves it open in one of these calls.
    fn each_there_may_be(&self, is_there: impl Fn(usize) -> bool) -> Vec<usize> {
        let is_open = |calls: &Vec<usize>| calls.iter().all(|&call| is_there(call));
        match self.open.iter().any(is_open) {
            true => Vec::new(),
            false => self.forms.clone(),
        }
    }
}

/// Where the names of methods lead in a program.
#[derive(Debug, Default)]
pub(crate) struct Ways {
    /// By the call, or by the bare name.
    uses: HashMap<usize, Use>,
}

/// Which operators count towards the depth of a recursion (PURE-31).
#[derive(Debug, Default, PartialEq)]
pub(crate) struct Counted {
    /// For each `defop` and each method, whether it lies in a circle of calls.
    of: Vec<bool>,
    /// The circles are others where the calls around the name of a method say which one it means: the model asks only
    /// the type at the place of the name, the rules do not say it.
    is_unsaid: bool,
}

impl Counted {
    /// Whether this `defop` or method lies in a circle of calls.
    pub(crate) fn holds(&self, defop: usize) -> bool {
        self.of[defop]
    }

    pub(crate) fn is_unsaid(&self) -> bool {
        self.is_unsaid
    }
}

/// Each once.
fn each_once(ways: impl Iterator<Item = Vec<usize>>) -> Vec<Vec<usize>> {
    let mut found: Vec<Vec<usize>> = Vec::new();
    for way in ways {
        if !found.contains(&way) {
            found.push(way);
        }
    }
    found
}

impl Ways {
    /// The operator on the top level that this call or this bare name means; none for a method.
    pub(crate) fn of_an_operator(scoped: &Scoped, node: usize) -> Option<usize> {
        let (Role::Call { defop, .. } | Role::Bare { defop, .. }) = scoped.roles[node] else {
            return None;
        };
        let of = &scoped.defops[defop];
        of.method.is_none().then_some(of.node)
    }

    /// The ways that the types say for this call or bare name, each once.
    fn known(&self, scoped: &Scoped, node: usize, by_texel: Option<bool>) -> Vec<Vec<usize>> {
        if let Some(operator) = Ways::of_an_operator(scoped, node) {
            return vec![vec![operator]];
        }
        let ways = self.uses.get(&node).into_iter().flat_map(|of| &of.ways);
        let ways = ways.filter(|way| by_texel.is_none_or(|wanted| way.by_texel == wanted));
        each_once(ways.map(|way| way.forms.clone()))
    }

    /// The same, and each way there may be where no type says one, as in an operator that nothing calls.
    pub(crate) fn all(&self, scoped: &Scoped, node: usize) -> Vec<Vec<usize>> {
        let known = self.known(scoped, node, None);
        let Some(of) = self.uses.get(&node).filter(|_| known.is_empty()) else {
            return known;
        };
        let forms = of.each_there_may_be(|_| true).into_iter();
        let nothing = of.mixes.then(Vec::new);
        forms.map(|form| vec![form]).chain(nothing).collect()
    }

    /// The operators to which the name may lead on any of these ways.
    pub(crate) fn leads(&self, scoped: &Scoped, node: usize) -> Vec<usize> {
        self.all(scoped, node).concat()
    }

    /// The operators and methods to which the name leads where the operator around it was reached through these calls, from
    /// the inside out. None where no type says which instance it takes.
    pub(super) fn leads_from(&self, scoped: &Scoped, node: usize, calls: &[usize]) -> Vec<usize> {
        if let Some(operator) = Ways::of_an_operator(scoped, node) {
            return vec![operator];
        }
        let of = self.uses.get(&node);
        let ways = of.into_iter().flat_map(|of| match of.mixes {
            true => &of.ways,
            false => &of.by_types,
        });
        let ways = ways.filter(|way| calls.starts_with(&way.calls));
        let mut forms: Vec<usize> = ways.flat_map(|way| way.forms.iter().copied()).collect();
        forms.sort_unstable();
        forms.dedup();
        forms
    }

    /// The operators to which it may lead by the type at its own place alone, whatever calls the operator around it: where
    /// that is a type variable or a hole, each that it may mean.
    pub(super) fn leads_by_its_place(&self, scoped: &Scoped, node: usize) -> Vec<usize> {
        match Ways::of_an_operator(scoped, node) {
            Some(operator) => vec![operator],
            None => {
                let of = self.uses.get(&node);
                of.map_or_else(Vec::new, |of| of.by_its_place.clone())
            }
        }
    }

    /// The operators and the methods to which the name may lead by its place, in groups of which one runs in any case: alone
    /// where the types say which, together where a hole leaves it open, and then with none where the library may mix without
    /// them (FIND-17).
    pub(super) fn alternatives(&self, scoped: &Scoped, node: usize) -> Vec<Vec<Option<usize>>> {
        let forms = self.leads_by_its_place(scoped, node).into_iter().map(Some);
        let of = self.uses.get(&node).filter(|of| of.is_open_there);
        match of.filter(|of| of.mixes || forms.len() > 1) {
            Some(of) => vec![forms.chain(of.mixes.then_some(None)).collect()],
            None => forms.map(|form| vec![form]).collect(),
        }
    }

    /// Each method that this name may lead to, whatever a hole leaves open.
    pub(super) fn each_it_may_be(&self, node: usize) -> &[usize] {
        self.uses.get(&node).map_or(&[], |of| &of.forms)
    }

    /// Whether a hole leaves open which instance the name of a method takes here, also only in one of the calls around it.
    pub(super) fn is_left_open(&self, node: usize) -> bool {
        let of = self.uses.get(&node);
        of.is_some_and(|of| !of.mixes && !of.open.is_empty())
    }

    /// The operators to which the name may lead where only the calls inside of some places say the types: each there may
    /// be where none of them says one.
    pub(crate) fn leads_within(&self, scoped: &Scoped, node: usize, inside: &[bool]) -> Vec<usize> {
        let Some(of) = self.uses.get(&node) else {
            return self.leads(scoped, node);
        };
        let is_inside = |way: &&Way| way.calls.iter().all(|&call| inside[call]);
        let mut ways = of.ways.iter().filter(is_inside).peekable();
        match ways.peek() {
            Some(_) => ways.flat_map(|way| way.forms.iter().copied()).collect(),
            None => of.each_there_may_be(|call| inside[call]),
        }
    }

    /// What the name leads to where there is one way, and nothing where there is none; none where there are several.
    pub(crate) fn one(
        &self,
        scoped: &Scoped,
        node: usize,
        by_texel: Option<bool>,
    ) -> Option<Vec<usize>> {
        let mut ways = self.known(scoped, node, by_texel);
        // Of several a hole may still say another one, whatever the calls say (FIND-17).
        let of = self.uses.get(&node);
        let is_sure = of.is_none_or(|of| of.open.is_empty() || !of.mixes && of.forms.len() < 2);
        let found = |ways: &mut Vec<Vec<usize>>| ways.pop().filter(|_| is_sure);
        (ways.len() < 2).then(|| found(&mut ways).unwrap_or_default())
    }

    /// The methods of which a hole leaves open whether a call computes them.
    pub(crate) fn left_open(&self) -> impl Iterator<Item = usize> + '_ {
        let open = self.uses.values().filter(|of| !of.open.is_empty());
        open.flat_map(|of| of.forms.iter().copied())
    }

    /// The places from which a method runs, each with the calls that give its type: by its name, and where the
    /// library mixes, but not texel by texel.
    pub(crate) fn to(&self, method: usize) -> Vec<(usize, Vec<usize>)> {
        let mut found = Vec::new();
        for (&node, of) in &self.uses {
            let leads = |way: &&Way| way.forms.contains(&method) && !(of.mixes && way.by_texel);
            found.extend((of.ways.iter().filter(leads)).map(|way| (node, way.calls.clone())));
            // Where no type says it, it may be any.
            if !of.mixes && of.ways.is_empty() && of.open.is_empty() && of.forms.contains(&method) {
                found.push((node, Vec::new()));
            }
        }
        found.sort_unstable();
        found
    }

    /// The places where the name of a method stands, or the library mixes.
    pub(crate) fn places(&self) -> impl Iterator<Item = usize> {
        self.uses.keys().copied()
    }
}

/// An instance that the program writes: its interface, its type and its form.
struct Instance {
    interface: String,
    of: Declared,
    form: usize,
}

impl Checker<'_, '_> {
    /// Finds where the names of the methods lead.
    pub(super) fn find_ways(&mut self) {
        let (tree, scoped) = (self.tree, self.scoped);
        let methods = scoped.defops.iter().filter(|defop| defop.free);
        let methods: Vec<usize> = methods.map(|defop| defop.node).collect();
        if methods.is_empty() {
            return;
        }
        let instances = self.instances_written();
        let name = |form: usize, part: usize| {
            let part = tree.children(form).get(part);
            part.and_then(|&part| tree.leaf(part)).unwrap_or_default()
        };
        let instance = |method: usize| tree.parent(method).expect("it stands in an instance");
        let is_of_lerp = |&&method: &&usize| name(instance(method), 1) == "Lerp";
        // An `xfade` that is not written as one, and the bare name of an operator with which the library mixes: nobody
        // knows what they mix.
        let is_left_open = |node: usize| match (tree.leaf(node), &scoped.roles[node]) {
            (Some("xfade"), Role::Other) => {
                let form = tree.parent(node);
                form.is_some_and(|form| {
                    tree.head(form) == Some("xfade") && !scoped.mixes(tree, form)
                })
            }
            (Some("lerp" | "mix" | "smooth"), Role::Hole { .. }) => true,
            (Some("xfade"), Role::Apart(_)) => true,
            _ => false,
        };
        let mut uses = HashMap::new();
        for (node, role) in scoped.roles.iter().enumerate() {
            let mut of = Use::default();
            let called = match *role {
                Role::Call { defop, .. } | Role::Bare { defop, .. } => {
                    let Some((interface, _)) = scoped.defops[defop].method else {
                        continue;
                    };
                    Some((interface, name(scoped.defops[defop].node, 0)))
                }
                _ if scoped.mixes(tree, node) => None,
                _ if is_left_open(node) => {
                    of.mixes = true;
                    of.forms = methods.iter().filter(is_of_lerp).copied().collect();
                    of.by_its_place = of.forms.clone();
                    uses.insert(node, of);
                    continue;
                }
                _ => continue,
            };
            let typ = match *role {
                Role::Call { defop, .. } | Role::Bare { defop, .. } => {
                    let variable = scoped.defops[defop].variables.start;
                    let fresh = self.instantiated.get(&node);
                    fresh.and_then(|fresh| fresh.get(&variable)).copied()
                }
                _ => self.mixed.get(&node).copied(),
            };
            let types: Vec<(Type, Vec<usize>)> = match typ {
                Some(typ) => {
                    let mut types = vec![(typ, Vec::new())];
                    types.extend(self.at_calls(typ, node));
                    types
                }
                None => Vec::new(),
            };
            let open = types.iter().filter(|(of, _)| self.types.holds_any(*of));
            of.open = open.map(|(_, calls)| calls.clone()).collect();
            of.is_open_there = typ.is_some_and(|typ| self.types.holds_any(typ));
            match called {
                Some((interface, called)) => {
                    let is_named = |&&method: &&usize| name(method, 0) == called;
                    of.forms = methods.iter().filter(is_named).copied().collect();
                    let named = of.forms.clone();
                    let interface = &scoped.interfaces[interface].name;
                    // Of one type that is known it is that of its instance.
                    let written = typ.map(|typ| [typ, self.types.in_a_gpu_body(typ)]);
                    let written: Vec<Declared> = (written.into_iter().flatten())
                        .filter_map(|typ| self.types.written(typ))
                        .collect();
                    let met = instances.iter().filter(|of| written.contains(&of.of));
                    let met: Vec<usize> = met.map(|of| of.form).collect();
                    if of.forms.iter().any(|&form| met.contains(&instance(form))) {
                        of.forms.retain(|&form| met.contains(&instance(form)));
                    }
                    of.by_its_place = of.forms.clone();
                    let way = |forms: Vec<usize>, calls: Vec<usize>| Way {
                        forms,
                        calls,
                        by_texel: false,
                    };
                    let mut taken = |typ: Type| {
                        let taken = self.instance_for(interface, typ, &instances);
                        let mut forms = named.clone();
                        forms.retain(|&form| Some(instance(form)) == taken);
                        forms
                    };
                    for (typ, calls) in types {
                        let forms = taken(typ);
                        if !forms.is_empty() {
                            of.by_types.push(way(forms, calls));
                        }
                    }
                    of.ways = match of.forms[..] {
                        [only] => vec![way(vec![only], Vec::new())],
                        _ => of.by_types.clone(),
                    };
                }
                None => {
                    of.mixes = true;
                    of.forms = methods.iter().filter(is_of_lerp).copied().collect();
                    of.by_its_place = of.forms.clone();
                    let is_said =
                        |typ: &Type| !self.types.has_variable(*typ) && !self.types.holds_any(*typ);
                    if let Some(typ) = typ.filter(is_said) {
                        let taken = self.instances_at(typ, &instances);
                        of.by_its_place
                            .retain(|&form| taken.contains(&instance(form)));
                    }
                    // A call with too many or too few arguments mixes nothing. One whose types the checker does not look
                    // at may be each instance.
                    let is_wrong = types.is_empty() && !matches!(role, Role::Fade { .. });
                    if is_wrong && !scoped.is_in_a_size(node) {
                        of.ways.push(Way {
                            forms: Vec::new(),
                            calls: Vec::new(),
                            by_texel: false,
                        });
                    }
                    for (typ, calls) in types {
                        if self.types.has_variable(typ) {
                            continue; // what the calls give for them comes beside
                        }
                        let by_texel = self.mixes_by_texel(typ, node, &instances);
                        let taken = self.instances_at(typ, &instances);
                        let mut forms = of.forms.clone();
                        forms.retain(|&form| taken.contains(&instance(form)));
                        of.ways.push(Way {
                            forms,
                            calls,
                            by_texel,
                        });
                    }
                }
            }
            uses.insert(node, of);
        }
        self.ways = Rc::new(Ways { uses });
    }

    /// Where the name stands that says which operator or method this call runs, also behind the name at its head; or the
    /// bare name itself, or the form with which the library mixes.
    pub(super) fn named_by(&self, node: usize) -> Option<usize> {
        let (tree, scoped) = (self.tree, self.scoped);
        let place = match scoped.roles[node] {
            Role::Apply(used) => scoped.function_behind(tree, used),
            _ => Some(node),
        };
        place.filter(|&place| {
            let is_a_name = matches!(scoped.roles[place], Role::Call { .. } | Role::Bare { .. });
            is_a_name || self.ways.uses.contains_key(&place)
        })
    }

    /// Which operators count towards the depth of a recursion (PURE-31).
    pub(super) fn counted(&self) -> Counted {
        let (tree, scoped) = (self.tree, self.scoped);
        if scoped.defops.iter().all(|defop| !defop.free) {
            return Counted {
                of: scoped.defops.iter().map(|defop| defop.is_counted).collect(),
                is_unsaid: false,
            };
        }
        let index = scoped.defops.iter().enumerate();
        let index: HashMap<usize, usize> = index.map(|(k, defop)| (defop.node, k)).collect();
        let (mut by_its_place, mut by_the_calls) = (Vec::new(), Vec::new());
        for defop in &scoped.defops {
            let inside = defop.node..scoped.ends[defop.node];
            let names = inside.filter(|&node| {
                let is_a_name = matches!(scoped.roles[node], Role::Call { .. } | Role::Bare { .. });
                is_a_name || scoped.mixes(tree, node)
            });
            let (mut here, mut there) = (Vec::new(), Vec::new());
            for node in names {
                let of = self.ways.leads_by_its_place(scoped, node);
                here.extend(of.iter().map(|form| index[form]));
                let of = self.ways.leads(scoped, node);
                there.extend(of.iter().map(|form| index[form]));
            }
            by_its_place.push(here);
            by_the_calls.push(there);
        }
        let of = |edges: &[Vec<usize>]| {
            let circles = circles(edges).into_iter();
            circles.map(|circle| circle.is_some()).collect::<Vec<_>>()
        };
        let (here, there) = (of(&by_its_place), of(&by_the_calls));
        Counted {
            is_unsaid: here != there,
            of: here,
        }
    }

    /// The operator or the methods to which the name at this node leads where the type variables around it are worth that
    /// (IFACE-11), and the methods with which the library mixes there (IFACE-28); or only of what it mixes texel by texel.
    pub(super) fn leads_where(
        &mut self,
        node: usize,
        worth: &HashMap<usize, Type>,
        by_texel: bool,
    ) -> Vec<usize> {
        let (tree, scoped) = (self.tree, self.scoped);
        if let Some(operator) = Ways::of_an_operator(scoped, node) {
            return vec![operator];
        }
        let ways = self.ways.clone();
        let Some(of) = ways.uses.get(&node) else {
            return Vec::new();
        };
        if !of.mixes && of.forms.len() < 2 {
            return of.forms.clone();
        }
        let interface = match scoped.roles[node] {
            Role::Call { defop, .. } | Role::Bare { defop, .. } => {
                let of = &scoped.defops[defop];
                of.method
                    .map(|(interface, _)| (interface, of.variables.start))
            }
            _ => None,
        };
        let typ = match interface {
            Some((_, variable)) => {
                let fresh = self.instantiated.get(&node);
                fresh.and_then(|fresh| fresh.get(&variable)).copied()
            }
            None => self.mixed.get(&node).copied(),
        };
        let Some(typ) = typ.filter(|_| of.open.is_empty()) else {
            return Vec::new();
        };
        let typ = self.types.substituted(typ, worth);
        let taken = match interface {
            Some((interface, _)) => {
                let interface = &scoped.interfaces[interface].name;
                let instances = self.instances_written();
                let taken = self.instance_for(interface, typ, &instances);
                taken.into_iter().collect()
            }
            None => {
                let instances = self.instances_written();
                if by_texel && !self.mixes_by_texel(typ, node, &instances)
                    || self.types.has_variable(typ)
                {
                    return Vec::new();
                }
                self.instances_at(typ, &instances)
            }
        };
        let forms = of.forms.iter().copied();
        let forms = forms.filter(|&form| tree.parent(form).is_some_and(|of| taken.contains(&of)));
        forms.collect()
    }

    /// Whether the library mixes values of this type texel by texel there: those of a raster without an instance of its
    /// own, or in a call that is lifted (FADE-52).
    fn mixes_by_texel(&self, typ: Type, node: usize, instances: &[Instance]) -> bool {
        if !self.over_raster(typ) {
            return self.is_lifted(node);
        }
        let written = self.types.written(typ);
        let mut instances = instances.iter();
        !instances.any(|of| of.interface == "Lerp" && Some(&of.of) == written.as_ref())
    }

    /// For each call of a method and for each bare name of one those that it may run: that of the instance for its type,
    /// or where the type is a type variable, that of each instance (IFACE-42).
    pub(super) fn method_calls(&mut self) -> HashMap<usize, Vec<usize>> {
        let (tree, scoped) = (self.tree, self.scoped);
        let name = |form: usize, part: usize| {
            let part = tree.children(form).get(part);
            part.and_then(|&part| tree.leaf(part))
        };
        let calls = scoped.roles.iter().enumerate();
        let calls = calls.filter_map(|(node, role)| match *role {
            Role::Call { defop, .. } | Role::Bare { defop, .. } => {
                Some((node, defop, scoped.defops[defop].method?.0))
            }
            _ => None,
        });
        let calls: Vec<(usize, usize, usize)> = calls.collect();
        if calls.is_empty() {
            return HashMap::new();
        }
        let methods = scoped.defops.iter().filter(|of| of.free);
        let methods: Vec<usize> = methods.map(|of| of.node).collect();
        let instances = self.instances_written();
        let run = calls.into_iter().filter_map(|(node, defop, interface)| {
            let of = &scoped.defops[defop];
            let typ = *self.instantiated.get(&node)?.get(&of.variables.start)?;
            let is_a_variable = matches!(self.types.name(typ), Some(Name::Rigid(_)));
            let interface = &scoped.interfaces[interface];
            let taken = self.instance_for(&interface.name, typ, &instances);
            let forms = interface.forms.values().copied();
            let forms = forms.filter(|&form| is_a_variable || Some(form) == taken);
            let forms: Vec<usize> = forms.collect();
            let called = name(of.node, 0);
            let is_one = |&&method: &&usize| {
                name(method, 0) == called
                    && tree
                        .parent(method)
                        .is_some_and(|form| forms.contains(&form))
            };
            Some((node, methods.iter().filter(is_one).copied().collect()))
        });
        run.collect()
    }

    /// Finds which functions each call runs.
    pub(super) fn find_meant(&mut self) {
        self.meant = Arc::new(Meant::new(self.tree, self.scoped, &self.method_calls()));
        self.flow.is_settled = true;
    }

    /// The hints on a function that reads something where it stands and is called elsewhere (`W-HINWEIS-03`), and those on
    /// a cue where a body reaches into calls (`W-HINWEIS-13`, `W-HINWEIS-14`).
    pub(super) fn functions_elsewhere(&mut self) {
        match hints(self.tree, self.scoped, &self.meant) {
            Some(lines) => lines
                .into_iter()
                .for_each(|line| self.found_there("W-HINWEIS-03", line)),
            None => _ = self.unstated.get_or_insert(FAULT),
        }
        let cues = calls::hints(self.tree, self.scoped, self.meant.clone());
        for (code, line) in cues.found {
            self.found_there(code, line);
        }
        self.unstated = self.unstated.or(cues.unstated);
        if let Some(reason) = cues.open {
            self.leave_open(reason);
        }
    }

    fn over_raster(&self, of: Type) -> bool {
        self.types.texel_of(of).is_some()
    }

    /// Whether the call here is lifted over a raster, a value on the GPU too (RASTER-30).
    pub(super) fn is_lifted(&self, node: usize) -> bool {
        self.lifts.contains(&node) && self.over_raster(self.typ(node))
    }

    fn instances_written(&self) -> Vec<Instance> {
        let interfaces = self.scoped.interfaces.iter();
        let written = interfaces.flat_map(|interface| {
            interface.forms.iter().map(|(of, &form)| Instance {
                interface: interface.name.clone(),
                of: of.clone(),
                form,
            })
        });
        written.collect()
    }

    /// The instance that the program writes for this type. In a GPU body a value on the GPU counts as its texel, as a part of
    /// another type too (GPU-79); on the top level a type that has only that one has a finding.
    fn instance_for(&mut self, interface: &str, of: Type, written: &[Instance]) -> Option<usize> {
        let inside = self.types.in_a_gpu_body(of);
        [of, inside].into_iter().find_map(|of| {
            let of = self.types.written(of)?;
            let mut written = written.iter();
            let own = written.find(|one| one.interface == interface && one.of == of);
            own.map(|one| one.form)
        })
    }

    /// The instances of `Lerp` that compute where values of this type are mixed: its own, and without one, for a raster,
    /// a value on the GPU or a record, those of its parts (IFACE-28, FADE-52).
    fn instances_at(&mut self, of: Type, instances: &[Instance]) -> Vec<usize> {
        let (mut todo, mut met, mut found) = (vec![of], HashSet::new(), Vec::new());
        while let Some(of) = todo.pop() {
            if let Some(own) = self.instance_for("Lerp", of, instances) {
                found.push(own);
                continue;
            }
            match self.types.name(of) {
                Some(Name::Raster(_) | Name::Pair) => todo.extend(self.types.args(of).to_vec()),
                Some(Name::Defined(record)) if met.insert(record) => {
                    // An enum has none by its parts, and neither has a record without a `derive`.
                    let lerp = self.scoped.common(Common::Lerp);
                    if self.scoped.interfaces[lerp].is_derived_for(record) {
                        todo.extend(self.parts_of(of).unwrap_or_default());
                    }
                }
                _ => {}
            }
        }
        found
    }

    /// What a type at a place in an operator stands for by the calls of the operator, also through those of the one that
    /// a call stands in; each with these calls, from the inside out.
    pub(super) fn at_calls(&mut self, of: Type, place: usize) -> Vec<(Type, Vec<usize>)> {
        let mut found = Vec::new();
        let mut todo = vec![(of, place, Vec::new())];
        while let Some((of, place, way)) = todo.pop() {
            let Some(defop) = self.scoped.defop_around(place) else {
                continue;
            };
            if self.scoped.defops[defop].free || !self.types.has_variable(of) {
                continue;
            }
            let calls = self.calls_and_names().get(&defop).cloned();
            for call in calls.unwrap_or_default() {
                if way.contains(&call) {
                    continue;
                }
                let Some(fresh) = self.instantiated.get(&call).cloned() else {
                    continue;
                };
                self.followed += 1;
                if self.followed > MOST_FOLLOWED {
                    self.unstated.get_or_insert(crate::scope::MANY_FINDINGS);
                    return found;
                }
                let there = self.types.substituted(of, &fresh);
                if self.types.are_same(there, of) {
                    continue;
                }
                let mut way = way.clone();
                way.push(call);
                found.push((there, way.clone()));
                todo.push((there, call, way));
            }
        }
        found
    }

    /// The calls and the bare names of each operator (FN-05).
    fn calls_and_names(&mut self) -> &HashMap<usize, Vec<usize>> {
        if self.calls_of.is_none() {
            let mut calls: HashMap<usize, Vec<usize>> = HashMap::new();
            for (node, role) in self.scoped.roles.iter().enumerate() {
                if let Role::Call { defop, .. } | Role::Bare { defop, .. } = *role {
                    calls.entry(defop).or_default().push(node);
                }
            }
            self.calls_of = Some(calls);
        }
        self.calls_of.as_ref().expect("just made")
    }
}
