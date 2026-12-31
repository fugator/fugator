//! Interfaces, their instances and `derive` (`59-interfaces`): the names of the methods, which
//! instance a type has, and what a signature needs of its type variables (IFACE-03 to IFACE-10,
//! IFACE-13, IFACE-14, IFACE-17 to IFACE-22, IFACE-25, IFACE-29 to IFACE-32, IFACE-34, IFACE-35, TYPE-08).
//!
//! A method stands among the operators twice: as its interface declares it, which is what its name
//! means, and as each instance defines it, which is what a call takes (IFACE-11).
//!
//! Behind the interfaces of the program stand those of the library that `derive` writes ([`Common`]). A program
//! that defines one of their names has that one too, and means its own.

use std::collections::{HashMap, HashSet};
use std::ops::Range;
use std::sync::Arc;

use super::defop::Reading;
use super::{Declared, Defop, Dimensions, Role, Scoped, Walk};
use crate::leaf::{self, begins_small};
use crate::library::Vector;
use crate::module;
use crate::part::{self, LIBRARY};
use crate::read::Tree;

/// An interface of the library that `derive` writes (IFACE-35).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Common {
    /// `=` (IFACE-15).
    Eq,
    /// `<` (IFACE-16).
    Ord,
    /// What `hash` takes, and an `Id` is made of (IFACE-26, IFACE-27).
    Hash,
    /// `lerp`, `mix` and `xfade` (FADE-19, FADE-20), and the only one of which a program writes an `instance`
    /// (IFACE-32).
    Lerp,
}

impl Common {
    const ALL: [Common; 4] = [Common::Eq, Common::Ord, Common::Hash, Common::Lerp];

    pub(crate) fn name(self) -> &'static str {
        match self {
            Common::Eq => "Eq",
            Common::Ord => "Ord",
            Common::Hash => "Hash",
            Common::Lerp => "Lerp",
        }
    }

    fn named(name: &str) -> Option<Common> {
        Common::ALL.into_iter().find(|of| of.name() == name)
    }
}

/// An interface that the program defines, or one of the library.
#[derive(Debug)]
pub(crate) struct Interface {
    pub(crate) name: String,
    /// Which one of the library it is, if it is one.
    pub(crate) common: Option<Common>,
    /// Its name is like a hole (TYPE-33).
    pub(crate) is_like_a_hole: bool,
    /// Its `definterface`; none has the number of one of the library.
    definition: usize,
    /// Its methods as it declares them.
    methods: Vec<Method>,
    /// For each type with an instance, the operator that defines each of these methods.
    pub(crate) instances: HashMap<Declared, Vec<Option<usize>>>,
    /// The form of each of them.
    pub(crate) forms: HashMap<Declared, usize>,
    /// There is one for a type that nobody knows (IFACE-40).
    pub(crate) has_one_of_a_hole: bool,
    /// The records and enums that have it by a `derive`, each with that.
    derived: HashMap<usize, usize>,
}

impl Interface {
    /// Whether this record or enum has it by a `derive`.
    pub(crate) fn is_derived_for(&self, of: usize) -> bool {
        self.derived.contains_key(&of)
    }

    /// For a type with an instance the operators of its methods. One in which a value on the GPU lies has that of the type
    /// that it is in a GPU body (GPU-79).
    pub(crate) fn methods_at(&self, of: &Declared) -> Option<&[Option<usize>]> {
        if self.instances.is_empty() {
            return None;
        }
        let methods = self.instances.get(of);
        let methods = methods.or_else(|| self.instances.get(&of.in_a_body()));
        methods.map(Vec::as_slice)
    }

    /// The form of the instance for a type, as [`Interface::methods_at`].
    pub(crate) fn form_at(&self, of: &Declared) -> Option<&usize> {
        let form = self.forms.get(of);
        form.or_else(|| self.forms.get(&of.in_a_body()))
    }

    /// The `derive` that gives it to a record or an enum.
    pub(crate) fn derive_of(&self, of: &Declared) -> Option<usize> {
        match of {
            Declared::Named(of) => self.derived.get(of).copied(),
            _ => None,
        }
    }

    /// The leaf of the name of a method.
    pub(super) fn name_of(&self, method: usize) -> usize {
        self.methods[method].name
    }

    /// Whether it declares a method of this name.
    pub(super) fn has(&self, tree: &Tree<'_>, name: &str) -> bool {
        let mut methods = self.methods.iter();
        methods.any(|method| tree.leaf(method.name) == Some(name))
    }
}

/// A method as its interface declares it.
#[derive(Debug)]
struct Method {
    called: String,
    /// Its form, `(name [(p Type) …] -> Type)`, and the leaf of its name. One of the library has none.
    node: usize,
    name: usize,
    params: Vec<usize>,
    types: Vec<Declared>,
    result: Declared,
    /// The first of its type variables, which is the type parameter of the interface, and the
    /// place after the last.
    variables: Range<usize>,
}

impl Method {
    /// The types of its parameters and of what it gives, where the type parameter of its interface is this type.
    fn for_a_type(&self, of: &Declared) -> (Vec<Declared>, Declared) {
        let parameter = self.variables.start;
        let types = self.types.iter().map(|k| k.with(parameter, of));
        (types.collect(), self.result.with(parameter, of))
    }
}

