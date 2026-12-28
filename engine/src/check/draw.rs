//! What is drawn (`76-camera`, `77-draw`): the types of a camera, of a curve and a mesh, of what stands in the
//! slots of `draw` and `draw-strokes`, and of the target that comes out; and once the types are known, what is
//! wrong with a drawing as a whole.

use std::collections::HashMap;

use super::sizes::shown_behind;
use super::types::{ANY, BOOL, DURATION, FLOAT, INT, KEYWORD, Left, Name, Type, UNIT};
use super::waiting::Later;
use super::{Checker, MISFIT, raster::ByRaster};
use crate::draw::{FieldDrawn, Kind};
use crate::leaf;
use crate::library::{Spatial, Vector};
use crate::part::FAULT;
use crate::scope::{
    Declared, Dimensions, Drawing, Draws, FIELDS_OF_A_CAMERA, Geometry, Parts, Role, Says,
};

/// The ways to mix (DRAW-43, DRAW-95).
pub(crate) const BLENDS: [&str; 4] = [":over", ":add", ":max", ":replace"];

const WITHOUT_A_RASTER: &str = "E-ZEICHNEN-08";

/// A call of a form that draws and takes what it is called with.
#[derive(Clone, Copy)]
pub(super) struct Drawn {
    node: usize,
    /// The type of what `:fragment` gives.
    value: Type,
    over: Over,
}

/// What a drawing goes over.
#[derive(Clone, Copy)]
enum Over {
    /// A mesh.
    Mesh,
    /// The types of an element and of a vertex of its curve.
    Strokes(Type, Type),
    /// The type of an element.
    Texts(Type),
}

/// A target that `:into` names.
enum Shown {
    /// A raster of such texels.
    Raster(Type),
    /// The fields of a record of rasters, or of a raster of records, each with the type of its texels.
    Record(Vec<(String, Type)>),
}

