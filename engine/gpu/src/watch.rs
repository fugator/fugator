//! WGSL that says whether a number that a texel needs left the finite ones, where the engine stops, and
//! which marks it needs, for the notes of the kernel. Which texels need a step says a `Bool` for each
//! (`n` and its number), from the last step on: a branch of an `if` that a texel does not take does not
//! count for it (IF-02).
//!
//! In a loop that is said for each round, before the loop can end and before the next one begins.
//! There `left` and the number of the loop says whether one of its rounds met such a number, and `o`
//! with that and the number of a step before the loop whether a round needed that one. Both count
//! only where the texel needs what the loop gives, and that is said behind it.

use std::collections::BTreeMap;

use fugator::kernel::{Loop, Need};

use crate::kernel::{Kernel, OfARaster, What};
use crate::wgsl::name;

/// What a kernel says about its steps, for the text that watches them.
pub(crate) struct Watch<'k> {
    kernel: &'k Kernel,
    needs: &'k [Vec<Need>],
    loops: &'k [Loop],
    /// For each step whether it, or one that it is computed from, can leave the finite numbers or is a
    /// mark. No other needs to be watched.
    watched: Vec<bool>,
}

/// One pass over the steps of a round, or over those outside every loop, from the last one on.
struct Pass<'w> {
    watch: &'w Watch<'w>,
    /// The loop whose round it is.
    around: Option<&'w Loop>,
    /// The step that needs the others.
    root: usize,
    /// For each step whether the pass has said who needs it, and whether every texel does.
    said: Vec<Option<bool>>,
    text: String,
}

impl<'k> Watch<'k> {
    pub(crate) fn of(kernel: &'k Kernel, of: &'k OfARaster) -> Watch<'k> {
        let OfARaster { needs, loops, .. } = of;
        let mut watched = vec![false; needs.len()];
        for (k, of) in needs.iter().enumerate() {
            watched[k] |= matches!(kernel.steps[k].0, What::Rounded(_) | What::Mark);
            if watched[k] {
                of.iter().for_each(|need| watched[need.by] = true);
            }
        }
        Watch {
            kernel,
            needs,
            loops,
            watched,
        }
    }

    /// After all steps; and for each mark WGSL that says whether the texel needs it.
    pub(crate) fn at_the_end(&self) -> (String, BTreeMap<usize, String>) {
        let last = self.needs.len() - 1;
        let pass = self.pass(None, last);
        let steps = self.kernel.steps.iter().enumerate();
        let marks = steps.filter(|(_, (what, _))| matches!(what, What::Mark));
        let marks = marks.map(|(k, _)| {
            let needed = match pass.said[k] {
                Some(true) => String::from("true"),
                Some(false) => format!("n{k}"),
                None => String::from("false"),
            };
            (k, needed)
        });
        let marks = marks.collect();
        let text = match pass.text {
            text if text.is_empty() => text,
            text => format!(
                "  var left = false;\n{text}  if left {{ atomicStore(&not_finite, 1u); }}\n"
            ),
        };
        (text, marks)
    }

    /// Before a loop: what its rounds say.
    pub(crate) fn before(&self, begin: usize) -> String {
        let of = self.loop_at(begin);
        if !self.watched[of.next] {
            return String::new();
        }
        let mut text = format!("  var left{begin} = false;\n");
        for step in self.outer(of, of.next) {
            text += &format!("  var {} = false;\n", outer(of, step));
        }
        text
    }

    /// In a round, before the step that ends the loop or the round.
    pub(crate) fn in_a_round(&self, begin: usize, root: usize) -> String {
        match self.pass(Some(self.loop_at(begin)), root).text {
            text if text.is_empty() => text,
            text => format!("  {{\n{text}  }}\n"),
        }
    }

    fn loop_at(&self, begin: usize) -> &Loop {
        let mut loops = self.loops.iter();
        loops.find(|of| of.begin == begin).expect("it ends")
    }

    /// The steps before a loop that a step in it takes, up to this one, and that have to be watched.
    fn outer(&self, of: &Loop, root: usize) -> impl Iterator<Item = usize> {
        (0..of.begin).filter(move |&step| {
            let mut needs = self.needs[step].iter();
            self.watched[step] && needs.any(|need| of.begin < need.by && need.by <= root)
        })
    }

    fn pass<'w>(&'w self, around: Option<&'w Loop>, root: usize) -> Pass<'w> {
        let mut pass = Pass {
            watch: self,
            around,
            root,
            said: vec![None; self.needs.len()],
            text: String::new(),
        };
        pass.go();
        pass
    }
}

impl Pass<'_> {
    fn go(&mut self) {
        let from = self.around.map_or(0, |of| of.begin + 1);
        let left = match self.around {
            None => String::from("left"),
            Some(of) => format!("left{}", of.begin),
        };
        self.said[self.root] = Some(true);
        for k in (from..=self.root).rev() {
            if self.inner(k).is_some() || !self.watch.watched[k] {
                continue;
            }
            if k != self.root {
                let needed = self.needed(k);
                let always = needed.iter().any(|needed| needed == "true");
                if needed.is_empty() {
                    continue;
                }
                self.said[k] = Some(always);
                if !always {
                    self.text += &format!("  let n{k} = {};\n", needed.join(" || "));
                }
            }
            let met = match self.watch.kernel.steps[k].0 {
                What::Rounded(_) => format!("beyond({})", name(k)),
                What::Next(begin, _) if k != self.root => format!("left{begin}"),
                _ => continue,
            };
            let needed = match self.said[k] {
                Some(true) => String::new(),
                _ => format!("n{k} && "),
            };
            self.text += &format!("  {left} |= {needed}{met};\n");
        }
        let Some(around) = self.around else {
            return;
        };
        let steps: Vec<usize> = self.watch.outer(around, self.root).collect();
        for step in steps {
            let needed = self.needed(step);
            if !needed.is_empty() {
                let needed = needed.join(" || ");
                self.text += &format!("  {} |= {needed};\n", outer(around, step));
            }
        }
    }

    /// The outermost loop in the round, or outside every loop, to which this step belongs.
    fn inner(&self, step: usize) -> Option<&Loop> {
        let loops = self.watch.loops.iter();
        // They stand in the order in which they end.
        let mut here = loops.rev().filter(|of| match self.around {
            None => true,
            Some(around) => around.holds(of.begin),
        });
        here.find(|of| of.holds(step))
    }

    /// Where this step is needed: `Bool`s in WGSL of which one has to hold.
    fn needed(&self, step: usize) -> Vec<String> {
        let mut all = Vec::new();
        for need in &self.watch.needs[step] {
            let (by, under) = match self.inner(need.by) {
                None => {
                    let under = need.under.map(|(condition, holds)| match holds {
                        true => name(condition),
                        false => format!("!{}", name(condition)),
                    });
                    (need.by, under)
                }
                Some(of) => (of.next, Some(outer(of, step))),
            };
            let needed = match (self.said[by], under) {
                (None, _) => continue,
                (Some(true), None) => String::from("true"),
                (Some(true), Some(under)) => under,
                (Some(false), None) => format!("n{by}"),
                (Some(false), Some(under)) => format!("(n{by} && {under})"),
            };
            if !all.contains(&needed) {
                all.push(needed);
            }
        }
        all
    }
}

/// The name of the `Bool` that says whether a round of the loop needed this step before it.
fn outer(of: &Loop, step: usize) -> String {
    format!("o{}_{step}", of.begin)
}
