//! Names, `let` and `do` (`30-names`, `52-defop`): one type for all uses of a name (TYPE-02).

use std::collections::{HashMap, HashSet};

use super::types::{ANY, Left, Name, Shape, Type};
use super::waiting::Later;
use super::{Checker, FieldRead, MISFIT, OwnField};
use crate::column::FIELDS_OF_A_PAIR;
use crate::leaf;
use crate::library::Vector;
use crate::module;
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

    /// Whether a name stands here whose type says nothing.
    pub(super) fn is_a_name_like_a_hole(&self, node: usize) -> bool {
        match (self.tree.leaf(node), &self.scoped.roles[node]) {
            (None, _) => false,
            (_, &Role::Name(used)) => self.is_like_a_hole(used),
            // Also a word with a prefix that means nothing (MOD-23).
            (Some(name), Role::Hole { .. } | Role::Apart(_)) => {
                let holes = &self.scoped.like_holes;
                holes.contains_key(module::without_fields(name))
            }
            _ => self.scoped.is_of_a_definition(node),
        }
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

    /// The type of the field behind the name, one field after the other.
    pub(super) fn fields(&mut self, id: usize, of: Type) -> Type {
        let text = self.tree.leaf(id).expect("a name is a leaf");
        let mut of = of;
        for field in text.split('.').skip(1) {
            let out = self.types.left(self.line(id), Left::Waits);
            self.fields.push(FieldRead {
                of,
                field,
                node: id,
                out,
            });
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

    /// The same field of one value has one type at each use, also where nothing says which value it is (TYPE-35): it is
    /// like a name of its own, whose uses meet once those of the names have.
    pub(super) fn fields_meet(&mut self) {
        let binding = |of: &FieldRead| match self.scoped.roles[of.node] {
            Role::Name(used) => Some(self.scoped.uses[used].binding),
            _ => None,
        };
        let reads = self.fields.iter();
        let reads = reads.filter_map(|of| Some((*of, binding(of)?)));
        let all: Vec<(FieldRead<'a>, usize)> = reads.collect();
        if all.iter().all(|(read, _)| !self.types.is_open(read.of)) {
            return;
        }
        let of_fields: HashSet<Type> = all.iter().map(|(read, _)| read.out).collect();
        // For what a use of a value was the type of all its uses: of a field too, of which there may be a field again.
        let mut own = HashMap::new();
        for (read, binding) in &all {
            if let (Some(of), false) = (self.own[*binding], of_fields.contains(&read.of)) {
                own.insert(read.of, of);
            }
        }
        // Of each field the reads that none has met yet, in their order: a large program has many of them.
        let mut left: HashMap<&str, Vec<usize>> = HashMap::new();
        for (k, (read, _)) in all.iter().enumerate() {
            left.entry(read.field).or_default().push(k);
        }
        let mut has_met = vec![false; all.len()];
        for (k, &(read, binding)) in all.iter().enumerate() {
            if has_met[k] {
                continue;
            }
            let ways = self.known_as(read.of, &own);
            let first = ways[0];
            if !self.types.is_open(first) {
                continue;
            }
            let one = self.types.open_texel(first).unwrap_or(first);
            if self.types.is_open(one) && !self.may_have_a_field(one, read) {
                let form = self.tree.parent(read.node);
                self.find_in((self.line(read.node), "E-TYP-11"), form);
                continue;
            }
            // What comes of another type says more once that one is known.
            if !self.types.is_open(one) || self.says_more_later(first) {
                continue;
            }
            // Also of another name for it, which a GPU body leaves for itself.
            let of_this_field = left.get_mut(read.field).expect("it is one of them");
            let rest = of_this_field.split_off(of_this_field.partition_point(|&of| of < k));
            let (same, others): (Vec<_>, Vec<_>) = rest.into_iter().partition(|&other| {
                self.types.visited += 1;
                (self.known_as(all[other].0.of, &own).iter()).any(|of| ways.contains(of))
            });
            *of_this_field = others;
            let same: Vec<FieldRead<'a>> = same
                .into_iter()
                .map(|k| {
                    has_met[k] = true;
                    all[k].0
                })
                .collect();
            let whole = self.types.left(self.line(read.node), Left::Waits);
            self.of_any_type.push(whole);
            self.own_of_fields.push(OwnField {
                binding,
                own: whole,
                node: read.node,
            });
            own.extend(same.iter().map(|read| (read.out, whole)));
            let uses = same.iter().map(|read| (read.out, read.node)).collect();
            self.uses_meet(whole, uses, self.value_of(binding), true);
            self.run_waiting();
        }
    }

    /// What a use of a value is: the type of all uses of its name, and that of the name from which that one comes.
    fn known_as(&self, of: Type, own: &HashMap<Type, Type>) -> Vec<Type> {
        let names = self.types.names_behind(of).into_iter();
        let known = names.map(|of| self.types.now(own.get(&of).copied().unwrap_or(of)));
        known.collect()
    }

    /// Whether this open type is only what comes of another one that is not known yet, and no hole.
    fn says_more_later(&mut self, of: Type) -> bool {
        let Some(v) = self.types.root(of) else {
            return false;
        };
        self.types.visited += self.holes.len() + self.of_any_type.len();
        let mut of_any_type = self.holes.iter().chain(&self.of_any_type);
        matches!(self.types.left_at(v), Some((Left::Waits, _)))
            && !of_any_type.any(|&of| self.types.root(of) == Some(v))
    }

    /// Whether a type that fits here has such a field: a new one has any.
    fn may_have_a_field(&mut self, of: Type, read: FieldRead<'a>) -> bool {
        let new = self.types.atom(Name::New);
        if self.types.fits(of, new) {
            return true;
        }
        let Some(v) = self.types.root(of) else {
            return false;
        };
        let shapes = self.shapes(v, read.node, &[]);
        shapes.into_iter().any(|(shape, _)| {
            self.type_of_a_field(shape, read.field, read.node).is_some()
                && self.types.fits(of, shape)
        })
    }

    /// The type of the value of a field path, once that of the value before the point is known; whether
    /// that has such a field (TYPE-15, LIB-30, REC-04, FADE-42). Of a raster it is the raster of that field of
    /// its texels (RASTER-08, RASTER-81).
    pub(super) fn field(&mut self, of: Type, field: &'a str, node: usize, out: Type) {
        let (over, of) = match self.types.shape(of) {
            Shape::Raster(over) => (Some(over), self.types.args(of)[0]),
            _ => (None, of),
        };
        if let Some(typ) = self.type_of_a_field(of, field, node) {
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

    /// The type of this field of a value of this type; none where it has no such field.
    fn type_of_a_field(&mut self, of: Type, field: &'a str, node: usize) -> Option<Type> {
        match self.types.name(of) {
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
            // SCORE-03.
            Some(Name::Clip) => self.named_field_of_a_clip(self.types.args(of)[0], field),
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
        }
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