/// A type variable of a signature (TYPE-08).
#[derive(Debug)]
pub(crate) struct Variable {
    pub(crate) name: String,
    /// The definition whose signature has it.
    pub(crate) definition: usize,
    /// The interfaces that a type it stands for needs (IFACE-03).
    pub(crate) needs: Vec<usize>,
    /// The names in its `:where` that are like a hole: they ask for nothing (FIND-12), and yet they are named there.
    named: Vec<String>,
    /// The signature can say what it needs: that of a `defop`, and not that of a method.
    pub(crate) bounded: bool,
    /// In the signature it stands for the type of a texel (RASTER-88).
    pub(crate) of_texels: bool,
}

impl Variable {
    pub(super) fn new(name: &str, definition: usize, bounded: bool) -> Variable {
        Variable {
            name: name.to_string(),
            definition,
            needs: Vec::new(),
            named: Vec::new(),
            bounded,
            of_texels: false,
        }
    }
}

/// What a form names that may give a type an interface, though nobody knows which one it gives to which.
#[derive(Debug)]
pub(crate) enum MaybeGiven {
    /// One that would be an instance or a `derive`, but is not written as one or does not stand on the top level
    /// (FIND-15): the names of an interface and of a type, as far as they stand there.
    Either(Vec<Said>),
    /// An instance or a `derive` that names an interface and a type, of which one is like a hole (FIND-12).
    Both(String, Said),
}

/// A name as it stands there.
#[derive(Debug)]
pub(crate) struct Said {
    text: String,
    /// Where it is like a hole, the name of the language it may mean, too (MOD-31).
    of_the_language: Option<String>,
}

impl Said {
    fn may_be(&self, name: &str) -> bool {
        self.text == name || self.of_the_language.as_deref() == Some(name)
    }
}

/// An interface as it is written: its name, its type parameter and its methods.
pub(crate) struct WrittenInterface<'a> {
    definition: usize,
    pub(super) name: usize,
    /// None where there is not one, which is a name (IFACE-34).
    pub(crate) parameter: Option<&'a str>,
    pub(crate) methods: Vec<WrittenMethod>,
}

/// A method in an interface: its form, its name, its parameters with their types, and the type of
/// its result.
pub(crate) struct WrittenMethod {
    pub(super) node: usize,
    pub(crate) name: usize,
    params: Vec<(usize, usize)>,
    result: usize,
}

/// A method in an instance: its form, its name, its parameters and its body.
struct Written<'t> {
    node: usize,
    name: usize,
    params: &'t [usize],
    body: &'t [usize],
}

/// Which interface the name in an instance means.
#[derive(Clone, Copy)]
enum Meant {
    Interface(usize),
    /// Only `derive` writes instances of it (IFACE-32).
    Derived,
    /// The name is like a hole (FIND-12).
    Hole,
    /// One that only the library knows.
    Library,
}

impl<'a> Tree<'a> {
    /// `(definterface Name [t] (method [(p Type) …] -> Type) …)` (IFACE-06); none where it is not
    /// written so.
    pub(crate) fn interface_parts(
        &self,
        top: usize,
        items: &[usize],
    ) -> Option<WrittenInterface<'a>> {
        let [name, vector, forms @ ..] = items else {
            return None;
        };
        self.name(*name)?;
        let parameters = self.square(*vector)?;
        let mut methods = Vec::new();
        for &form in forms {
            let &[method, vector, arrow, result] = self.call_of(form)? else {
                return None;
            };
            self.name(method)?;
            if self.leaf(arrow) != Some("->") {
                return None;
            }
            let mut params = Vec::new();
            for &param in self.square(vector)? {
                let &[param, of] = self.call_of(param)? else {
                    return None;
                };
                self.name(param)?;
                params.push((param, of));
            }
            methods.push(WrittenMethod {
                node: form,
                name: method,
                params,
                result,
            });
        }
        Some(WrittenInterface {
            definition: top,
            name: *name,
            parameter: match parameters {
                &[parameter] => self.name(parameter),
                _ => None,
            },
            methods,
        })
    }

    /// What `:where` says, `[(Interface t) …]` (IFACE-06): each interface with its type variable.
    pub(crate) fn bounds(&self, node: usize) -> Option<Vec<(&'a str, &'a str)>> {
        let entries = self.square(node)?.iter();
        let pair = |&entry: &usize| {
            let &[interface, variable] = self.call_of(entry)? else {
                return None;
            };
            let variable = self.name(variable).filter(|name| begins_small(name))?;
            Some((self.name(interface)?, variable))
        };
        entries.map(pair).collect()
    }
}

