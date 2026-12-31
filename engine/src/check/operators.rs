//! Calls of the eight operators (`20-expressions`) and of the names of the library that compute
//! (`73-library`, `74-time`, `78-math`): what each takes and gives.
//!
//! A call whose arguments must be known first waits for them ([`Checker::computed`]): `(+ a b)` is over
//! numbers, over a vector and a number, or over two times. What is wrong whatever stands beside it is
//! found at once, also in a `fn` that nobody uses (FN-09).
//!
//! All but `mix` and `lerp` compute over rasters as over their texels (RASTER-30, LIB-59): they see the type
//! of the texel of each argument, and what they give for one texel each is lifted ([`super::texels`]).

use super::types::{
    ANY, AUDIO, BOOL, DURATION, FLOAT, INT, LAYOUT, Left, Name, SHOW_TIME, TIME_OF_DAY, Type,
    WALL_TIME,
};
use super::waiting::Later;
use super::{Checker, Fault, MISFIT};
use crate::library::{Head, Noise, Spatial, Vector};
use crate::op::Op;
use crate::scope::Common;

/// A call, or one step of it, whose type rests on those of its arguments.
#[derive(Clone)]
pub(super) struct Call {
    pub(super) node: usize,
    pub(super) what: What,
    /// The type of each argument, and the expression that a finding there names. Of a call with more
    /// than two arguments that computes from the left, that is the call itself for what it has so far.
    pub(super) args: Vec<(Type, usize)>,
}

/// What such a call computes.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum What {
    /// `+`, `-`, `*` or `/` over two values; which pair of the call it is, from the left.
    Pair(Op, usize),
    /// `min`, `max` or `clamp`.
    Bounds(Head),
    /// `dot`, `length`, `distance`, `normalize`, `limit-length` or `fbm`: vectors of one type, none of them a
    /// colour or a sample.
    Whole(Head),
    /// `-` over one value.
    Negation,
    /// A name of the library over one value.
    One(Head),
    /// `is-nan` or `finite?` over a value, or `finite` over two.
    OfFloats(Head),
    /// `vec2`, `vec3`, `ivec2` or `ivec3`.
    Vector(Vector),
    Seconds,
    Cycle,
    Pan,
}

/// Whether `+`, `-`, `*` and `/` are over this operator, each pair from the left (LIB-03).
fn is_arithmetic(op: Op) -> bool {
    matches!(op, Op::Add | Op::Subtract | Op::Multiply | Op::Divide)
}

impl Checker<'_, '_> {
    /// The arguments of a call with their types.
    pub(super) fn given(&self, args: &[usize]) -> Vec<(Type, usize)> {
        args.iter().map(|&arg| (self.typ(arg), arg)).collect()
    }

    /// The type of a call with a finding: what the rule of its name says whatever its arguments are
    /// (TYPE-30), but any beside any type and beside a hole; `length` and `distance` give a `Float` there, too, and
    /// `is-nan` and `finite?` a `Bool`.
    fn always(&mut self, op: Op, args: &[(Type, usize)]) -> Type {
        match self.has_a_hole(args) {
            true if !matches!(
                op,
                Op::Library(Head::Length | Head::Distance | Head::IsNan | Head::IsFinite)
            ) =>
            {
                ANY
            }
            _ => self.gives(op),
        }
    }

    /// The type of a call whatever its arguments are, any where that rests on them.
    fn gives(&mut self, op: Op) -> Type {
        match op {
            Op::Less | Op::Equal | Op::Not => BOOL,
            Op::Modulo => INT,
            Op::Library(head) => match head {
                Head::And | Head::Or | Head::Greater | Head::AtMost | Head::AtLeast => BOOL,
                Head::NotEqual | Head::IsNan | Head::IsFinite => BOOL,
                Head::FloorInt | Head::CeilInt | Head::RoundInt | Head::Int => INT,
                Head::Float | Head::Length | Head::Distance => FLOAT,
                Head::Sin | Head::Cos | Head::Tan | Head::Asin | Head::Acos | Head::Atan => FLOAT,
                Head::Atan2 | Head::Exp | Head::Log | Head::Pow | Head::AngleOf => FLOAT,
                Head::Smoothstep | Head::Step | Head::Noise { .. } | Head::Luma => FLOAT,
                Head::Rgb | Head::Rgba | Head::Over => self.of_vectors(Vector::COLOR),
                Head::Fade | Head::ShiftHue | Head::GradientMap => self.of_vectors(Vector::COLOR),
                Head::Stereo => self.of_vectors(Vector::STEREO),
                Head::Cross | Head::Place => self.of_vectors(Vector::VEC3),
                Head::Turn => self.spatial(Spatial::Quat),
                Head::Pose { .. } | Head::Compose | Head::Invert => self.spatial(Spatial::Pose),
                Head::Project { .. } => {
                    let hit = self.spatial(Spatial::Hit);
                    self.option(hit)
                }
                Head::UnitCircle | Head::Rotate | Head::Extent => self.of_vectors(Vector::VEC2),
                _ => ANY,
            },
            _ => ANY,
        }
    }

