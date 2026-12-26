//! What the names of the library give that go over all the components of a vector: `dot`, `cross`, `length`,
//! `distance` and `normalize`; and the colours that `rgb` and `rgba` build (`73-library`, `79-poses`). What
//! the operators give component by component is in `compute/operators.rs`.
//!
//! A vector and a colour are records of their components, so each step here runs over the values of one
//! component in a row. In a kernel each component has steps of its own.

use super::held::{Held, What};
use super::kernel::Builder;
use super::operators::zip;
use crate::arithmetic;
use crate::column::Data;
use crate::kernel::{Scalar, Step};
use crate::library::{Head, Vector};
use crate::op::Op;
use crate::row::Row;

/// What such a name gives, lane by lane; a lane that does not compute keeps a value of no meaning.
pub(super) fn over_all(head: Head, args: &[&Data], lanes: usize) -> Data {
    let (of, components) = match (head, args) {
        (Head::Dot, [a, b]) => return dot(a.fields(), b.fields()),
        (Head::Length, [v]) => return Data::Float(length(v.fields())),
        // LIB-38: the length of the difference.
        (Head::Distance, [a, b]) => {
            let between = a.fields().iter().zip(b.fields());
            let between: Vec<Data> = between.map(|(a, b)| over(Op::Subtract, a, b)).collect();
            return Data::Float(length(&between));
        }
        (Head::Cross, [a, b]) => (Vector::VEC3, cross(a.fields(), b.fields())),
        (Head::Normalize, [v]) => {
            let of = Vector {
                of_int: false,
                count: v.fields().len(),
            };
            (of, normalized(v.fields()))
        }
        // LIB-41, RASTER-53.
        (Head::Rgb, [r, g, b]) => {
            let opaque = Data::Float(Row::all(1.0, lanes));
            (
                Vector::COLOR,
                [r, g, b, &&opaque].map(|&of| of.clone()).to_vec(),
            )
        }
        (Head::Rgba, [r, g, b, a]) => {
            let mut channels = [r, g, b].map(|of| over(Op::Multiply, of, a)).to_vec();
            channels.push(Data::clone(a));
            (Vector::COLOR, channels)
        }
        // LETTER-15.
        (Head::Extent, [Data::Layout(texts)]) => {
            let side = |k: usize| Data::Float(texts.iter().map(|text| text.extent[k]).collect());
            (Vector::VEC2, vec![side(0), side(1)])
        }
        // DRAW-05: what lies above, and of what lies below as much as shows through, each step rounded.
        (Head::Over, [below, above]) => {
            let (below, above) = (below.fields(), above.fields());
            let opaque = Data::Float(Row::all(1.0, lanes));
            let through = over(Op::Subtract, &opaque, &above[above.len() - 1]);
            let mixed = below
                .iter()
                .zip(above)
                .map(|(below, above)| over(Op::Add, above, &over(Op::Multiply, below, &through)));
            (Vector::COLOR, mixed.collect())
        }
        _ => unreachable!("the checker gives each of these names its arguments"),
    };
    Data::record(&of.names(), components, lanes)
}

/// `+`, `-` or `*` over the values of two components.
fn over(op: Op, a: &Data, b: &Data) -> Data {
    match (a, b) {
        (Data::Int(a), Data::Int(b)) => Data::Int(zip(
            a,
            b,
            match op {
                Op::Add => arithmetic::add,
                Op::Subtract => arithmetic::subtract,
                _ => arithmetic::multiply,
            },
        )),
        (Data::Float(a), Data::Float(b)) => Data::Float(zip(
            a,
            b,
            match op {
                Op::Add => |a: f32, b: f32| a + b,
                Op::Subtract => |a: f32, b: f32| a - b,
                _ => |a: f32, b: f32| a * b,
            },
        )),
        _ => unreachable!("the checker gives the components one type"),
    }
}

/// The sum of the products, from the first component on, each step rounded (LIB-36).
fn dot(a: &[Data], b: &[Data]) -> Data {
    let products = a.iter().zip(b).map(|(a, b)| over(Op::Multiply, a, b));
    let sum = products.reduce(|so_far, next| over(Op::Add, &so_far, &next));
    sum.expect("a vector has components")
}

/// The root of the `dot` with itself (LIB-37).
fn length(v: &[Data]) -> Row<f32> {
    match dot(v, v) {
        Data::Float(squares) => squares.iter().copied().map(f32::sqrt).collect(),
        _ => unreachable!("the checker gives length only vectors of Float"),
    }
}

