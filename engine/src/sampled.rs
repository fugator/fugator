//! The samples that an island in the clock of samples gives to an output for sound (DEVICE-76), from its ticks to the
//! host: each tick of such an island gives one, or none (DEVICE-64).

use crate::effect::Goal;
use crate::island::Clock;
use crate::media::Samples;
use crate::port::{Outside, Turn};
use crate::sound::last_value_to;
use crate::{Effect, Value};

/// What ticks of an island that follow each other have given to an output. Only one island gives to it (PORT-46).
#[derive(Clone, Debug)]
pub(crate) struct Sampled {
    /// The name of the output.
    output: String,
    clock: Clock,
    /// The first of the ticks.
    first: u64,
    /// `Panic` is on (CUE-49).
    is_silent: bool,
    samples: Vec<Option<[f32; 2]>>,
}

impl Sampled {
    /// Whether one of the ticks has given something.
    fn is_heard(&self) -> bool {
        self.samples.iter().any(Option::is_some)
    }

    /// Goes on with the other one, where that is possible: between them no tick has given anything.
    fn takes(&mut self, other: &Sampled) -> bool {
        let is_one = self.output == other.output
            && self.clock == other.clock
            && self.is_silent == other.is_silent;
        let ends = self.first + self.samples.len() as u64;
        if !is_one || other.first < ends {
            return false;
        }
        let first = (other.first - self.first) as usize;
        self.samples.resize(first, None);
        self.samples.extend(&other.samples);
        true
    }

    /// What of it lies at this time or later.
    fn from(&self, at: i128) -> Option<Sampled> {
        let mut ticks = self.first..self.first + self.samples.len() as u64;
        let first = ticks.find(|&k| self.clock.time(k) >= at)?;
        let left = (first - self.first) as usize;
        Some(Sampled {
            output: self.output.clone(),
            first,
            samples: self.samples[left..].to_vec(),
            clock: self.clock.clone(),
            is_silent: self.is_silent,
        })
    }

    /// The name of the output and the samples as a host gets them in a run that has begun at this time, with a tick of
    /// `show`; none where there are more in a second than can be counted.
    pub(crate) fn told(self, begins: i128, given: i128) -> Option<(String, Samples)> {
        let samples = Samples {
            given: given - begins,
            at: self.clock.time(self.first) - begins,
            rate: u32::try_from(self.clock.rate).ok()?,
            block: u32::try_from(self.clock.block()).unwrap_or(u32::MAX),
            is_silent: self.is_silent,
            samples: self.samples,
        };
        Some((self.output, samples))
    }
}

/// What the last block of its island has given to each output for sound.
#[derive(Clone, Debug, Default)]
pub(crate) struct Blocks(Vec<Sampled>);

impl Blocks {
    /// Takes what a tick has sent, and hands on what its block has given once that is over.
    pub(crate) fn takes(
        &mut self,
        outside: &Outside,
        turn: &Turn<'_>,
        sent: &[(Goal, Effect)],
        is_silent: bool,
        out: &mut Vec<Sampled>,
    ) {
        let (k, clock) = (turn.k, turn.clock);
        let given = || outside.sounds.iter().filter(|of| of.by == turn.owner);
        for (n, of) in given().enumerate() {
            // Several places of an island can give something to one output (DEVICE-65).
            if given().take(n).any(|before| before.sink == of.sink) {
                continue;
            }
            let output = outside.sinks[of.sink].name.as_str();
            if k % clock.block() == 0 {
                self.0.retain(|of| of.output != output);
                self.0.push(Sampled {
                    output: output.to_string(),
                    clock: clock.clone(),
                    first: k,
                    is_silent,
                    samples: Vec::new(),
                });
            }
            let Some(block) = self.0.iter_mut().find(|of| of.output == output) else {
                continue;
            };
            block
                .samples
                .push(match last_value_to(outside, of.sink, sent) {
                    Some(Value::Float(x)) => Some([*x; 2]),
                    Some(Value::Stereo(sides)) => match sides[..] {
                        [Value::Float(left), Value::Float(right)] => Some([left, right]),
                        _ => None,
                    },
                    _ => None,
                });
            if (k + 1) % clock.block() == 0
                && block.is_heard()
                && !out.iter_mut().any(|of| of.takes(block))
            {
                out.push(block.clone());
            }
        }
    }

    /// What lies at this time or later of what was handed on already, now that `Panic` goes on or off.
    pub(crate) fn again(&mut self, is_silent: bool, at: i128) -> Vec<Sampled> {
        self.0 = self.0.iter().filter_map(|of| of.from(at)).collect();
        self.0.iter_mut().for_each(|of| of.is_silent = is_silent);
        let sounds = |of: &&Sampled| of.is_heard();
        self.0.iter().filter(sounds).cloned().collect()
    }
}