    fn of_vectors(&mut self, of: Vector) -> Type {
        self.types.atom(Name::Vector(of))
    }

    pub(super) fn spatial(&mut self, of: Spatial) -> Type {
        self.types.atom(Name::Defined(self.scoped.spatial(of)))
    }

    /// The type of each argument of a name that has the same whatever stands beside it (LIB-05, LIB-41,
    /// POSE-01 to POSE-15, DRAW-05, MATH-09 to MATH-47); none for the other names.
    fn wanted(&mut self, head: Head, count: usize) -> Option<Vec<Type>> {
        let [circle, space, colour] =
            [Vector::VEC2, Vector::VEC3, Vector::COLOR].map(|of| self.of_vectors(of));
        Some(match head {
            Head::And | Head::Or => vec![BOOL; count],
            Head::Rgb | Head::Rgba | Head::UnitCircle | Head::Smoothstep | Head::Step => {
                vec![FLOAT; count]
            }
            Head::Sin | Head::Cos | Head::Tan | Head::Asin | Head::Acos | Head::Atan => vec![FLOAT],
            Head::Exp | Head::Log => vec![FLOAT],
            Head::Atan2 | Head::Pow | Head::Stereo => vec![FLOAT; 2],
            Head::Cross => vec![space; 2],
            Head::Over => vec![colour; 2],
            Head::AngleOf => vec![circle],
            Head::Rotate => vec![circle, FLOAT],
            Head::Fade | Head::ShiftHue => vec![colour, FLOAT],
            Head::Luma => vec![colour],
            Head::Turn => vec![space, FLOAT],
            Head::Compose => vec![self.spatial(Spatial::Pose); 2],
            Head::Invert => vec![self.spatial(Spatial::Pose)],
            Head::Extent => vec![LAYOUT],
            Head::Pose { pos, rot, scale } => {
                let quat = self.spatial(Spatial::Quat);
                let fields = [(pos, space), (rot, quat), (scale, FLOAT)].into_iter();
                fields
                    .filter_map(|(is_named, of)| is_named.then_some(of))
                    .collect()
            }
            Head::Project { camera } => {
                let mut wanted = vec![circle, self.spatial(Spatial::Pose)];
                wanted.extend(camera.then(|| self.type_of_a_camera()));
                wanted
            }
            Head::GradientMap => {
                let mut wanted = vec![colour; count];
                wanted[0] = FLOAT;
                wanted
            }
            Head::Noise { of, .. } => {
                let mut wanted = vec![INT; count];
                wanted[0] = match of {
                    Noise::Two => circle,
                    Noise::Three => space,
                    // [`Checker::named`] looks at it.
                    Noise::Sum => ANY,
                };
                wanted
            }
            _ => return None,
        })
    }

    /// A call whose arguments have names, in the order in which the name takes them; none where it does not
    /// fit. What it gives, its name says alone (TYPE-30). `project` alone among them does not go over rasters
    /// (LIB-59).
    pub(super) fn named(&mut self, id: usize, op: Op, fits: bool, nodes: &[usize]) -> Type {
        let whole = self.given(nodes);
        let is_lifted = !matches!(op, Op::Library(Head::Project { .. }));
        let args = match is_lifted {
            true => self.seen_as_texels(&whole),
            false => whole.clone(),
        };
        let of = match op {
            _ if !fits => {
                self.miscalled(id, nodes);
                self.gives(op)
            }
            Op::Library(head) => {
                let wanted = self.wanted(head, args.len()).unwrap_or_default();
                let mut each: Vec<(Type, (Type, usize))> =
                    wanted.into_iter().zip(args.iter().copied()).collect();
                each.sort_by_key(|&(_, (_, node))| node);
                for (want, arg) in each.into_iter().filter(|&(want, _)| want != ANY) {
                    self.each_is(want, &[arg]);
                }
                // MATH-38.
                if matches!(head, Head::Noise { of: Noise::Sum, .. }) {
                    self.computed(Call {
                        node: id,
                        what: What::Whole(head),
                        args: vec![args[0]],
                    });
                }
                match head {
                    Head::Pose { .. } | Head::Project { .. } => self.gives(op),
                    _ => self.always(op, &args),
                }
            }
            _ => unreachable!("only names of the library have named arguments"),
        };
        if !is_lifted {
            return of;
        }
        self.of_the_library_per_texel(of, &whole, id)
    }