impl<'t> Checker<'t, '_> {
    fn color(&mut self) -> Type {
        self.types.atom(Name::Vector(Vector::COLOR))
    }

    fn vec3(&mut self) -> Type {
        self.types.atom(Name::Vector(Vector::VEC3))
    }

    /// Each value of a camera has the type of its field (CAM-03).
    pub(super) fn camera(&mut self, fields: &[(usize, usize)]) -> Type {
        for &(field, value) in fields {
            let name = FIELDS_OF_A_CAMERA[field];
            let want = self.field_of_a_camera(name).expect("a field");
            self.expect(want, self.typ(value), value, MISFIT);
        }
        self.type_of_a_camera()
    }

    /// The type of what `camera` gives and `:camera` takes.
    pub(super) fn type_of_a_camera(&mut self) -> Type {
        self.types.atom(Name::Camera)
    }

    pub(super) fn field_of_a_camera(&mut self, name: &str) -> Option<Type> {
        Some(match name {
            "eye" | "target" | "up" => self.vec3(),
            "fov" | "near" | "far" => FLOAT,
            _ => return None,
        })
    }

    /// The fields of the place of a stroke (DRAW-65).
    pub(super) fn field_of_a_stroke_point(&mut self, name: &str) -> Option<Type> {
        Some(match name {
            "color" => self.color(),
            "u" => FLOAT,
            "normal" => self.vec3(),
            _ => return None,
        })
    }

    /// `(curve xs)` and `(mesh xs)` take a list of vertices (DRAW-03, DRAW-19), `(anim xs)` one of keys (ANIM-05).
    pub(super) fn geometry(&mut self, id: usize, of: Geometry, list: usize) -> Type {
        match self.unknown(&[(self.typ(list), list)]) {
            true => ANY,
            false => self.made_of(id, of, list),
        }
    }

    /// `(fit-curve xs :tolerance e)` gives a curve of the same vertices (DRAW-73), `fit-anim` an animation of the same
    /// keys (ANIM-16).
    pub(super) fn fitted(
        &mut self,
        id: usize,
        of: Geometry,
        list: usize,
        tolerance: usize,
    ) -> Type {
        let of = self.made_of(id, of, list);
        self.expect(FLOAT, self.typ(tolerance), tolerance, MISFIT);
        of
    }

    fn made_of(&mut self, id: usize, of: Geometry, list: usize) -> Type {
        let vertex = self.types.var(self.line(id));
        let wanted = self.listed(vertex, id);
        self.expect(wanted, self.typ(list), list, MISFIT);
        self.soon(Later::Vertex {
            geometry: of,
            of: vertex,
            node: id,
            is_built: true,
        });
        self.types.made(Name::Geometry(of), &[vertex])
    }

    /// `(anim-at a x)` gives a key of the animation, or none (ANIM-07).
    pub(super) fn key_at(&mut self, id: usize, anim: usize, time: usize) -> Type {
        if [anim, time]
            .iter()
            .any(|&arg| self.types.is_any(self.typ(arg)))
        {
            return ANY;
        }
        let key = self.types.var(self.line(id));
        let wanted = self.types.made(Name::Geometry(Geometry::Anim), &[key]);
        self.expect(wanted, self.typ(anim), anim, MISFIT);
        self.expect(DURATION, self.typ(time), time, MISFIT);
        self.types.made(Name::Option, &[key])
    }

    /// The vertex of a curve or a mesh is a `Vec2`, a `Vec3` or a record with such a `pos` (DRAW-06, DRAW-17). In
    /// a definition a type variable stands for the one that a call brings: a call that builds a curve of it needs
    /// a parameter that is a curve or a mesh of it (DRAW-97). The key of an animation is a record with a `t` that is
    /// a `Duration` (ANIM-03), and nothing says that of a type variable (ANIM-04).
    pub(super) fn vertex(&mut self, geometry: Geometry, of: Type, node: usize, is_built: bool) {
        let places = [
            Vector {
                count: 2,
                ..Vector::VEC3
            },
            Vector::VEC3,
        ];
        let is_an_anim = geometry == Geometry::Anim;
        let is_one = match self.types.name(of) {
            Some(Name::Vector(of)) => !is_an_anim && places.contains(&of),
            Some(Name::Rigid(_)) if is_an_anim => !is_built,
            Some(Name::Rigid(variable)) => {
                if is_built {
                    self.vertex_of_a_call(variable, node);
                }
                true
            }
            Some(Name::Defined(of)) => {
                let of = &self.scoped.types[of];
                let fits = |of: &Declared| match of {
                    Declared::Vector(of) => !is_an_anim && places.contains(of),
                    of => is_an_anim && *of == Declared::Duration,
                };
                let number = of.field(if is_an_anim { "t" } else { "pos" });
                match (&of.parts, number) {
                    (Parts::Record(fields), Some(number)) => {
                        // Of two of one name either one counts.
                        let mut twice = of.twice.iter();
                        fits(&fields[number])
                            || twice.any(|(field, of)| *field == number && fits(of))
                    }
                    _ => false,
                }
            }
            _ => self.types.is_any(of),
        };
        if !is_one {
            self.report(geometry.finding(), self.line(node));
        }
    }

    /// The same for a method, whose parameters its interface writes (LAYER-05). Where a hole stands in the type of a
    /// parameter, it may be a curve or a mesh of it.
    fn vertex_of_a_call(&mut self, variable: usize, node: usize) {
        let (tree, scoped) = (self.tree, self.scoped);
        let mut defops = scoped.defops.iter();
        // In an instance the parameters of a method are names alone.
        let defop = defops.find(|defop| !defop.free && defop.variables.contains(&variable));
        let params = defop.map_or(&[][..], |defop| &defop.params);
        let name = scoped.variables[variable].name.as_str();
        let brings = |&param: &usize| {
            let written = tree.parent(param).map(|written| tree.children(written));
            let Some(&[_, of]) = written else {
                return false;
            };
            let (head, of) = match *tree.children(of) {
                [head, of] => (head, of),
                _ => (of, of),
            };
            matches!(tree.leaf(head), Some("Curve" | "Mesh" | "_"))
                && tree.leaf(of).is_some_and(|of| of == name || of == "_")
        };
        if !params.iter().any(brings) {
            self.report("E-ZEICHNEN-01", self.line(node));
        }
    }

    /// `(draw g …)`, `(draw-strokes xs …)`, `(draw-text xs …)` and `(text s …)`.
    pub(super) fn drawing(&mut self, id: usize, drawing: &Drawing) -> Type {
        if !drawing.fits() {
            self.miscalled(id, &drawing.parts());
            return ANY;
        }
        let (line, given) = (self.line(id), drawing.args[0]);
        let (value, over);
        match drawing.of {
            Draws::Strokes => {
                let element = self.element_type(self.typ(given), given, self.line(given));
                let vertex = self.types.var(line);
                value = self.types.var(line);
                self.options_of_a_drawing(id, drawing, element);
                self.fields_of_a_stroke(id, drawing, element, vertex);
                self.slots_of_a_stroke(id, drawing, element, value);
                over = Over::Strokes(element, vertex);
            }
            Draws::Mesh => {
                let vertex = self.types.var(line);
                value = self.types.var(line);
                let mesh = self.types.made(Name::Geometry(Geometry::Mesh), &[vertex]);
                self.expect(mesh, self.typ(given), given, MISFIT);
                let instance = self.instance_type(id, drawing);
                self.options_of_a_drawing(id, drawing, instance);
                self.slots_of_a_mesh(id, drawing, vertex, instance, value);
                over = Over::Mesh;
            }
            Draws::Texts | Draws::Text => {
                let element = match drawing.of {
                    Draws::Text => self.text_drawn(drawing),
                    _ => {
                        let out = self.types.left(self.line(given), Left::Waits);
                        self.soon(Later::Texts {
                            got: self.typ(given),
                            item: given,
                            out,
                        });
                        out
                    }
                };
                self.options_of_a_drawing(id, drawing, element);
                self.reads_of_a_text(id, drawing, element);
                value = self.color();
                over = Over::Texts(element);
            }
        }
        self.drawn.push(Drawn {
            node: id,
            value,
            over,
        });
        self.target_type(id, drawing, value)
    }

    /// The value behind this word, if it stands there, has this type.
    pub(super) fn expect_option(&mut self, want: Type, drawing: &Drawing, says: Says) {
        if let Some(value) = drawing.option(says) {
            self.expect(want, self.typ(value), value, MISFIT);
        }
    }

    /// What all take alike: `:order` gives a number for what is drawn (DRAW-27).
    fn options_of_a_drawing(&mut self, id: usize, drawing: &Drawing, drawn: Type) {
        self.expect_option(KEYWORD, drawing, Says::Blend);
        self.expect_option(BOOL, drawing, Says::Depth);
        if drawing.option(Says::Camera).is_some() {
            let camera = self.type_of_a_camera();
            self.expect_option(camera, drawing, Says::Camera);
        }
        let number = self.types.number(self.line(id));
        let order = self.types.function(&[drawn], number);
        self.expect_option(order, drawing, Says::Order);
    }

    /// What the slots of `draw` get beside a vertex: an element of `:instances`, or `(nothing)` (DRAW-26, DRAW-28,
    /// DRAW-29).
    fn instance_type(&mut self, id: usize, drawing: &Drawing) -> Type {
        let Some(instances) = drawing.option(Says::Instances) else {
            return UNIT;
        };
        let out = self.types.left(self.line(id), Left::Waits);
        self.soon(Later::Instance {
            got: self.typ(instances),
            item: instances,
            node: id,
            out,
        });
        out
    }

    pub(super) fn instance(&mut self, got: Type, item: usize, node: usize, out: Type) {
        match self.types.name(got) {
            Some(Name::List | Name::Pool | Name::Events) => {
                self.becomes(self.types.args(got)[0], out, node);
                return;
            }
            Some(Name::Raster(over)) if over.has_sides() => {
                self.becomes(self.types.args(got)[0], out, node);
                return;
            }
            _ if self.types.is_any(got) => {}
            _ => {
                let (line, _) = self.blamed(item, MISFIT);
                self.report("E-TYP-07", line);
            }
        }
        self.give_up(&[out]);
    }

    /// `:vertex` gives a vertex and `:fragment` the value of a pixel, each for a vertex and an instance (DRAW-32);
    /// without `:fragment` the value is the field `color` (DRAW-39).
    fn slots_of_a_mesh(
        &mut self,
        id: usize,
        drawing: &Drawing,
        vertex: Type,
        instance: Type,
        value: Type,
    ) {
        for (says, gives) in [(Says::Vertex, vertex), (Says::Fragment, value)] {
            let slot = self.types.function(&[vertex, instance], gives);
            self.expect_option(slot, drawing, says);
        }
        if drawing.option(Says::Fragment).is_none() {
            let out = self.types.left(self.line(id), Left::Waits);
            self.soon(Later::Field {
                of: vertex,
                field: "color",
                node: id,
                out,
            });
            self.expect(value, out, id, MISFIT);
        }
    }

    /// What `draw-strokes` reads of an element: from a slot, else from the field of that name (DRAW-55, DRAW-56,
    /// POSE-22).
    fn fields_of_a_stroke(&mut self, id: usize, drawing: &Drawing, element: Type, vertex: Type) {
        let same = self.types.var(self.line(id));
        let wants = self.wants_of_a_stroke(vertex, same);
        for (_, says, want) in wants {
            let slot = self.types.function(&[element], want);
            self.expect_option(slot, drawing, says);
        }
        self.soon(Later::Stroke {
            element,
            node: id,
            wants: [vertex, same],
        });
    }

    fn wants_of_a_stroke(&mut self, vertex: Type, id: Type) -> [(&'static str, Says, Type); 5] {
        let curve = Name::Geometry(Geometry::Curve);
        [
            ("curve", Says::Curve, self.types.made(curve, &[vertex])),
            ("width", Says::Width, FLOAT),
            ("color", Says::Color, self.color()),
            ("id", Says::Id, id),
            ("pose", Says::Pose, self.spatial(Spatial::Pose)),
        ]
    }

    pub(super) fn stroke(&mut self, element: Type, node: usize, [vertex, id]: [Type; 2]) {
        let Role::Draw(drawing) = &self.scoped.roles[node] else {
            unreachable!("strokes are drawn")
        };
        let record = match self.types.name(element) {
            Some(Name::Defined(of)) => Some(of),
            _ => None,
        };
        let mut fields = Vec::new();
        for (name, says, want) in self.wants_of_a_stroke(vertex, id) {
            if drawing.option(says).is_none()
                && let Some(got) = record.and_then(|of| self.field_of_a_record(of, name))
            {
                let at = match says {
                    Says::Pose => drawing.args[0],
                    _ => node,
                };
                self.expect(want, got, at, MISFIT);
                fields.push(says);
            }
        }
        let slot = drawing.option(Says::Id);
        if slot.is_some() || fields.contains(&Says::Id) {
            self.soon(Later::Equality {
                of: id,
                node: slot.unwrap_or(node),
            });
        }
    }

    /// `:grow` gives a share for an element, `:offset` a distance for it, a place and a share, and `:fragment` the
    /// value of a pixel for a place of the stroke and the element (DRAW-59); without it that is the colour of the
    /// stroke (DRAW-69).
    fn slots_of_a_stroke(&mut self, id: usize, drawing: &Drawing, element: Type, value: Type) {
        let vec2 = Vector {
            count: 2,
            ..Vector::VEC3
        };
        let vec2 = self.types.atom(Name::Vector(vec2));
        let point = self.types.atom(Name::StrokePoint);
        let grow = self.types.function(&[element], FLOAT);
        let offset = self.types.function(&[element, vec2, FLOAT], FLOAT);
        let fragment = self.types.function(&[point, element], value);
        self.expect_option(grow, drawing, Says::Grow);
        self.expect_option(offset, drawing, Says::Offset);
        self.expect_option(fragment, drawing, Says::Fragment);
        if drawing.option(Says::Fragment).is_none() {
            let color = self.color();
            self.expect(value, color, id, MISFIT);
        }
    }

    /// The type of what a drawing gives: that of the target from `:into` (DRAW-91), else a raster from the type of
    /// the value (DRAW-37, DRAW-84), or a record of rasters from its fields (DRAW-38, DRAW-48).
    fn target_type(&mut self, id: usize, drawing: &Drawing, value: Type) -> Type {
        let out = self.types.left(self.line(id), Left::Waits);
        if let Some(size) = drawing.option(Says::Size) {
            self.by_raster(ByRaster::IsASize, size, id);
        }
        self.soon(match drawing.option(Says::Into) {
            Some(target) => Later::Target {
                got: self.typ(target),
                item: target,
                node: id,
                out,
            },
            None => Later::Drawn {
                value,
                node: id,
                out,
            },
        });
        out
    }

    /// Whether the text says `:depth true`; none where it says neither that nor `false`.
    fn is_with_depth(&self, drawing: &Drawing) -> Option<bool> {
        let Some(depth) = drawing.option(Says::Depth) else {
            return Some(false);
        };
        match self.tree.leaf(depth) {
            Some("true") => Some(true),
            Some("false") => Some(false),
            _ => None,
        }
    }

    pub(super) fn target(&mut self, got: Type, item: usize, node: usize, out: Type) {
        match self.types.name(got) {
            Some(Name::Raster(Dimensions::Two) | Name::Layers(_)) => {
                return self.becomes(got, out, node);
            }
            Some(Name::Raster(Dimensions::Three)) => {} // DRAW-94
            _ if self.types.is_any(got) => {}
            _ => {
                let (line, _) = self.blamed(item, MISFIT);
                self.report(MISFIT, line);
            }
        }
        self.give_up(&[out]);
    }

    /// The type of the value is known, and with it that of a new target: a raster of it (LAYER-01), or with `:depth
    /// true` a record of rasters, where the field `depth` comes first, and a value without a name is the field `color`
    /// (DRAW-48).
    pub(super) fn new_target(&mut self, value: Type, node: usize, out: Type) {
        let Role::Draw(drawing) = &self.scoped.roles[node] else {
            unreachable!("something is drawn")
        };
        let mut fields = self.fields_drawn(value);
        let depth = self.is_with_depth(drawing);
        if depth == Some(true) {
            for (name, _) in &mut fields {
                name.get_or_insert_with(|| "color".to_string());
            }
            fields.retain(|(name, _)| name.as_deref() != Some("depth"));
            fields.insert(0, (Some("depth".to_string()), FLOAT));
        }
        if depth.is_none() || fields.iter().any(|&(_, of)| self.types.is_any(of)) {
            return self.give_up(&[out]);
        }
        let of = match depth {
            Some(false) => {
                let texel = self.types.off_the_gpu(value);
                self.types.raster(Dimensions::Two, texel)
            }
            _ => {
                let fields = fields.into_iter();
                let fields = fields.map(|(name, of)| (name.expect("a field of a record"), of));
                let fields: Vec<(String, Type)> = fields.collect();
                self.types.record_of_rasters(&fields)
            }
        };
        self.becomes(of, out, node);
    }

    /// The fields of the target that a value gives: of a record its fields, of any other value the one without a
    /// name (DRAW-37, DRAW-84). A value on the GPU counts as its texel.
    fn fields_drawn(&mut self, value: Type) -> Vec<(Option<String>, Type)> {
        let whole = self.types.off_the_gpu(value);
        let Some(fields) = self.fields_of(whole) else {
            return vec![(None, whole)];
        };
        fields
            .into_iter()
            .map(|(name, of)| (Some(name), of))
            .collect()
    }

    /// The fields of a record with their types, none for any other type.
    fn fields_of(&mut self, of: Type) -> Option<Vec<(String, Type)>> {
        let Some(Name::Defined(of)) = self.types.name(of) else {
            return None;
        };
        let scoped = self.scoped;
        let Parts::Record(fields) = &scoped.types[of].parts else {
            return None;
        };
        let names = scoped.types[of].names.parts.iter().cloned();
        let fields = names.zip(fields);
        Some(fields.map(|(name, of)| (name, self.declared(of))).collect())
    }

    /// The kind of the fields that a value of each drawing gives, for the run, and the record that it is; no kind for one
    /// that no raster holds.
    pub(super) fn kinds_drawn(&mut self) -> HashMap<usize, (Vec<FieldDrawn>, Option<usize>)> {
        let mut kinds = HashMap::new();
        for drawn in self.drawn.clone() {
            let fields = self.fields_drawn(drawn.value).into_iter();
            let fields = fields.map(|(name, of)| (name, self.kind_of(of))).collect();
            let of = self.types.off_the_gpu(drawn.value);
            let record = match self.types.name(of) {
                Some(Name::Defined(record)) if self.fields_of(of).is_some() => Some(record),
                _ => None,
            };
            kinds.insert(drawn.node, (fields, record));
        }
        kinds
    }

    fn kind_of(&self, of: Type) -> Option<Kind> {
        Some(match self.types.name(of)? {
            Name::Float => Kind::Float,
            Name::Int => Kind::Int,
            Name::Bool => Kind::Bool,
            Name::Vector(of) => Kind::Vector(of),
            Name::Defined(number) if self.is_an_enum(of) => Kind::Enum(number),
            _ => return None,
        })
    }

    /// The type is known, and is not the one that fits every type.
    pub(super) fn is_known(&self, of: Type) -> bool {
        self.types.name(of).is_some_and(|name| name != Name::Any)
    }

    /// The same type, as far as the checker knows both.
    fn may_be_same(&mut self, a: Type, b: Type) -> bool {
        !(self.is_known(a) && self.is_known(b)) || self.types.are_same(a, b)
    }

    /// Whether a raster that is drawn into holds such values: a colour, a number, a vector, a `Bool` or an enum
    /// without a payload (DRAW-37, DRAW-84).
    fn has_a_raster_of(&self, of: Type) -> bool {
        match self.types.name(of) {
            Some(Name::Defined(of)) => match &self.scoped.types[of].parts {
                Parts::Enum(cases) => cases.iter().all(Vec::is_empty),
                Parts::Record(_) => false,
            },
            Some(Name::Vector(_)) => true,
            _ => [FLOAT, INT, BOOL].contains(&self.types.now(of)),
        }
    }

    /// What is wrong with the drawings of the program, once all types are known.
    pub(super) fn what_is_drawn(&mut self) {
        let scoped: &'t crate::scope::Scoped = self.scoped;
        let is_one = |(node, role): (usize, &'t Role)| match role {
            Role::Draw(drawing) => Some((node, drawing)),
            _ => None,
        };
        let drawings: Vec<(usize, &Drawing)> =
            scoped.roles.iter().enumerate().filter_map(is_one).collect();
        self.drawn_on_the_gpu();
        self.another_setting();
        for &(node, drawing) in &drawings {
            self.target_without_a_depth(node, drawing);
            self.three_sides(node, drawing);
            self.another_blend(node, drawing);
            self.depth_in_the_run(drawing);
        }
        for drawn in self.drawn.clone() {
            let Role::Draw(drawing) = &scoped.roles[drawn.node] else {
                unreachable!("something is drawn")
            };
            let value = self.types.off_the_gpu(drawn.value);
            self.what_is_wrong_with_a_target(drawn.node, drawing, value);
            match drawn.over {
                Over::Mesh => {}
                Over::Strokes(element, vertex) => {
                    self.strokes(drawn.node, drawing, element, vertex);
                }
                Over::Texts(element) => {
                    self.element_without_a_text(drawn.node, drawing, element);
                }
            }
        }
    }

    /// What is wrong with the target of a drawing. What hangs on a type with two definitions has no finding of its own
    /// (TYPE-36), but the model takes one of them for it: so the engine says nothing where neither has one.
    fn what_is_wrong_with_a_target(&mut self, node: usize, drawing: &Drawing, value: Type) {
        let values = self.with_this_name(value);
        let mut has_two = !values.is_empty();
        let mut is_wrong = false;
        for of in values
            .into_iter()
            .chain((!has_two).then_some(value))
            .collect::<Vec<_>>()
        {
            for part in self.parts_of(of).unwrap_or_default() {
                let all = self.with_this_name(part);
                has_two |= !all.is_empty();
                is_wrong |= all.into_iter().any(|of| !self.is_plain(of));
            }
            let before = self.there.len();
            self.fields_of_a_target(node, drawing, of);
            self.value_of_a_target(node, drawing, of);
            if has_two {
                is_wrong |= self.there.len() > before;
                self.there.truncate(before);
            }
        }
        if is_wrong {
            self.unstated.get_or_insert(FAULT);
        }
    }

    /// The types with the name of this one, where two definitions have it, else none.
    fn with_this_name(&mut self, of: Type) -> Vec<Type> {
        let scoped = self.scoped;
        let Some(Name::Defined(number)) = self.types.name(of) else {
            return Vec::new();
        };
        let one = &scoped.types[number];
        let all = scoped.types.iter().enumerate();
        let all = all.filter(|(_, of)| one.has_two && of.names.name == one.names.name);
        all.map(|(number, _)| self.types.atom(Name::Defined(number)))
            .collect()
    }

    /// Whether it is an enum without a payload.
    fn is_plain(&self, of: Type) -> bool {
        self.is_an_enum(of) && self.has_a_raster_of(of)
    }

    /// DRAW-45, DRAW-90, LETTER-39: nothing is drawn in a GPU body.
    fn drawn_on_the_gpu(&mut self) {
        for node in 0..self.scoped.roles.len() {
            let head = self.scoped.form_at(self.tree, node);
            if let Some("draw" | "draw-strokes" | "draw-text" | "text" | "hud") = head {
                for line in self.lines_on_the_gpu(&[node]) {
                    self.found_there("E-ZEICHNEN-04", line);
                }
            }
        }
    }

    /// The target that `:into` names, as far as its type is known.
    fn shown_target(&mut self, drawing: &Drawing) -> Option<Shown> {
        let target = self.types.now(self.typ(drawing.option(Says::Into)?));
        if let Some(layers) = self.types.layers(target) {
            let fields = layers.map(|(name, of)| (name.to_string(), of));
            let fields: Vec<(String, Type)> = fields.collect();
            let texel = |(name, of)| (name, self.types.now(self.types.args(of)[0]));
            return Some(Shown::Record(fields.into_iter().map(texel).collect()));
        }
        let texel = self.types.texel_of(target)?;
        Some(match self.fields_of(texel) {
            Some(fields) => Shown::Record(fields),
            None => Shown::Raster(texel),
        })
    }

    /// DRAW-51: `:depth true` needs a target with a field `depth`.
    fn target_without_a_depth(&mut self, node: usize, drawing: &Drawing) {
        if self.is_with_depth(drawing) != Some(true) {
            return;
        }
        let has_one = match self.shown_target(drawing) {
            None => true,
            Some(Shown::Raster(of)) => self.types.is_any(of),
            Some(Shown::Record(fields)) => fields.iter().any(|(name, of)| {
                name == "depth" && (self.types.now(*of) == FLOAT || self.types.is_any(*of))
            }),
        };
        if !has_one {
            self.found_there("E-ZEICHNEN-07", self.line(node));
        }
    }

    /// LAYER-03: the text says whether there is a depth. A hole may still say it.
    fn depth_in_the_run(&mut self, drawing: &Drawing) {
        let depth = drawing.option(Says::Depth);
        let depth =
            depth.filter(|&depth| self.tree.leaf(depth).map(leaf::kind) != Some(leaf::Kind::Blank));
        if let Some(depth) = depth
            && self.is_with_depth(drawing).is_none()
        {
            self.found_there("E-ZEICHNEN-07", self.line(depth));
        }
    }

    /// DRAW-94: a target has two sides.
    fn three_sides(&mut self, node: usize, drawing: &Drawing) {
        let is_one = |says: Says, three: Name| {
            let value = drawing.option(says);
            value.is_some_and(|value| self.types.name(self.typ(value)) == Some(three))
        };
        if is_one(Says::Size, Name::Size(Dimensions::Three))
            || is_one(Says::Into, Name::Raster(Dimensions::Three))
        {
            self.found_there("E-ZEICHNEN-09", self.line(node));
        }
    }

    /// DRAW-95: the text shows another keyword behind `:blend`.
    fn another_blend(&mut self, node: usize, drawing: &Drawing) {
        let Some(blend) = drawing.option(Says::Blend) else {
            return;
        };
        let shown = shown_behind(self.tree, self.scoped, blend);
        let mut words = shown.literals.iter().filter_map(|&k| self.tree.keyword(k));
        if words.any(|word| !BLENDS.contains(&word)) {
            self.found_there("E-ZEICHNEN-10", self.line(node));
        }
    }

    /// What is wrong with a field of the target: DRAW-25, that the empty texel of a new target would need a
    /// payload, and DRAW-44, that one with a single probe is mixed.
    fn fields_of_a_target(&mut self, node: usize, drawing: &Drawing, value: Type) {
        let line = self.line(node);
        let mut has_one_probe = false;
        for (_, of) in self.fields_drawn(value) {
            has_one_probe |= self.kind_of(of).is_some_and(Kind::has_one_probe);
            if let Some(Name::Defined(of)) = self.types.name(of)
                && let Parts::Enum(cases) = &self.scoped.types[of].parts
                && drawing.option(Says::Into).is_none()
                && cases.first().is_some_and(|first| !first.is_empty())
            {
                self.found_there("E-ZEICHNEN-03", line);
            }
        }
        if !has_one_probe {
            return;
        }
        let blend = match drawing.option(Says::Blend) {
            None => Some(":over"),
            Some(blend) => {
                let is_a_name = self.tree.leaf(blend).map(leaf::kind) == Some(leaf::Kind::Name);
                let written = match is_a_name {
                    true => self.scoped.expression_of(self.tree, blend),
                    false => Some(blend),
                };
                written.and_then(|written| self.tree.keyword(written))
            }
        };
        match blend {
            // LAYER-04; a hole may still become `:replace` (FIND-17).
            None => {
                let blend = drawing.option(Says::Blend).expect("else it is :over");
                let shown = shown_behind(self.tree, self.scoped, blend);
                let mut words = shown.literals.iter().map(|&k| self.tree.keyword(k));
                let is_another = words.any(|word| word != Some(":replace"));
                if is_another || shown.is_unseen {
                    self.found_there("E-ZEICHNEN-03", line);
                }
            }
            Some(":replace") => {}
            Some(_) => self.found_there("E-ZEICHNEN-03", line),
        }
    }

    /// What is wrong with the value of `:fragment` beside its target: DRAW-86, DRAW-87, DRAW-88, DRAW-92, DRAW-93
    /// and DRAW-99.
    fn value_of_a_target(&mut self, node: usize, drawing: &Drawing, value: Type) {
        let has_a_depth = self.is_with_depth(drawing) == Some(true);
        let fields = self.fields_of(value);
        let is_known = self.is_known(value);
        let holds = self.has_a_raster_of(value);
        let color = self.color();
        let is_a_color = self.types.now(value) == color;
        let mut wrong = 0;
        match &fields {
            Some(fields) => {
                let is_wrong = |of: Type| self.is_known(of) && !self.has_a_raster_of(of);
                wrong += usize::from(fields.iter().any(|&(_, of)| is_wrong(of)));
                let has_its_own = fields.iter().any(|(name, _)| name == "depth");
                wrong += usize::from(has_a_depth && has_its_own);
            }
            None if has_a_depth => wrong += usize::from(is_known && !is_a_color),
            None => wrong += usize::from(is_known && !holds),
        }
        match self.shown_target(drawing) {
            None => {}
            Some(Shown::Raster(texel)) => {
                wrong += usize::from(!self.may_be_same(value, texel));
            }
            Some(Shown::Record(target)) if is_known => {
                let is_a_record = fields.is_some();
                let given = match fields {
                    _ if is_a_color => vec![("color".to_string(), color)],
                    Some(fields) => fields,
                    None => Vec::new(),
                };
                let mut fits = is_a_color || is_a_record;
                for (name, of) in given {
                    let there = target.iter().find(|(there, _)| *there == name);
                    fits &= there.is_some_and(|&(_, there)| self.may_be_same(there, of));
                }
                wrong += usize::from(!fits);
            }
            Some(Shown::Record(_)) => {}
        }
        for _ in 0..wrong {
            self.found_there(WITHOUT_A_RASTER, self.line(node));
        }
    }

    /// DRAW-57, that `draw-strokes` finds neither a slot nor a field, and DRAW-64, that an `:offset` has no plane.
    fn strokes(&mut self, node: usize, drawing: &Drawing, element: Type, vertex: Type) {
        let needed = [
            ("curve", Says::Curve),
            ("width", Says::Width),
            ("color", Says::Color),
        ];
        let is_missing = |&(name, says): &(&str, Says)| {
            drawing.option(says).is_none()
                && self.has_field(element, name) == Some(false)
                && (says == Says::Curve || self.has_field(vertex, name) == Some(false))
        };
        if needed.iter().any(is_missing) {
            self.found_there("E-ZEICHNEN-05", self.line(node));
        }
        let place = match self.fields_of(vertex) {
            None => vertex,
            Some(fields) => {
                let place = fields.into_iter().find(|(name, _)| name == "pos");
                place.map_or(ANY, |(_, of)| of)
            }
        };
        if drawing.option(Says::Offset).is_some() && self.types.vector(place) == Some(Vector::VEC3)
        {
            self.found_there("E-ZEICHNEN-06", self.line(node));
        }
    }

    /// Whether a value of this type has the field; none where nobody knows the type.
    fn has_field(&self, of: Type, name: &str) -> Option<bool> {
        match self.types.name(of)? {
            Name::Any => None,
            Name::Defined(of) => Some(self.scoped.types[of].field(name).is_some()),
            _ => Some(false),
        }
    }
}
