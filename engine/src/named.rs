//! Which devices of a computer a program means by what stands behind `:device` (PLUG-01, PLUG-04).

use crate::leaf::{self, Kind, text_of};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Named {
    /// Those with this name, or else those in whose name it stands.
    By(String),
    /// The one with this number, counted from 0; none where no device can have it.
    Number(Option<usize>),
}

impl Named {
    /// What this word behind `:device` says; none where that is neither a text nor a number.
    pub(crate) fn read(word: &str) -> Option<Named> {
        if let Some(name) = text_of(word) {
            return Some(Named::By(name));
        }
        if leaf::kind(word) != Kind::Number {
            return None;
        }
        let number: Option<f64> = word.parse().ok();
        let number = number.filter(|number| *number >= 0.0 && number.fract() == 0.0);
        Some(Named::Number(number.map(|number| number as usize)))
    }

    /// Which of the devices with these names it means, each by its place among them. They stand in the order in which the
    /// system names them.
    pub fn among<N: AsRef<str>>(&self, names: &[N]) -> Vec<usize> {
        let which = |is_meant: &dyn Fn(&str) -> bool| -> Vec<usize> {
            (0..names.len())
                .filter(|&k| is_meant(names[k].as_ref()))
                .collect()
        };
        match self {
            Named::Number(number) => number.filter(|&k| k < names.len()).into_iter().collect(),
            Named::By(name) => {
                let whole = which(&|of| of == name);
                match whole.is_empty() {
                    true => which(&|of| of.contains(name.as_str())),
                    false => whole,
                }
            }
        }
    }

    /// Why there is none, for a person: these are there instead, all of them and in the order in which a number counts them.
    pub fn is_none_of<N: AsRef<str>>(&self, names: impl IntoIterator<Item = N>) -> String {
        let names = names.into_iter().map(|name| format!("{:?}", name.as_ref()));
        let (what, names) = match self {
            Named::By(_) => {
                let mut names: Vec<String> = names.collect();
                names.dedup();
                ("name", names)
            }
            Named::Number(_) => {
                let names = names.enumerate().map(|(k, name)| format!("{k} {name}"));
                ("number", names.collect())
            }
        };
        format!("there is none of this {what}, but {}", names.join(", "))
    }
}

#[cfg(test)]
mod tests {
    use super::Named;

    /// PLUG-01, PLUG-04.
    #[test]
    fn a_part_of_a_name_or_a_number_is_enough() {
        let meant = |word: &str, names: &[&str]| Named::read(word).unwrap().among(names);
        let keys = [
            "Keystation 49 MK3",
            "Arturia KeyStep 32",
            "K3",
            "Keystation 88",
        ];
        assert_eq!(meant("\"Keystation\"", &keys), [0, 3]);
        assert_eq!(meant("\"K3\"", &keys), [2]);
        assert_eq!(meant("\"K3\"", &keys[..2]), [0]);
        assert_eq!(meant("\"keystation\"", &keys), []);
        assert_eq!(meant("\"K3\"", &["K3", "K3", "K3 Mini"]), [0, 1]);
        for (word, is) in [("0", 0), ("3", 3), ("1.0", 1)] {
            assert_eq!(meant(word, &keys), [is]);
        }
        for word in ["4", "-1", "0.5", "99999999999999999999999"] {
            assert_eq!(meant(word, &keys), []);
        }
        assert_eq!(meant("\"0\"", &keys), []);
        for word in ["K3", ":default", "_"] {
            assert_eq!(Named::read(word), None);
        }
        // Whoever counts in what it says finds the number of each.
        let says = Named::Number(Some(4)).is_none_of(["C920", "C920", "OBS"]);
        assert!(says.ends_with(r#"0 "C920", 1 "C920", 2 "OBS""#), "{says}");
        let says = Named::By("K3".to_string()).is_none_of(["C920", "C920", "OBS"]);
        assert!(says.ends_with(r#"but "C920", "OBS""#), "{says}");
    }
}
