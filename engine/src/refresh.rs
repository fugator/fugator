//! How many pictures a second the screens show on which the outputs of a program are seen: whoever has the windows says it
//! here, and a project that has it ([`crate::project::Project::with_refresh`]) computes as many when it performs (LAG-21).

use std::sync::{Arc, Mutex, PoisonError};

/// The refresh rates of the screens on which the outputs of a program are seen, each in thousandths of a picture a second;
/// none as long as nobody says it.
#[derive(Clone, Debug, Default)]
pub struct Refresh(Arc<Mutex<Seen>>);

#[derive(Debug, Default)]
struct Seen {
    /// Where all outputs are seen that nothing throws.
    here: Option<u32>,
    /// Which output each projector throws, and what its screen shows, in the order in which they count.
    thrown: Vec<(String, Option<u32>)>,
}

impl Refresh {
    /// The screen on which one sees every output shows so many thousandths of a picture a second; none where there is no
    /// screen, or it does not say so. Those that projectors throw go by the screen of the first of these.
    pub fn is(&self, here: Option<u32>, thrown: Vec<(String, Option<u32>)>) {
        *self.seen() = Seen { here, thrown };
    }

    /// The pictures a second at this output as a line of a script says them (LAG-28).
    pub(crate) fn says(&self, output: &str) -> Option<String> {
        let seen = self.seen();
        let thrown = seen.thrown.iter().find(|(of, _)| of == output);
        let thousandths = thrown.map_or(seen.here, |&(_, shows)| shows)?;
        let (whole, part) = (thousandths / 1000, thousandths % 1000);
        let says = match part {
            0 => whole.to_string(),
            _ => format!("{whole}.{part:03}")
                .trim_end_matches('0')
                .to_string(),
        };
        (thousandths > 0).then_some(says)
    }

    fn seen(&self) -> std::sync::MutexGuard<'_, Seen> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl PartialEq for Refresh {
    fn eq(&self, other: &Refresh) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

impl Eq for Refresh {}

#[cfg(test)]
mod tests {
    use super::Refresh;

    #[test]
    fn a_rate_is_written_as_it_is() {
        let refresh = Refresh::default();
        assert_eq!(refresh.says("main"), None);
        for (thousandths, says) in [
            (60_000, "60"),
            (59_940, "59.94"),
            (143_981, "143.981"),
            (23_076, "23.076"),
        ] {
            refresh.is(Some(thousandths), Vec::new());
            assert_eq!(refresh.says("main").as_deref(), Some(says));
        }
        for none in [None, Some(0)] {
            refresh.is(none, Vec::new());
            assert_eq!(refresh.says("main"), None);
        }
    }

    /// An output goes by the first projector that throws it, also where that one stands on no screen, and else by the desk.
    #[test]
    fn each_output_has_the_rate_of_its_projector() {
        let refresh = Refresh::default();
        let thrown = [
            ("wand", Some(50_000)),
            ("boden", None),
            ("wand", Some(144_000)),
        ];
        let thrown = thrown.map(|(of, shows)| (of.to_string(), shows));
        refresh.is(Some(60_000), thrown.to_vec());
        assert_eq!(refresh.says("wand").as_deref(), Some("50"));
        assert_eq!(refresh.says("boden"), None);
        assert_eq!(refresh.says("decke").as_deref(), Some("60"));
    }
}
