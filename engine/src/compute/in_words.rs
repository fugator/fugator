//! Times in the kernel of a sample ([`super::samples`]). To the kernel of a texel a time is the same in all of them, and the
//! CPU computes before what comes of it ([`super::same`]). In a sample it is another one each time, as where a grain reads
//! a file at a place that the program counts. A kernel has numbers of 32 bits, so there a `ShowTime` is a record of four
//! of them and a `Duration` one of two (TIME-02), the lowest first, and each operator over times is made of steps
//! over these words. What is the same in all samples stays as it is until it meets such a time. The same holds for a tick
//! that is computed ahead ([`super::ahead`]): the next one may have another length.

use std::sync::{Arc, LazyLock};

use super::held::{Held, What};
use super::kernel::{Builder, NO_KERNEL};
use super::unrolled::Items;
use crate::column::{Data, Names, Of};
use crate::kernel::{Scalar, Step, Words};
use crate::library::Head;
use crate::op::Op;
use crate::time::Timed;

/// How many words a point of time has, and how many a `Duration`.
const OF_A_POINT: usize = 4;
const OF_A_SPAN: usize = 2;

/// A time in words: whether it is a `ShowTime`, and the steps of its words.
struct Time {
    is_a_point: bool,
    words: Vec<usize>,
}

/// The names of a `Duration` in words and those of a `ShowTime`. No other record has the same ones, so that these tell a
/// time from all of them.
static NAMES: LazyLock<[Arc<Names>; 2]> = LazyLock::new(|| {
    [("Duration", OF_A_SPAN), ("ShowTime", OF_A_POINT)].map(|(name, count)| {
        Arc::new(Names {
            name: String::from(name),
            parts: (0..count).map(|k| k.to_string()).collect(),
            of: Of::Named,
        })
    })
});

/// Whether a record with these names is a time in words.
pub(super) fn are_of_a_time(names: &Arc<Names>) -> bool {
    NAMES.iter().any(|of| Arc::ptr_eq(of, names))
}

/// The words of a time of one lane, and whether it is a `ShowTime`; none where it is something else.
pub(super) fn words_of(data: &Data) -> Option<(bool, Vec<i32>)> {
    let (is_a_point, units, count) = match data {
        Data::ShowTime(of) => (true, *of.first()?, OF_A_POINT),
        Data::Duration(of) => (false, i128::from(*of.first()?), OF_A_SPAN),
        _ => return None,
    };
    let word = |k: usize| (units >> (32 * k)) as i32;
    Some((is_a_point, (0..count).map(word).collect()))
}

/// The time that these words are, the lowest first.
pub(super) fn units_of(words: impl DoubleEndedIterator<Item = u32>) -> i128 {
    let mut words = words.rev();
    let highest = words.next().expect("a time has words").cast_signed();
    words.fold(highest.into(), |units, word| units << 32 | i128::from(word))
}

/// The record of so many lanes with these names and parts: times, where these are words.
pub(super) fn of_parts(names: &Arc<Names>, parts: Vec<Data>, many: usize) -> Data {
    if !are_of_a_time(names) {
        return Data::record(names, parts, many);
    }
    let units = (0..many).map(|lane| {
        units_of(parts.iter().map(|part| match part {
            Data::Int(of) => of[lane].cast_unsigned(),
            _ => unreachable!("a word is an Int"),
        }))
    });
    match parts.len() {
        OF_A_POINT => Data::ShowTime(units.collect()),
        _ => Data::Duration(units.map(|of| of as i64).collect()),
    }
}

fn is_in_words(held: &Held) -> bool {
    matches!(&held.what, What::Record(of) if are_of_a_time(&of.names))
}

/// Whether there is a time in it that is not in words.
fn has_another_time(held: &Held) -> bool {
    match &held.what {
        What::Same(of) => matches!(**of.read(), Data::ShowTime(_) | Data::Duration(_)),
        What::Either(_, two) => two.iter().any(has_another_time),
        What::Record(of) => of.fields.iter().any(has_another_time),
        What::Items(of) => of.elements.iter().any(has_another_time),
        _ => false,
    }
}

impl Builder<'_, '_, '_, '_> {
    /// Whether a time can be another one in each lane of this kernel.
    pub(super) fn has_times_in_words(&self) -> bool {
        self.fed.is_some()
    }

    /// Whether this node computes with `now` alone (`Walk::by_the_clock`) and gives the same in all lanes.
    pub(super) fn goes_by_the_clock(&self, node: usize) -> bool {
        !self.has_times_in_words() && self.walk.beside().by_the_clock(node).is_some()
    }

