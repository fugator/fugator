//! What a program reads of pictures, films, sounds and files, and the sound and the files that it gives to a
//! device (`87-files`, `86-devices`), with their types.

use super::operators::{Call, What};
use super::types::{ANY, AUDIO, BOOL, DURATION, FLOAT, INT, Name, STRING, Type};
use super::waiting::Later;
use super::{Checker, MISFIT};
use crate::device::Ports;
use crate::library::{Figured, Input, Vector};
use crate::medium::Look;
use crate::op::Op;
use crate::part::FAULT;
use crate::port::Clocks;
use crate::scope::{Dimensions, SOUND_TYPES};

/// What a read of a source looks at, as [`Role::Look`](crate::scope::Role::Look) has it.
pub(super) struct Read<'r> {
    pub(super) look: Look,
    pub(super) of: Option<usize>,
    pub(super) args: &'r [usize],
    pub(super) on: Option<usize>,
    pub(super) otherwise: Option<usize>,
}

impl Checker<'_, '_> {
    /// `(texture v t)`, `(audio q t)`, `(ended? q t)`, `(duration q)` or `(count bs)` (FILE-76). Where no source
    /// gives that, nobody knows what it is.
    pub(super) fn look(&mut self, id: usize, read: &Read<'_>) -> Type {
        let options = read.on.iter().chain(&read.otherwise);
        let Some(of) = read.of else {
            let read = read.args.iter().chain(options);
            let args: Vec<Type> = read.map(|&arg| self.typ(arg)).collect();
            self.give_up(&args);
            return ANY;
        };
        let is_a_folder = self.scoped.outside.sources.devices[of].kind.name == "Images";
        for &arg in read.args {
            let got = self.typ(arg);
            match is_a_folder {
                true => self.soon(Later::Place { of: got, node: arg }),
                false => {
                    self.expect(DURATION, got, arg, MISFIT);
                }
            }
        }
        let color = self.types.atom(Name::Vector(Vector::COLOR));
        let picture = self.types.raster(Dimensions::Two, color);
        if let Some(on) = read.on {
            let of = self.typ(on);
            self.soon(Later::Events { of, node: on });
        }
        if let Some(otherwise) = read.otherwise {
            self.expect(picture, self.typ(otherwise), otherwise, MISFIT);
        }
        match read.look {
            Look::Texture => picture,
            Look::Audio => self.sound(id),
            Look::Ended => BOOL,
            Look::Duration => DURATION,
            Look::Count => INT,
            Look::Model => self
                .types
                .atom(Name::Defined(self.scoped.figured(Figured::Model))),
            Look::File => ANY,
        }
    }

    /// The type of `audio` and `(silence)` where they stand (FILE-19).
    pub(super) fn sound(&mut self, id: usize) -> Type {
        match self.scoped.outside.clocks.get(&id) {
            // No island comes there, so any type is right.
            None => ANY,
            Some(&Clocks::WHOLE) => AUDIO,
            Some(&Clocks::SAMPLES) => self.types.atom(Name::Vector(Vector::STEREO)),
            Some(_) => {
                self.leave_open_at(id, SOUND_TYPES);
                ANY
            }
        }
    }

    /// `(WriteText name text)` or `(WriteImage name picture)` (FILE-88).
    pub(super) fn file_to_write(&mut self, id: usize, is_a_picture: bool, args: &[usize]) -> Type {
        match *args {
            [name, content] => {
                self.expect(STRING, self.typ(name), name, MISFIT);
                let of = self.typ(content);
                match is_a_picture {
                    true => self.soon(Later::Presented { of, node: content }),
                    false => {
                        self.expect(STRING, of, content, MISFIT);
                    }
                }
            }
            _ => self.miscalled(id, args),
        }
        self.types.atom(Name::ToWrite { is_a_picture })
    }

    /// `(osc address x…)` (DEVICE-91).
    pub(super) fn osc_message(&mut self, id: usize, args: &[usize]) -> Type {
        match args {
            [address, arguments @ ..] => {
                self.expect(STRING, self.typ(*address), *address, MISFIT);
                for &node in arguments {
                    let of = self.typ(node);
                    self.soon(Later::Argument { of, node });
                }
            }
            [] => self.miscalled(id, args),
        }
        self.types.atom(Name::OscMessage)
    }

    /// What goes into a message for the network: a number, a `Bool`, a string, a vector or a colour (DEVICE-91).
    pub(super) fn is_an_argument(&mut self, of: Type, node: usize) {
        let of = self.types.now(of);
        let is_one = [INT, FLOAT, BOOL, STRING].contains(&of)
            || self.types.vector(of).is_some_and(|of| of != Vector::STEREO);
        if !is_one && !self.types.is_any(of) {
            self.does_not_fit(node);
        }
    }

    /// `(texture bs i)`: a place in the folder or the name of a file in it (FILE-34, FILE-35).
    pub(super) fn is_a_place(&mut self, of: Type, node: usize) {
        if self.types.now(of) != STRING {
            self.expect(INT, of, node, MISFIT);
        }
    }

    /// What stands behind `:on` is events (FILE-17).
    pub(super) fn are_events(&mut self, of: Type, node: usize) {
        if !self.types.is_any(of) && self.types.name(of) != Some(Name::Events) {
            self.does_not_fit(node);
        }
    }

    fn does_not_fit(&mut self, node: usize) {
        let (line, _) = self.blamed(node, MISFIT);
        self.report(MISFIT, line);
    }

    /// What an output for sound gets: an `Audio` or a sample (DEVICE-76).
    pub(super) fn is_heard(&mut self, of: Type, node: usize) {
        let is_whole = self.types.now(of) == AUDIO;
        // Of a hole nobody knows it.
        if !self.types.is_any(of) {
            self.heard.push((node, is_whole));
        }
        if !is_whole && self.types.vector(of) != Some(Vector::STEREO) {
            self.expect(FLOAT, of, node, MISFIT);
        }
    }