    /// A call of an operator.
    pub(super) fn operator(&mut self, id: usize, op: Op) -> Type {
        let nodes = self.args(id);
        let whole = self.given(nodes);
        if let Op::Library(Head::Mix | Head::Lerp) = op {
            if !op.takes(whole.len()) {
                self.miscalled(id, nodes);
                return ANY;
            }
            let values = vec![whole[0].0, whole[1].0];
            return self.call_of_a_method(id, self.scoped.common(Common::Lerp), whole, values);
        }
        if let Op::Library(Head::EaseIn | Head::EaseOut | Head::EaseInOut) = op {
            if !op.takes(whole.len()) {
                self.miscalled(id, nodes);
                return self.of_the_library_per_texel(FLOAT, &whole, id);
            }
            return self.per_texel_of(FLOAT, FLOAT, &whole, id);
        }
        // They take or give what is no texel, and so do not go over rasters (LIB-59).
        if let Op::Library(head @ (Head::Extent | Head::Stereo | Head::Pan)) = op {
            if !op.takes(whole.len()) {
                self.miscalled(id, nodes);
                return self.always(op, &whole);
            }
            return match head {
                Head::Pan => self.pan(id, whole),
                _ => self.of_the_library(id, head, whole),
            };
        }
        let args = self.seen_as_texels(&whole);
        let of = if !op.takes(args.len()) {
            self.miscalled(id, nodes);
            self.always(op, &args)
        } else if let Op::Library(head) = op {
            self.of_the_library(id, head, args)
        } else {
            self.of_the_eight(id, op, &args)
        };
        match op {
            Op::Library(_) => self.of_the_library_per_texel(of, &whole, id),
            _ => self.per_texel(of, &whole, id),
        }
    }

    /// The type of a call of a name of the library that gives this for one texel each (LIB-59).
    pub(super) fn of_the_library_per_texel(
        &mut self,
        texel: Type,
        args: &[(Type, usize)],
        id: usize,
    ) -> Type {
        // A keyword that is written there names an argument and is none.
        let is_an_argument = |&&(_, node): &&(Type, usize)| self.tree.keyword(node).is_none();
        let args: Vec<(Type, usize)> = args.iter().filter(is_an_argument).copied().collect();
        let args = &args[..];
        let values = args.iter().map(|&(of, _)| of).collect();
        self.only_beside_texels(args, values);
        self.per_texel(texel, args, id)
    }

    /// A call of one of the eight operators, over one texel each.
    fn of_the_eight(&mut self, id: usize, op: Op, args: &[(Type, usize)]) -> Type {
        if matches!(op, Op::Not | Op::Modulo) {
            let is_known = !self.has_any_type(args);
            let want = self.gives(op);
            self.each_is(want, args);
            return if is_known { want } else { ANY };
        }
        if self.unknown(args) {
            return ANY;
        }
        if op == Op::Subtract && args.len() == 1 {
            return self.negated(id, args[0]);
        }
        if is_arithmetic(op) {
            return self.one_after_another(id, op, args);
        }
        if let Some(both) = self.alike(args[0], args[1]) {
            match op {
                Op::Equal => self.soon(Later::Equality { of: both, node: id }),
                _ => self.soon(Later::Ordering { of: both, node: id }),
            }
        }
        BOOL
    }

    /// Each argument has this type, whatever stands beside it.
    fn each_is(&mut self, want: Type, args: &[(Type, usize)]) {
        for &(got, node) in args {
            self.expect(want, got, node, MISFIT);
        }
    }

    /// The two values have one type: where they have not, the later one is wrong, or the collection that
    /// stands beside an element (TYPE-27, COLL-03); none then.
    fn alike(&mut self, a: (Type, usize), b: (Type, usize)) -> Option<Type> {
        let (first, second) = match self.types.is_collection(a.0) && !self.types.is_collection(b.0)
        {
            true => (b, a),
            false => (a, b),
        };
        let having = self.having(first.0, second.0, second.1);
        let beside = Some(first.1);
        let fit = self.expect_with(first.0, second.0, second.1, MISFIT, Some(&having), beside);
        fit.then_some(first.0)
    }

    /// `(op a b c …)` is `(op (op a b) c) …` (LIB-03), each pair as the call it is.
    fn one_after_another(&mut self, id: usize, op: Op, args: &[(Type, usize)]) -> Type {
        let mut so_far = args[0];
        for (k, &next) in args[1..].iter().enumerate() {
            let of = self.computed(Call {
                node: id,
                what: What::Pair(op, k),
                args: vec![so_far, next],
            });
            so_far = (of, id);
        }
        so_far.0
    }

    fn negated(&mut self, id: usize, arg: (Type, usize)) -> Type {
        self.computed(Call {
            node: id,
            what: What::Negation,
            args: vec![arg],
        })
    }

    /// The type of a call whose arguments must be known first: now, or once none of them is a type that
    /// nothing has fixed. An argument that the call may not have whatever stands beside it is wrong at
    /// once.
    pub(super) fn computed(&mut self, call: Call) -> Type {
        if self.unknown(&call.args) {
            return ANY;
        }
        if let Some(own) = self.own_call(&call) {
            return own;
        }
        if !call.args.iter().any(|&(of, _)| self.types.is_plain(of)) {
            return self.typed_call(&call);
        }
        if self.wrong_ones(&call) {
            return self.refused(&call);
        }
        let out = self.of_what_waits(&call);
        self.computed.push((call.clone(), out, false));
        self.soon(Later::Computed {
            call: call.clone(),
            out,
        });
        self.soon(Later::Result { call, out });
        out
    }