/// Each component divided by the length (LIB-39). Where that is not finite, no component is: the quotient
/// alone would come back into the finite numbers, and no rule says what the program gives.
fn normalized(v: &[Data]) -> Vec<Data> {
    let length = length(v);
    let divided = |x: f32, n: f32| if n.is_finite() { x / n } else { f32::NAN };
    let components = v.iter().map(|component| match component {
        Data::Float(values) => Data::Float(zip(values, &length, divided)),
        _ => unreachable!("the checker gives normalize only vectors of Float"),
    });
    components.collect()
}

/// Which components the products of a component of `cross` have, each product and each difference rounded
/// (POSE-01).
const CROSS: [[usize; 2]; 3] = [[1, 2], [2, 0], [0, 1]];

fn cross(a: &[Data], b: &[Data]) -> Vec<Data> {
    let of = |[j, k]: [usize; 2]| {
        let (first, second) = (
            over(Op::Multiply, &a[j], &b[k]),
            over(Op::Multiply, &a[k], &b[j]),
        );
        over(Op::Subtract, &first, &second)
    };
    CROSS.map(of).to_vec()
}

impl Builder<'_, '_, '_, '_> {
    /// What such a name gives in a kernel.
    pub(super) fn over_all(&mut self, head: Head, args: &[Held]) -> Result<Held, &'static str> {
        match (head, args) {
            (Head::Dot, [a, b]) => self.dot(a, b),
            (Head::Length, [v]) => self.length(v),
            (Head::Distance, _) => {
                let between = self.operator(Op::Subtract, args)?;
                self.length(&between)
            }
            (Head::Normalize, [v]) => {
                let length = self.length(v)?;
                self.operator(Op::Divide, &[v.clone(), length])
            }
            (Head::Cross, [a, b]) => {
                let (a, b) = (parts(a), parts(b));
                let mut components = Vec::new();
                for [j, k] in CROSS {
                    let first = self.operator(Op::Multiply, &[a[j].clone(), b[k].clone()])?;
                    let second = self.operator(Op::Multiply, &[a[k].clone(), b[j].clone()])?;
                    components.push(self.operator(Op::Subtract, &[first, second])?);
                }
                self.record(Vector::VEC3.names(), components)
            }
            (Head::Rgba, [.., a]) => {
                let mut channels = args.to_vec();
                for channel in &mut channels[..3] {
                    *channel = self.operator(Op::Multiply, &[channel.clone(), a.clone()])?;
                }
                self.record(Vector::COLOR.names(), channels)
            }
            (Head::Over, [below, above]) => {
                let (below, above) = (parts(below), parts(above));
                let opaque = self.value(Step::Literal(Scalar::Float(1.0)))?;
                let through =
                    self.operator(Op::Subtract, &[opaque, above[above.len() - 1].clone()])?;
                let mut channels = Vec::new();
                for (below, above) in below.iter().zip(above) {
                    let shows = self.operator(Op::Multiply, &[below.clone(), through.clone()])?;
                    channels.push(self.operator(Op::Add, &[above.clone(), shows])?);
                }
                self.record(Vector::COLOR.names(), channels)
            }
            _ => {
                let mut channels = args.to_vec();
                channels.push(self.value(Step::Literal(Scalar::Float(1.0)))?);
                self.record(Vector::COLOR.names(), channels)
            }
        }
    }

    fn dot(&mut self, a: &Held, b: &Held) -> Result<Held, &'static str> {
        let mut products = Vec::new();
        for (a, b) in parts(a).iter().zip(parts(b)) {
            products.push(self.operator(Op::Multiply, &[a.clone(), b.clone()])?);
        }
        self.operator(Op::Add, &products)
    }

    fn length(&mut self, v: &Held) -> Result<Held, &'static str> {
        let square = self.dot(v, v)?;
        self.operator(Op::Library(Head::Sqrt), &[square])
    }
}

