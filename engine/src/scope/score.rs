//! The functions of the library over clips and scores (`95-timeline`, SCORE-04 to SCORE-36).

use super::{Context, Given, Role, Walk};
use crate::library::OverScores;

/// A call of one of these functions that takes what it is called with.
#[derive(Clone, Debug)]
pub(crate) struct ScoreCall {
    pub(crate) of: OverScores,
    /// What stands by its place.
    pub(crate) args: Vec<usize>,
    /// What stands behind a keyword, as the text has it: which of [`OverScores::words`] that is, and the value.
    pub(crate) options: Vec<(usize, usize)>,
}

impl ScoreCall {
    /// What stands behind this word.
    pub(crate) fn option(&self, word: usize) -> Option<usize> {
        let mut options = self.options.iter();
        Some(options.find(|&&(of, _)| of == word)?.1)
    }

    /// All that computes in it, as the text has it.
    pub(crate) fn parts(&self) -> impl Iterator<Item = usize> {
        let options = self.options.iter().map(|&(_, value)| value);
        self.args.iter().copied().chain(options)
    }
}

impl Walk<'_, '_> {
    /// A call of one of them. Its arguments stand by their place first, then those with a keyword (DEFOP-34).
    pub(super) fn over_scores(
        &mut self,
        node: usize,
        of: OverScores,
        given: &[usize],
        context: Context,
    ) {
        if let (OverScores::Score, &[only]) = (of, given)
            && self.is_a_type(only)
        {
            // SCORE-07: the empty score of this type.
            self.out.roles[node] = Role::NoClips(self.type_written(only));
            return self.out.order.push(node);
        }
        match self.score_call(of, given) {
            Some(call) => {
                let parts: Vec<usize> = call.parts().collect();
                self.out.roles[node] = Role::OverScores(call);
                self.children(node, &parts, context);
            }
            None => self.called_wrong(node, given, Given::OverScores(of), false, context),
        }
    }

    /// None where it does not take what stands there, or a word is missing that it needs.
    fn score_call(&self, of: OverScores, given: &[usize]) -> Option<ScoreCall> {
        let (args, named) = given.split_at_checked(of.takes())?;
        let mut options: Vec<(usize, usize)> = Vec::new();
        for pair in named.chunks(2) {
            let &[word, value] = pair else {
                return None;
            };
            let word = self.keyword(word)?;
            let word = of.words().iter().position(|of| *of == word)?;
            if options.iter().any(|&(before, _)| before == word) {
                return None;
            }
            options.push((word, value));
        }
        let call = ScoreCall {
            of,
            args: args.to_vec(),
            options,
        };
        // SCORE-12.
        let is_whole = of != OverScores::Play || call.option(0).is_some();
        is_whole.then_some(call)
    }
}