    /// The type of a call that waits: no function, unless a sign of the program gives one (SIGN-05).
    pub(super) fn of_what_waits(&mut self, call: &Call) -> Type {
        let line = self.line(call.node);
        match self.a_sign_gives_a_function(call) {
            true => self.types.left(line, Left::Waits),
            false => self.types.valued(line),
        }
    }

    /// The arguments of the call are known, or one is there that it may not have.
    pub(super) fn computes(&mut self, call: &Call, out: Type) {
        let of = if self.is_wrong_now(call) && self.wrong_ones(call) {
            self.refused(call)
        } else if matches!(call.what, What::OfFloats(Head::Finite)) && self.unknown(&call.args) {
            self.finite_beside_a_hole(call, out)
        } else {
            self.typed_call(call)
        };
        self.becomes(of, out, call.node);
    }

    /// The type of what a call gives is known before its arguments are: each gives a number, a vector or
    /// a time.
    pub(super) fn result(&mut self, call: &Call, out: Type) {
        let given = self.types.now(out);
        if self.types.is_any(given)
            || self.is_computed_with(given)
            || self.is_given_by_a_sign(call, given)
        {
            return;
        }
        let args: Vec<Type> = call.args.iter().map(|&(of, _)| of).collect();
        self.give_up(&args);
        let own = self.types.var(self.line(call.node));
        let (_, dropped) = self.against(own, out, call.node);
        self.give_up(&dropped);
    }

    /// Whether a number, a vector, a time or a sound is of this type.
    fn is_computed_with(&self, of: Type) -> bool {
        match self.types.name(of) {
            Some(Name::Option | Name::Layout) => false,
            Some(Name::Civil(of)) => of.is_computed_with(),
            _ => self.types.is_number(of) || self.is_of_the_library(of),
        }
    }

    /// Whether the library gives the type.
    fn is_of_the_library(&self, of: Type) -> bool {
        matches!(
            self.types.name(of),
            Some(
                Name::Vector(_)
                    | Name::ShowTime
                    | Name::Duration
                    | Name::Civil(_)
                    | Name::Audio
                    | Name::Layout
                    | Name::Option
            )
        )
    }

    /// The arguments that a call may not have where they stand, whatever stands beside them.
    pub(super) fn not_there(&mut self, call: &Call) -> Vec<usize> {
        let is_wrong = |&k: &usize| {
            let of = call.args[k].0;
            !self.types.is_any(of) && !self.types.is_plain(of) && !self.takes(call, k)
        };
        (0..call.args.len()).filter(is_wrong).collect()
    }

    /// Whether a call may have the type of its argument `k` there.
    fn takes(&mut self, call: &Call, k: usize) -> bool {
        let of = call.args[k].0;
        match call.what {
            What::Pair(..) => self.is_computed_with(of) || self.is_in_a_sign(call, k),
            What::Bounds(_) => self.is_computed_with(of),
            What::Negation | What::One(_) | What::Seconds => true,
            // FINITE-04, and NUM-08 for a number that nothing has fixed. The others say what is wrong once their argument
            // is known.
            What::OfFloats(head) => {
                let is_open = || self.types.now(of) != INT && self.types.is_number(of);
                head != Head::Finite || self.is_of_floats(of) || is_open()
            }
            What::Whole(head) => match self.types.name(of) {
                // LIB-36; over an `IVec2` a `length` would be the root of an `Int` (LIB-37).
                Some(Name::Vector(of)) => of.is_a_vector() && !(of.of_int && head != Head::Dot),
                _ => false,
            },
            What::Vector(vector) => match self.types.name(of) {
                None => true,
                Some(Name::Vector(part)) => is_a_part(part, vector),
                Some(_) => self.types.now(of) == component(vector),
            },
            What::Cycle => match self.types.name(of) {
                Some(Name::Duration) => true,
                Some(Name::ShowTime) => k == 0, // TIME-19
                _ => false,
            },
            What::Pan => {
                let is_a_sample = self.types.vector(of) == Some(Vector::STEREO);
                is_a_sample || self.types.is_number(of) || self.types.now(of) == AUDIO
            }
        }
    }

    /// A number is wrong only at the end, for a literal that nothing fixes becomes an `Int` there
    /// (NUM-08).
    pub(super) fn is_wrong_now(&mut self, call: &Call) -> bool {
        let wrong = self.not_there(call);
        wrong.iter().any(|&k| !self.types.is_number(call.args[k].0))
    }

    /// Whether there are such arguments: each is a finding.
    pub(super) fn wrong_ones(&mut self, call: &Call) -> bool {
        let wrong = self.not_there(call);
        for &k in &wrong {
            self.mismatched(call.args[k]);
        }
        !wrong.is_empty()
    }

