//! Values that a device computes and the CPU gets later: what an aggregate gives over a raster there (RASTER-55), what a
//! `texel` or a `sample` reads there outside a GPU body, and what is computed of these alone.
//!
//! Each time the CPU asks a device for something, it waits until that has done all of its work so far. So it asks for all of
//! these together: once an expression of the tick needs one of them, and else when the tick ends, where it waits anyway. What
//! only a `readback` holds nobody needs before (GPU-53), so that it holds up nothing.

use std::cell::{Cell, OnceCell, RefCell};
use std::rc::{Rc, Weak};

use super::Walk;
use crate::column::{Column, Data, LOST};
use crate::half::in_format;

/// A value in one lane: a number, a `Bool` or a vector.
pub(super) struct Late {
    /// The numbers that the device gives for it.
    there: Data,
    /// What the CPU makes of them.
    gives: Box<Gives>,
    /// How many others in one another it is computed of.
    deep: usize,
    value: OnceCell<Rc<Column>>,
    all: Rc<Waiting>,
}

type Gives = dyn Fn(&Data) -> Data;

/// How many values may be computed of one another before one of them is needed: each holds the one before.
const DEEPEST: usize = 256;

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
            let data = (self.gives)(&self.there);
            Column::new(data, [true]).into()
        });
    }
}

/// The values of a tick for which the CPU has not asked yet.
#[derive(Default)]
pub(super) struct Waiting {
    /// In the order in which they arose, so that what is computed of others stands behind them.
    late: RefCell<Vec<Weak<Late>>>,
    is_lost: Cell<bool>,
}

impl Waiting {
    /// One more: what this gives for these numbers on a device.
    pub(super) fn late(
        self: &Rc<Waiting>,
        there: Data,
        gives: impl Fn(&Data) -> Data + 'static,
    ) -> Rc<Late> {
        self.add(there, 0, Box::new(gives))
    }

    /// The same for what is computed of others, so many in one another.
    fn of_others(self: &Rc<Waiting>, deep: usize, gives: impl Fn() -> Data + 'static) -> Rc<Late> {
        self.add(Data::Unit(Vec::new()), deep, Box::new(move |_| gives()))
    }

    fn add(self: &Rc<Waiting>, there: Data, deep: usize, gives: Box<Gives>) -> Rc<Late> {
        let late = Rc::new(Late {
            there,
            gives,
            deep,
            value: OnceCell::new(),
            all: Rc::clone(self),
        });
        self.late.borrow_mut().push(Rc::downgrade(&late));
        late
    }

    /// The same value as one on the GPU holds it: colours in fewer digits (RASTER-50).
    pub(super) fn in_format(self: &Rc<Waiting>, of: Rc<Late>) -> Rc<Late> {
        self.of_others(of.deep + 1, move || {
            in_format(of.column().data.clone(), &[true])
        })
    }

    /// Whether none waits.
    pub(super) fn is_empty(&self) -> bool {
        self.late.borrow().is_empty()
    }

    /// The CPU asks for all of them in one go, and beside them for the texels in this value of one lane. Where the device is
    /// gone, zeros stand for them, and it says so from then on: the tick has no value.
    pub(super) fn come(&self, beside: Option<&Data>) -> Result<(), &'static str> {
        let late = self.late.take();
        let late: Vec<Rc<Late>> = late.iter().filter_map(Weak::upgrade).collect();
        let waiting = late.iter().filter(|late| late.waits());
        let done = Data::bring_all(waiting.map(|late| &late.there), beside);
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

/// An argument of what is computed of late values.
#[derive(Clone)]
pub(super) enum Arg {
    Now(Rc<Column>),
    Late(Rc<Late>),
}

impl From<Column> for Arg {
    fn from(of: Column) -> Arg {
        Arg::Now(of.into())
    }
}

impl From<Rc<Column>> for Arg {
    fn from(of: Rc<Column>) -> Arg {
        Arg::Now(of)
    }
}

impl Walk<'_, '_, '_> {
    /// The value of the expression that computes now comes late: this column stands for it.
    pub(super) fn comes_late(&mut self, late: Rc<Late>) -> Column {
        self.is_late = Some(late);
        Column::new(Data::Unit(vec![()]), [true])
    }

    /// The same for what this gives of the values of these nodes in one lane, if one of them comes late and the others are
    /// numbers.
    pub(super) fn of_late_ones(
        &mut self,
        nodes: impl Iterator<Item = (usize, usize)>,
        gives: impl Fn(&[&Column]) -> Data + 'static,
    ) -> Option<Column> {
        if self.late.is_empty() {
            return None;
        }
        let arg = |(instance, node): (usize, usize)| {
            let frame = &self.frames[&instance];
            if let Some(late) = frame.late(node) {
                return Some(Arg::Late(Rc::clone(late)));
            }
            let column = frame.shared(node)?;
            let is_one = column.active[..] == [true] && column.data.is_of_numbers();
            is_one.then(|| Arg::Now(Rc::clone(column)))
        };
        let args: Vec<Arg> = nodes.map(arg).collect::<Option<_>>()?;
        let deep = args.iter().filter_map(|arg| match arg {
            Arg::Now(_) => None,
            Arg::Late(late) => Some(late.deep + 1),
        });
        let deep = deep.max().filter(|&deep| deep <= DEEPEST)?;
        let late = self.late.of_others(deep, move || {
            let columns = args.iter().map(|arg| match arg {
                Arg::Now(column) => &**column,
                Arg::Late(late) => &**late.column(),
            });
            gives(&columns.collect::<Vec<_>>())
        });
        Some(self.comes_late(late))
    }
}
