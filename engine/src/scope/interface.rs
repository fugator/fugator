//! Interfaces, their instances and `derive` (`59-interfaces`): the names of the methods, which
//! instance a type has, and what a signature needs of its type variables (IFACE-03 to IFACE-10,
//! IFACE-13, IFACE-14, IFACE-17 to IFACE-19, IFACE-34, TYPE-08).
//!
//! A method stands among the operators twice: as its interface declares it, which is what its name
//! means, and as each instance defines it, which is what a call takes (IFACE-11).

use std::collections::{HashMap, HashSet};
use std::ops::Range;
use std::rc::Rc;

use super::defop::Reading;
use super::record::{Derived, Equality, begins_small};
use super::{Declared, Defop, Dimensions, Parts, Role, Scoped, Walk};
use crate::library::Vector;
use crate::part::{self, LIBRARY};
use crate::read::Tree;

/// The question whether a program may have an instance for a value on the GPU.
const ON_THE_GPU: &str = "NR-153";
/// The interface of `lerp`, `mix` and `xfade` (FADE-19, FADE-20).
const LERP: &str = "Lerp";

/// An interface that the program defines, or [`LERP`].
#[derive(Debug)]
pub(crate) struct Interface {
    pub(crate) name: String,
    definition: usize,
    /// Its methods as it declares them.
    methods: Vec<Method>,
    /// For each type with an instance, the operator that defines each of these methods.
    pub(crate) instances: HashMap<Declared, Vec<Option<usize>>>,
}

impl Interface {
    /// The leaf of the name of a method.
    pub(super) fn name_of(&self, method: usize) -> usize {
        self.methods[method].name
    }
}

/// A method as its interface declares it.
#[derive(Debug)]
struct Method {
    /// Its form, `(name [(p Type) …] -> Type)`.
    node: usize,
    name: usize,
    params: Vec<usize>,
    types: Vec<Declared>,
    result: Declared,
    /// The first of its type variables, which is the type parameter of the interface, and the
    /// place after the last.
    variables: Range<usize>,
}

/// A type variable of a signature (TYPE-08).
#[derive(Debug)]
pub(crate) struct Variable {
    pub(crate) name: String,
    /// The definition whose signature has it.
    pub(crate) definition: usize,
    /// The interfaces that a type it stands for needs (IFACE-03).
    pub(crate) needs: Vec<usize>,
    /// Those that `:where` names beside them and that only the library knows.
    pub(crate) of_the_library: Vec<String>,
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
            of_the_library: Vec::new(),
            bounded,
            of_texels: false,
        }
    }
}