    fn refused(&mut self, call: &Call) -> Type {
        let args: Vec<Type> = call.args.iter().map(|&(of, _)| of).collect();
        self.give_up(&args);
        match call.what {
            What::One(head) | What::Whole(head) | What::OfFloats(head) => {
                self.gives(Op::Library(head))
            }
            What::Vector(vector) => self.types.atom(Name::Vector(vector)),
            What::Cycle => FLOAT,
            _ => ANY,
        }
    }

    /// A name of the library takes no value of this type: `E-TYP-09`, over a collection `E-TYP-06`
    /// (COLL-03).
    pub(super) fn mismatched(&mut self, (of, node): (Type, usize)) {
        let (line, _) = self.blamed(node, MISFIT);
        let code = self.mismatch(FLOAT, of, MISFIT);
        self.report(code, line);
        self.give_up(&[of]); // TYPE-20
    }

    /// The type of a call none of whose arguments is one that nothing has fixed.
    pub(super) fn typed_call(&mut self, call: &Call) -> Type {
        let has_a_hole = match call.what {
            What::Vector(_) | What::Cycle => self.has_any_type(&call.args),
            _ => self.unknown(&call.args),
        };
        if !has_a_hole && let Some(own) = self.own_call(call) {
            return own;
        }
        match call.what {
            What::Pan => self.panned(call),
            What::Pair(..) if has_a_hole => ANY,
            What::Pair(op, _) => self.pair(call, op),
            What::Negation => self.negation(call),
            What::Vector(vector) => self.built(call, vector),
            What::Cycle => {
                self.wrong_ones(call);
                FLOAT
            }
            _ if has_a_hole => ANY,
            What::Bounds(_) => self.in_bounds(call),
            What::Whole(head) => self.over_vectors(call, head),
            What::One(head) => self.of_one(call, head),
            What::OfFloats(_) => self.over_floats(call),
            What::Seconds => self.in_seconds(call),
        }
    }

    /// Two numbers are of one type (NUM-05); where a type of the library stands, the table of the library
    /// says what holds.
    fn pair(&mut self, call: &Call, op: Op) -> Type {
        let [a, b] = call.args[..] else {
            unreachable!("a pair")
        };
        if self.is_of_the_library(a.0) || self.is_of_the_library(b.0) {
            // STEREO-58: a sample is no texel.
            if [a, b]
                .iter()
                .any(|&(of, _)| self.types.vector(of) == Some(Vector::STEREO))
            {
                self.no_raster_beside(call.node);
            }
            // FILE-20: or sounds.
            return match self.pair_of_sounds(call.node, op, [a, b]) {
                Some(of) => of,
                None => self.in_the_table(a, b, Some(op)),
            };
        }
        let mut fit = true;
        for (of, node) in [a, b] {
            let number = self.types.number(self.line(call.node));
            fit &= self.expect(number, of, node, MISFIT);
        }
        if !fit {
            self.give_up(&[a.0, b.0]);
            return ANY;
        }
        self.expect(a.0, b.0, b.1, MISFIT);
        a.0 // TYPE-31
    }

    /// Two vectors of one type, or a number beside one, whose type is that of its components (LIB-34); and
    /// with `+` and `-` two times (TIME-05, TIME-15, TIME-16, TIME-29).
    fn in_the_table(&mut self, a: (Type, usize), b: (Type, usize), op: Option<Op>) -> Type {
        let (x, y) = (self.types.now(a.0), self.types.now(b.0));
        if let Some(vector) = self.types.vector(x).or(self.types.vector(y)) {
            if x == y {
                return x;
            }
            let (whole, number) = match self.types.vector(x) {
                Some(_) => (x, b),
                None => (y, a),
            };
            if self.types.is_number(number.0) {
                self.expect(component(vector), number.0, number.1, MISFIT);
                return whole;
            }
        }
        match (op, x, y) {
            (Some(Op::Subtract), SHOW_TIME, SHOW_TIME) => return DURATION,
            (Some(Op::Add | Op::Subtract), SHOW_TIME | DURATION, DURATION) => return x,
            (Some(Op::Add), DURATION, SHOW_TIME) => return SHOW_TIME,
            // TIME-29, TIME-31, TIME-32.
            (Some(Op::Subtract), WALL_TIME, WALL_TIME) => return DURATION,
            (Some(Op::Subtract), TIME_OF_DAY, TIME_OF_DAY) => return DURATION,
            (Some(Op::Add | Op::Subtract), WALL_TIME, DURATION) => return WALL_TIME,
            (Some(Op::Add), DURATION, WALL_TIME) => return WALL_TIME,
            _ => {}
        }
        let mut wrong = false;
        for of in [a, b] {
            if !self.is_computed_with(of.0) {
                self.mismatched(of);
                wrong = true;
            }
        }
        if !wrong {
            // Each may stand there, but not the two together: the later (TYPE-27).
            let (line, _) = self.blamed(b.1, MISFIT);
            self.report(MISFIT, line);
        }
        ANY
    }

