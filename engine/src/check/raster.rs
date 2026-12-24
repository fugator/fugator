//! The forms of rasters (`67-rasters`) and `readback` (`66-gpu`): a raster has its dimensions and the type of
//! its texels, not its size (RASTER-82, RASTER-92), a size and the place of a texel the dimensions of the
//! raster (RASTER-86).

use super::types::{ANY, FLOAT, INT, Left, Name, Shape, Type, UNIT};
use super::waiting::Later;
use super::{BOOL, Checker, MISFIT, Step};
use crate::library::Vector;
use crate::part::{FAULT, LIBRARY};
use crate::reading::Filter;
use crate::scope::{Dimensions, Given, Role, Scoped, Target};

/// Whether the program computes with rasters, or on the GPU, or names the type of one.
pub(super) fn computes_on_the_gpu(scoped: &Scoped) -> bool {
    let is_there = |role: &Role| match role {
        Role::Pool { kind, .. } => kind.on_the_gpu,
        Role::Miscalled {
            gives: Given::Pool { on_the_gpu, .. },
            ..
        } => *on_the_gpu,
        Role::Vector { .. } => false,
        _ => role.is_of_rasters(),
    };
    !scoped.texels.is_empty() || scoped.roles.iter().any(is_there)
}

/// What the type of a raster, or that of a size, says of another one.
#[derive(Clone, Copy)]
pub(super) enum ByRaster {
    /// Of a size the place of a texel in a raster of it.
    Place,
    /// Of a size a new raster with such texels.
    New(Type),
    /// Of a size nothing more than that it is one.
    IsASize,
    /// Of a raster its size.
    Size,
    /// Of a raster where a `texel` or a `sample` reads it.
    ReadAt { of_int: bool },
}

impl Checker<'_, '_> {
    /// `(rel k)` takes a `Float` (RASTER-86). That it lies on the CPU, RASTER-28 says.
    pub(super) fn rel(&mut self, k: usize) -> Type {
        let of = self.types.texel_view(self.typ(k));
        self.expect(FLOAT, of, k, MISFIT);
        self.types.atom(Name::Size(Dimensions::Two))
    }

    /// `(vox x y z)` and `(pixels x y)` take an `Int` for each side.
    pub(super) fn size_of_sides(&mut self, sides: &[usize]) -> Type {
        for &side in sides {
            let of = self.types.texel_view(self.typ(side));
            self.expect(INT, of, side, MISFIT);
        }
        self.types.atom(Name::Size(match sides.len() {
            3 => Dimensions::Three,
            _ => Dimensions::Two,
        }))
    }

    pub(super) fn size_of(&mut self, id: usize, raster: usize) -> Type {
        self.by_raster(ByRaster::Size, raster, id)
    }

    /// What this says for the type of the item, once that is known.
    pub(super) fn by_raster(&mut self, what: ByRaster, item: usize, node: usize) -> Type {
        let out = self.types.left(self.line(node), Left::Waits);
        self.soon(Later::ByRaster {
            what,
            got: self.typ(item),
            item,
            node,
            out,
        });
        out
    }

    /// The type of the item is known: any other than that of a texture, a volume or the size of one, whichever
    /// the form takes, is wrong.
    pub(super) fn is_by_raster(
        &mut self,
        what: ByRaster,
        got: Type,
        item: usize,
        node: usize,
        out: Type,
    ) {
        let is_a_size = matches!(what, ByRaster::Place | ByRaster::New(_) | ByRaster::IsASize);
        let over = match self.types.name(got) {
            Some(Name::Size(over)) if is_a_size => over,
            Some(Name::Raster(over)) if !is_a_size && over.has_sides() => over,
            _ => {
                if !self.types.is_any(got) {
                    let code = self.mismatch(out, got, MISFIT);
                    let (line, _) = self.blamed(item, MISFIT);
                    self.unfit(got, code, line);
                }
                return self.give_up(&[out]);
            }
        };
        let of = match what {
            ByRaster::Place => self.types.atom(Name::Place(over)),
            ByRaster::New(texel) => self.types.raster(over, texel),
            ByRaster::IsASize => UNIT,
            ByRaster::Size => self.types.atom(Name::Size(over)),
            ByRaster::ReadAt { of_int } => self.types.atom(vector_in(over, of_int)),
        };
        self.becomes(of, out, node);
    }

