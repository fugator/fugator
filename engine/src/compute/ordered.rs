//! `<` in a kernel, and what stands for it, over records, enums and what no kernel computes with, such as texts
//! (IFACE-21 to IFACE-24, LIB-11 to LIB-16).

use super::held::{Case, Held, What};
use super::kernel::{Builder, NO_KERNEL};
use crate::column::{Data, Of};
use crate::kernel::{Scalar, Step};
use crate::library::Head;
use crate::op::Op;

/// The steps that say whether the first of two values stands before the second one, and whether the second one
/// stands before the first.
#[derive(Clone, Copy)]
struct Order {
    less: usize,
    greater: usize,
}

impl Builder<'_, '_, '_, '_> {
    /// What an operator gives that asks for the order of these values; none where it asks for none of them, or
    /// compares numbers or the components of a vector (LIB-33).
    pub(super) fn ordered(&mut self, op: Op, args: &[Held]) -> Result<Option<Held>, &'static str> {
        let is_one = match args.first().map(|first| &first.what) {
            Some(What::Record(of)) => of.names.of != Of::Vector,
            Some(What::Case(_)) => true,
            _ => false,
        };
        let held = match (op, args) {
            _ if !is_one => return Ok(None),
            (Op::Less, [a, b]) => Held::of_step(self.order(a, b)?.less),
            // LIB-11 to LIB-13. Beside NaN neither value may stand before the other, and they are not equal.
            (Op::Library(Head::Greater), [a, b]) => Held::of_step(self.order(a, b)?.greater),
            (Op::Library(Head::AtMost), [a, b]) => {
                let less = self.order(a, b)?.less;
                self.or_equal(less, args)?
            }
            (Op::Library(Head::AtLeast), [a, b]) => {
                let greater = self.order(a, b)?.greater;
                self.or_equal(greater, args)?
            }
            (Op::Library(Head::Min), [a, b]) => self.smaller(a, b)?,
            (Op::Library(Head::Max), [a, b]) => self.larger(a, b)?,
            // LIB-16.
            (Op::Library(Head::Clamp), [x, low, high]) => {
                let larger = self.larger(x, low)?;
                self.smaller(&larger, high)?
            }
            _ => return Ok(None),
        };
        self.with(held, args.iter().filter_map(|arg| arg.step))
            .map(Some)
    }

    /// Whether this holds or the two values are equal.
    fn or_equal(&mut self, stands: usize, args: &[Held]) -> Result<Held, &'static str> {
        let equal = self.operator(Op::Equal, args)?;
        let either = Op::Library(Head::Or);
        match equal.step {
            Some(equal) => self
                .push(Step::Call(either, vec![stands, equal]))
                .map(Held::of_step),
            None => Ok(equal),
        }
    }

    /// LIB-14: the first one where neither stands before the other.
    fn smaller(&mut self, a: &Held, b: &Held) -> Result<Held, &'static str> {
        let greater = self.order(a, b)?.greater;
        self.either(greater, b, a)
    }

    /// LIB-15: the first one where neither stands before the other.
    fn larger(&mut self, a: &Held, b: &Held) -> Result<Held, &'static str> {
        let less = self.order(a, b)?.less;
        self.either(less, b, a)
    }

    fn order(&mut self, a: &Held, b: &Held) -> Result<Order, &'static str> {
        self.more_parts(1)?;
        if let Some([a, b]) = self.both_in_words(a, b)? {
            return self.order(&a, &b);
        }
        if let (Some(less), Some(greater)) = (self.is_before(a, b)?, self.is_before(b, a)?) {
            return Ok(Order { less, greater });
        }
        match (&a.what, &b.what) {
            // As for `=`, nothing reads what comes of it.
            (What::Unknown, _) | (_, What::Unknown) => Ok(Order {
                less: 0,
                greater: 0,
            }),
            (What::Value, What::Value) => {
                let [a, b] = [a, b].map(|of| of.step.expect("a value has a step"));
                self.order_of(a, b)
            }
            _ if a.is_the_same() && b.is_the_same() => {
                let of = [a.clone(), b.clone()];
                let order = self.computed_before(&of, &mut |_, of| {
                    let order = of[0].order(of[1], 1);
                    Ok(Data::Int(order.into_iter().map(|of| of as i32).collect()))
                })?;
                let order = self.number(&order)?;
                let equal = self.push(Step::Literal(Scalar::Int(0)))?;
                self.order_of(order, equal)
            }
            // IFACE-23.
            (What::Record(a), What::Record(b)) => self.order_of_all(&a.fields, &b.fields),
            (What::Case(a), What::Case(b)) => self.order_of_cases(a, b),
            _ => Err(NO_KERNEL),
        }
    }

    /// The order of two numbers of one type.
    fn order_of(&mut self, a: usize, b: usize) -> Result<Order, &'static str> {
        Ok(Order {
            less: self.push(Step::Call(Op::Less, vec![a, b]))?,
            greater: self.push(Step::Call(Op::Less, vec![b, a]))?,
        })
    }

    /// The order by the first of these parts in which one stands before the other.
    fn order_of_all(&mut self, a: &[Held], b: &[Held]) -> Result<Order, &'static str> {
        let parts = a.iter().zip(b).map(|(a, b)| self.order(a, b));
        let parts: Vec<Order> = parts.collect::<Result<_, _>>()?;
        let mut parts = parts.into_iter().rev();
        let Some(last) = parts.next() else {
            return self.no_order();
        };
        parts.try_fold(last, |behind, first| self.order_before(first, behind))
    }

    /// The first order, and the second one where the first tells nothing apart. What only the second one needs is
    /// computed only there (IF-02).
    fn order_before(&mut self, first: Order, second: Order) -> Result<Order, &'static str> {
        let [no, yes] = [false, true].map(|of| Step::Literal(Scalar::Bool(of)));
        let [no, yes] = [self.push(no)?, self.push(yes)?];
        let mut of = |[here, there]: [usize; 2], behind: usize| {
            let behind = self.push(Step::If(there, no, behind))?;
            self.push(Step::If(here, yes, behind))
        };
        Ok(Order {
            less: of([first.less, first.greater], second.less)?,
            greater: of([first.greater, first.less], second.greater)?,
        })
    }

    fn no_order(&mut self) -> Result<Order, &'static str> {
        let no = self.push(Step::Literal(Scalar::Bool(false)))?;
        Ok(Order {
            less: no,
            greater: no,
        })
    }

    /// The order by the numbers of the cases, and in one case by its payload (IFACE-24).
    fn order_of_cases(&mut self, a: &Case, b: &Case) -> Result<Order, &'static str> {
        let cases = self.order_of(a.case, b.case)?;
        let mut within = None;
        for (of, payload) in &a.payloads {
            let Some(other) = b.payload(*of).filter(|_| !payload.is_empty()) else {
                continue;
            };
            let behind = match within {
                Some(within) => within,
                None => self.no_order()?,
            };
            let here = self.is_the_case(a.case, *of)?;
            let order = self.order_of_all(payload, other)?;
            within = Some(Order {
                less: self.push(Step::If(here, order.less, behind.less))?,
                greater: self.push(Step::If(here, order.greater, behind.greater))?,
            });
        }
        match within {
            Some(within) => self.order_before(cases, within),
            None => Ok(cases),
        }
    }
}