/// The components of a vector in a kernel.
fn parts(of: &Held) -> &[Held] {
    match &of.what {
        What::Record(of) => &of.fields,
        _ => unreachable!("the checker gives these names vectors"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LANES: usize = 3;

    fn column(values: [f32; LANES]) -> Data {
        Data::Float(Row::from(&values[..]))
    }

    fn vector(components: &[[f32; LANES]]) -> Data {
        let of = Vector {
            of_int: false,
            count: components.len(),
        };
        let components = components.iter().copied().map(column).collect();
        Data::record(&of.names(), components, LANES)
    }

    fn values(of: &Data) -> &[f32] {
        match of {
            Data::Float(values) => values,
            _ => panic!("no Float"),
        }
    }

    /// The bits of each component in each lane, so that the two zeros differ.
    fn bits(of: &Data) -> Vec<Vec<u32>> {
        let part = |part: &Data| values(part).iter().map(|x| x.to_bits()).collect();
        match of.vector() {
            Some(_) => of.fields().iter().map(part).collect(),
            None => vec![part(of)],
        }
    }

    const A: [[f32; LANES]; 3] = [[1.0, -2.5, 0.1], [-0.0, 7.75, 1.0e8], [0.3, 1.0, -1.0]];
    const B: [[f32; LANES]; 3] = [[2.0, 0.7, 0.2], [0.0, -7.75, 1.0], [3.0, 0.1, 0.9]];

    /// LIB-36: it begins at `x`, and every step is rounded, so the order of the components counts.
    #[test]
    fn a_dot_is_a_sum_from_the_first_component_on() {
        let one = vector(&[[1.0; LANES]; 3]);
        let forth = vector(&[[1.0; LANES], [1.0e8; LANES], [-1.0e8; LANES]]);
        let back = vector(&[[-1.0e8; LANES], [1.0e8; LANES], [1.0; LANES]]);
        let dot = |a, b| bits(&over_all(Head::Dot, &[a, b], LANES));
        assert_ne!(dot(&forth, &one), dot(&back, &one));
        assert_eq!(dot(&forth, &one), dot(&one, &forth));
    }

    /// LIB-37 to LIB-39: a distance is the same both ways and to no vector its length, and what `normalize`
    /// gives points where its argument does.
    #[test]
    fn a_distance_is_the_length_of_the_difference() {
        let (a, b) = (vector(&A), vector(&B));
        let distance = |a, b| bits(&over_all(Head::Distance, &[a, b], LANES));
        assert_eq!(distance(&a, &b), distance(&b, &a));
        let length = over_all(Head::Length, &[&a], LANES);
        assert_eq!(distance(&a, &vector(&[[0.0; LANES]; 3])), bits(&length));
        let direction = over_all(Head::Normalize, &[&a], LANES);
        for (part, wanted) in direction.fields().iter().zip(a.fields()) {
            let scaled: Row<f32> = zip(values(part), values(&length), |x, n| x * n);
            for (x, y) in scaled.iter().zip(values(wanted)) {
                assert!((x - y).abs() <= y.abs() * 1.0e-6, "{x} {y}");
            }
        }
    }

    /// LIB-39: a length beyond the finite numbers leaves no component that is one, or the engine would give
    /// a value where the model gives none.
    #[test]
    fn no_vector_without_a_finite_length_has_a_direction() {
        for x in [1.0e30, 0.0] {
            let v = vector(&[[x; LANES], [0.0; LANES]]);
            for component in over_all(Head::Normalize, &[&v], LANES).fields() {
                assert!(values(component).iter().all(|x| !x.is_finite()));
            }
        }
    }

    /// POSE-01: it stands upright on both, and the other way round it is its negative.
    #[test]
    fn a_cross_product_stands_upright() {
        let (a, b) = (vector(&A), vector(&B));
        let there = over_all(Head::Cross, &[&a, &b], LANES);
        let back = over_all(Head::Cross, &[&b, &a], LANES);
        for (there, back) in there.fields().iter().zip(back.fields()) {
            for (x, y) in values(there).iter().zip(values(back)) {
                assert!(*x == -*y, "{x} {y}");
            }
        }
        for v in [&a, &b] {
            let length = |of| over_all(Head::Length, &[of], LANES);
            let (all, v_long) = (length(&there), length(v));
            let on_it = over_all(Head::Dot, &[&there, v], LANES);
            for (k, x) in values(&on_it).iter().enumerate() {
                let most = values(&all)[k] * values(&v_long)[k];
                assert!(x.abs() <= most * 1.0e-5, "{x} {most}");
            }
        }
    }

    /// LIB-41, LIB-42, RASTER-53: `rgb` is opaque and keeps its channels; `rgba` multiplies them with its last
    /// one, and that is no other than `rgb` where it is 1.
    #[test]
    fn a_colour_holds_its_channels_multiplied() {
        let [r, g, b] = A.map(column);
        let opaque = over_all(Head::Rgb, &[&r, &g, &b], LANES);
        let rgba = |a: f32| over_all(Head::Rgba, &[&r, &g, &b, &column([a; LANES])], LANES);
        assert_eq!(bits(&opaque)[..3], bits(&vector(&A)));
        assert_eq!(bits(&opaque), bits(&rgba(1.0)));
        for (half, whole) in rgba(0.5).fields().iter().zip(opaque.fields()) {
            let halves: Row<f32> = zip(values(whole), &[2.0; LANES], |x, n| x / n);
            assert_eq!(values(half), &halves[..]);
        }
    }
}