/// An interface as it is written: its name, its type parameter and its methods.
pub(crate) struct WrittenInterface<'a> {
    definition: usize,
    pub(super) name: usize,
    /// None where there is not one, which is a name (IFACE-34).
    pub(super) parameter: Option<&'a str>,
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
    /// The name is like a hole (FIND-12).
    Hole,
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
            let &[method, vector, arrow, result] = self.part_of(form)? else {
                return None;
            };
            self.name(method)?;
            if self.leaf(arrow) != Some("->") {
                return None;
            }
            let mut params = Vec::new();
            for &param in self.square(vector)? {
                let &[param, of] = self.part_of(param)? else {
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
            let &[interface, variable] = self.part_of(entry)? else {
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
    pub(super) fn define(&mut self) {
        let written = self.written_types();
        self.define_types(written);
        self.define_interfaces();
        let tree = self.tree;
        // The operators stand in the order of the text.
        for &top in tree.tops() {
            let children = tree.children(top);
            match tree.head(top) {
                Some("defop") => self.define_defop(top, children),
                Some("definterface") => self.define_methods(top),
                Some("instance") => self.define_instance(top, &children[1..]),
                Some("derive") => self.define_derive(top, &children[1..]),
                _ => {}
            }
        }
        self.derived();
        self.give_meanings();
    }

    /// Reads the interfaces on the top level, and behind them that of the library which `lerp` needs unless
    /// the program has one of its name: a `Float` has it (FADE-19), and a vector of them
    /// (LIB-40).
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
        let own = self.definitions.interfaces.get(LERP).copied();
        self.out.lerp = own.unwrap_or(self.out.interfaces.len());
        if own.is_none() {
            let vectors = ["Vec2", "Vec3"].into_iter().filter_map(Vector::named);
            let of = std::iter::once(Declared::Float).chain(vectors.map(Declared::Vector));
            self.out.interfaces.push(Interface {
                name: LERP.to_string(),
                definition: usize::MAX,
                methods: Vec::new(),
                instances: of.map(|of| (of, Vec::new())).collect(),
            });
        }
    }

    /// Reads the signatures of an interface.
    fn define_interface(&mut self, written: WrittenInterface<'a>, parameter: &'a str) {
        let interface = self.out.interfaces.len();
        let mut methods = Vec::new();
        for WrittenMethod {
            node,
            name,
            params,
            result,
        } in written.methods
        {
            let mut reading = Reading::signature([parameter]);
            let types = params.iter().map(|&(_, of)| of).chain([result]);
            let types: Vec<usize> = types.collect();
            // IFACE-19.
            if !types
                .iter()
                .any(|&of| self.names_within(of).any(|name| name == parameter))
            {
                self.found("E-FORM-03", self.line(node));
            }
            let types = types
                .into_iter()
                .map(|of| self.declared(of, 0, &mut reading));
            let mut types: Vec<Declared> = types.collect();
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
            definition: written.definition,
            methods,
            instances: HashMap::new(),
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
            let [name, vector, body @ ..] = self.part_of(node)? else {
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
        let head = self.part_of(node).and_then(|call| self.name(call[0]));
        head.is_some_and(begins_small)
    }

    /// An instance on the top level: its methods are operators without a name of their own.
    fn define_instance(&mut self, top: usize, items: &[usize]) {
        let line = self.line(top);
        let Some((name, of, written)) = self.instance_parts(items) else {
            self.wrong.insert(top, vec![line]);
            return;
        };
        self.out.roles[top] = Role::Definition;
        let meant = match self.definitions.interfaces.get(name) {
            _ if self.definitions.holes.contains(name) => Meant::Hole,
            Some(&interface) => Meant::Interface(interface),
            None => Meant::Library,
        };
        let of = match meant {
            Meant::Hole => Declared::Untyped,
            _ => self.type_at(of),
        };
        let mut second = false;
        match meant {
            Meant::Hole => {}
            Meant::Interface(interface) => {
                // Which one a GPU body takes, no rule says.
                if let Declared::Raster(Dimensions::Zero, _) = of {
                    self.open(ON_THE_GPU);
                }
                second = self.out.interfaces[interface].instances.contains_key(&of);
                if second {
                    self.of_a_type("E-TYP-14", line);
                    // The model takes all that is no type for one.
                    if of == Declared::Untyped {
                        self.unstated(part::FAULT);
                    }
                }
            }
            // What it says of the types that only the library knows, nobody knows (IFACE-07).
            Meant::Library => {
                self.open(LIBRARY);
                if name == LERP {
                    let lerp = self.out.lerp;
                    let instances = &mut self.out.interfaces[lerp].instances;
                    instances.entry(of.clone()).or_default();
                }
            }
        }
        let interface = match meant {
            Meant::Interface(interface) if !second => Some(interface),
            _ => None,
        };
        let count = interface.map_or(0, |k| self.out.interfaces[k].methods.len());
        let mut defined: Vec<Option<usize>> = vec![None; count];
        // IFACE-09: each method once, and no other.
        let mut is_whole = true;
        for method in &written {
            let number = interface.and_then(|of| self.number_of(of, method.name));
            let defop = self.method(method, interface.zip(number), &of);
            let index = self.out.defops.len();
            if interface.is_some() && !defop.is_typed {
                self.of_a_type("E-TYP-16", self.line(method.node));
            }
            is_whole &= match number {
                Some(number) => defined[number].replace(index).is_none(),
                None => false,
            };
            let is_typed = defop.is_typed || matches!(meant, Meant::Hole);
            self.out.defops.push(Defop {
                body: method.body.to_vec(),
                free: true,
                is_typed,
                fits_anything: matches!(meant, Meant::Hole),
                ..defop
            });
            self.out.roles[method.node] = Role::Defop(index);
        }
        if let Some(interface) = interface {
            if !is_whole || defined.contains(&None) {
                self.of_a_type("E-TYP-16", line);
            }
            let instances = &mut self.out.interfaces[interface].instances;
            instances.insert(of, defined);
        }
        self.methods
            .insert(top, written.iter().map(|m| m.node).collect());
    }

    /// A method as an instance for this type defines it: its parameters are names without types and as many
    /// as those of the method of the interface that it is (IFACE-09). Else no one gives it types.
    fn method(
        &self,
        written: &Written<'_>,
        of: Option<(usize, usize)>,
        instance: &Declared,
    ) -> Defop {
        let params = written.params.iter().copied();
        let params: Vec<usize> = params.filter(|&k| self.name(k).is_some()).collect();
        let wanted = of.map(|(interface, number)| &self.out.interfaces[interface].methods[number]);
        let fitting = wanted.filter(|wanted| {
            params.len() == written.params.len() && wanted.params.len() == params.len()
        });
        let Some(wanted) = fitting else {
            let types = vec![Declared::Untyped; params.len()];
            return Defop {
                is_typed: false,
                ..Defop::new(written.node, params, types, Declared::Untyped)
            };
        };
        let parameter = wanted.variables.start;
        let types = wanted.types.iter().map(|of| of.with(parameter, instance));
        Defop {
            variables: wanted.variables.clone(),
            ..Defop::new(
                written.node,
                params,
                types.collect(),
                wanted.result.with(parameter, instance),
            )
        }
    }

    fn number_of(&self, interface: usize, name: usize) -> Option<usize> {
        let name = self.leaf(name);
        let mut methods = self.out.interfaces[interface].methods.iter();
        methods.position(|method| self.leaf(method.name) == name)
    }

    /// `(derive Interface Type)` on the top level (IFACE-06, IFACE-07): only `Eq` for a record is
    /// what the rules give, all else the library.
    fn define_derive(&mut self, top: usize, items: &[usize]) {
        let names: Option<Vec<&'a str>> = items.iter().map(|&item| self.name(item)).collect();
        let Some(names) = names.filter(|names| names.len() >= 2) else {
            self.wrong.insert(top, vec![self.line(top)]);
            return;
        };
        self.out.roles[top] = Role::Definition;
        let &[interface, _] = &names[..] else {
            self.open(LIBRARY);
            let last = names[names.len() - 1];
            if let Some(record) = self.record_of(last) {
                self.out.types[record].derived = Derived::ByTheLibrary;
            }
            return;
        };
        let of = self.type_at(items[1]);
        if self.definitions.holes.contains(interface) {
            return;
        }
        if interface != "Eq" {
            return self.open(LIBRARY);
        }
        // The model takes one that the program defines for that of the library.
        if self.definitions.interfaces.contains_key(interface) {
            self.unstated(part::FAULT);
        }
        if let Declared::Named(record) = of
            && let Parts::Record(_) = self.out.types[record].parts
            && self.out.types[record].derived == Derived::Not
        {
            self.out.types[record].derived = Derived::At(top);
        } else if of != Declared::Untyped {
            self.derives.push((top, of));
        }
    }

    /// The record of this name.
    fn record_of(&self, name: &str) -> Option<usize> {
        let mut types = self.out.types.iter();
        types.position(|of| !of.is_an_enum() && of.names.name == name)
    }

    /// A form that would be an instance or a `derive`, but is not written as one or does not stand on the
    /// top level: whether a type has an instance that it names is not checked (FIND-15).
    pub(super) fn not_given(&mut self, node: usize) {
        if !matches!(self.tree.head(node), Some("instance" | "derive")) {
            return;
        }
        let items = self.tree.children(node).iter().skip(1).take(2);
        let named = items.filter(|&&item| !self.is_a_method(item));
        let named: Vec<String> = named.map(|&item| self.tree.text(item)).collect();
        if !named.is_empty() {
            self.out.maybe_given.push(named);
        }
    }

    /// The findings on `derive`, once every one is read: a type that has `=` already gets no second
    /// one (IFACE-05), and every field of a record needs `=` (IFACE-14).
    fn derived(&mut self) {
        // An instance or a `derive` below the top level or written wrong counts, too (FIND-15).
        let tops = self.tree.tops();
        for node in 0..self.tree.size() {
            if self.wrong.contains_key(&node) || tops.binary_search(&node).is_err() {
                self.not_given(node);
            }
        }
        for of in 0..self.out.types.len() {
            let is_not = self.out.types[of].derived == Derived::Not;
            let name = &self.out.types[of].names.name;
            if is_not && self.out.is_maybe_given("Eq", name) {
                self.out.types[of].derived = Derived::Maybe;
            }
        }
        self.out.find_equalities();
        for (top, of) in std::mem::take(&mut self.derives) {
            let is_a_record =
                matches!(&of, Declared::Named(of) if !self.out.types[*of].is_an_enum());
            match self.out.has_equality(&of) {
                Equality::Has | Equality::Unknown => self.of_a_type("E-TYP-14", self.line(top)),
                _ if is_a_record => self.of_a_type("E-TYP-14", self.line(top)),
                Equality::Lacks | Equality::OfTheLibrary => self.open(LIBRARY),
            }
        }
        for of in 0..self.out.types.len() {
            let Derived::At(top) = self.out.types[of].derived else {
                continue;
            };
            let held = self.out.types[of].held();
            let held: Vec<Equality> = held.map(|held| self.out.has_equality(held)).collect();
            if held.contains(&Equality::Lacks) {
                self.of_a_type("E-TYP-12", self.line(top));
            }
            if held.contains(&Equality::OfTheLibrary) {
                self.open(LIBRARY);
            }
        }
    }

    /// What `:where` says of a type variable of a signature (IFACE-03): an interface whose name is like a
    /// hole asks for nothing (FIND-12).
    pub(super) fn needs(&mut self, variable: usize, interface: &'a str) {
        if self.definitions.holes.contains(interface) {
            return;
        }
        let known = self.definitions.interfaces.get(interface).copied();
        let of = &mut self.out.variables[variable];
        match known.or((interface == LERP).then_some(self.out.lerp)) {
            Some(interface) => of.needs.push(interface),
            None => {
                of.of_the_library.push(interface.to_string());
                self.open(LIBRARY);
            }
        }
    }
}

impl Scoped {
    /// Whether a form that is no instance and no `derive` names this interface or this type, and no other
    /// (FIND-15).
    pub(crate) fn is_maybe_given(&self, interface: &str, of: &str) -> bool {
        let is_one = |name: &String| name == interface || name == of;
        self.maybe_given
            .iter()
            .any(|named| named.iter().all(is_one))
    }

    /// A type as a program writes it.
    pub(crate) fn written(&self, of: &Declared) -> String {
        match of {
            Declared::List(of) => format!("(List {})", self.written(of)),
            Declared::Option(of) => format!("(Option {})", self.written(of)),
            Declared::Events(of) => format!("(Events {})", self.written(of)),
            Declared::Raster(raster, of) => format!("({} {})", raster.name(), self.written(of)),
            Declared::Vector(of) => of.name().to_string(),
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
    /// Whether the type variable stands in it. A type in a signature is not deep.
    pub(crate) fn holds(&self, variable: usize) -> bool {
        match self {
            Declared::Variable(v) => *v == variable,
            Declared::List(of)
            | Declared::Option(of)
            | Declared::Events(of)
            | Declared::Raster(_, of) => of.holds(variable),
            Declared::Function(parts) => {
                let mut parts = parts.0.iter().chain([&parts.1]);
                parts.any(|part| part.holds(variable))
            }
            _ => false,
        }
    }

    /// What lies in a list or an `Option` of others in the end; of another type, itself.
    pub(crate) fn innermost(&self) -> &Declared {
        let mut at = self;
        while let Declared::List(of) | Declared::Option(of) = at {
            at = of;
        }
        at
    }

    /// The type of a value as a GPU body sees it, which does not tell one of the CPU and one on the GPU apart
    /// (GPU-79).
    pub(crate) fn off_the_gpu(&self) -> &Declared {
        match self {
            Declared::Raster(Dimensions::Zero, of) => of,
            _ => self,
        }
    }

    /// The type with this one for a type variable.
    pub(super) fn with(&self, variable: usize, of: &Declared) -> Declared {
        match self {
            Declared::Variable(v) if *v == variable => of.clone(),
            Declared::List(element) => Declared::List(Rc::new(element.with(variable, of))),
            Declared::Option(value) => Declared::Option(Rc::new(value.with(variable, of))),
            Declared::Events(element) => Declared::Events(Rc::new(element.with(variable, of))),
            Declared::Raster(raster, texel) => {
                Declared::Raster(*raster, Rc::new(texel.with(variable, of)))
            }
            Declared::Function(parts) => {
                let params = parts.0.iter().map(|part| part.with(variable, of));
                let result = parts.1.with(variable, of);
                Declared::Function(Rc::new((params.collect(), result)))
            }
            plain => plain.clone(),
        }
    }
}
