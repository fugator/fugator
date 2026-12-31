//! The windows with a picture on projectors and other screens, and which of them throws what: each output of a program
//! goes to a projector of its own, and where there are more projectors than outputs several throw parts of one picture.

use std::sync::{Arc, Mutex, PoisonError};
use std::time::Instant;

use fugator::mapping::Beam;
use fugator::picture::Format;

use crate::desk::Desk;
use crate::performer::{Performer, View};
use crate::projector::{Bell, Projector};

/// Rings for whoever draws a picture elsewhere, in all of these windows. The program that performs has it, too, on a
/// thread of its own.
#[derive(Clone, Default)]
pub struct Bells(Arc<Mutex<Vec<Arc<Bell>>>>);

impl Bells {
    /// There is something new.
    pub fn ring(&self) {
        for bell in self.all().iter() {
            bell.rings();
        }
    }

    fn all(&self) -> std::sync::MutexGuard<'_, Vec<Arc<Bell>>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// A window with a picture.
pub struct Beamer {
    /// It keeps this number as long as it is open.
    pub id: usize,
    pub projector: Projector,
    bell: Arc<Bell>,
    /// What it throws; none as long as nobody knows which outputs there are.
    beam: Option<Beam>,
    /// What there is to see of that; none before it was asked for.
    view: Option<View>,
}

impl Beamer {
    pub fn beam(&self) -> Option<&Beam> {
        self.beam.as_ref()
    }

    /// How large the picture is that it throws, and how it lies there.
    pub fn picture(&self) -> Option<Format> {
        self.view.as_ref()?.format()
    }
}

/// All of these windows, in the order in which they were opened.
#[derive(Default)]
pub struct Beamers {
    all: Vec<Beamer>,
    bells: Bells,
    /// How many were opened.
    count: usize,
    /// Whether another program performs than when it was said last what each throws.
    is_another: bool,
}

impl Beamers {
    pub fn bells(&self) -> Bells {
        self.bells.clone()
    }

    pub fn all(&self) -> &[Beamer] {
        &self.all
    }

    pub fn all_mut(&mut self) -> &mut [Beamer] {
        &mut self.all
    }

    pub fn is_empty(&self) -> bool {
        self.all.is_empty()
    }

    /// Opens one more window. It throws the first thing that no other one does.
    pub fn opens(
        &mut self,
        open: impl FnOnce(Arc<Bell>) -> Result<Projector, String>,
    ) -> Result<(), String> {
        let bell = Arc::<Bell>::default();
        let projector = open(Arc::clone(&bell))?;
        self.bells.all().push(Arc::clone(&bell));
        self.count += 1;
        self.all.push(Beamer {
            id: self.count,
            projector,
            bell,
            beam: None,
            view: None,
        });
        Ok(())
    }

    /// Takes the window with this number away.
    pub fn takes(&mut self, id: usize) -> Option<Projector> {
        let at = self.all.iter().position(|of| of.id == id)?;
        let Beamer {
            projector, bell, ..
        } = self.all.remove(at);
        self.bells.all().retain(|of| !Arc::ptr_eq(of, &bell));
        Some(projector)
    }

    /// Nothing performs any more, or another program does from now on: black, until it is known what each throws of that.
    pub fn is_over(&mut self) {
        self.is_another = true;
        for of in &mut self.all {
            of.view = None;
            of.bell.has(None);
        }
    }

    /// The window with this number throws this from now on.
    pub fn turns(&mut self, id: usize, beam: Beam) {
        if let Some(of) = self.all.iter_mut().find(|of| of.id == id)
            && of.beam.as_ref() != Some(&beam)
        {
            (of.beam, of.view) = (Some(beam), None);
        }
    }

    /// Tells each window what it throws of this program, and where which part of that goes.
    pub fn throw(&mut self, desk: &Desk, performer: &Performer) {
        let outputs = desk.outputs();
        if outputs.is_empty() {
            return;
        }
        let mut beams: Vec<_> = self.all.iter().map(|of| of.beam.clone()).collect();
        shares_out(&mut beams, outputs, std::mem::take(&mut self.is_another));
        for (of, beam) in self.all.iter_mut().zip(beams) {
            if of.beam != beam {
                (of.beam, of.view) = (beam, None);
            }
            let Some(beam) = &of.beam else {
                continue;
            };
            if of.view.is_none() {
                of.view = Some(performer.view(&beam.output));
                of.bell.has(of.view.clone());
                of.projector.is_named(&format!("{}: {beam}", desk.name()));
            }
            of.bell.throws(Some(desk.throws(beam)));
        }
    }

