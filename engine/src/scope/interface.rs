//! Interfaces, their instances and `derive` (`59-interfaces`): the names of the methods, which
//! instance a type has, and what a signature needs of its type variables (IFACE-03 to IFACE-07,
//! IFACE-09, IFACE-10, IFACE-13, IFACE-14, TYPE-08).
//!
//! A method stands among the operators twice: as its interface declares it, which is what its name
//! means, and as each instance defines it, which is what a call takes (IFACE-11).
//!
//! The reasons to stop here:
//!
//! - [`RECORD_FINDINGS`]: what the checker reports on an instance that is wrong in two lines, or
//!   whose methods have other parameters than names and `(name Type)`; what else it reports on the
//!   methods of a wrong instance; what an instance of an interface that is written wrong is
//!   (#456).
//! - [`LIBRARY`]: interfaces of the library (IFACE-07).

use std::collections::HashMap;
use std::ops::Range;
use std::rc::Rc;

use super::defop::{Header, Reading};
use super::record::Equality;
use super::{Declared, Defop, NAMES, Parts, RECORD_FINDINGS, Role, Step, Walk, finding};
use crate::part::LIBRARY;
use crate::read::Tree;

/// The reason to stop at an interface with more than one type parameter: the question NR-41 asks
/// it.
const MANY_PARAMETERS: &str = "NR-41";

/// The reason to stop at a type variable in `:where` that the signature does not have: the question
/// NR-96 asks what it means.
const UNKNOWN_VARIABLE: &str = "NR-96";

/// The interface of `lerp`, `mix` and `xfade` (FADE-19, FADE-20).
const LERP: &str = "Lerp";

/// An interface that the program defines, or [`LERP`].
#[derive(Debug)]
pub(crate) struct Interface {
    definition: usize,
    /// Its name is one of the library, too: whose instances count, no rule says.
    pub(crate) hides: bool,
    /// Its methods as it declares them.
    methods: Vec<Method>,
    /// For each type with an instance, the operator that defines each of these methods.
    pub(crate) instances: HashMap<Declared, Vec<Option<usize>>>,
}

impl Interface {
    pub(crate) fn has_methods(&self) -> bool {
        !self.methods.is_empty()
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
    /// The signature can say what it needs, and is written so. A `:where` that is not has its
    /// finding, and a method has none.
    pub(crate) bounded: bool,
}

/// What a `:where` says that the type variables need (IFACE-03).
pub(super) struct Bounds {
    /// Each interface of the program with the variable, by its number in the signature.
    pub(super) needs: Vec<(usize, usize)>,
    /// The part that an interface brings which is none of the program, or the question that a
    /// variable asks which the signature does not have: such a program has no value, and its
    /// findings are those it has anyway.
    pub(super) lacks: Option<&'static str>,
    /// Why the engine does not know which interface a name means.
    pub(super) unsure: Option<&'static str>,
}

/// An interface as it is written: its name, its type parameter and its methods.
pub(crate) struct WrittenInterface<'a> {
    pub(super) definition: usize,
    pub(super) name: usize,
    /// None where there is not one, which is a name (IFACE-04).
    parameter: Option<&'a str>,
    pub(crate) methods: Vec<WrittenMethod>,
}

/// A method in an interface: its form, its name, its parameters with their types, and the type of
/// its result.
pub(crate) struct WrittenMethod {
    node: usize,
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
}