impl<'t, 'a> Walk<'t, 'a> {
    pub(super) fn square(&self, node: usize) -> Option<&'t [usize]> {
        self.tree.square(node)
    }

    /// The definitions of the top level, whose names hold everywhere before the walk begins.
    pub(super) fn define(&mut self, unmet: &HashSet<usize>) {
        let written = self.written_types();
        self.define_types(written);
        self.define_interfaces();
        self.find_not_given(unmet);
        let tree = self.tree;
        // The operators stand in the order of the text.
        for &top in tree.tops() {
            let children = tree.children(top);
            match tree.head(top) {
                Some("defop") => self.define_defop(top, children),
                Some("definterface") => self.define_methods(top),
                Some("instance") => self.define_instance(top, &children[1..]),
                _ => {}
            }
        }
        self.define_derives();
        self.give_meanings();
    }

    /// Reads the interfaces on the top level, and behind them those of the library.
    fn define_interfaces(&mut self) {
        let tree = self.tree;
        for &top in tree.tops() {
            if tree.head(top) != Some("definterface") {
                continue;
            }
            let line = self.line(top);
            match tree.interface_parts(top, &tree.children(top)[1..]) {
                None => _ = self.wrong.insert(top, vec![line]),
                Some(parts) => {
                    self.out.roles[top] = Role::Definition;
                    match parts.parameter {
                        Some(parameter) => self.define_interface(parts, parameter),
                        // IFACE-34: the program defines none of this name.
                        None => self.found("E-FORM-03", line),
                    }
                }
            }
        }
        for common in Common::ALL {
            let methods = match common {
                Common::Lerp => vec![self.method_of_lerp()],
                _ => Vec::new(),
            };
            self.out.interfaces.push(Interface {
                name: common.name().to_string(),
                common: Some(common),
                is_like_a_hole: false,
                definition: usize::MAX,
                methods,
                instances: HashMap::new(),
                forms: HashMap::new(),
                has_one_of_a_hole: false,
                derived: HashMap::new(),
            });
        }
    }

    /// `(lerp [(a t) (b t) (w Float)] -> t)`, the method of the interface of the library that a program writes
    /// instances of (FADE-18).
    fn method_of_lerp(&mut self) -> Method {
        let variable = self.out.variables.len();
        self.out
            .variables
            .push(Variable::new("t", usize::MAX, false));
        let of = Declared::Variable(variable);
        Method {
            called: "lerp".to_string(),
            node: usize::MAX,
            name: usize::MAX,
            params: vec![usize::MAX; 3],
            types: vec![of.clone(), of.clone(), Declared::Float],
            result: of,
            variables: variable..variable + 1,
        }
    }

    /// Whether a method names the type parameter in the type of a parameter or in its result (IFACE-19).
    pub(super) fn names_its_type(&self, method: &WrittenMethod, parameter: &str) -> bool {
        let types = method.params.iter().map(|&(_, of)| of);
        let mut types = types.chain([method.result]);
        types.any(|of| self.names_within(of).any(|name| name == parameter))
    }

    /// Reads the signatures of an interface.
    fn define_interface(&mut self, written: WrittenInterface<'a>, parameter: &'a str) {
        let interface = self.out.interfaces.len();
        let mut methods = Vec::new();
        for method in written.methods {
            if !self.names_its_type(&method, parameter) {
                self.found("E-FORM-03", self.line(method.node));
            }
            let WrittenMethod {
                node,
                name,
                params,
                result,
            } = method;
            let mut reading = Reading::signature([parameter]);
            let types = params.iter().map(|&(_, of)| of).chain([result]);
            let types: Vec<usize> = types.collect();
            let is_named_as = |node: usize| {
                let is_a_head =
                    |call| self.tree.head(call).is_some() && self.tree.children(call)[0] == node;
                self.leaf(node) == Some(parameter) && !self.tree.parent(node).is_some_and(is_a_head)
            };
            let mut nodes = types.iter().flat_map(|&of| of..self.tree.end(of));
            let is_named = leaf::begins_with_a_capital(parameter) && nodes.any(is_named_as);
            let types = types
                .into_iter()
                .map(|of| self.declared(of, 0, &mut reading));
            let mut types: Vec<Declared> = types.collect();
            // A name with a capital letter is a type wherever a type stands (TYPE-08). Where the type parameter has the
            // name of one, the model takes it for the parameter instead.
            if is_named && !reading.names_an_unknown() {
                self.unstated(part::FAULT);
            }
            self.read_types(&reading);
            // IFACE-18.
            let mut before = HashSet::new();
            for &(param, _) in &params {
                if !before.insert(self.leaf(param)) {
                    self.found("E-NAME-02", self.line(param));
                }
            }
            let first = self.out.variables.len();
            for (number, &name) in reading.variables().iter().enumerate() {
                let mut variable = Variable::new(name, written.definition, false);
                variable.needs.extend((number == 0).then_some(interface));
                self.out.variables.push(variable);
            }
            self.out.roles[node] = Role::Definition;
            methods.push(Method {
                called: self.leaf(name).expect("a name").to_string(),
                node,
                name,
                params: params.into_iter().map(|(param, _)| param).collect(),
                result: types.pop().expect("the result"),
                types,
                variables: first..self.out.variables.len(),
            });
        }
        let name = self.leaf(written.name).expect("a name");
        self.out.interfaces.push(Interface {
            name: name.to_string(),
            common: None,
            is_like_a_hole: self.definitions.holes.contains_key(name),
            definition: written.definition,
            methods,
            instances: HashMap::new(),
            forms: HashMap::new(),
            has_one_of_a_hole: false,
            derived: HashMap::new(),
        });
        self.definitions.interfaces.insert(name, interface);
    }

    /// The methods of an interface, by their names, which hold like that of a `defop` (IFACE-10).
    fn define_methods(&mut self, top: usize) {
        let mut interfaces = self.out.interfaces.iter();
        let Some(interface) = interfaces.position(|of| of.definition == top) else {
            return;
        };
        for (number, of) in self.out.interfaces[interface].methods.iter().enumerate() {
            self.out.defops.push(Defop {
                method: Some((interface, number)),
                variables: of.variables.clone(),
                ..Defop::new(
                    of.node,
                    of.params.clone(),
                    of.types.clone(),
                    of.result.clone(),
                )
            });
        }
    }

    /// `(instance Interface Type (method [p …] body…) …)` (IFACE-06): its interface, its type and
    /// its methods.
    fn instance_parts(&self, items: &[usize]) -> Option<(&'a str, usize, Vec<Written<'t>>)> {
        let [interface, of, forms @ ..] = items else {
            return None;
        };
        let interface = self.name(*interface)?;
        if self.is_a_method(*of) {
            return None;
        }
        let mut methods = Vec::new();
        for &node in forms {
            let [name, vector, body @ ..] = self.call_of(node)? else {
                return None;
            };
            self.name(*name)?;
            if body.is_empty() {
                return None;
            }
            methods.push(Written {
                node,
                name: *name,
                params: self.square(*vector)?,
                body,
            });
        }
        Some((interface, *of, methods))
    }

    /// Whether a method stands here, a call of a name with a small letter first (IFACE-10), and so no type.
    fn is_a_method(&self, node: usize) -> bool {
        let head = self.call_of(node).and_then(|call| self.name(call[0]));
        head.is_some_and(begins_small)
    }

    /// An instance on the top level: its methods are operators without a name of their own.
    fn define_instance(&mut self, top: usize, items: &[usize]) {
        let line = self.line(top);
        let Some((name, of, written)) = self.instance_parts(items) else {
            return;
        };
        self.out.roles[top] = Role::Definition;
        let meant = match (self.definitions.interfaces.get(name), Common::named(name)) {
            _ if self.definitions.holes.contains_key(name) => Meant::Hole,
            (Some(&interface), _) => Meant::Interface(interface),
            (None, Some(Common::Lerp)) => Meant::Interface(self.out.common(Common::Lerp)),
            (None, Some(_)) => Meant::Derived,
            (None, None) => Meant::Library,
        };
        let written_type = of;
        let of = match meant {
            Meant::Interface(_) => self.type_at(of),
            _ => Declared::Untyped,
        };
        let mut second = false;
        match meant {
            Meant::Hole => {}
            Meant::Derived => self.of_a_type("E-TYP-16", line),
            // What it says of the types that only the library knows, nobody knows (IFACE-07).
            Meant::Library => self.open_at(top, LIBRARY),
            Meant::Interface(interface) => {
                // For a value on the GPU that for its texel holds (IFACE-38).
                if let Declared::Raster(Dimensions::Zero, _) = of {
                    self.of_a_type("E-TYP-16", line);
                }
                // FN-27.
                if let Declared::Function(_) = of {
                    self.of_a_type("E-FUNKTION-03", line);
                }
                let of_the_library = self.out.interfaces[interface].common;
                second = match of {
                    // Of a type that nobody knows only the name says which one it is.
                    Declared::Untyped => {
                        let is_one = |name: &&str| leaf::begins_with_a_capital(name);
                        let name = self.name(written_type).filter(is_one);
                        let name = name.filter(|name| !self.definitions.holes.contains_key(*name));
                        name.is_some_and(|name| !self.unknown.insert((interface, name)))
                    }
                    // Nothing says that one with a hole in it is the same as another (IFACE-40).
                    _ => {
                        of.is_whole()
                            && (self.out.interfaces[interface].instances.contains_key(&of)
                                || of_the_library.is_some_and(|common| self.out.has(common, &of)))
                    }
                };
                if second {
                    self.of_a_type("E-TYP-14", line);
                }
            }
        }
        let interface = match meant {
            Meant::Interface(interface) => Some(interface),
            _ => None,
        };
        let count = interface.map_or(0, |k| self.out.interfaces[k].methods.len());
        let mut defined: Vec<Option<usize>> = vec![None; count];
        // IFACE-09: each method once, and no other.
        let mut is_whole = true;
        for method in &written {
            let number = interface.and_then(|of| self.number_of(of, method.name));
            let defop = self.method(method, meant, number, &of);
            let index = self.out.defops.len();
            is_whole &= match number {
                Some(number) => defined[number].replace(index).is_none(),
                None => false,
            };
            self.out.defops.push(Defop {
                body: method.body.to_vec(),
                free: true,
                ..defop
            });
            self.out.roles[method.node] = Role::Defop(index);
        }
        if let Some(interface) = interface {
            // Two methods of one name are one that is defined twice (IFACE-10, DEFOP-11).
            let methods = &self.out.interfaces[interface].methods;
            for (number, method) in methods.iter().enumerate() {
                let first = methods.iter().position(|of| of.called == method.called);
                defined[number] = defined[first.expect("it is there")];
            }
            if !is_whole || defined.contains(&None) {
                self.of_a_type("E-TYP-16", line);
            }
            if !second && of != Declared::Untyped {
                let of_it = &mut self.out.interfaces[interface];
                of_it.instances.insert(of.clone(), defined);
                of_it.forms.insert(of.clone(), top);
                self.given.insert((interface, of), top);
            } else if of == Declared::Untyped {
                self.out.interfaces[interface].has_one_of_a_hole = true;
            }
        }
        self.methods
            .insert(top, written.iter().map(|m| m.node).collect());
    }

    /// A method as an instance for this type defines it: its parameters are names without types and as many
    /// as those of the method of the interface that it is, else it is `E-TYP-16` (IFACE-09). Its body gets types all the
    /// same, with holes for what the interface says nothing of (IFACE-41).
    fn method(
        &mut self,
        written: &Written<'_>,
        meant: Meant,
        number: Option<usize>,
        instance: &Declared,
    ) -> Defop {
        let params: Vec<Option<usize>> = (written.params.iter())
            .map(|&param| self.name_of_a_parameter(param))
            .collect();
        let are_names = written.params.iter().all(|&k| self.name(k).is_some());
        // The model does not see that one with a type has the name of another (IFACE-18).
        let is_repeated = |params: &[usize]| {
            let mut before = HashSet::new();
            let mut names = params.iter().filter_map(|&param| self.name(param));
            !names.all(|name| before.insert(name))
        };
        let named: Vec<usize> = params.iter().flatten().copied().collect();
        if !are_names && is_repeated(&named) {
            self.unstated(part::FAULT);
        }
        let untyped = vec![Declared::Untyped; named.len()];
        let untyped = Defop::new(written.node, named.clone(), untyped, Declared::Untyped);
        let of_two = |interface: usize, number: usize| {
            let methods = &self.out.interfaces[interface].methods;
            let mut same = methods.iter().map(|of| &of.called);
            same.by_ref().any(|of| *of == methods[number].called)
                && same.any(|of| *of == methods[number].called)
        };
        let interface = match (meant, number) {
            // What its parameters are, nothing says, or says neither of the two.
            (Meant::Hole, _) if are_names => {
                return Defop {
                    fits_anything: true,
                    ..untyped
                };
            }
            (Meant::Interface(of), Some(number)) if are_names && of_two(of, number) => {
                return Defop {
                    fits_anything: true,
                    ..untyped
                };
            }
            (Meant::Interface(of), _) => Some(of),
            _ => None,
        };
        let line = self.line(written.node);
        let Some(interface) = interface else {
            if matches!(meant, Meant::Hole) {
                self.of_a_type("E-TYP-16", line);
            }
            return Defop {
                is_typed: false,
                ..untyped
            };
        };
        let number = number.filter(|&number| !of_two(interface, number));
        let wanted = number.map(|number| &self.out.interfaces[interface].methods[number]);
        let fits = wanted.is_some_and(|wanted| wanted.params.len() == params.len());
        let (types, result) = wanted.map(|wanted| wanted.for_a_type(instance)).unzip();
        let types: Vec<Declared> = types.unwrap_or_default();
        let each = params.iter().enumerate();
        let each = each.filter_map(|(k, param)| Some(((*param)?, types.get(k).cloned())));
        let each: Vec<(usize, Option<Declared>)> = each.collect();
        let holes = each.iter().filter(|(_, of)| of.is_none());
        let of = Defop {
            variables: wanted.map_or(0..0, |wanted| wanted.variables.clone()),
            holes: holes.map(|&(param, _)| param).collect(),
            gives_anything: result.is_none(),
            types: (each.into_iter())
                .map(|(_, of)| of.unwrap_or(Declared::Untyped))
                .collect(),
            result: result.unwrap_or(Declared::Untyped),
            ..untyped
        };
        if !fits || !are_names {
            self.of_a_type("E-TYP-16", line);
        }
        of
    }

    /// The name of a parameter of a method in an instance, also of one with a type.
    fn name_of_a_parameter(&self, param: usize) -> Option<usize> {
        let written = match self.name(param) {
            Some(_) => param,
            None => *self.call_of(param)?.first()?,
        };
        self.name(written).map(|_| written)
    }

    fn number_of(&self, interface: usize, name: usize) -> Option<usize> {
        let name = self.leaf(name);
        let mut methods = self.out.interfaces[interface].methods.iter();
        methods.position(|method| Some(&method.called[..]) == name)
    }

    /// Whether this form is an instance or a `derive`, or would be one.
    pub(super) fn is_for_an_instance(&self, node: usize) -> bool {
        match self.tree.head(node).filter(|_| !self.is_no_call(node)) {
            Some("instance") => true,
            Some("derive") => !self.definitions.names_derive,
            _ => false,
        }
    }

    /// A form that would be an instance or a `derive`, but is not written as one or does not stand on the
    /// top level: whether a type has an instance that it names is not checked (FIND-15).
    fn not_given(&mut self, node: usize) {
        let items = self.tree.children(node).iter().skip(1).take(2);
        let named = items.filter(|&&item| !self.is_a_method(item));
        let named: Vec<Said> = named.map(|&item| self.said(item)).collect();
        if !named.is_empty() {
            self.out.maybe_given.push(MaybeGiven::Either(named));
        }
    }

    /// What stands here as the name of an interface or of a type.
    fn said(&self, node: usize) -> Said {
        let mut leaves = (node..self.tree.end(node)).filter_map(|node| self.leaf(node));
        let is_like_a_hole = leaves.any(|leaf| self.definitions.holes.contains_key(leaf));
        let text = self.tree.text(node);
        Said {
            of_the_language: is_like_a_hole.then(|| module::unmarked(&text)),
            text,
        }
    }

    /// An instance or a `derive` that names an interface and a type of which one is like a hole (FIND-12).
    fn may_be_given(&mut self, interface: usize, of: usize) {
        let [interface, of] = [interface, of].map(|node| self.said(node));
        if interface.of_the_language.is_some() || of.of_the_language.is_some() {
            self.out
                .maybe_given
                .push(MaybeGiven::Both(interface.text, of));
        }
    }

    /// The instances and the `derive`s on the top level that are not written as one, and what those and all below
    /// the top level name (FIND-15), but for these, which the checker does not meet.
    fn find_not_given(&mut self, unmet: &HashSet<usize>) {
        let tree = self.tree;
        for &top in tree.tops() {
            let items = tree.children(top).get(1..).unwrap_or_default();
            let is_written = match tree.head(top) {
                Some("instance") => self.instance_parts(items).is_some(),
                Some("derive") => items.len() >= 2 && items.iter().all(|&k| self.name(k).is_some()),
                _ => true,
            };
            if !is_written {
                self.wrong.insert(top, vec![self.line(top)]);
                continue;
            }
            match (tree.head(top), items) {
                (Some("instance"), &[interface, of, ..]) => self.may_be_given(interface, of),
                (Some("derive"), [interfaces @ .., of]) if self.is_for_an_instance(top) => {
                    interfaces.iter().for_each(|&k| self.may_be_given(k, *of));
                }
                _ => {}
            }
        }
        let tops = tree.tops();
        for node in 0..tree.size() {
            let is_given = tops.binary_search(&node).is_ok() && !self.wrong.contains_key(&node);
            if self.is_for_an_instance(node) && !is_given && !unmet.contains(&node) {
                self.not_given(node);
            }
        }
    }

    /// `(derive Interface … Type)` on the top level (IFACE-06, IFACE-20), once every instance is read: which
    /// records and enums have an interface of the library by it, and what is wrong with it.
    fn define_derives(&mut self) {
        let tree = self.tree;
        // What may have its instance without this `derive`: that is asked once all are known.
        let mut again = Vec::new();
        for &top in tree.tops() {
            if tree.head(top) != Some("derive") || self.wrong.contains_key(&top) {
                continue;
            }
            self.out.roles[top] = Role::Definition;
            let names = &tree.children(top)[1..];
            let (&of, interfaces) = names.split_last().expect("two names");
            let of = self.type_at(of);
            for &interface in interfaces {
                if let Some(common) = self.derive(top, interface, &of) {
                    again.push((top, common, of.clone()));
                }
            }
        }
        self.out.find_equalities();
        for (top, common, of) in again {
            let has_it = self.out.has(common, &of);
            if has_it && common == Common::Eq && self.out.asks_the_library(&of) {
                self.open_at(top, LIBRARY);
                continue;
            }
            let code = match has_it {
                true => "E-TYP-14",
                // IFACE-31.
                false => "E-TYP-12",
            };
            self.of_a_type(code, self.line(top));
        }
        // Every field and every payload needs the interface (IFACE-14, IFACE-29).
        for common in Common::ALL {
            let derived = &self.out.interfaces[self.out.common(common)].derived;
            for (of, top) in derived.clone() {
                let is_open = |held| self.out.has(common, held) && self.out.asks_the_library(held);
                let is_open = common == Common::Eq && self.out.types[of].held().any(is_open);
                // To mix rasters the interface for their texels is enough (IFACE-37).
                let is_mixed_by_texels = |held: &Declared| {
                    matches!(held, Declared::Raster(_, texel)
                        if common == Common::Lerp && self.out.has(common, texel))
                };
                let lacks =
                    |held: &Declared| !self.out.has(common, held) && !is_mixed_by_texels(held);
                let lacks_one = self.out.types[of].held().any(lacks);
                if is_open {
                    self.open_at(top, LIBRARY);
                }
                if lacks_one {
                    self.of_a_type("E-TYP-12", self.line(top));
                }
            }
        }
    }

    /// One interface that a `derive` names, for this type. The interface comes back where the type may have it
    /// without this `derive`, or cannot have it by one.
    fn derive(&mut self, top: usize, interface: usize, of: &Declared) -> Option<Common> {
        let name = self.leaf(interface).expect("a name");
        let line = self.line(top);
        if self.definitions.holes.contains_key(name) {
            return None;
        }
        // IFACE-32.
        if self.definitions.interfaces.contains_key(name) {
            self.of_a_type("E-TYP-16", line);
            return None;
        }
        let Some(common) = Common::named(name) else {
            self.open_at(interface, LIBRARY);
            return None;
        };
        let number = self.out.common(common);
        // Of an instance and a `derive` the later one is the second (IFACE-05).
        if let Some(&instance) = self.given.get(&(number, of.clone())) {
            self.of_a_type("E-TYP-14", self.line(top.max(instance)));
            return None;
        }
        let of = match of {
            Declared::Untyped => return None,
            Declared::Named(of) if !self.out.is_spatial(*of) => *of,
            _ => return Some(common),
        };
        let is_an_enum = self.out.types[of].is_an_enum();
        if is_an_enum && common == Common::Eq || self.out.has(common, &Declared::Named(of)) {
            return Some(common);
        }
        match is_an_enum && common == Common::Lerp {
            // IFACE-30.
            true => self.of_a_type("E-TYP-12", line),
            false => _ = self.out.interfaces[number].derived.insert(of, top),
        }
        None
    }

    /// What `:where` says of a type variable of a signature (IFACE-03): an interface whose name is like a
    /// hole asks for nothing (FIND-12).
    pub(super) fn needs(&mut self, variable: usize, interface: &'a str) {
        if self.definitions.holes.contains_key(interface) {
            let named = &mut self.out.variables[variable].named;
            return named.push(interface.to_string());
        }
        let own = self.definitions.interfaces.get(interface).copied();
        let common = || Common::named(interface).map(|common| self.out.common(common));
        match own.or_else(common) {
            Some(interface) => self.out.variables[variable].needs.push(interface),
            None => self.open(LIBRARY),
        }
    }
}