    /// A new raster of this size: once the type of its texels is known, it is a texel type (GPU-84).
    fn new_raster(&mut self, size: usize, texel: Type, node: usize) -> Type {
        self.soon(Later::Texel { of: texel, node });
        self.by_raster(ByRaster::New(texel), size, node)
    }

    /// `paper-grain`: a picture in colour, how strong the grain is, and how fine (MATH-49).
    pub(super) fn grain(&mut self, picture: usize, strength: usize, scale: Option<usize>) -> Type {
        let of = self.type_of_a_picture();
        self.expect(of, self.typ(picture), picture, MISFIT);
        for number in [strength].into_iter().chain(scale) {
            self.expect(FLOAT, self.typ(number), number, MISFIT);
        }
        of
    }

    pub(super) fn type_of_a_picture(&mut self) -> Type {
        let colour = self.types.atom(Name::Vector(Vector::COLOR));
        self.types.raster(Dimensions::Two, colour)
    }

    /// The size of a `generate` says which place its delegate gets (RASTER-82).
    pub(super) fn sized(&mut self, id: usize, size: usize) {
        let place = self.by_raster(ByRaster::Place, size, id);
        self.begun.insert(id, place);
    }

    /// With the type that the delegate gives, the size says which raster comes out (RASTER-82). A value on the
    /// GPU counts there as its texel.
    pub(super) fn generate(&mut self, id: usize, size: usize, delegate: usize) -> Type {
        let texel = self.types.left(self.line(id), Left::Waits);
        let place = self.begun.remove(&id).expect("its size comes first");
        let given = match self.gives_its_raster(delegate) {
            true => ANY,
            false => self.types.one_or_raster(self.line(id), texel, true),
        };
        let wanted = self.types.function(&[place], given);
        let fits = self.expect(wanted, self.typ(delegate), delegate, MISFIT);
        if let Role::Prev {
            start: Some(start), ..
        } = self.scoped.roles[delegate]
            && self.is_place_misread(start, fits)
        {
            self.unstated.get_or_insert(FAULT);
        }
        self.new_raster(size, texel, id)
    }

    /// Whether this `fn` that stands in a `prev` does with its place what the model reads in another way there: where
    /// it calls it, the model finds no field in the place (RASTER-09), and where the `fn` does not fit, it says that
    /// of each field besides (REC-04).
    fn is_place_misread(&self, function: usize, fits: bool) -> bool {
        self.uses_of_the_place(function).any(|node| {
            self.tree.headed_by(node).is_some() || !fits && self.has_a_field_behind(node)
        })
    }

    /// Stops where the `fn` in a `prev` that makes a raster says itself what its place is, and it is none. The model
    /// reads that `fn` before it knows of a size that is wrong, and finds no field in what it takes the place for;
    /// at a `fn` that no `prev` holds it does not (REC-04).
    pub(super) fn places_that_are_none(&mut self) {
        for role in &self.scoped.roles {
            let &Role::Generate { delegate, .. } = role else {
                continue;
            };
            let Role::Prev {
                start: Some(start), ..
            } = self.scoped.roles[delegate]
            else {
                continue;
            };
            let place = self.uses_of_the_place(start).next();
            let is_one =
                place.is_none_or(|k| matches!(self.types.name(self.typ(k)), Some(Name::Place(_))));
            let has_a_field = |node| self.has_a_field_behind(node);
            if !is_one
                && self.uses_of_the_place(start).any(has_a_field)
                && !self.uses_of_the_place(start).all(has_a_field)
            {
                self.unstated.get_or_insert(FAULT);
            }
        }
    }

    /// Where a `fn` names its first parameter.
    fn uses_of_the_place(&self, function: usize) -> impl Iterator<Item = usize> {
        let scoped = self.scoped;
        let place = match &scoped.roles[function] {
            Role::Fn { params, .. } => params.first(),
            _ => None,
        };
        let uses = scoped.uses.iter();
        let of_the_place = uses.filter(move |of| place == Some(&scoped.bindings[of.binding].name));
        of_the_place.map(|of| of.node)
    }

