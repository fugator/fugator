//! The lists the comparison goes by: `../stops.txt`, `../crashes.txt` and `../device.txt`.

use std::collections::BTreeMap;

/// The three lists the comparison goes by, each reason or crash -> issue.
#[derive(Default)]
pub struct Lists {
    /// `stops.txt`: the reasons to stop where the model gives values or reports an error.
    pub stops: BTreeMap<String, u32>,
    /// `crashes.txt`: how the model fails itself at broken programs.
    pub crashes: BTreeMap<String, u32>,
    /// `device.txt`: the reasons to stop with a device where the engine says something without one.
    pub device: BTreeMap<String, u32>,
}

impl Lists {
    /// Each from its file; where none is named, from the one beside this program.
    pub fn read(
        stops: Option<String>,
        crashes: Option<String>,
        device: Option<String>,
    ) -> Result<Lists, String> {
        let of = |file: Option<String>, name: &str| {
            read_list(&file.unwrap_or_else(|| format!("{}/{name}", env!("CARGO_MANIFEST_DIR"))))
        };
        Ok(Lists {
            stops: of(stops, "stops.txt")?,
            crashes: of(crashes, "crashes.txt")?,
            device: of(device, "device.txt")?,
        })
    }
}

/// A list, read from lines `<reason> #<issue>`.
fn read_list(file: &str) -> Result<BTreeMap<String, u32>, String> {
    let text = std::fs::read_to_string(file).map_err(|e| format!("{file}: {e}"))?;
    list_of(&text).map_err(|e| format!("{file} {e}"))
}

pub fn list_of(text: &str) -> Result<BTreeMap<String, u32>, String> {
    let mut stops = BTreeMap::new();
    for (k, line) in text.lines().enumerate() {
        let (reason, issue) = line
            .rsplit_once(" #")
            .and_then(|(reason, issue)| Some((reason, issue.parse::<u32>().ok()?)))
            .filter(|(reason, _)| !reason.trim().is_empty() && reason.trim() == *reason)
            .ok_or(format!("line {}: not a reason and #issue: {line:?}", k + 1))?;
        if stops.insert(reason.to_string(), issue).is_some() {
            return Err(format!(
                "line {}: the reason {reason:?} stands twice",
                k + 1
            ));
        }
    }
    Ok(stops)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_list_of_reasons() {
        let list = list_of("reading #12\nform with spaces #7\n").unwrap();
        assert_eq!(list.get("reading"), Some(&12));
        assert_eq!(list.get("form with spaces"), Some(&7));
        for bad in [
            "reading",
            "reading #",
            "reading #x",
            " reading #1",
            "#1",
            "",
            "a #1\na #2",
        ] {
            assert!(list_of(bad).is_err() || bad.is_empty(), "{bad:?} was read");
        }
        assert!(list_of("").unwrap().is_empty());
    }
}