impl Scoped {
    /// The number of an interface of the library.
    pub(crate) fn common(&self, common: Common) -> usize {
        self.interfaces.len() - Common::ALL.len() + common as usize
    }

    /// The operator that computes this method for a type (IFACE-11), and none where the program has no instance for it.
    pub(crate) fn method_at(&self, method: usize, of: Option<&Declared>) -> Option<usize> {
        let (interface, number) = self.defops[method].method?;
        self.interfaces[interface].methods_at(of?)?[number]
    }

    /// The definition of the method that mixes two values of this type, where an `instance` of `Lerp` gives it
    /// (IFACE-28). Without one for the raster itself its texels are mixed (IFACE-37).
    pub(crate) fn own_lerp(&self, of: &Declared) -> Option<usize> {
        let lerp = &self.interfaces[self.common(Common::Lerp)];
        let methods = match of {
            Declared::Raster(..) => lerp.instances.get(of).map(Vec::as_slice),
            _ => lerp.methods_at(of),
        };
        let method = methods?.first().copied().flatten()?;
        Some(self.defops[method].node)
    }

    /// Whether the program has one.
    pub(crate) fn has_an_own_lerp(&self) -> bool {
        let lerp = &self.interfaces[self.common(Common::Lerp)];
        let methods = lerp.instances.values();
        methods.flatten().any(Option::is_some)
    }

