//! The built-in operations over collections (`64-collections`, COLL-01): what each takes.

/// An operation, by the name at the head of its call. `list` is none of them: it takes any number
/// of elements and no option.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Operation {
    Range,
    Bounded,
    Append,
    Filter,
    Fold,
    Iterate,
    IterateUntil,
    IterateAll,
    Sum,
    Count,
    Any,
    All,
    Mean,
    MinOf,
    MaxOf,
    /// `retain`, which holds the elements that are missing for some time more (FADE-41).
    Retain,
}

impl Operation {
    /// Which of its arguments are the delegates that get the value so far.
    pub(crate) fn delegates(self) -> &'static [usize] {
        match self {
            Operation::Fold | Operation::Iterate | Operation::IterateAll => &[2],
            Operation::IterateUntil => &[1, 2],
            _ => &[],
        }
    }

    /// The operation this name calls, where nothing in the program hides it.
    pub(crate) fn of(head: &str) -> Option<Operation> {
        Some(match head {
            "range" => Operation::Range,
            "bounded" => Operation::Bounded,
            "append" => Operation::Append,
            "filter" => Operation::Filter,
            "fold" => Operation::Fold,
            "iterate" => Operation::Iterate,
            "iterate-until" => Operation::IterateUntil,
            "iterate-all" => Operation::IterateAll,
            "sum" => Operation::Sum,
            "count" => Operation::Count,
            "any" => Operation::Any,
            "all" => Operation::All,
            "mean" => Operation::Mean,
            "min-of" => Operation::MinOf,
            "max-of" => Operation::MaxOf,
            "retain" => Operation::Retain,
            _ => return None,
        })
    }

    /// Which of its arguments says how many elements it gives or how many steps it makes at most.
    pub(crate) fn count(self) -> Option<usize> {
        match self {
            Operation::Range => Some(0),
            Operation::Iterate | Operation::IterateAll | Operation::Bounded => Some(1),
            _ => None,
        }
    }

    /// How many arguments stand before its options.
    pub(crate) fn takes(self) -> usize {
        match self {
            Operation::Bounded | Operation::Append | Operation::Filter => 2,
            Operation::Fold
            | Operation::Iterate
            | Operation::IterateUntil
            | Operation::IterateAll => 3,
            _ => 1,
        }
    }

    /// The options it has: `:max` of `range` (GPU-44) and of the loops (COLL-42 to COLL-44), `:else`
    /// of the aggregates that have no value over an empty collection (COLL-49, COLL-50), and the
    /// two of `retain`.
    pub(crate) fn options(self) -> &'static [&'static str] {
        match self {
            Operation::Range
            | Operation::Iterate
            | Operation::IterateUntil
            | Operation::IterateAll => &[":max"],
            Operation::Retain => &[":key", ":for"],
            _ if self.needs_else() => &[":else"],
            _ => &[],
        }
    }

    /// Whether it needs all its options and nothing stands in for one (FADE-41).
    pub(crate) fn needs_all(self) -> bool {
        self == Operation::Retain
    }

    /// Whether it needs `:else` (COLL-49).
    pub(crate) fn needs_else(self) -> bool {
        matches!(self, Operation::Mean | Operation::MinOf | Operation::MaxOf)
    }

    /// Whether it is an aggregate: it takes one collection and no delegate (COLL-46).
    pub(crate) fn is_aggregate(self) -> bool {
        self.needs_else()
            || matches!(
                self,
                Operation::Sum | Operation::Count | Operation::Any | Operation::All
            )
    }

    /// Whether it calls a function that it is given (COLL-28).
    pub(crate) fn has_delegate(self) -> bool {
        matches!(
            self,
            Operation::Filter
                | Operation::Fold
                | Operation::Iterate
                | Operation::IterateUntil
                | Operation::IterateAll
                | Operation::Retain
        )
    }
}

/// Why a program stops in which a pool in a `prev` changes between the CPU and the GPU.
pub(crate) const CHANGES_SIDES: &str = "NR-247";

/// What a pool is by the place where it is made.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct PoolKind {
    /// A new value replaces the oldest where the pool is full (COLL-26).
    pub(crate) ring: bool,
    /// It lies on the GPU (GPU-03).
    pub(crate) on_the_gpu: bool,
}
