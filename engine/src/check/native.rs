//! What is found at native operators (`89-native`): a raster in the signature of one that computes on the CPU and a number
//! that one gives on the GPU (NATIVE-48, NATIVE-49), and in an island the calls that lead to one that does not say of
//! itself what the island needs (NATIVE-33, NATIVE-34, NATIVE-47, GPU-65).

use std::collections::{HashSet, VecDeque};

use super::Checker;
use super::types::{Name, Type, Types};
use crate::calls::LARGE;
use crate::island::Island;
use crate::native::Native;
use crate::part::FAULT;
use crate::scope::{Role, Scoped};

/// How many operators the engine enters on its way to native code before it stops.
const MOST_ENTERED: usize = 1 << 16;

/// What an island asks of the native operators that it reaches: the code of the finding where one is as `is_wrong` says.
struct Asked {
    code: &'static str,
    is_wrong: fn(Native) -> bool,
}

/// In an exact island each has to be deterministic (NATIVE-33) and its state, if it has one, to be saved (NATIVE-34) and
/// to lie on the CPU (GPU-65).
const EXACT: [Asked; 3] = [
    Asked {
        code: "E-EXAKT-02",
        is_wrong: |of| !of.deterministic,
    },
    Asked {
        code: "E-EXAKT-02",
        is_wrong: |of| of.state && !of.snapshot,
    },
    Asked {
        code: "E-EXAKT-01",
        is_wrong: |of| of.state && of.on_the_gpu,
    },
];

/// In one that takes up its run, a state on the CPU that is not saved begins anew (NATIVE-47).
const RESUMING: [Asked; 1] = [Asked {
    code: "W-NATIV-01",
    is_wrong: |of| of.state && !of.snapshot && !of.on_the_gpu,
}];

impl Checker<'_, '_> {
    /// What is found at the native operators of the program.
    pub(super) fn native_operators(&mut self) {
        let scoped = self.scoped;
        let natives = scoped.roles.iter().enumerate();
        // One that stands in a chain that is written wrong declares nothing (DEFOP-32).
        let natives = natives.filter_map(|(node, role)| match role {
            Role::Native(of) if scoped.defop_around(node).is_some() => Some((node, *of)),
            _ => None,
        });
        let natives: Vec<(usize, Native)> = natives.collect();
        if natives.is_empty() {
            return;
        }
        for &(node, of) in &natives {
            self.signature_of_a_native(node, of);
        }
        for island in &scoped.outside.islands {
            if island.exact {
                self.reached_in(island, &natives, &EXACT);
            }
            if island.resume.and_then(|word| self.tree.leaf(word)) == Some("true") {
                self.reached_in(island, &natives, &RESUMING);
            }
        }
    }

    /// E-NATIV-02 at the definition where the signature names a raster and the code computes on the CPU (NATIVE-48), or
    /// where it computes on the GPU and something that it gives lies on the CPU (NATIVE-49).
    fn signature_of_a_native(&mut self, code: usize, of: Native) {
        let scoped = self.scoped;
        let defop = scoped.defop_around(code).expect("it is the body of one");
        let defop = &scoped.defops[defop];
        let result = self.declared(&defop.result);
        let [by_the_rules, by_the_model] = match of.on_the_gpu {
            true => self.lies_on_the_cpu(result),
            false => {
                let types = defop.types.iter().map(|of| self.declared(of));
                let types: Vec<Type> = types.chain([result]).collect();
                let is_a_raster =
                    |types: &Types, of: Type| matches!(types.name(of), Some(Name::Raster(_)));
                // The model does not see one that a function in it takes or gives (#876).
                let each = types.into_iter();
                let each = each.map(|of| [self.holds_a_raster(of), self.carries(of, is_a_raster)]);
                each.fold([false; 2], |all, of| [all[0] || of[0], all[1] || of[1]])
            }
        };
        if by_the_rules != by_the_model {
            self.unstated.get_or_insert(FAULT);
        } else if by_the_rules {
            self.found_there("E-NATIV-02", self.line(defop.node));
        }
    }