    /// Whether the values of a type have what this interface of the library asks for: of themselves (IFACE-01,
    /// IFACE-21, IFACE-25, FADE-19, LIB-35, LIB-40, DATA-07, DATA-38), by a `derive`, or by an instance. A hole has it, and
    /// so may what a form that is no `derive` names (FIND-15).
    pub(crate) fn has(&self, common: Common, of: &Declared) -> bool {
        let interface = &self.interfaces[self.common(common)];
        let is_there = match (common, of) {
            (_, Declared::Untyped | Declared::Variable(_)) => true,
            (Common::Eq, Declared::Named(of)) if self.types[*of].is_an_enum() => {
                return self.equalities[*of];
            }
            (Common::Hash, Declared::Named(of))
                if self.types[*of].is_an_enum() && self.types[*of].held().next().is_none() =>
            {
                true
            }
            // Whoever asks looks for them, too ([`Self::asks_the_library`]).
            (Common::Eq, Declared::Named(of)) if self.is_spatial(*of) => true,
            (_, Declared::Named(of)) => interface.derived.contains_key(of),
            // An `Option` is an enum that holds it (LIB-44), and a `Result` one (FAIL-27).
            (Common::Eq, Declared::List(of) | Declared::Option(of)) => self.has(common, of),
            // Its keys always do.
            (Common::Eq, Declared::Map(of)) => self.has(common, &of[1]),
            (Common::Eq, Declared::Result(of)) => of.iter().all(|part| self.has(common, part)),
            // SCORE-36.
            (Common::Eq, Declared::Score(_)) => return false,
            (Common::Eq, Declared::Clip(_) | Declared::Edit(_)) => {
                return self.has(common, of.carried());
            }
            (_, Declared::Pair(of)) => of.iter().all(|part| self.has(common, part)),
            (Common::Eq, Declared::Id | Declared::StrokeId) => true,
            // Whoever asks looks for them, too ([`Self::asks_the_library`]).
            (Common::Eq, Declared::Geometry(..) | Declared::Layout) => true,
            (Common::Eq | Common::Hash, Declared::Bool | Declared::Keyword) => true,
            (Common::Eq, Declared::Vector(_)) => true,
            (Common::Hash, Declared::Vector(of)) => *of != Vector::STEREO,
            (
                Common::Eq | Common::Ord | Common::Hash,
                Declared::Int
                | Declared::Float
                | Declared::String
                | Declared::ShowTime
                | Declared::Duration
                | Declared::Civil(_),
            ) => true,
            (Common::Lerp, Declared::Float) => true,
            (Common::Lerp, Declared::Vector(of)) => !of.of_int,
            _ => false,
        };
        is_there
            || interface.instances.contains_key(of)
            || !self.maybe_given.is_empty() && self.is_maybe_given(common.name(), &self.written(of))
    }