    /// The time with these words.
    pub(super) fn of_words(&mut self, words: &[usize]) -> Result<Held, &'static str> {
        let words = words.iter().map(|&word| Held::of_step(word));
        let words: Vec<Held> = words.collect();
        let names = &NAMES[usize::from(words.len() == OF_A_POINT)];
        self.record(Arc::clone(names), words)
    }

    /// The words of this time; none where it is none.
    fn time(&mut self, held: &Held) -> Result<Option<Time>, &'static str> {
        self.more_parts(1)?;
        match &held.what {
            What::Record(of) if are_of_a_time(&of.names) => {
                let words = of.fields.iter().map(|word| self.number(word));
                Ok(Some(Time {
                    is_a_point: of.fields.len() == OF_A_POINT,
                    words: words.collect::<Result<_, _>>()?,
                }))
            }
            What::Same(data) => {
                let Some((is_a_point, words)) = words_of(data.read()) else {
                    return Ok(None);
                };
                let words = words.into_iter().map(|word| self.word(word));
                let words = words.collect::<Result<_, _>>()?;
                Ok(Some(Time { is_a_point, words }))
            }
            What::Either(condition, two) => {
                let (a, b) = (self.time(&two[0])?, self.time(&two[1])?);
                let (Some(a), Some(b)) = (a, b) else {
                    return Ok(None);
                };
                let words = a.words.iter().zip(&b.words);
                let words = words.map(|(&a, &b)| self.push(Step::If(*condition, a, b)));
                Ok(Some(Time {
                    is_a_point: a.is_a_point,
                    words: words.collect::<Result<_, _>>()?,
                }))
            }
            _ => Ok(None),
        }
    }

    fn word(&mut self, word: i32) -> Result<usize, &'static str> {
        self.push(Step::Literal(Scalar::Int(word)))
    }

    /// The same value with each time in it in words, as a cell of a sample holds it or a `send` sends it.
    pub(super) fn with_times_in_words(&mut self, held: &Held) -> Result<Held, &'static str> {
        if !self.has_times_in_words() || !has_another_time(held) {
            return Ok(held.clone());
        }
        self.more_parts(1)?;
        let same = match &held.what {
            What::Record(of) => {
                let fields = of.fields.iter();
                let fields = fields.map(|field| self.with_times_in_words(field));
                let fields = fields.collect::<Result<_, _>>()?;
                self.record(Arc::clone(&of.names), fields)?
            }
            What::Items(of) => {
                let elements = of.elements.iter();
                let elements = elements.map(|of| self.with_times_in_words(of));
                let elements = elements.collect::<Result<_, _>>()?;
                What::Items(Arc::new(Items { elements })).into()
            }
            _ => {
                let time = self.time(held)?.ok_or(NO_KERNEL)?;
                self.of_words(&time.words)?
            }
        };
        self.with(same, held.step)
    }

    /// Both values with their times in words, where one of them is a time in words and the other one is not.
    pub(super) fn both_in_words(
        &mut self,
        a: &Held,
        b: &Held,
    ) -> Result<Option<[Held; 2]>, &'static str> {
        let is_mixed = is_in_words(a) != is_in_words(b);
        // Where none can be in words, both would stay as they are, and who asks would ask again.
        match is_mixed && self.has_times_in_words() && [a, b].into_iter().any(has_another_time) {
            true => {
                let a = self.with_times_in_words(a)?;
                Ok(Some([a, self.with_times_in_words(b)?]))
            }
            false => Ok(None),
        }
    }

    /// What an operator gives over times of which one is in words; none where none is.
    pub(super) fn over_words(
        &mut self,
        op: Op,
        args: &[Held],
    ) -> Result<Option<Held>, &'static str> {
        if !args.iter().any(is_in_words) {
            return Ok(None);
        }
        let args = args.iter().map(|arg| self.with_times_in_words(arg));
        let args = args.collect::<Result<Vec<_>, _>>()?;
        let held = match op {
            Op::Add | Op::Subtract => self.sum_of_times(op, &args)?,
            Op::Equal => self.equal(&args[0], &args[1])?,
            Op::Less
            | Op::Library(
                Head::Greater | Head::AtMost | Head::AtLeast | Head::Min | Head::Max | Head::Clamp,
            ) => self.ordered(op, &args)?.ok_or(NO_KERNEL)?,
            _ => return Err(NO_KERNEL),
        };
        self.with(held, args.iter().filter_map(|arg| arg.step))
            .map(Some)
    }

    /// `+` and `-` from the left, as [`super::time::over_times`]: around at 128 bits, a `Duration` at 64 (TIME-07).
    fn sum_of_times(&mut self, op: Op, args: &[Held]) -> Result<Held, &'static str> {
        let mut times = Vec::new();
        for arg in args {
            times.push(self.time(arg)?.ok_or(NO_KERNEL)?);
        }
        if let [_] = times[..] {
            let zero = self.word(0)?;
            let nothing = Time {
                is_a_point: false,
                words: vec![zero; times[0].words.len()],
            };
            times.insert(0, nothing);
        }
        let mut times = times.into_iter();
        let mut so_far = times.next().expect("an operator has an argument");
        for next in times {
            // With a point of time on either side the sum is one (TIME-15), and between two of them lies a span.
            let is_a_point = match op {
                Op::Add => so_far.is_a_point || next.is_a_point,
                _ => so_far.is_a_point && !next.is_a_point,
            };
            let count = if is_a_point { OF_A_POINT } else { OF_A_SPAN };
            let a = self.so_wide(so_far.words, count)?;
            let b = self.so_wide(next.words, count)?;
            let mut words = Vec::new();
            let mut over = None;
            for k in 0..count {
                let mut word = self.push(Step::Call(op, vec![a[k], b[k]]))?;
                if let Some(over) = over {
                    word = self.push(Step::Call(op, vec![word, over]))?;
                }
                words.push(word);
                if k + 1 < count {
                    over = Some(self.over([a[k], b[k]], over, op)?);
                }
            }
            so_far = Time { is_a_point, words };
        }
        self.of_words(&so_far.words)
    }

    /// What two words, and what was over in the words below them, leave over for the words above.
    fn over(
        &mut self,
        [a, b]: [usize; 2],
        below: Option<usize>,
        op: Op,
    ) -> Result<usize, &'static str> {
        let below = match below {
            Some(below) => below,
            None => self.word(0)?,
        };
        let of = match op {
            Op::Add => Words::Carry,
            _ => Words::Borrow,
        };
        self.push(Step::Words(of, vec![a, b, below]))
    }

    /// The same number in so many words, or the lowest ones of it.
    fn so_wide(&mut self, mut words: Vec<usize>, count: usize) -> Result<Vec<usize>, &'static str> {
        if words.len() < count {
            let highest = *words.last().expect("a time has words");
            let sign = self.push(Step::Words(Words::Sign, vec![highest]))?;
            words.resize(count, sign);
        }
        words.truncate(count);
        Ok(words)
    }

    /// Whether the first of these times is before the second one; none where they are no times in words.
    pub(super) fn is_before(&mut self, a: &Held, b: &Held) -> Result<Option<usize>, &'static str> {
        if !is_in_words(a) || !is_in_words(b) {
            return Ok(None);
        }
        let (Some(a), Some(b)) = (self.time(a)?, self.time(b)?) else {
            return Ok(None);
        };
        let count = a.words.len().max(b.words.len());
        let a = self.so_wide(a.words, count)?;
        let b = self.so_wide(b.words, count)?;
        let mut over = None;
        for k in 0..count - 1 {
            over = Some(self.over([a[k], b[k]], over, Op::Subtract)?);
        }
        let over = over.expect("a time has two words or more");
        let highest = vec![a[count - 1], b[count - 1], over];
        self.push(Step::Words(Words::Below, highest)).map(Some)
    }

    /// `seconds` or `cycle` over what hangs on the sample.
    pub(super) fn timed_in_words(
        &mut self,
        of: Timed,
        args: &[Held],
    ) -> Result<Held, &'static str> {
        let held = match (of, args) {
            (Timed::Seconds, [x]) if matches!(x.what, What::Value) => {
                let x = self.number(x)?;
                let word = |k| Step::Words(Words::OfSeconds(k), vec![x]);
                let words = [self.push(word(0))?, self.push(word(1))?];
                self.of_words(&words)?
            }
            (Timed::Seconds, [t]) => {
                let words = self.words_of_a_place(t)?;
                Held::of_step(self.push(Step::Words(Words::Seconds, words))?)
            }
            (Timed::Cycle, [t, period]) => {
                let mut words = self.words_of_a_place(t)?;
                let period = self.time(period)?.ok_or(NO_KERNEL)?;
                words.extend(period.words);
                Held::of_step(self.push(Step::Words(Words::Cycle, words))?)
            }
            _ => return Err(NO_KERNEL),
        };
        self.with(held, args.iter().filter_map(|arg| arg.step))
    }

    /// The words of a time that may also be a `Duration`, as those of a `ShowTime`.
    pub(super) fn words_of_a_place(&mut self, held: &Held) -> Result<Vec<usize>, &'static str> {
        let time = self.time(held)?.ok_or(NO_KERNEL)?;
        self.so_wide(time.words, OF_A_POINT)
    }

    /// Whether one of these hangs on the sample, so that nothing can be computed of them before.
    pub(super) fn hang_on_a_sample(&self, args: &[Held]) -> bool {
        self.has_times_in_words()
            && args.iter().any(|arg| match arg.what {
                What::Value => arg.step.is_some_and(|step| self.known(step).is_none()),
                _ => is_in_words(arg),
            })
    }
}