    /// Which output each of them throws, and how many pictures in a thousand seconds its screen shows: first those that throw
    /// the first part of one.
    pub fn refreshes(&self) -> Vec<(String, Option<u32>)> {
        let thrown = self.all.iter();
        let mut thrown: Vec<_> = thrown
            .filter_map(|of| Some((of.beam.as_ref()?, of.projector.refreshes())))
            .collect();
        thrown.sort_by_key(|(beam, _)| *beam);
        let of = |(beam, shows): (&Beam, _)| (beam.output.clone(), shows);
        thrown.into_iter().map(of).collect()
    }

    /// When one of them is to be looked after though nothing happens.
    pub fn next(&self) -> Option<Instant> {
        self.all.iter().filter_map(|of| of.projector.next()).min()
    }
}

/// Says what each window throws of a program with these outputs, where that is not said yet or not there any more: the
/// first output that no other one throws. Where all are thrown already, a new window throws the first one again, with a
/// mapping of its own. One that is open stays with what it has when its output is gone, as that can come again with
/// the next version; with another program it does as a new one.
fn shares_out(beams: &mut [Option<Beam>], outputs: &[String], is_another: bool) {
    let is_there = |of: &Beam| outputs.contains(&of.output);
    if is_another {
        // A further part of a picture is nothing by itself.
        let is_first = |of: &Beam| {
            beams
                .iter()
                .flatten()
                .any(|beam| *beam == Beam::of(&of.output))
        };
        let stays = |of: &Beam| is_there(of) && is_first(of);
        let stay: Vec<bool> = beams
            .iter()
            .map(|of| of.as_ref().is_some_and(stays))
            .collect();
        for (beam, stays) in beams.iter_mut().zip(stay) {
            *beam = beam.take().filter(|_| stays);
        }
    }
    for k in 0..beams.len() {
        if beams[k].as_ref().is_some_and(is_there) {
            continue;
        }
        let is_thrown = |of: &Beam| beams.iter().flatten().any(|beam| beam == of);
        let mut all = outputs.iter().map(|output| Beam::of(output));
        let is_free = |of: &Beam| beams.iter().flatten().all(|beam| beam.output != of.output);
        let next = all.find(is_free);
        if next.is_some() {
            beams[k] = next;
        } else if beams[k].is_none()
            && let Some(first) = outputs.first()
        {
            let again = (1..).map(|number| Beam {
                output: first.clone(),
                number,
            });
            let next = { again }.find(|of| !is_thrown(of));
            beams[k] = next;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn thrown<const N: usize>(beams: [&str; N], outputs: &[&str], is_another: bool) -> [String; N] {
        let mut beams = beams.map(|of| (!of.is_empty()).then(|| Beam::read(of)));
        let outputs: Vec<String> = outputs.iter().map(|of| (*of).to_string()).collect();
        shares_out(&mut beams, &outputs, is_another);
        beams.map(|of| of.map_or_else(String::new, |of| of.to_string()))
    }

    /// Each output has a projector of its own as far as there are so many, and what is chosen stays.
    #[test]
    fn a_new_window_throws_what_no_other_does() {
        assert_eq!(thrown(["", ""], &["a", "b"], false), ["a", "b"]);
        assert_eq!(thrown(["b", ""], &["a", "b"], false), ["b", "a"]);
        assert_eq!(thrown(["", "", ""], &["a"], false), ["a", "a 2", "a 3"]);
        // Where one was closed, its part is free again.
        assert_eq!(thrown(["a 2", ""], &["a"], false), ["a 2", "a"]);
        assert_eq!(thrown(["a", "a"], &["a", "b"], false), ["a", "a"]);
    }

    /// An output that is gone from the text for a moment does not bring a picture onto a wall where it does not belong.
    #[test]
    fn a_window_waits_for_its_output() {
        assert_eq!(thrown(["a", "b"], &["a"], false), ["a", "b"]);
        assert_eq!(thrown(["a", "b"], &["a", "c"], false), ["a", "c"]);
        assert_eq!(thrown(["a"], &["main"], false), ["main"]);
    }

    /// With another program every window has something to throw again.
    #[test]
    fn another_program_is_shared_out_anew() {
        assert_eq!(thrown(["a", "b"], &["main"], true), ["main", "main 2"]);
        assert_eq!(thrown(["main", "main 2"], &["a", "b"], true), ["a", "b"]);
        assert_eq!(thrown(["b", "a"], &["a", "b"], true), ["b", "a"]);
        assert_eq!(thrown(["a", "b"], &["b", "c"], true), ["c", "b"]);
        assert_eq!(thrown(["a", "a 2"], &["a", "b"], true), ["a", "a 2"]);
        assert_eq!(thrown(["a 2"], &["a"], true), ["a"]);
        assert_eq!(thrown(["a 3", "a 2"], &["a"], true), ["a", "a 2"]);
    }
}