    /// Whether only the program says that a type has this interface, one of the library or one of its own: any type may have
    /// one of its own; one of the library a record has, an enum, but for `=` (IFACE-01), and for `Lerp` all that the library
    /// does not mix itself.
    pub(crate) fn asks_the_program(&self, common: Option<Common>, of: &Declared) -> bool {
        let is_a_variable = matches!(of, Declared::Variable(_));
        let is_an_enum = matches!(of, Declared::Named(of) if self.types[*of].is_an_enum());
        let is_a_record = matches!(of, Declared::Named(_)) && !is_an_enum;
        let is_mixed = match of {
            Declared::Float => true,
            Declared::Vector(of) => !of.of_int,
            _ => false,
        };
        match common {
            None => !is_a_variable,
            Some(Common::Lerp) => !is_mixed,
            Some(Common::Eq) => is_a_record,
            Some(_) => is_a_record || is_an_enum,
        }
    }

    /// Whether a curve, a mesh, a text that is set or a record of the library lies in it, also in a list or in an enum:
    /// whether two of them compare, only the library says. A record has its own `derive`, and the question is asked there.
    pub(crate) fn asks_the_library(&self, of: &Declared) -> bool {
        let (mut todo, mut met) = (vec![of], HashSet::new());
        while let Some(of) = todo.pop() {
            match of {
                Declared::Geometry(..) | Declared::Layout => return true,
                Declared::Named(of) if self.is_spatial(*of) => return true,
                Declared::List(_)
                | Declared::Option(_)
                | Declared::Result(_)
                | Declared::Pair(_)
                | Declared::Map(_)
                | Declared::Clip(_)
                | Declared::Edit(_) => todo.extend(of.args()),
                Declared::Named(of) if self.types[*of].is_an_enum() && met.insert(*of) => {
                    todo.extend(self.types[*of].held());
                }
                _ => {}
            }
        }
        false
    }

