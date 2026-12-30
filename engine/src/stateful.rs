//! The operators with state of the library (`docs/spec/83-state-operators.md`), and `delay`, a native one whose state is a value like
//! theirs (`docs/spec/89-native.md`, NATIVE-09): what each takes. Each has one cell at the place of its call.

/// One of them, by the name at the head of its call.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Stateful {
    Rising,
    Falling,
    Changed,
    /// `(became? x F)` is `(rising (is x F))` (STATE-09), and the name of the case stands for the `is` in it.
    Became,
    First,
    TimeTrue,
    TimeScaled,
    SinceEnter,
    Smooth,
    Debounce,
    History,
    Gather,
    Added,
    Removed,
    PulseRate,
    Delay,
}

impl Stateful {
    /// The operator this name calls, where nothing in the program hides it.
    pub(crate) fn of(head: &str) -> Option<Stateful> {
        Some(match head {
            "rising" => Stateful::Rising,
            "falling" => Stateful::Falling,
            "changed?" => Stateful::Changed,
            "became?" => Stateful::Became,
            "first?" => Stateful::First,
            "time-true" => Stateful::TimeTrue,
            "time-scaled" => Stateful::TimeScaled,
            "since-enter" => Stateful::SinceEnter,
            "smooth" => Stateful::Smooth,
            "debounce" => Stateful::Debounce,
            "history" => Stateful::History,
            "gather" => Stateful::Gather,
            "added" => Stateful::Added,
            "removed" => Stateful::Removed,
            "pulse-rate" => Stateful::PulseRate,
            "delay" => Stateful::Delay,
            _ => return None,
        })
    }

    /// How many arguments it takes by their place.
    fn takes(self) -> usize {
        match self {
            Stateful::First | Stateful::SinceEnter => 0,
            Stateful::Smooth | Stateful::Debounce | Stateful::Gather | Stateful::Delay => 2,
            _ => 1,
        }
    }

    /// The word before the argument it takes behind them.
    fn word(self) -> Option<&'static str> {
        match self {
            Stateful::History => Some(":depth"),
            Stateful::Added | Stateful::Removed => Some(":key"),
            Stateful::Delay => Some(":max"),
            _ => None,
        }
    }

    /// The arguments of a call: those by their place, then the one behind its word, without which only a `delay` may stand
    /// (NATIVE-12); each argument is given with what the text says where it is a leaf. None where the call does not fit
    /// (DEFOP-34).
    pub(crate) fn args<'a>(
        self,
        given: &[usize],
        leaf: impl Fn(usize) -> Option<&'a str>,
    ) -> Option<Vec<usize>> {
        let (args, rest) = given.split_at_checked(self.takes())?;
        let mut args = args.to_vec();
        match (self.word(), rest) {
            (None, []) => {}
            (Some(_), []) if self == Stateful::Delay => {}
            (Some(word), &[named, value]) if leaf(named) == Some(word) => args.push(value),
            _ => return None,
        }
        Some(args)
    }

    /// Whether it counts show time in its cell (STATE-20, STATE-22, STATE-28, STATE-34, STATE-48), which nobody knows of a cell on the GPU
    /// (NR-125).
    pub(crate) fn is_timed(self) -> bool {
        matches!(
            self,
            Stateful::TimeTrue
                | Stateful::TimeScaled
                | Stateful::SinceEnter
                | Stateful::Debounce
                | Stateful::PulseRate
        )
    }

    /// Whether what it gives rests on the length of the tick (ISLAND-35).
    pub(crate) fn rests_on_the_tick(self) -> bool {
        self.is_timed() || matches!(self, Stateful::Smooth | Stateful::Delay)
    }

    /// Whether it compares the elements of two lists.
    pub(crate) fn compares_lists(self) -> bool {
        matches!(self, Stateful::Added | Stateful::Removed)
    }

    /// Whether it makes a list or goes over one.
    pub(crate) fn is_over_a_collection(self) -> bool {
        self.compares_lists() || matches!(self, Stateful::History | Stateful::Gather)
    }

    /// Whether it is a native operator (NATIVE-01).
    pub(crate) fn is_native(self) -> bool {
        self == Stateful::Delay
    }

    /// Whether it is not small: it is over a collection (INCR-07), or native and does not say that it is (INCR-15).
    pub(crate) fn is_not_small(self) -> bool {
        self.is_over_a_collection() || self.is_native()
    }

    /// Whether it keeps a value of any type to compare with it or to give it again: no function (STATE-28, FN-27), and no
    /// events (STATE-29, NATIVE-20).
    pub(crate) fn keeps_any_value(self) -> bool {
        self.compares_any_value() || self.gives_a_value_again()
    }

    /// Whether it only gives a value again that it has kept, and asks nothing of it (STATE-29, NATIVE-06).
    pub(crate) fn gives_a_value_again(self) -> bool {
        matches!(self, Stateful::History | Stateful::Delay)
    }

    /// Whether it asks of a value of any type if it is the one before (STATE-06, STATE-28).
    pub(crate) fn compares_any_value(self) -> bool {
        matches!(self, Stateful::Changed | Stateful::Debounce)
    }
}
