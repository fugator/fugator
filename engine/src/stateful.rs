//! The operators with state of the library (`docs/spec/83-state-operators.md`): what each takes. Each has one
//! cell at the place of its call.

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
    SinceEnter,
    Smooth,
    Debounce,
    History,
    Gather,
    Added,
    Removed,
    PulseRate,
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
            "since-enter" => Stateful::SinceEnter,
            "smooth" => Stateful::Smooth,
            "debounce" => Stateful::Debounce,
            "history" => Stateful::History,
            "gather" => Stateful::Gather,
            "added" => Stateful::Added,
            "removed" => Stateful::Removed,
            "pulse-rate" => Stateful::PulseRate,
            _ => return None,
        })
    }

    /// How many arguments it takes by their place.
    fn takes(self) -> usize {
        match self {
            Stateful::First | Stateful::SinceEnter => 0,
            Stateful::Smooth | Stateful::Debounce | Stateful::Gather => 2,
            _ => 1,
        }
    }

    /// The word before the argument it takes behind them.
    fn word(self) -> Option<&'static str> {
        match self {
            Stateful::History => Some(":depth"),
            Stateful::Added | Stateful::Removed => Some(":key"),
            _ => None,
        }
    }

    /// The arguments of a call: those by their place, then the one behind its word; each argument is given with
    /// what the text says where it is a leaf. None where the call does not fit (DEFOP-34).
    pub(crate) fn args<'a>(
        self,
        given: &[usize],
        leaf: impl Fn(usize) -> Option<&'a str>,
    ) -> Option<Vec<usize>> {
        let (args, rest) = given.split_at_checked(self.takes())?;
        let mut args = args.to_vec();
        match (self.word(), rest) {
            (None, []) => {}
            (Some(word), &[named, value]) if leaf(named) == Some(word) => args.push(value),
            _ => return None,
        }
        Some(args)
    }

    /// Whether it counts show time in its cell (STATE-20, STATE-22, STATE-28, STATE-34), which nobody knows of a cell on the GPU
    /// (NR-125).
    pub(crate) fn is_timed(self) -> bool {
        matches!(
            self,
            Stateful::TimeTrue | Stateful::SinceEnter | Stateful::Debounce | Stateful::PulseRate
        )
    }

    /// Whether what it gives rests on the length of the tick (ISLAND-35).
    pub(crate) fn rests_on_the_tick(self) -> bool {
        self.is_timed() || self == Stateful::Smooth
    }

    /// Whether it compares the elements of two lists.
    pub(crate) fn compares_lists(self) -> bool {
        matches!(self, Stateful::Added | Stateful::Removed)
    }

    /// Whether it makes a list or goes over one: none of these is small (INCR-07).
    pub(crate) fn is_over_a_collection(self) -> bool {
        self.compares_lists() || matches!(self, Stateful::History | Stateful::Gather)
    }

    /// Whether it keeps a value of any type to compare with it or to give it again: no function (STATE-28), and no
    /// events (STATE-29).
    pub(crate) fn keeps_any_value(self) -> bool {
        self.compares_any_value() || self == Stateful::History
    }

    /// Whether it asks of a value of any type if it is the one before (STATE-06, STATE-28).
    pub(crate) fn compares_any_value(self) -> bool {
        matches!(self, Stateful::Changed | Stateful::Debounce)
    }
}
