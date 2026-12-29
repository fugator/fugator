//! How many pictures a second the screen of a window shows: whoever has the window says it here, and a project that has it
//! ([`crate::project::Project::with_refresh`]) computes as many when it performs (LAG-21).

use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

/// The refresh rate of the screen on which the outputs of a program are seen; none as long as nobody says it.
#[derive(Clone, Debug, Default)]
pub struct Refresh(Arc<AtomicU32>);

impl Refresh {
    /// The screen shows so many thousandths of a picture a second; none where there is no screen, or it does not say so.
    pub fn is(&self, thousandths: Option<u32>) {
        self.0.store(thousandths.unwrap_or(0), Ordering::Relaxed);
    }

    /// The pictures a second as a line of a script says them (LAG-28).
    pub(crate) fn says(&self) -> Option<String> {
        let thousandths = self.0.load(Ordering::Relaxed);
        let (whole, part) = (thousandths / 1000, thousandths % 1000);
        let says = match part {
            0 => whole.to_string(),
            _ => format!("{whole}.{part:03}")
                .trim_end_matches('0')
                .to_string(),
        };
        (thousandths > 0).then_some(says)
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
        assert_eq!(refresh.says(), None);
        for (thousandths, says) in [
            (60_000, "60"),
            (59_940, "59.94"),
            (143_981, "143.981"),
            (23_076, "23.076"),
        ] {
            refresh.is(Some(thousandths));
            assert_eq!(refresh.says().as_deref(), Some(says));
        }
        refresh.is(None);
        assert_eq!(refresh.says(), None);
    }
}