    /// Whether the word at this node is a name with a point behind it.
    fn has_a_field_behind(&self, node: usize) -> bool {
        self.tree.leaf(node).is_some_and(|text| text.contains('.'))
    }

    /// Whether the delegate gives a texture or a volume that it makes itself: that has its own finding (GPU-29,
    /// GPU-83).
    fn gives_its_raster(&mut self, delegate: usize) -> bool {
        let function = match self.scoped.roles[delegate] {
            Role::Name(used) if !self.is_a_path(delegate) => {
                let binding = &self.scoped.bindings[self.scoped.uses[used].binding];
                match self.scoped.roles[binding.form()].is_let() {
                    true => binding.expression,
                    false => return false,
                }
            }
            _ => delegate,
        };
        let value = match &self.scoped.roles[function] {
            Role::Fn { body, .. } => body.last().copied(),
            _ => self.args(function).last().copied(),
        };
        let Some(value) = value else {
            return false;
        };
        let (value, _) = self.origin(value, MISFIT);
        let makes_one = self.types.has_sides(self.typ(value))
            && (self.lifts.contains(&value)
                || matches!(
                    self.scoped.roles[value],
                    Role::Generate { .. }
                        | Role::Fill { .. }
                        | Role::Grain { .. }
                        | Role::Miscalled {
                            gives: Given::Picture,
                            ..
                        }
                ));
        // The model takes a chain for something else than the call that it stands for (DEFOP-31).
        if makes_one && self.tree.is_a_chain(value) {
            self.unstated.get_or_insert(FAULT);
        }
        makes_one
    }

    /// `(fill size value)`: every texel is the value (RASTER-89).
    pub(super) fn fill(&mut self, id: usize, size: usize, value: usize) -> Type {
        let texel = self.types.left(self.line(id), Left::Waits);
        let wanted = self.types.one_or_raster(self.line(id), texel, true);
        self.expect(wanted, self.typ(value), value, MISFIT);
        self.new_raster(size, texel, id)
    }

    /// `(texel r place)` and `(sample r place)` give a texel as a value on the GPU (RASTER-83).
    pub(super) fn texel(
        &mut self,
        id: usize,
        raster: usize,
        place: usize,
        filter: Option<Filter>,
    ) -> Type {
        let texel = self.types.left(self.line(id), Left::Waits);
        let of_int = filter == Some(Filter::None);
        let wanted = self.by_raster(ByRaster::ReadAt { of_int }, raster, id);
        self.expect(wanted, self.typ(place), place, MISFIT);
        let rest = self.args(id).iter();
        let rest = rest.filter(|&&arg| arg != raster && arg != place);
        let rest: Vec<Type> = rest.map(|&arg| self.typ(arg)).collect();
        self.give_up(&rest);
        let got = self.typ(raster);
        self.soon(Later::TexelOf {
            got,
            node: id,
            out: texel,
        });
        self.types.raster(Dimensions::Zero, texel)
    }

    /// An output for a picture takes a raster of `Float` or `Color` with two axes (DEVICE-67).
    pub(super) fn is_shown(&mut self, of: Type, node: usize) {
        let texel = match self.types.shape(of) {
            Shape::Raster(Dimensions::Two) => self.types.texel_of(of),
            _ => None,
        };
        let is_of_a_picture = |texel: Type| {
            let name = self.types.name(texel);
            matches!(name, Some(Name::Float | Name::Vector(Vector::COLOR)))
                || self.types.is_any(texel)
        };
        if !self.types.is_any(of) && !texel.is_some_and(is_of_a_picture) {
            let (line, _) = self.blamed(node, MISFIT);
            self.report(MISFIT, line);
        }
    }

    /// What is read of a raster has the type of its texels.
    pub(super) fn is_read_of(&mut self, got: Type, node: usize, out: Type) {
        match self.types.texel_of(got) {
            Some(texel) if self.types.has_sides(got) => self.becomes(texel, out, node),
            _ => self.give_up(&[out]),
        }
    }

