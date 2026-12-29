//! Names, `let` and `do` (`30-names`, `52-defop`): one type for all uses of a name (TYPE-02).

use std::collections::{HashMap, HashSet};

use super::types::{ANY, Left, Name, Shape, Type};
use super::waiting::Later;
use super::{Checker, MISFIT};
use crate::column::FIELDS_OF_A_PAIR;
use crate::leaf;
use crate::library::Vector;
use crate::read::apart;
use crate::scope::Role;

impl<'a> Checker<'_, 'a> {
    /// Gives a binding its type.
    pub(super) fn own(&mut self, binding: usize, of: Type) {
        if self.own[binding].replace(of).is_none() {
            self.names.push(binding);
        }
    }

    /// The binding whose expression, or whose leaf, is at this node.
    pub(super) fn bind(&mut self, expression: usize, of: Type) {
        if let Some(&binding) = self.bound.get(&expression) {
            self.own(binding, of);
        }
    }

    /// The type that a binder begins with, of which its writing says that it is a pair where it takes one apart
    /// (DATA-04); this is said of what is open in it.
    pub(super) fn of_a_binder(&mut self, binder: usize, left: Left) -> Type {
        let line = self.line(binder);
        match self.tree.leaf(binder).is_some_and(apart::is_a_pair) {
            true => {
                let parts = [(); 2].map(|()| self.types.left(line, left));
                self.types.made(Name::Pair, &parts)
            }
            false => self.types.left(line, left),
        }
    }

    /// The name of a `let` has the type of its expression (TYPE-02), which is a pair where it takes one apart.
    pub(super) fn bind_value(&mut self, expression: usize) {
        let mut of = self.typ(expression);
        let binding = self.bound.get(&expression);
        let name = binding.map(|&binding| self.scoped.bindings[binding].name);
        let is_apart = |&name: &usize| self.tree.leaf(name).is_some_and(apart::is_a_pair);
        if let Some(name) = name.filter(is_apart) {
            let pair = self.of_a_binder(name, Left::Waits);
            self.expect(pair, of, expression, MISFIT);
            of = pair;
        }
        self.bind(expression, of);
    }

    /// Whether the type of a use says nothing: its fault is reported elsewhere (TYPE-23, FIND-12).
    pub(super) fn is_like_a_hole(&self, used: usize) -> bool {
        let used = &self.scoped.uses[used];
        used.is_too_early() || self.scoped.on_circle[used.binding] || self.twice[used.binding]
    }

    /// A name, or a field path that begins with one (LET-07): its type, with what is open in it open for
    /// this use until the uses meet.
    pub(super) fn name(&mut self, id: usize, used: usize) -> Type {
        let of = self.used(id, used);
        match self.is_like_a_hole(used) {
            true => of,
            false => self.fields(id, of),
        }
    }

    /// What belongs to a `fn` that nobody uses, or that only such a one uses (FN-08): for each binding whether it is the name
    /// of such a `fn` or stands in one. That `fn` is the value of its name; one elsewhere in the expression of a name, such
    /// as the body of a `generate`, has its caller there.
    pub(super) fn only_unused(&self) -> Vec<bool> {
        let scoped = self.scoped;
        let mut is_a_value = HashSet::new();
        for role in &scoped.roles {
            let Role::Body { bound, .. } = role else {
                continue;
            };
            for &expression in bound {
                let mut value = expression;
                while let Role::Body { body, .. } = &scoped.roles[value] {
                    value = *body.last().expect("it is not empty");
                }
                is_a_value.insert(value);
            }
        }
        let named = scoped
            .functions
            .iter()
            .map(|&(form, owner)| (form, Some(owner)));
        let others = scoped.functions_of_nobody.iter().map(|&form| (form, None));
        let mut fns: Vec<(usize, Option<usize>)> = named.chain(others).collect();
        fns.retain(|(form, _)| is_a_value.contains(form));
        fns.sort_unstable();
        // The innermost of them around each node, by its number.
        let (mut inside, mut open) = (Vec::new(), Vec::new());
        let mut next = 0;
        for node in 0..scoped.ends.len() {
            while open
                .last()
                .is_some_and(|&k: &usize| scoped.ends[fns[k].0] <= node)
            {
                open.pop();
            }
            if fns.get(next).is_some_and(|&(form, _)| form == node) {
                open.push(next);
                next += 1;
            }
            inside.push(open.last().copied());
        }
        let named = fns.iter().enumerate();
        let named = named.filter_map(|(k, &(_, owner))| Some((owner?, k)));
        let named: HashMap<usize, usize> = named.collect();
        let (mut uses, mut todo) = (vec![Vec::new(); fns.len()], Vec::new());
        for used in &scoped.uses {
            match inside[used.node] {
                Some(k) => uses[k].push(used.binding),
                None => todo.push(used.binding),
            }
        }
        // A use that says nothing, such as one before the binding, does not count.
        let mut is_used = vec![false; fns.len()];
        while let Some(binding) = todo.pop() {
            if let Some(&k) = named.get(&binding)
                && !is_used[k]
                && self.wanted[binding].is_some()
            {
                is_used[k] = true;
                todo.append(&mut uses[k]);
            }
        }
        let bindings = scoped.bindings.iter().enumerate();
        let is_unused = bindings.map(|(k, of)| {
            named
                .get(&k)
                .or(inside[of.form()].as_ref())
                .is_some_and(|&k| !is_used[k])
        });
        is_unused.collect()
    }

    /// The type of the name before the fields.
    fn used(&mut self, id: usize, used: usize) -> Type {
        let binding = self.scoped.uses[used].binding;
        if self.is_like_a_hole(used) {
            self.unseen.push(binding);
            return ANY;
        }
        if let Some(own) = self.own[binding]
            && self.types.is_any(own)
        {
            // It depends on a hole (TYPE-07); the name is used all the same.
            self.wanted[binding].get_or_insert_default();
            return self.types.now(own);
        }
        let of = match self.own[binding] {
            Some(own) => self.types.copied(own),
            None => self.types.var(self.line(id)),
        };
        let uses = self.wanted[binding].get_or_insert_default();
        uses.push((of, id));
        of
    }

    /// What has a field that a use of this type names. Where the way to the name is a circle, that is one type: of a hole
    /// where one lies on it.
    fn whose_field(&self, of: Type) -> Type {
        self.types.of_the_name(of).unwrap_or_else(|circle| {
            let mut holes = self.holes.iter().map(|&of| self.types.now(of));
            holes.find(|of| circle.contains(of)).unwrap_or(circle[0])
        })
    }

    /// The type of the field behind the name, one field after the other. A field of a hole has one type, whatever stands
    /// there (TYPE-35).
    pub(super) fn fields(&mut self, id: usize, of: Type) -> Type {
        let text = self.tree.leaf(id).expect("a name is a leaf");
        let mut of = of;
        for field in text.split('.').skip(1) {
            let whose = self.whose_field(of);
            if let Some(&known) = self.fields_of_holes.get(&(whose, field)) {
                of = known;
                continue;
            }
            let out = self.types.left(self.line(id), Left::Waits);
            self.fields.push((of, out));
            if self.is_a_hole(whose) {
                self.fields_of_holes.insert((whose, field), out);
                self.holes.push(out);
            }
            self.soon(Later::Field {
                of,
                field,
                node: id,
                out,
            });
            of = out;
        }
        of
    }

    /// The type of the value of a field path, once that of the value before the point is known; whether
    /// that has such a field (TYPE-15, LIB-30, REC-04, FADE-42). Of a raster it is the raster of that field of
    /// its texels (RASTER-08, RASTER-81).
    pub(super) fn field(&mut self, of: Type, field: &'a str, node: usize, out: Type) {
        let (over, of) = match self.types.shape(of) {
            Shape::Raster(over) => (Some(over), self.types.args(of)[0]),
            _ => (None, of),
        };
        let typ = match self.types.name(of) {
            _ if self.types.is_any(of) => None,
            Some(Name::Vector(Vector { of_int, .. }))
                if self
                    .types
                    .vector(of)
                    .expect("it is one")
                    .fields()
                    .contains(&field) =>
            {
                Some(if of_int { super::INT } else { super::FLOAT })
            }
            Some(Name::Retained) => match field {
                "value" => Some(self.types.args(of)[0]),
                "alive" => Some(super::BOOL),
                "weight" => Some(super::FLOAT),
                _ => None,
            },
            Some(Name::Defined(of)) => self.field_of_a_record(of, field),
            // DATA-03.
            Some(Name::Pair) => {
                let mut parts = FIELDS_OF_A_PAIR.iter().zip(self.types.args(of));
                parts.find(|&(name, _)| *name == field).map(|(_, &of)| of)
            }
            Some(Name::Place(over)) => self.field_of_a_place(over, field),
            Some(Name::Civil(of)) => self.field_of_a_civil(of, field, node),
            Some(Name::Camera) => self.field_of_a_camera(field),
            Some(Name::New) => Some(self.types.left(self.line(node), Left::Waits)),
            Some(Name::StrokePoint) => self.field_of_a_stroke_point(field),
            Some(Name::Layers(_)) => {
                let mut layers = self.types.layers(of).expect("they are some");
                layers.find(|&(name, _)| name == field).map(|(_, of)| of)
            }
            _ => None,
        };
        if let Some(typ) = typ {
            let typ = match over {
                Some(over) => self.types.raster(over, typ),
                None => typ,
            };
            self.becomes(typ, out, node);
            return;
        }
        if !self.types.is_any(of) {
            self.report("E-TYP-11", self.line(node));
        }
        self.give_up(&[out]);
    }

    pub(super) fn let_or_do(&mut self, id: usize, body: &[usize]) -> Type {
        let of = self.body(body);
        let head = self
            .children(id)
            .first()
            .and_then(|&head| self.tree.leaf(head));
        match head {
            Some("do") => self.no_function(of, id),
            _ => of,
        }
    }

    /// The call of a name bound to a function: each argument has the type of its parameter; another
    /// number is `E-AUFRUF-01` (DEFOP-34), and what is no function `E-TYP-09` at the name.
    pub(super) fn apply(&mut self, id: usize, used: usize) -> Type {
        let children = self.children(id);
        let (head, args) = (children[0], &children[1..]);
        let given: Vec<Type> = args.iter().map(|&arg| self.typ(arg)).collect();
        let of = self.used(head, used);
        if !self.types.is_function(of) {
            return self.called(id, of, &given);
        }
        let parts = self.types.args(of).to_vec();
        let (&result, params) = parts.split_last().expect("a function has a result");
        if params.len() != args.len() {
            self.miscalled(id, args);
            self.give_up(&[of]);
            return result;
        }
        for ((&want, got), &arg) in params.iter().zip(given).zip(args) {
            self.expect(want, got, arg, MISFIT);
        }
        result
    }

    /// What the call gives of something that is not known to be a function: it must be one of these
    /// arguments.
    pub(super) fn called(&mut self, id: usize, of: Type, given: &[Type]) -> Type {
        let result = self.types.left(self.line(id), Left::Call);
        let wanted = self.types.function(given, result);
        match self.expect(wanted, of, self.children(id)[0], MISFIT) {
            true => result,
            false => ANY,
        }
    }

    /// The name of a `defop` that is not written as it must be, or a call of it: the use has some type, and
    /// that nothing says which one shows only once the uses of all names meet.
    pub(super) fn unread(&mut self, id: usize) -> Type {
        let Some((&head, args)) = self.children(id).split_first() else {
            let of = self.unread_name(id);
            return self.fields(id, of);
        };
        let given: Vec<Type> = args.iter().map(|&arg| self.typ(arg)).collect();
        let of = self.unread_name(head);
        self.called(id, of, &given)
    }

    fn unread_name(&mut self, leaf: usize) -> Type {
        let of = self.types.var(self.line(leaf));
        let text = self.tree.leaf(leaf).expect("a name");
        let name = text.split('.').next().expect("a part of it");
        match self.unread.iter_mut().find(|uses| uses.0 == name) {
            Some((_, uses)) => uses.push(of),
            None => self.unread.push_back((name, vec![of])),
        }
        of
    }

    /// Whether the text begins like the name of a field path.
    pub(super) fn is_a_path(&self, id: usize) -> bool {
        let text = self.tree.leaf(id);
        text.is_some_and(|text| leaf::kind(text) == leaf::Kind::FieldPath)
    }
}
