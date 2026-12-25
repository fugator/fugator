//! Operators in a row, without brackets between them. A fault puts another operator into the text, and then all of
//! them bind anew: `a || b || c` with `&&` for the second is `a || (b && c)`, not `(a || b) && c`.

use syn::{BinOp, Expr, ExprBinary};

/// All operators that belong to one row, from the left to the right.
#[derive(Default)]
pub struct Row<'e> {
    pub operators: Vec<&'e ExprBinary>,
    /// For each, the first and the last operand that it joins.
    pub joins: Vec<(usize, usize)>,
    pub operands: Vec<&'e Expr>,
}

impl<'e> Row<'e> {
    /// The row under this operator, which no other of the row stands above.
    pub fn of(top: &'e ExprBinary) -> Row<'e> {
        let mut row = Row::default();
        row.join(top);
        row
    }

    fn join(&mut self, b: &'e ExprBinary) -> (usize, usize) {
        let (first, _) = self.side(&b.left);
        let at = self.operators.len();
        self.operators.push(b);
        self.joins.push((0, 0));
        let (_, last) = self.side(&b.right);
        self.joins[at] = (first, last);
        (first, last)
    }

    fn side(&mut self, e: &'e Expr) -> (usize, usize) {
        match e {
            Expr::Binary(b) if !assigns(&b.op) => self.join(b),
            _ => {
                self.operands.push(e);
                (self.operands.len() - 1, self.operands.len() - 1)
            }
        }
    }

    /// The operator whose part of the row is the smallest that holds that of `at` and stays one part in `other`,
    /// a row of the same length. Outside it the two are alike.
    pub fn around(&self, at: usize, other: &Row) -> usize {
        let (first, last) = self.joins[at];
        (0..self.joins.len())
            .filter(|&k| self.joins[k].0 <= first && last <= self.joins[k].1)
            .filter(|&k| other.joins.contains(&self.joins[k]))
            .min_by_key(|&k| self.joins[k].1 - self.joins[k].0)
            .expect("the whole row is one part in both")
    }
}

/// `+=` and its like stand above every row, and no fault makes one of them another kind of operator.
pub fn assigns(op: &BinOp) -> bool {
    use BinOp::*;
    matches!(
        op,
        AddAssign(_)
            | SubAssign(_)
            | MulAssign(_)
            | DivAssign(_)
            | RemAssign(_)
            | BitXorAssign(_)
            | BitAndAssign(_)
            | BitOrAssign(_)
            | ShlAssign(_)
            | ShrAssign(_)
    )
}