    /// `(- x)` over a number, a vector or a `Duration` (LIB-07, TIME-05).
    fn negation(&mut self, call: &Call) -> Type {
        let (of, node) = call.args[0];
        match self.types.name(of) {
            Some(Name::Vector(_) | Name::Duration) => self.types.now(of),
            Some(Name::ShowTime | Name::Civil(_) | Name::Option) => {
                self.mismatched((of, node));
                ANY
            }
            _ if self.types.is_any(of) => self.types.now(of),
            _ => {
                let number = self.types.number(self.line(call.node));
                match self.expect(number, of, node, MISFIT) {
                    true => of,
                    false => ANY,
                }
            }
        }
    }

    /// A call of a name of the library that takes so many arguments.
    fn of_the_library(&mut self, id: usize, head: Head, args: Vec<(Type, usize)>) -> Type {
        let op = Op::Library(head);
        if let Some(wanted) = self.wanted(head, args.len()) {
            // Where one is any already, `over` gives any, too; where one is wrong, it gives a colour.
            let is_known = match head {
                Head::Over => !self.has_any_type(&args),
                _ => !self.unknown(&args),
            };
            for (want, &arg) in wanted.into_iter().zip(&args) {
                self.each_is(want, &[arg]);
            }
            return match head {
                Head::Over if is_known => self.gives(op),
                _ => self.always(op, &args),
            };
        }
        let is_whole = matches!(
            head,
            Head::Dot | Head::Length | Head::Distance | Head::Normalize
        );
        let is_of_floats = matches!(head, Head::IsNan | Head::IsFinite | Head::Finite);
        if self.unknown(&args) {
            return match is_whole || is_of_floats {
                true => self.always(op, &args),
                false => ANY,
            };
        }
        if is_whole || is_of_floats {
            let what = match is_whole {
                true => What::Whole(head),
                false => What::OfFloats(head),
            };
            let of = self.computed(Call {
                node: id,
                what,
                args,
            });
            return match self.gives(op) {
                ANY => of,
                known => known,
            };
        }
        match (head, &args[..]) {
            (Head::Greater | Head::AtMost | Head::AtLeast, &[a, b]) => {
                if let Some(of) = self.alike(a, b) {
                    self.soon(Later::Ordering { of, node: id });
                    if head != Head::Greater {
                        self.soon(Later::Equality { of, node: id });
                    }
                }
                BOOL
            }
            // MATH-26.
            (Head::NotEqual, &[a, b]) => {
                if let Some(of) = self.alike(a, b) {
                    self.soon(Later::Equality { of, node: id });
                }
                BOOL
            }
            // POSE-08, POSE-09.
            (Head::Place, &[pose, v]) => {
                let want = self.spatial(Spatial::Pose);
                self.each_is(want, &[pose]);
                self.computed(Call {
                    node: id,
                    what: What::Whole(head),
                    args: vec![v],
                })
            }
            // MATH-24.
            (Head::LimitLength, &[v, most]) => {
                self.each_is(FLOAT, &[most]);
                self.computed(Call {
                    node: id,
                    what: What::Whole(head),
                    args: vec![v],
                })
            }
            (Head::Min | Head::Max | Head::Clamp, _) => self.number_or_vector(Call {
                node: id,
                what: What::Bounds(head),
                args,
            }),
            _ => {
                let call = Call {
                    node: id,
                    what: What::One(head),
                    args,
                };
                // Any other takes one type alone, and the call fixes it (TYPE-02).
                match is_per_component(head) {
                    true => self.computed(call),
                    false => self.typed_call(&call),
                }
            }
        }
    }

    /// `min`, `max` and `clamp` make the types of their arguments one, but beside a vector a number may stand (LIB-34):
    /// with a vector there, the call waits for all of them. One that nothing has fixed may still become a vector: beside
    /// numbers and others like it the call waits until a vector is there or none can come.
    fn number_or_vector(&mut self, call: Call) -> Type {
        if call
            .args
            .iter()
            .any(|&(of, _)| self.types.vector(of).is_some())
        {
            return self.computed(call);
        }
        if !self.may_become_a_vector(&call) {
            return self.typed_call(&call);
        }
        let out = self.types.valued(self.line(call.node));
        self.computed.push((call.clone(), out, false));
        self.soon(Later::NumberOrVector { call, out });
        out
    }

    fn may_become_a_vector(&self, call: &Call) -> bool {
        let is_plain = |&(of, _): &(Type, usize)| self.types.is_plain(of);
        let mut args = call.args.iter();
        call.args.iter().any(is_plain)
            && args.all(|arg| is_plain(arg) || self.types.is_number(arg.0))
    }

    /// The types that such a call waits for: none where a vector is there or none can come, for an argument or the
    /// result is known to be something else.
    pub(super) fn waits_for_a_vector(&mut self, call: &Call, out: Type) -> Vec<u32> {
        let is_another = !self.types.is_plain(out) && self.types.vector(out).is_none();
        if is_another || !self.may_become_a_vector(call) {
            return Vec::new();
        }
        let open = call.args.iter().map(|&(of, _)| of).chain([out]);
        open.filter_map(|of| self.types.root(of)).collect()
    }