    /// A message has a type that its device takes (DEVICE-90, DEVICE-92, FILE-77, FILE-88).
    pub(super) fn is_told(&mut self, of: Type, device: usize, node: usize) {
        let to = &self.scoped.outside.sources.devices[device];
        let fits = match (to.kind.ports, &to.file) {
            (Ports::Lines, Some(entry)) => {
                let want = self.declared(&entry.declared);
                !self.types.is_any(want) && self.types.now(want) == self.types.now(of)
            }
            // Its declaration has a finding.
            (Ports::Lines, None) => true,
            (Ports::Words, _) => self.types.now(of) == STRING,
            (Ports::Osc, _) => self.types.name(of) == Some(Name::OscMessage),
            (Ports::Midi, _) => {
                let messages = [Input::NoteEvent, Input::ControlChange];
                let messages = messages.map(|of| Name::Defined(self.scoped.input(of)));
                self.types.name(of).is_some_and(|of| messages.contains(&of))
            }
            _ => matches!(self.types.name(of), Some(Name::ToWrite { .. })),
        };
        if !fits && !self.types.is_any(of) {
            self.does_not_fit(node);
        }
    }

    /// DEVICE-76: an island that computes samples gives samples to an output for sound, and every other one an
    /// `Audio`.
    pub(super) fn sounds(&mut self) {
        let scoped = self.scoped;
        // DEVICE-21.
        let mut lines = Vec::new();
        for &node in &scoped.outside.misheard {
            let line = self.line(node);
            if !lines.contains(&line) {
                lines.push(line);
                self.finds_beside_the_types(line);
            }
        }
        let mut wrong = Vec::new();
        for of in &scoped.outside.sounds {
            let mut heard = self.heard.iter();
            let fits_not = heard
                .any(|&(node, is_whole)| is_whole != of.is_whole && self.lies_in(node, of.node));
            let place = (self.line(of.node), of.sink);
            if fits_not && !wrong.contains(&place) {
                wrong.push(place);
                self.finds_beside_the_types(place.0);
            }
        }
    }

    /// A type that does not fit in this line, which not the types of its parts say. The model reports it a second time
    /// where something else does not fit in that line (TYPE-21).
    fn finds_beside_the_types(&mut self, line: u32) {
        let found = (line, MISFIT);
        if self.found.contains(&found) || self.there.contains(&found) {
            self.unstated.get_or_insert(FAULT);
        }
        self.there.push(found);
    }

    /// Two sounds at once, or one that a number makes louder (FILE-20); none of another pair.
    pub(super) fn pair_of_sounds(
        &mut self,
        node: usize,
        op: Op,
        [a, b]: [(Type, usize); 2],
    ) -> Option<Type> {
        let is_a_sound = |of: Type| self.types.now(of) == AUDIO;
        let is_beside_a_number = (is_a_sound(a.0) || is_a_sound(b.0))
            && [a, b].iter().any(|of| self.types.is_number(of.0));
        let is_one = match op {
            Op::Add => is_a_sound(a.0) && is_a_sound(b.0),
            Op::Multiply => is_beside_a_number,
            _ => false,
        };
        if !is_one {
            return None;
        }
        self.no_raster_beside(node);
        Some(AUDIO)
    }

    /// What this operator computes with is no texel: no argument of the call is a raster (RASTER-31).
    pub(super) fn no_raster_beside(&mut self, node: usize) {
        let whole = self.given(self.args(node));
        let values = whole.iter().map(|&(of, _)| of).collect();
        self.only_beside_texels(&whole, values);
    }

    /// `pan` over a sound, or over a sample in an island on the sample clock (STEREO-47, STEREO-60).
    pub(super) fn pan(&mut self, id: usize, args: Vec<(Type, usize)>) -> Type {
        let clocks = self.scoped.outside.clocks.get(&id);
        // A hole there is a sound (FIND-17).
        if clocks == Some(&Clocks::WHOLE) && !self.unknown(&args) && self.types.is_plain(args[0].0)
        {
            self.types.unify(AUDIO, args[0].0);
        }
        self.computed(Call {
            node: id,
            what: What::Pan,
            args,
        })
    }

    pub(super) fn panned(&mut self, call: &Call) -> Type {
        let clocks = self.scoped.outside.clocks.get(&call.node).copied();
        let clocks = clocks.unwrap_or_default();
        let [x, p] = call.args[..] else {
            unreachable!("two arguments")
        };
        let of = self.types.now(x.0);
        let gives = match clocks {
            Clocks::SAMPLES => self.types.atom(Name::Vector(Vector::STEREO)),
            Clocks::WHOLE => AUDIO,
            _ if of == AUDIO || self.types.is_any(of) => of,
            _ => self.types.atom(Name::Vector(Vector::STEREO)),
        };
        self.expect(FLOAT, p.0, p.1, MISFIT);
        if clocks.blocks {
            self.leave_open_at(call.node, SOUND_TYPES);
            return ANY;
        }
        let first = Call {
            args: vec![x],
            ..call.clone()
        };
        if self.wrong_ones(&first) {
            return gives;
        }
        // In samples it puts a sample at its place, elsewhere a sound.
        let is_a_sound = of == AUDIO;
        if is_a_sound && clocks.samples || !is_a_sound && clocks.whole {
            let (line, _) = self.blamed(x.1, MISFIT);
            self.report(MISFIT, line);
        } else if !is_a_sound && self.types.vector(of) != Some(Vector::STEREO) {
            self.expect(FLOAT, x.0, x.1, MISFIT);
        }
        gives
    }
}
