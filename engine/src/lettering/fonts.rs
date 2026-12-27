//! Which font has the picture for a sign (LETTER-02 to LETTER-05): the one that the program names, else the one that the
//! engine brings along, and where that is none the test font of the model (LETTER-24).

use crate::typeface::{Face, Joined, Measures, Run};

/// The measures of the test font: each sign is a square as high and wide as the size, and with `:digits :natural` the 1
/// is half as wide.
const OF_THE_TEST: Measures = Measures {
    units: 10,
    above: 8,
    below: 2,
    next: 10,
};

/// The fonts of a text.
#[derive(Clone, Debug, Default)]
pub(crate) struct Fonts {
    /// The one that the program names, once it is loaded (LETTER-03).
    named: Option<Face>,
    /// The one that the engine brings along; without it that is the test font.
    brought: Option<Face>,
}

/// Which font has the picture for a sign.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Whose {
    Named,
    Brought,
    /// Neither has one: the one that is brought along has one for that (LETTER-04).
    None,
    /// White space that neither knows, of which one sees nothing: it is as wide as a space.
    Space,
}

impl Fonts {
    pub(crate) fn new(named: Option<Face>, brought: Option<Face>) -> Fonts {
        Fonts { named, brought }
    }

    /// The font whose picture stands there; none where that is the test font.
    pub(super) fn face(&self, whose: Whose) -> Option<&Face> {
        match whose {
            Whose::Named => self.named.as_ref(),
            Whose::Brought | Whose::None => self.brought.as_ref(),
            Whose::Space => match self.whose(" ") {
                Whose::Named => self.named.as_ref(),
                _ => self.brought.as_ref(),
            },
        }
    }

    /// The font that says how high the lines are.
    fn of_the_text(&self) -> Option<&Face> {
        self.named.as_ref().or(self.brought.as_ref())
    }

    pub(super) fn whose(&self, sign: &str) -> Whose {
        let has = |face: &Option<Face>| face.as_ref().map(|face| face.0.has(sign));
        if has(&self.named) == Some(true) {
            Whose::Named
        } else if has(&self.brought).unwrap_or(true) {
            Whose::Brought
        } else if super::is_unseen(sign) {
            Whose::Space
        } else {
            Whose::None
        }
    }

    /// Into how many parts the size is cut, so that each unit of both fonts has a whole number of them.
    pub(super) fn parts(&self) -> i64 {
        let units = |face: &Option<Face>| face.as_ref().map(|face| face.0.measures().units);
        let of = [&self.named, &self.brought].map(|face| units(face).map_or(1, i64::from));
        let of_the_test = match self.brought {
            Some(_) => 1,
            None => OF_THE_TEST.units.into(),
        };
        common(common(of[0], of[1]), of_the_test)
    }

    /// How many of them a unit of this font has.
    pub(super) fn parts_of_a_unit(&self, whose: Whose) -> i64 {
        self.parts() / i64::from(measures(self.face(whose)).units)
    }

    /// How far a line reaches over the one on which the letters stand and under it, and how far below it the next one
    /// stands, in parts of the size (LETTER-19).
    pub(super) fn measures(&self) -> [i64; 3] {
        let of = measures(self.of_the_text());
        let parts = self.parts() / i64::from(of.units);
        [of.above, of.below, of.next].map(|units| i64::from(units) * parts)
    }

    /// The pictures for signs of a line that stand side by side, from left to right.
    pub(super) fn joined(
        &self,
        whose: Whose,
        signs: &[&str],
        is_from_the_right: bool,
        has_fixed_digits: bool,
    ) -> Vec<Joined> {
        let mut run = Run {
            signs,
            is_from_the_right,
            has_fixed_digits,
        };
        let spaces = vec![" "; signs.len()];
        let each = |of: &dyn Fn(&str) -> (u32, i32)| {
            let joined = signs.iter().zip(0..).map(|(sign, k)| {
                let (picture, advance) = of(sign);
                Joined {
                    picture,
                    sign: k,
                    advance,
                    offset: [0; 2],
                }
            });
            let mut joined: Vec<Joined> = joined.collect();
            if is_from_the_right {
                joined.reverse();
            }
            joined
        };
        let is_narrow = |sign: &str| !has_fixed_digits && sign.starts_with('1');
        let units = i32::from(OF_THE_TEST.units);
        match (self.face(whose), whose) {
            (None, _) => each(&|sign| (0, if is_narrow(sign) { units / 2 } else { units })),
            (Some(face), Whose::None) => each(&|_| face.0.missing()),
            (Some(face), _) => {
                if whose == Whose::Space {
                    run.signs = &spaces;
                }
                face.0.joined(&run)
            }
        }
    }
}

fn measures(of: Option<&Face>) -> Measures {
    of.map_or(OF_THE_TEST, |face| face.0.measures())
}

/// The least common multiple of two numbers greater than 0.
fn common(a: i64, b: i64) -> i64 {
    let (mut x, mut y) = (a, b);
    while y != 0 {
        (x, y) = (y, x % y);
    }
    a / x * b
}
