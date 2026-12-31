//! Which pictures of a film or of a folder were not there yet when a tick read them (`87-files`, MEDIA-05, MEDIA-06). How
//! fast a computer unpacks no program says, so that is an input as what stands in a file: a line of a script holds it,
//! and a rehearsal with that line shows the same picture without the files.

use std::collections::HashMap;

use crate::Value;
use crate::leaf::{self, Kind as Leaf, string_of};
use crate::message::written;
use crate::read::Tree;

/// The reason to stop at the number of a picture that the engine does not count so far.
const LARGE: &str = crate::medium::LARGE;

/// A picture as a line of a script names it.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Named {
    /// One of a film, by its number.
    Number(usize),
    /// One of a folder, by its name there.
    Name(String),
}

/// A picture that was not there in time.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Late {
    pub(crate) picture: Named,
    /// The number of the one that stood in its place (FILE-06); none where none did.
    pub(crate) shows: Option<usize>,
}

impl Late {
    /// What a line of a script says of a source of this kind, such as `:late 26 :shows 25` or `:late "a.jpg"`; none
    /// where it is not written so.
    pub(crate) fn written(kind: &str, tree: &Tree<'_>) -> Option<Result<Late, &'static str>> {
        let leaves = tree.tops().iter().map(|&top| tree.leaf(top));
        let leaves = leaves.collect::<Option<Vec<&str>>>()?;
        let (picture, shows) = match leaves[..] {
            [":late", picture] => (picture, None),
            [":late", picture, ":shows", shows] => (picture, Some(shows)),
            _ => return None,
        };
        if kind == "Images" {
            let is_a_name = leaf::kind(picture) == Leaf::String && shows.is_none();
            let picture = is_a_name.then(|| Named::Name(string_of(picture)))?;
            return Some(Ok(Late {
                picture,
                shows: None,
            }));
        }
        let is_a_number = |text: &str| text.bytes().all(|c| c.is_ascii_digit());
        if kind != "Video" || !is_a_number(picture) || !shows.is_none_or(is_a_number) {
            return None;
        }
        // One that the engine does not count so far no film has.
        let picture = Named::Number(picture.parse().unwrap_or(usize::MAX));
        let shows = shows
            .map(|text| text.parse().map_err(|_| LARGE))
            .transpose();
        Some(shows.map(|shows| Late { picture, shows }))
    }

    /// The same as such a line says it.
    pub(crate) fn line(&self) -> String {
        let picture = match &self.picture {
            Named::Number(number) => number.to_string(),
            Named::Name(name) => written(&Value::String(name.clone())),
        };
        let shows = self.shows.map(|number| format!(" :shows {number}"));
        format!(":late {picture}{}", shows.unwrap_or_default())
    }
}

/// Which picture stands where a tick reads one, in one tick of `show`: that is found out once, and holds for every tick
/// that begins in it (MEDIA-06). No island reads a picture so far whose ticks begin between two of `show`; one that does
/// can find another content there than the tick before it, and has to ask that anew.
#[derive(Debug, Default)]
pub(crate) struct Stands {
    /// What the lines of a script say of these sources, by their numbers, and these pictures; none where none stands.
    said: HashMap<(usize, Named), Option<usize>>,
    /// What was found out, by the numbers of the pictures: two files of a folder can have one name.
    found: HashMap<(usize, usize), Option<usize>>,
    /// The tick of `show` of which it says so.
    k: u64,
    /// Those that were not there, and that no line has said, each with that tick and its source.
    late: Vec<(u64, usize, Late)>,
}

impl Stands {
    /// This tick of `show` begins.
    pub(crate) fn begins(&mut self, k: u64) {
        self.k = k;
        self.said.clear();
        self.found.clear();
    }

    /// The same for a tick of `main` that goes on while the next ones of `show` begin: it finds what holds where it began.
    pub(crate) fn go_with_a_tick(&self) -> Stands {
        Stands {
            said: self.said.clone(),
            found: self.found.clone(),
            k: self.k,
            late: Vec::new(),
        }
    }