    /// Whether something that a value of this type holds lies on the CPU: the value itself where it has no parts, or one of
    /// them. What nobody knows and what a type variable leaves open does not count. The model does not look into a type
    /// that lies in one of the same name, such as a list of lists (#876); so beside it whether the model sees it, on the
    /// shortest way.
    fn lies_on_the_cpu(&mut self, of: Type) -> [bool; 2] {
        let mut todo = VecDeque::from([(of, Vec::new(), true)]);
        let (mut lies, mut met) = (false, HashSet::new());
        while let Some((of, around, is_seen)) = todo.pop_front() {
            let Some(name) = self.types.name(of) else {
                continue;
            };
            let parts = match name {
                Name::Any | Name::Rigid(_) | Name::Raster(_) | Name::Pool => continue,
                Name::Defined(number) if !met.insert(number) => continue,
                Name::Defined(_) => self.parts_of(of).unwrap_or_default(),
                _ => self.types.args(of).to_vec(),
            };
            let is_seen = is_seen && !around.contains(&name);
            if parts.is_empty() {
                lies = true;
                if is_seen {
                    return [true; 2];
                }
            }
            let around: Vec<Name> = around.into_iter().chain([name]).collect();
            todo.extend(parts.into_iter().map(|of| (of, around.clone(), is_seen)));
        }
        [lies, false]
    }

    /// The findings in an island: one for each call and each bare name in it that leads to a native operator that is as one
    /// of these says it must not be.
    fn reached_in(&mut self, island: &Island, natives: &[(usize, Native)], asked: &[Asked]) {
        let scoped = self.scoped;
        for Asked { code, is_wrong } in asked {
            let wrong = natives.iter().filter(|(_, of)| is_wrong(*of));
            let operators = wrong.filter_map(|&(node, _)| scoped.defop_around(node));
            let wrong: Vec<usize> = operators.map(|of| scoped.defops[of].node).collect();
            if wrong.is_empty() {
                continue;
            }
            for node in island.node..scoped.ends[island.node] {
                match self.leads_to_one(node, &wrong) {
                    Ok(true) => self.found_there(code, self.line(node)),
                    Ok(false) => {}
                    Err(reason) => {
                        self.unstated.get_or_insert(reason);
                        return;
                    }
                }
            }
        }
    }

    /// Whether the call or the bare name here computes the body of one of these operators, itself or through others: of a
    /// method that of the instance which the type takes there (IFACE-11), and where the library mixes those of `Lerp`
    /// (IFACE-28). Or the reason to stop: more ways than the engine follows, or one on which the model takes another
    /// instance too (#784).
    fn leads_to_one(&self, node: usize, wanted: &[usize]) -> Result<bool, &'static str> {
        let scoped = self.scoped;
        // Each operator with those on the way to it and with the calls that give its types, from the inside out.
        let mut todo = VecDeque::from([(node, Vec::new(), Vec::new())]);
        let mut met: HashSet<(usize, Vec<usize>)> = HashSet::new();
        while let Some((node, way, calls)) = todo.pop_front() {
            if self.ways.leads_elsewhere(node) {
                return Err(FAULT);
            }
            for form in self.ways.leads_from(scoped, node, &calls) {
                if wanted.contains(&form) {
                    return Ok(true);
                }
                // Without a type variable nothing comes to it from outside.
                let calls: Vec<usize> = match has_variables(scoped, form) {
                    true => [node].iter().chain(&calls).copied().collect(),
                    false => Vec::new(),
                };
                if way.contains(&form) || !met.insert((form, calls.clone())) {
                    continue;
                }
                if met.len() > MOST_ENTERED {
                    return Err(LARGE);
                }
                let way: Vec<usize> = way.iter().copied().chain([form]).collect();
                let inside = form..scoped.ends[form];
                let names = inside.filter(|&node| {
                    let is_a_name =
                        matches!(scoped.roles[node], Role::Call { .. } | Role::Bare { .. });
                    is_a_name || scoped.mixes(self.tree, node)
                });
                todo.extend(names.map(|node| (node, way.clone(), calls.clone())));
            }
        }
        Ok(false)
    }
}

/// Whether the types of this operator have variables.
fn has_variables(scoped: &Scoped, form: usize) -> bool {
    let mut defops = scoped.defops.iter();
    defops.any(|of| of.node == form && !of.variables.is_empty())
}