    /// Whether a form that is no instance and no `derive` names this interface or this type, and no other
    /// (FIND-15), or whether one that names both says one of them by a name that is like a hole (FIND-12).
    pub(crate) fn is_maybe_given(&self, interface: &str, of: &str) -> bool {
        self.maybe_given.iter().any(|given| match given {
            MaybeGiven::Either(named) => {
                (named.iter()).all(|said| said.may_be(interface) || said.may_be(of))
            }
            MaybeGiven::Both(name, said) => name == interface && said.may_be(of),
        })
    }

    /// Whether the `:where` of the signature that has this type variable names the interface for it (IFACE-03).
    pub(crate) fn asks_for(&self, variable: usize, interface: usize) -> bool {
        let variable = &self.variables[variable];
        variable.needs.contains(&interface)
            || variable.named.contains(&self.interfaces[interface].name)
    }

    /// A type as a program writes it.
    pub(crate) fn written(&self, of: &Declared) -> String {
        match of {
            Declared::List(of) => format!("(List {})", self.written(of)),
            Declared::Option(of) => format!("(Option {})", self.written(of)),
            Declared::Events(of) => format!("(Events {})", self.written(of)),
            Declared::Raster(raster, of) => format!("({} {})", raster.name(), self.written(of)),
            Declared::Geometry(kind, of) => format!("({} {})", kind.name(), self.written(of)),
            Declared::Result(of) => {
                format!("(Result {} {})", self.written(&of[0]), self.written(&of[1]))
            }
            Declared::Pair(of) => {
                format!("(Pair {} {})", self.written(&of[0]), self.written(&of[1]))
            }
            Declared::Map(of) => format!("(Map {} {})", self.written(&of[0]), self.written(&of[1])),
            Declared::Score(_) | Declared::Clip(_) | Declared::Edit(_) => {
                let head = match of {
                    Declared::Score(_) => "Score",
                    Declared::Clip(_) => "Clip",
                    _ => "Edit",
                };
                format!("({head} {})", self.written(of.carried()))
            }
            Declared::Vector(of) => of.name().to_string(),
            Declared::Civil(of) => of.name().to_string(),
            Declared::Function(parts) => {
                let params: Vec<String> = parts.0.iter().map(|of| self.written(of)).collect();
                format!("(Fn [{}] {})", params.join(" "), self.written(&parts.1))
            }
            Declared::Named(of) => self.types[*of].names.name.clone(),
            Declared::Variable(of) => self.variables[*of].name.clone(),
            Declared::Untyped => "?".to_string(),
            plain => format!("{plain:?}"),
        }
    }
}

