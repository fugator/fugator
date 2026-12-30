//! Values that a device computes and the CPU gets later: what an aggregate gives over a raster there (RASTER-55), and what a
//! `texel` or a `sample` reads there outside a GPU body.
//!
//! Each time the CPU asks a device for something, it waits until that has done all of its work so far (GPU-09). So it asks for
//! all of these together: once an expression of the tick needs one of them, and else when the tick ends, where it waits
//! anyway. What only a `readback` holds nobody needs before (GPU-53), so that it holds up nothing.

use std::cell::{Cell, OnceCell, RefCell};
use std::rc::{Rc, Weak};

use super::collections::{mean_of, over_lists};
use crate::collection::Operation;
use crate::column::{Column, Data, LOST};
use crate::half::in_format;
use crate::library::Vector;

/// A value in one lane.
pub(super) struct Late {
    /// The few numbers that the device gives.
    few: Data,
    then: Then,
    value: OnceCell<Rc<Column>>,
    all: Rc<Waiting>,
}

/// What the CPU makes of the few numbers.
pub(super) enum Then {
    /// They are the value.
    Nothing,
    /// This aggregate over them, of `Float`s or not, or of such vectors. It is a sum of which it takes the mean where it says of
    /// how many.
    Aggregate {
        of: Operation,
        float: bool,
        vector: Option<Vector>,
        many: Option<usize>,
    },
}

impl Late {
    /// The value, for which the CPU waits where it has not come yet.
    pub(super) fn column(&self) -> &Rc<Column> {
        if self.value.get().is_none() {
            // Whoever looks at the end of the tick hears that the device is gone.
            let _ = self.all.come(None);
        }
        self.value.get().expect("it has come with all others")
    }

    /// The same, or why there is none.
    pub(super) fn data(&self) -> Result<&Data, &'static str> {
        let column = self.column();
        match self.all.is_lost() {
            true => Err(LOST),
            false => Ok(&column.data),
        }
    }

    /// Whether the CPU has to wait for it.
    pub(super) fn waits(&self) -> bool {
        self.value.get().is_none()
    }

    /// The device has given the numbers.
    fn comes(&self) {
        self.value.get_or_init(|| {
            let few = &self.few;
            let data = match &self.then {
                Then::Nothing => few.as_the_cpu_has_it(),
                &Then::Aggregate {
                    of,
                    float,
                    vector,
                    many,
                } => {
                    let of_all = (&[(0, few.len())][..], few);
                    let given = over_lists(of, of_all, &[true], (float, vector));
                    match many {
                        Some(many) => mean_of(given, |_| many),
                        None => given,
                    }
                }
            };
            Column::new(in_format(data, &[true]), [true]).into()
        });
    }
}

/// The values of a tick for which the CPU has not asked yet.
#[derive(Default)]
pub(super) struct Waiting {
    late: RefCell<Vec<Weak<Late>>>,
    is_lost: Cell<bool>,
}

impl Waiting {
    /// One more, of these numbers on a device.
    pub(super) fn late(self: &Rc<Waiting>, few: Data, then: Then) -> Rc<Late> {
        let late = Rc::new(Late {
            few,
            then,
            value: OnceCell::new(),
            all: Rc::clone(self),
        });
        self.late.borrow_mut().push(Rc::downgrade(&late));
        late
    }

    /// The CPU asks for all of them in one go, and beside them for the texels in this value of one lane. Where the device is
    /// gone, zeros stand for them, and it says so from then on: the tick has no value.
    pub(super) fn come(&self, beside: Option<&Data>) -> Result<(), &'static str> {
        let late = self.late.take();
        let late: Vec<Rc<Late>> = late.iter().filter_map(Weak::upgrade).collect();
        let few = late.iter().filter(|late| late.waits());
        let done = Data::bring_all(few.map(|late| &late.few), beside);
        if done.is_err() {
            self.is_lost.set(true);
        }
        late.iter().for_each(|late| late.comes());
        match self.is_lost() {
            true => Err(LOST),
            false => Ok(()),
        }
    }

    /// Whether the device was gone when the CPU asked.
    pub(super) fn is_lost(&self) -> bool {
        self.is_lost.get()
    }
}
