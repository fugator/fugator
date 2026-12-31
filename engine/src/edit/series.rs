//! Several gestures of one text, one behind the other, as one change of it.

use std::ops::Range;

use super::{Change, Kept, Splice};

impl Change {
    /// None yet: the text as it is.
    pub(crate) fn none(text: &str) -> Change {
        Change::replacing(text, Vec::new())
    }

    /// This change and, behind it, one of the text that it gives, as one change of the text before both. Which expression
    /// is which says only where each stands: `moved` is empty.
    pub(crate) fn then(self, next: Change) -> Change {
        let mut kept = Vec::new();
        for later in &next.kept {
            for own in &self.kept {
                // What both hold of the text between them.
                let start = later.from.start.max(own.to);
                let end = later.from.end.min(own.to + own.from.len());
                if start < end {
                    let from = own.from.start + start - own.to..own.from.start + end - own.to;
                    let to = later.to + start - later.from.start;
                    kept.push(Kept { from, to });
                }
            }
        }
        let named = self.named.iter().filter_map(|of| next.place_of(of));
        let named = named.chain(next.named.iter().cloned()).collect();
        let put = self.put.iter();
        let put = put.filter_map(|(number, of)| Some((*number, next.place_of(of)?)));
        let put = put.chain(next.put.iter().cloned()).collect();
        Change {
            splices: self.splices_with(&next),
            text: next.text,
            kept,
            moved: Vec::new(),
            named,
            put,
        }
    }

    /// What both replace, as if one had done it at once.
    fn splices_with(&self, next: &Change) -> Vec<Splice> {
        let (first, second) = (self.stays(), next.stays());
        let mut splices = Vec::new();
        // How far one has gone in the first text and in the last one.
        let (mut old, mut new) = (0, 0);
        let mut goes_to = |from: usize, to: usize, end: usize| {
            if old < from || new < to {
                splices.push(Splice {
                    range: old..from,
                    text: next.text[new..to].to_string(),
                });
            }
            (old, new) = (end, to + end - from);
        };
        for of in &second {
            for own in &first {
                let start = of.from.start.max(own.to);
                let end = of.from.end.min(own.to + own.from.len());
                if start < end {
                    let from = own.from.start + start - own.to;
                    goes_to(from, of.to + start - of.from.start, from + end - start);
                }
            }
        }
        let before = self.length_before();
        goes_to(before, next.text.len(), before);
        splices
    }

    /// The pieces of the old text between those that are replaced, and where each of them stands in the new one.
    fn stays(&self) -> Vec<Kept> {
        let mut out = Vec::new();
        let (mut at, mut to) = (0, 0);
        let mut stays = |from: Range<usize>, by: usize| {
            let length = from.len();
            if length > 0 {
                out.push(Kept { from, to });
            }
            to += length + by;
        };
        for of in &self.splices {
            stays(at..of.range.start, of.text.len());
            at = of.range.end;
        }
        stays(at..self.length_before(), 0);
        out
    }

    /// How long the old text is.
    fn length_before(&self) -> usize {
        let gone: usize = self.splices.iter().map(|of| of.range.len()).sum();
        let added: usize = self.splices.iter().map(|of| of.text.len()).sum();
        self.text.len() + gone - added
    }
}