    /// That tick is over, and this is what it has found out.
    pub(crate) fn come_back(&mut self, of: Stands) {
        self.late.extend(of.late);
        if of.k == self.k {
            self.found = of.found;
        }
    }

    /// A line of a script says that this one is not there.
    pub(crate) fn lacks(&mut self, source: usize, late: Late) {
        self.said.insert((source, late.picture), late.shows);
    }

    /// The number of the picture that stands where a tick reads this one, whose number is `number`; none where none does.
    /// `finds` looks which one that is where nothing says so yet.
    pub(crate) fn instead_of(
        &mut self,
        source: usize,
        (picture, number): (Named, usize),
        finds: impl FnOnce() -> Option<usize>,
    ) -> Option<usize> {
        let of = (source, picture);
        if let Some(shows) = self.said.get(&of) {
            return *shows;
        }
        *self.found.entry((source, number)).or_insert_with(|| {
            let shows = finds();
            if shows != Some(number) {
                let picture = of.1;
                self.late.push((self.k, source, Late { picture, shows }));
            }
            shows
        })
    }

    /// Those that were not there since this was asked last, each with the tick of `show` in which that was found out, and with
    /// its source.
    pub(crate) fn told(&mut self) -> Vec<(u64, usize, Late)> {
        std::mem::take(&mut self.late)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::read;

    fn of(kind: &str, line: &str) -> Option<Late> {
        let tree = read::read(line).ok()?;
        Late::written(kind, &tree)?.ok()
    }

    /// MEDIA-05: what a recording says of such a picture is a line that a script takes, and it says the same.
    #[test]
    fn a_line_comes_back_as_it_was_written() {
        let numbers = [(0, None), (26, Some(25)), (usize::MAX, Some(0))];
        let of_films = numbers.map(|(picture, shows)| ("Video", Named::Number(picture), shows));
        let names = ["a.jpg", "zwei Wörter.png", "\"\\.webp"];
        let of_folders = names.map(|name| ("Images", Named::Name(name.to_string()), None));
        for (kind, picture, shows) in of_films.into_iter().chain(of_folders) {
            let late = Late { picture, shows };
            assert_eq!(of(kind, &late.line()), Some(late));
        }
    }

    /// MEDIA-06: what is found out in a tick of `show` holds until the next, and is told once.
    #[test]
    fn a_picture_is_looked_for_once_in_each_tick_of_show() {
        let mut stands = Stands::default();
        stands.begins(7);
        let picture = || (Named::Number(26), 26);
        assert_eq!(stands.instead_of(0, picture(), || Some(24)), Some(24));
        assert_eq!(stands.instead_of(0, picture(), || Some(26)), Some(24));
        assert_eq!(stands.instead_of(1, picture(), || Some(26)), Some(26));
        let late = Late {
            picture: Named::Number(26),
            shows: Some(24),
        };
        assert_eq!(stands.told(), [(7, 0, late)]);
        assert_eq!(stands.told(), []);
        stands.begins(8);
        assert_eq!(stands.instead_of(0, picture(), || Some(26)), Some(26));
        assert_eq!(stands.told(), []);
    }

    /// Two files of a folder can have one name, such as `ké.png` once with one character and
    /// once with two: a line means both, and otherwise each is looked for by itself.
    #[test]
    fn two_pictures_of_one_name_are_two() {
        let mut stands = Stands::default();
        let picture = |number| (Named::Name("a.jpg".to_string()), number);
        for number in [0, 1] {
            let finds = || Some(number);
            assert_eq!(stands.instead_of(0, picture(number), finds), Some(number));
        }
        stands.begins(1);
        let late = Late {
            picture: picture(0).0,
            shows: None,
        };
        stands.lacks(0, late);
        for number in [0, 1] {
            let finds = || Some(number);
            assert_eq!(stands.instead_of(0, picture(number), finds), None);
        }
        assert_eq!(stands.told(), []);
    }
}