    pub(super) fn is_a_vector_there(&mut self, call: Call, out: Type) {
        let node = call.node;
        let mut args = call.args.iter();
        let is_beside_a_number = args.any(|&(of, _)| self.types.is_number(of));
        let of = if is_beside_a_number && self.wrong_ones(&call) {
            self.refused(&call)
        } else if call
            .args
            .iter()
            .any(|&(of, _)| self.types.vector(of).is_some())
        {
            self.computed(call)
        } else {
            // One that has become any type by now makes no difference to the others, unlike one that had it before.
            self.in_bounds(&call)
        };
        // Else its place has a finding, and what is wrong with the arguments is one of its own (TYPE-25).
        if !self.types.is_any(out) {
            self.becomes(of, out, node);
        }
    }

    /// The type of such a call; `(clamp x lo hi)` is `(min (max x lo) hi)` (LIB-16).
    fn in_bounds(&mut self, call: &Call) -> Type {
        let node = call.node;
        match call.args[..] {
            [x, lo, hi] => {
                let larger = self.smaller_or_larger(node, x, lo);
                self.smaller_or_larger(node, (larger, node), hi)
            }
            [a, b] => self.smaller_or_larger(node, a, b),
            _ => unreachable!("two or three"),
        }
    }

    /// Two values of one type that have `<` (LIB-14, LIB-15), per component over vectors (LIB-33).
    fn smaller_or_larger(&mut self, node: usize, a: (Type, usize), b: (Type, usize)) -> Type {
        if [a, b]
            .iter()
            .all(|&(of, _)| self.types.vector(of).is_none())
        {
            return self.ordered(node, a, b);
        }
        if self.unknown(&[a, b]) {
            return ANY;
        }
        self.in_the_table(a, b, None)
    }

    /// Two values of one type that have `<`: the type of the smaller or larger one.
    fn ordered(&mut self, id: usize, a: (Type, usize), b: (Type, usize)) -> Type {
        if self.alike(a, b).is_none() {
            return match self.types.is_number(a.0) && self.types.is_number(b.0) {
                true => a.0,
                false => ANY,
            };
        }
        self.soon(Later::Ordering { of: a.0, node: id });
        // Of two functions, which have their finding, neither is smaller (TYPE-30).
        match self.types.is_function(a.0) {
            true => ANY,
            false => a.0,
        }
    }

    /// A name over one number, or per component over a vector (LIB-17 to LIB-28, LIB-33).
    fn of_one(&mut self, call: &Call, head: Head) -> Type {
        let (of, node) = call.args[0];
        if let Some(vector) = self.types.vector(of).filter(|_| is_per_component(head)) {
            if !(head == Head::Abs || self.types.fits(FLOAT, component(vector))) {
                self.mismatched((component(vector), node));
            }
            return self.types.now(of);
        }
        if self.is_of_the_library(of) {
            self.mismatched((of, node));
            return self.gives(Op::Library(head));
        }
        let want = match head {
            Head::Abs => self.types.number(self.line(call.node)),
            Head::Float => INT,
            _ => FLOAT,
        };
        let fits = self.expect(want, of, node, MISFIT);
        match head {
            Head::Abs if fits => of,
            Head::Sqrt | Head::Floor | Head::Ceil | Head::Round | Head::Fract if fits => FLOAT,
            _ => self.gives(Op::Library(head)),
        }
    }

    /// Whether this is a `Float`, or a vector or a colour of them (FINITE-04).
    fn is_of_floats(&self, of: Type) -> bool {
        match self.types.name(of) {
            Some(Name::Vector(of)) => !of.of_int,
            _ => self.types.now(of) == FLOAT,
        }
    }

    /// `is-nan` and `finite?` over one value, and `finite` over two of one type: its type (FINITE-04).
    fn over_floats(&mut self, call: &Call) -> Type {
        let (of, node) = call.args[0];
        if let [a, b] = call.args[..]
            && self.alike(a, b).is_none()
        {
            return ANY;
        }
        if self.is_of_floats(of) {
            return self.types.now(of);
        }
        if self.is_of_the_library(of) {
            self.mismatched((of, node));
            return ANY;
        }
        match self.expect(FLOAT, of, node, MISFIT) {
            true => FLOAT,
            false => ANY,
        }
    }

    /// `finite` where a hole leaves open what one of its arguments is, or both: what it gives has the type of the other one,
    /// or that of what stands in the hole, so a `Float`, a vector or a colour of them and never anything else (FINITE-04,
    /// TYPE-35).
    fn finite_beside_a_hole(&mut self, call: &Call, out: Type) -> Type {
        let first = call.args[0].0;
        if !self.types.is_any(first) {
            return self.types.now(first);
        }
        let mut args = call.args.iter().map(|&(of, _)| of);
        let of = match args.find(|&of| !self.types.is_any(of)) {
            Some(other) => self.types.now(other),
            None if self.leaves_only_a_float(out) => FLOAT,
            None => ANY,
        };
        if of == FLOAT || self.fault == Some(Fault::TakesFloats) {
            return FLOAT;
        }
        self.felt.entry(Fault::TakesFloats).or_default();
        of
    }