impl<'t, 'a> Walk<'t, 'a> {
    fn square(&self, node: usize) -> Option<&'t [usize]> {
        self.tree.square(node)
    }

    /// The interfaces on the top level that are written as such.
    pub(super) fn written_interfaces(&mut self) -> Vec<WrittenInterface<'a>> {
        let mut written = Vec::new();
        for &top in self.tree.tops() {
            let Some(children @ [head, items @ ..]) = self.call_of(top) else {
                continue;
            };
            if self.leaf(*head) != Some("definterface") {
                continue;
            }
            let reason = match self.tree.interface_parts(top, items) {
                Some(parts) if parts.parameter.is_some() => {
                    written.push(parts);
                    continue;
                }
                Some(_) => Some(MANY_PARAMETERS),
                None => None,
            };
            self.out.unread.insert(top);
            self.unread.insert(
                top,
                match reason {
                    Some(part) => Header::Lacks(part),
                    None => Header::Wrong(self.line(top)),
                },
            );
            if reason.is_none() {
                self.names_in_a_wrong_form(children);
            }
            // What an instance of it is, no rule says.
            if let Some(name) = items.first().and_then(|&name| self.leaf(name)) {
                let reason = reason.unwrap_or(RECORD_FINDINGS);
                self.interfaces.insert(name, Err(reason));
            }
        }
        written
    }

    /// Reads the signatures of an interface: its name holds everywhere, before the walk begins.
    pub(super) fn define_interface(&mut self, written: WrittenInterface<'a>) {
        let top = written.definition;
        self.out.roles[top] = Role::Definition;
        let interface = self.out.interfaces.len();
        let mut methods = Vec::new();
        for method in written.methods {
            let WrittenMethod {
                node,
                name,
                params,
                result,
            } = method;
            let mut reading = Reading::signature(written.parameter);
            let types = params.iter().map(|&(_, of)| of).chain([result]);
            let types: Result<Vec<Declared>, _> =
                types.map(|of| self.declared(of, 0, &mut reading)).collect();
            for &node in &reading.wrong {
                self.at_the_definition("E-TYP-03", node, top);
            }
            let mut types = match types {
                Ok(types) => types,
                Err(part) => {
                    self.unread.insert(top, Header::Lacks(part));
                    vec![Declared::Untyped; params.len() + 1]
                }
            };
            let first = self.out.variables.len();
            for (number, &name) in reading.variables().iter().enumerate() {
                self.out.variables.push(Variable {
                    name: name.to_string(),
                    definition: top,
                    needs: match number {
                        0 => vec![interface],
                        _ => Vec::new(),
                    },
                    bounded: false,
                });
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
            definition: top,
            hides: [LERP, "Eq", "Hash", "Ord"].contains(&name),
            methods,
            instances: HashMap::new(),
        });
        // Which of two interfaces of one name is meant, no rule says (REC-14).
        let first = self.interfaces.insert(name, Ok(interface));
        if first.is_some() {
            self.interfaces.insert(name, Err(NAMES));
        }
    }

    /// Behind the interfaces of the program that of the library which `lerp` needs, if anything has
    /// its name: a `Float` has it (FADE-19).
    pub(super) fn define_lerp(&mut self) {
        if !(0..self.tree.size()).any(|node| self.leaf(node) == Some(LERP)) {
            return;
        }
        self.out.lerp = Some(self.out.interfaces.len());
        self.out.interfaces.push(Interface {
            definition: usize::MAX,
            hides: false,
            methods: Vec::new(),
            instances: HashMap::from([(Declared::Float, Vec::new())]),
        });
    }

    /// The methods of an interface, by their names, which hold like that of a `defop` (IFACE-10).
    pub(super) fn define_methods(&mut self, top: usize) {
        // They stand in the order of the text.
        let interfaces = &self.out.interfaces;
        let Ok(interface) = interfaces.binary_search_by_key(&top, |of| of.definition) else {
            return;
        };
        for number in 0..self.out.interfaces[interface].methods.len() {
            let of = &self.out.interfaces[interface].methods[number];
            let (node, name) = (of.node, of.name);
            let defop = Defop {
                method: Some((interface, number)),
                variables: of.variables.clone(),
                ..Defop::new(node, of.params.clone(), of.types.clone(), of.result.clone())
            };
            self.out.defops.push(defop);
            let meaning = Ok(self.out.defops.len() - 1);
            self.name_operator(name, node, meaning, true);
        }
    }

    /// `(instance Interface Type (method [p …] body…) …)` (IFACE-06): its interface, its type and
    /// its methods.
    fn instance_parts(&self, items: &[usize]) -> Option<(&'a str, usize, Vec<Written<'t>>)> {
        let [interface, of, forms @ ..] = items else {
            return None;
        };
        let interface = self.name(*interface)?;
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

    /// An instance on the top level: its methods are operators without a name of their own.
    pub(super) fn define_instance(&mut self, top: usize, items: &[usize]) {
        self.out.roles[top] = Role::Definition;
        let line = self.line(top);
        let Some((name, of, written)) = self.instance_parts(items) else {
            self.out.unread.insert(top);
            self.unread.insert(top, Header::Wrong(line));
            return;
        };
        let interface = match self.interfaces.get(name) {
            Some(&Ok(interface)) => interface,
            other => {
                let part = other.map_or(LIBRARY, |of| of.unwrap_err());
                self.out.unread.insert(top);
                self.unread.insert(top, Header::Lacks(part));
                return;
            }
        };
        let of = self.type_at(of, top);
        let second = self.out.interfaces[interface].instances.contains_key(&of);
        if second {
            // Whether two instances for what is no type are two for one, no rule says.
            if of == Declared::Untyped {
                self.unstated(RECORD_FINDINGS);
            }
            self.out.wrong_instances = true;
            self.out.findings.push(finding("E-TYP-14", line));
        }
        let count = self.out.interfaces[interface].methods.len();
        let mut defined: Vec<Option<usize>> = vec![None; count];
        let mut twice = false;
        // The methods that do not fit the interface (IFACE-09).
        let mut unfitting = Vec::new();
        for method in &written {
            let number = self.number_of(interface, method.name);
            let params = self.untyped(method.params);
            let fits = number.filter(|&number| {
                let wanted = &self.out.interfaces[interface].methods[number];
                params.is_some() && wanted.params.len() == method.params.len()
            });
            let defop = match fits {
                Some(number) => {
                    let wanted = &self.out.interfaces[interface].methods[number];
                    let parameter = wanted.variables.start;
                    let types = wanted.types.iter();
                    Defop {
                        variables: wanted.variables.clone(),
                        ..Defop::new(
                            method.node,
                            method.params.to_vec(),
                            types.map(|t| t.with(parameter, &of)).collect(),
                            wanted.result.with(parameter, &of),
                        )
                    }
                }
                None => {
                    unfitting.push(method.node);
                    let params = params.unwrap_or_else(|| self.names_with_types(method.params));
                    let types = vec![Declared::Untyped; params.len()];
                    Defop::new(method.node, params, types, Declared::Untyped)
                }
            };
            self.out.defops.push(Defop {
                body: method.body.to_vec(),
                free: true,
                ..defop
            });
            let index = self.out.defops.len() - 1;
            self.out.roles[method.node] = Role::Defop(index);
            if let Some(number) = number {
                twice |= defined[number].replace(index).is_some();
            }
        }
        // IFACE-09: a method that is missing or stands there twice is one of the instance.
        let whole = !twice && defined.iter().all(Option::is_some);
        if !whole || !unfitting.is_empty() {
            self.out.wrong_instances = true;
            // Whether a second instance has this finding too, no rule says.
            if second || !self.all_in_line(top, &unfitting) {
                self.unstated(RECORD_FINDINGS);
            }
            self.out.findings.push(finding("E-TYP-16", line));
        }
        if !second {
            let instances = &mut self.out.interfaces[interface].instances;
            instances.insert(of, defined);
        }
        self.methods
            .insert(top, written.iter().map(|m| m.node).collect());
    }

    fn number_of(&self, interface: usize, name: usize) -> Option<usize> {
        let name = self.leaf(name);
        let mut methods = self.out.interfaces[interface].methods.iter();
        methods.position(|method| self.leaf(method.name) == name)
    }

    /// The parameters of a method in an instance, which are names without types (IFACE-09).
    fn untyped(&self, params: &[usize]) -> Option<Vec<usize>> {
        let names = params.iter().all(|&param| self.name(param).is_some());
        names.then(|| params.to_vec())
    }

    /// The names among parameters some of which are written with their types. What anything else is
    /// there, no rule says.
    fn names_with_types(&mut self, params: &[usize]) -> Vec<usize> {
        let mut names = Vec::new();
        for &param in params {
            let name = match self.call_of(param) {
                Some(&[name, _]) => name,
                _ => param,
            };
            match self.name(name) {
                Some(_) => names.push(name),
                None => self.unstated(RECORD_FINDINGS),
            }
        }
        names
    }

    /// `(derive Interface Type)` on the top level (IFACE-06, IFACE-07): only `Eq` for a record is
    /// what the rules give, all else the library.
    pub(super) fn define_derive(&mut self, top: usize, items: &[usize]) {
        self.out.roles[top] = Role::Definition;
        let names = items.iter().all(|&item| self.name(item).is_some());
        let header = match *items {
            _ if !names || items.len() < 2 => Header::Wrong(self.line(top)),
            [interface, of]
                if self.leaf(interface) == Some("Eq") && !self.interfaces.contains_key("Eq") =>
            {
                let of = self.type_at(of, top);
                if let Declared::Named(of) = of
                    && let Parts::Record(_) = self.out.types[of].parts
                    && self.out.types[of].derived.is_none()
                {
                    self.out.types[of].derived = Some(top);
                } else {
                    self.derives.push((top, of));
                }
                return;
            }
            _ => Header::Lacks(LIBRARY),
        };
        self.out.unread.insert(top);
        self.unread.insert(top, header);
    }

    /// The findings on `derive`, once every one is read: a type that has `=` already gets no second
    /// one (IFACE-05), and every field of a record needs `=` (IFACE-14).
    pub(super) fn derived(&mut self) {
        self.out.find_equalities();
        for (top, of) in std::mem::take(&mut self.derives) {
            match self.out.has_equality(&of) {
                // Whether an enum has `=` where a payload of it is no type, no rule says.
                Equality::Unknown if matches!(of, Declared::Named(_)) => {
                    self.unstated(RECORD_FINDINGS);
                }
                // The type has its finding (TYPE-09).
                Equality::Unknown => {}
                Equality::Has => {
                    let line = self.line(top);
                    self.out.findings.push(finding("E-TYP-14", line));
                }
                // An enum one of whose payloads has no `=`, or a function.
                Equality::Lacks | Equality::OfTheLibrary => {
                    self.out.unread.insert(top);
                    self.unread.insert(top, Header::Lacks(LIBRARY));
                }
            }
        }
        for of in 0..self.out.types.len() {
            let Some(top) = self.out.types[of].derived else {
                continue;
            };
            let is = |equality| {
                let mut held = self.out.types[of].held();
                held.any(|held| self.out.has_equality(held) == equality)
            };
            let (lacks, library) = (is(Equality::Lacks), is(Equality::OfTheLibrary));
            if lacks {
                let line = self.line(top);
                self.out.findings.push(finding("E-TYP-12", line));
            } else if library {
                self.open(LIBRARY);
            }
        }
    }

    /// The needs that `:where` names, each an interface and a type variable among these (IFACE-03,
    /// IFACE-06); none where it is not written as `[(Interface t) …]`.
    pub(super) fn needs(&self, node: usize, variables: &[&str]) -> Option<Bounds> {
        let entries = self.square(node)?;
        let mut written = Vec::new();
        for &entry in entries {
            let &[interface, variable] = self.call_of(entry)? else {
                return None;
            };
            match (self.name(interface), self.name(variable)) {
                (Some(interface), Some(variable)) if variable.starts_with(char::is_lowercase) => {
                    written.push((interface, variable));
                }
                _ => return None,
            }
        }
        let mut bounds = Bounds {
            needs: Vec::new(),
            lacks: None,
            unsure: None,
        };
        for (name, variable) in written {
            let variable = variables.iter().position(|&of| of == variable);
            if variable.is_none() {
                bounds.lacks.get_or_insert(UNKNOWN_VARIABLE);
            }
            match (self.interfaces.get(name), variable) {
                (Some(&Ok(interface)), Some(variable)) => bounds.needs.push((interface, variable)),
                (Some(&Ok(_)), None) => {}
                (Some(&Err(why)), _) => _ = bounds.unsure.get_or_insert(why),
                (None, variable) if name == LERP => {
                    let lerp = self.out.lerp.expect("the program names it");
                    bounds
                        .needs
                        .extend(variable.map(|variable| (lerp, variable)));
                }
                (None, _) => _ = bounds.lacks.get_or_insert(LIBRARY),
            }
        }
        Some(bounds)
    }

    /// An instance the walk meets: its methods, each like a `defop`.
    pub(super) fn instance_form(&mut self, node: usize) -> Result<(), &'static str> {
        self.type_definition(node)?;
        let methods = self.methods.remove(&node).unwrap_or_default();
        self.steps
            .extend(methods.into_iter().rev().map(Step::Method));
        Ok(())
    }
}

impl Declared {
    /// Whether the type variable stands in it. A type in a signature is not deep.
    pub(crate) fn holds(&self, variable: usize) -> bool {
        match self {
            Declared::Variable(v) => *v == variable,
            Declared::List(of) => of.holds(variable),
            Declared::Function(parts) => {
                let mut parts = parts.0.iter().chain([&parts.1]);
                parts.any(|part| part.holds(variable))
            }
            _ => false,
        }
    }

    /// What lies in a list of lists in the end; of another type, itself.
    pub(crate) fn innermost(&self) -> &Declared {
        let mut at = self;
        while let Declared::List(of) = at {
            at = of;
        }
        at
    }

    /// The type with this one for a type variable.
    fn with(&self, variable: usize, of: &Declared) -> Declared {
        match self {
            Declared::Variable(v) if *v == variable => of.clone(),
            Declared::List(element) => Declared::List(Rc::new(element.with(variable, of))),
            Declared::Function(parts) => {
                let params = parts.0.iter().map(|part| part.with(variable, of));
                let result = parts.1.with(variable, of);
                Declared::Function(Rc::new((params.collect(), result)))
            }
            plain => plain.clone(),
        }
    }
}