impl Declared {
    /// Whether every part of it is a type: of one that is not so nothing says that it is the same as another (IFACE-40).
    pub(crate) fn is_whole(&self) -> bool {
        match self {
            Declared::Untyped => false,
            Declared::Function(parts) => {
                let mut parts = parts.0.iter().chain([&parts.1]);
                parts.all(Declared::is_whole)
            }
            _ => self.args().iter().all(Declared::is_whole),
        }
    }

    /// Whether the type variable stands in it. A type in a signature is not deep.
    pub(crate) fn holds(&self, variable: usize) -> bool {
        match self {
            Declared::Variable(v) => *v == variable,
            Declared::Function(parts) => {
                let mut parts = parts.0.iter().chain([&parts.1]);
                parts.any(|part| part.holds(variable))
            }
            _ => self.args().iter().any(|part| part.holds(variable)),
        }
    }

    /// What lies in the end in a list, an `Option`, a `Result` or a pair, and as a value in a map; of another type, itself.
    /// A score is there itself, too, for it has no `=`, whatever it carries (SCORE-36).
    pub(crate) fn innermost(&self) -> Vec<&Declared> {
        let (mut innermost, mut todo) = (Vec::new(), vec![self]);
        while let Some(of) = todo.pop() {
            match of {
                Declared::List(of) | Declared::Option(of) => todo.push(of),
                Declared::Result(of) | Declared::Pair(of) => todo.extend(of.iter()),
                Declared::Map(of) => todo.push(&of[1]),
                Declared::Score(what) => {
                    innermost.push(of);
                    todo.push(what);
                }
                Declared::Clip(_) | Declared::Edit(_) => todo.push(of.carried()),
                other => innermost.push(other),
            }
        }
        innermost
    }

    /// Whether a definition stands in it, whose number says nothing without the others.
    pub(crate) fn names_a_definition(&self) -> bool {
        let innermost = self.innermost();
        innermost.iter().any(|of| matches!(of, Declared::Named(_)))
    }

    /// The records and enums of the program that it names.
    pub(crate) fn named(&self) -> Vec<usize> {
        match self {
            Declared::Named(of) => vec![*of],
            _ => self.args().iter().flat_map(Declared::named).collect(),
        }
    }

    /// The type as a GPU body takes it: a value on the GPU counts there as its texel (GPU-79), as a part of another type,
    /// too.
    fn in_a_body(&self) -> Declared {
        match self {
            Declared::Raster(Dimensions::Zero, texel) => texel.in_a_body(),
            Declared::Function(parts) => {
                let params = parts.0.iter().map(Declared::in_a_body);
                Declared::Function(Arc::new((params.collect(), parts.1.in_a_body())))
            }
            other => other.with_args(Declared::in_a_body),
        }
    }

    /// The type with this one for a type variable.
    pub(super) fn with(&self, variable: usize, of: &Declared) -> Declared {
        match self {
            Declared::Variable(v) if *v == variable => of.clone(),
            Declared::Function(parts) => {
                let params = parts.0.iter().map(|part| part.with(variable, of));
                let result = parts.1.with(variable, of);
                Declared::Function(Arc::new((params.collect(), result)))
            }
            other => other.with_args(|part| part.with(variable, of)),
        }
    }
}