    /// `(select c a b)` takes a `Bool` and two values of one texel type (RASTER-85).
    pub(super) fn select(&mut self, id: usize, args: [usize; 3]) -> Type {
        let args = args.map(|arg| (self.typ(arg), arg));
        let seen = self.seen_as_texels(&args);
        self.expect(BOOL, seen[0].0, seen[0].1, MISFIT);
        let one = seen[1].0;
        if !self.expect(one, seen[2].0, seen[2].1, MISFIT) {
            return ANY;
        }
        self.soon(Later::Texel { of: one, node: id });
        self.per_texel(one, &args, id)
    }

    /// What a `readback` reads comes before its start value.
    pub(super) fn enter_readback(&mut self, id: usize) {
        let Role::Prev { target, start, .. } = self.scoped.roles[id] else {
            unreachable!("a readback")
        };
        self.steps.push(Step::Leave(id));
        self.steps.extend(start.map(Step::Enter));
        let args = self.args(id).iter().rev();
        for &arg in args.filter(|&&arg| Some(arg) != start) {
            self.steps.push(match target {
                Target::Name(used) if self.scoped.uses[used].node == arg => Step::Named(arg, used),
                _ => Step::Enter(arg),
            });
        }
    }

    /// The start value alone gives a `readback` its type, as that of a `prev` does (GPU-58, PREV-07).
    pub(super) fn leave_readback(
        &mut self,
        id: usize,
        target: Target,
        start: Option<usize>,
    ) -> Type {
        let read = self.looked_at(target);
        if let Some(&scale) = self.scoped.scales.get(&id) {
            self.expect(FLOAT, self.typ(scale), scale, MISFIT);
        }
        let rest = self.args(id).iter().skip(1);
        let rest: Vec<Type> = rest
            .filter(|&&arg| Some(arg) != start)
            .map(|&arg| self.typ(arg))
            .collect();
        self.give_up(&rest);
        let got = self.typ(read);
        let Some(start) = start else {
            self.give_up(&[got]);
            return ANY;
        };
        let cell = self.typ(start);
        for v in self.types.open(cell) {
            if self.types.is_number(Type::Var(v)) {
                self.types.unify(Type::Var(v), INT); // PREV-08
            }
        }
        self.soon(Later::ReadBack {
            got,
            cell,
            read,
            start,
            node: id,
        });
        cell
    }

    /// Of a value on the GPU a `readback` gives the texel (GPU-85), of a pool there a list (GPU-71); what of a
    /// texture, the library says (GPU-51), and that a volume does not come back, GPU-73.
    pub(super) fn read_back(
        &mut self,
        got: Type,
        cell: Type,
        read: usize,
        start: usize,
        node: usize,
    ) {
        if self.scoped.scales.contains_key(&node) && !self.types.has_sides(got) {
            self.report(MISFIT, self.line(node)); // RASTER-80
        }
        match self.types.shape(got) {
            Shape::Raster(Dimensions::Two) => self.leave_open_at(node, LIBRARY),
            Shape::Raster(Dimensions::Three) => {}
            _ if self.types.name(got) == Some(Name::Pool) && self.is_on_the_gpu(read) => {
                let element = self.types.args(got)[0];
                let list = self.types.list(element);
                self.expect(list, cell, start, MISFIT);
            }
            _ => {
                let wanted = self.types.raster(Dimensions::Zero, cell);
                self.expect(wanted, got, read, MISFIT);
            }
        }
        self.give_up(&[cell]);
    }

    /// The field of a place (RASTER-10, RASTER-11).
    pub(super) fn field_of_a_place(&mut self, over: Dimensions, field: &str) -> Option<Type> {
        let of_int = match (field, over) {
            ("px" | "size", _) => true,
            ("uv", Dimensions::Two) | ("uvw", Dimensions::Three) => false,
            _ => return None,
        };
        Some(self.types.atom(vector_in(over, of_int)))
    }
}

/// The type of a place in a raster of these dimensions.
fn vector_in(over: Dimensions, of_int: bool) -> Name {
    let count = match over {
        Dimensions::Three => 3,
        _ => 2,
    };
    Name::Vector(Vector { of_int, count })
}