    /// Whether the use of what `finite` gives leaves only a `Float` for it: it is known, and no vector or colour of them.
    fn leaves_only_a_float(&self, out: Type) -> bool {
        let is_open = self.types.is_any(out) || self.types.is_plain(out);
        self.types.now(out) == FLOAT || !is_open && !self.is_of_floats(out)
    }

    /// `dot`, `length`, `distance` and `normalize` over vectors, two of one type (LIB-36 to LIB-39), and
    /// `limit-length`, `fbm` and `place` over one (MATH-24, MATH-38, POSE-08).
    fn over_vectors(&mut self, call: &Call, head: Head) -> Type {
        let is_wrong = self.wrong_ones(call);
        if head == Head::Place {
            return self.gives(Op::Library(head));
        }
        if is_wrong {
            return ANY;
        }
        if let [a, b] = call.args[..] {
            self.alike(a, b);
        }
        let of = self.types.now(call.args[0].0);
        match head {
            Head::Dot => component(self.types.vector(of).expect("each is a vector")),
            Head::Normalize | Head::LimitLength => of,
            _ => FLOAT,
        }
    }

    /// A call of `vec2`, `vec3`, `ivec2` or `ivec3`.
    pub(super) fn vector(&mut self, id: usize, of: Vector, parts: &[usize]) -> Type {
        let whole = self.given(parts);
        let args = self.seen_as_texels(&whole);
        let of = if args.is_empty() {
            self.miscalled(id, parts);
            self.types.atom(Name::Vector(of))
        } else if self.unknown(&args) {
            ANY
        } else {
            self.computed(Call {
                node: id,
                what: What::Vector(of),
                args,
            })
        };
        self.of_the_library_per_texel(of, &whole, id)
    }

    /// Numbers and vectors whose components add up to its number, or one number for all (LIB-31). What has any
    /// type may be a vector.
    fn built(&mut self, call: &Call, of: Vector) -> Type {
        let whole = self.types.atom(Name::Vector(of));
        let counts = call.args.iter().map(|&(part, _)| {
            let part = self.types.vector(part);
            part.filter(|&part| is_a_part(part, of))
                .map(|part| part.count)
        });
        let counts: Vec<Option<usize>> = counts.collect();
        let count: usize = counts.iter().map(|count| count.unwrap_or(1)).sum();
        let may_be_more = self.has_any_type(&call.args) && count < of.count;
        if count != of.count && !(counts.len() == 1 && count == 1) && !may_be_more {
            let args: Vec<usize> = call.args.iter().map(|&(_, node)| node).collect();
            self.miscalled(call.node, &args);
            return whole;
        }
        for (&(part, node), count) in call.args.iter().zip(counts) {
            if count.is_none() {
                self.expect(component(of), part, node, MISFIT);
            }
        }
        whole
    }

    /// `seconds` over a time gives a `Float`, over a number a `Duration` (TIME-09, TIME-10).
    fn in_seconds(&mut self, call: &Call) -> Type {
        let (of, node) = call.args[0];
        match self.types.now(of) {
            SHOW_TIME | DURATION => FLOAT,
            of if self.types.is_number(of) => DURATION,
            of => {
                self.mismatched((of, node));
                ANY
            }
        }
    }

    /// A call of `seconds` or `cycle`.
    pub(super) fn timed(&mut self, id: usize, timed: crate::time::Timed) -> Type {
        use crate::time::Timed;
        let nodes = self.args(id);
        let args = self.given(nodes);
        let (what, always) = match timed {
            Timed::Seconds => (What::Seconds, ANY),
            Timed::Cycle => (What::Cycle, FLOAT),
        };
        if args.len() != timed.takes() {
            self.miscalled(id, nodes);
            return if self.has_a_hole(&args) { ANY } else { always };
        }
        if self.unknown(&args) {
            return ANY;
        }
        self.computed(Call {
            node: id,
            what,
            args,
        })
    }
}

/// Whether the name computes per component over a vector (LIB-33); each of the others over one value takes one type.
fn is_per_component(head: Head) -> bool {
    matches!(
        head,
        Head::Abs | Head::Sqrt | Head::Floor | Head::Ceil | Head::Round | Head::Fract
    )
}

/// Whether the components of the one may stand in the other where it is built (LIB-31).
fn is_a_part(part: Vector, of: Vector) -> bool {
    part.of_int == of.of_int && part.is_a_vector()
}

/// The type of the components of a vector.
fn component(of: Vector) -> Type {
    if of.of_int { INT } else { FLOAT }
}
