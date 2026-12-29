//! What the microphones have heard, for the islands in the clock of samples (DEVICE-20): the host says it tick by tick of
//! `show`, before they compute. Without a host a microphone is silent.

use crate::Value;
use crate::port::Owner;

/// For such an island and a microphone a sample for each of the ticks that come next.
#[derive(Clone, Debug, Default)]
pub(crate) struct Heard(Vec<Samples>);

#[derive(Clone, Debug)]
struct Samples {
    by: Owner,
    output: usize,
    first: u64,
    samples: Vec<[f32; 2]>,
}

impl Heard {
    pub(crate) fn forgets(&mut self) {
        self.0.clear();
    }

    /// Takes what this island hears at this output, from this tick on.
    pub(crate) fn takes(&mut self, by: Owner, output: usize, first: u64, samples: Vec<[f32; 2]>) {
        self.0.push(Samples {
            by,
            output,
            first,
            samples,
        });
    }

    /// What this island hears there in tick `k`, as one number or as one for each side.
    pub(crate) fn at(&self, by: Owner, output: usize, k: u64, is_stereo: bool) -> Option<Value> {
        let mut all = self.0.iter();
        let of = all.find(|of| of.by == by && of.output == output)?;
        let k = usize::try_from(k.checked_sub(of.first)?).ok()?;
        let [left, right] = of.samples.get(k)?.map(Value::Float);
        Some(match is_stereo {
            true => Value::Stereo(vec![left, right]),
            false => left,
        })
    }
}
