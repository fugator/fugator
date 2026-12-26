//! Text in a picture (`96-lettering`): the types of `layout` and `hud`, and of what `draw-text` and `text` read of what
//! they draw; and what is wrong with a text once the types are known.

use super::sizes::shown_behind;
use super::types::{ANY, FLOAT, KEYWORD, LAYOUT, Name, STRING, Type};
use super::waiting::Later;
use super::{Checker, MISFIT};
use crate::library::{Spatial, Vector};
use crate::scope::{Drawing, Lettering, Role, Says, Sets};

/// What `draw-text` reads of an element, from a slot or from the field of that name (LETTER-31, LETTER-33).
const READS: [(&str, Says); 4] = [
    ("text", Says::Text),
    ("at", Says::At),
    ("color", Says::Color),
    ("pose", Says::Pose),
];

impl<'t> Checker<'t, '_> {
    /// `(layout s :size x …)` (LETTER-08).
    pub(super) fn layout(&mut self, of: &Lettering) -> Type {
        self.expect(STRING, self.typ(of.text), of.text, MISFIT);
        for &(sets, value) in &of.options {
            let want = match sets.choice() {
                Some(_) => KEYWORD,
                None => FLOAT,
            };
            self.expect(want, self.typ(value), value, MISFIT);
        }
        LAYOUT
    }

    /// `(hud b s)` (LETTER-43).
    pub(super) fn hud(&mut self, picture: usize, text: usize) -> Type {
        let of = self.type_of_a_picture();
        self.expect(of, self.typ(picture), picture, MISFIT);
        self.expect(STRING, self.typ(text), text, MISFIT);
        let given = [picture, text].map(|node| (self.typ(node), node));
        match self.has_a_hole(&given) {
            true => ANY, // TYPE-30
            false => of,
        }
    }

    /// What `text` sets, and how (LETTER-41, LETTER-42): the type of what it draws.
    pub(super) fn text_drawn(&mut self, drawing: &Drawing) -> Type {
        self.layout(&drawing.lettering());
        self.expect_option(FLOAT, drawing, Says::Opacity);
        self.spatial(Spatial::Text)
    }

    /// What `draw-text` draws one by one, once it is known whether a `Layout` stands there alone (LETTER-32).
    pub(super) fn text_or_texts(&mut self, got: Type, item: usize, out: Type) {
        if self.types.name(got) == Some(Name::Layout) {
            let alone = self.spatial(Spatial::Text);
            return self.becomes(alone, out, item);
        }
        self.element_into(got, item, out);
    }

    /// What `draw-text` and `text` read of an element (LETTER-31, LETTER-33).
    pub(super) fn reads_of_a_text(&mut self, id: usize, drawing: &Drawing, element: Type) {
        for (_, says) in READS {
            if let Some(slot) = drawing.option(says) {
                self.soon(Later::Slot {
                    says,
                    got: self.typ(slot),
                    element,
                    node: slot,
                });
            }
        }
        self.soon(Later::Lettered { element, node: id });
    }

    /// Behind such a word stands a value or a `fn` that gives one for the element (LETTER-33).
    pub(super) fn slot_of_a_text(&mut self, says: Says, got: Type, element: Type, node: usize) {
        if self.types.name(got) != Some(Name::Function) {
            return self.fits_a_text(says, got, node);
        }
        let gives = match self.wanted_of_a_text(says) {
            Some(want) => want,
            None => self.types.var(self.line(node)),
        };
        let slot = self.types.function(&[element], gives);
        self.expect(slot, got, node, MISFIT);
        self.fits_a_text(says, gives, node);
    }

    /// The fields of the element that no slot stands for, once it is known.
    pub(super) fn fields_of_a_text(&mut self, element: Type, node: usize) {
        let Role::Draw(drawing) = &self.scoped.roles[node] else {
            unreachable!("a text is drawn")
        };
        let Some(Name::Defined(record)) = self.types.name(element) else {
            return;
        };
        for (name, says) in READS {
            if drawing.option(says).is_none()
                && let Some(got) = self.field_of_a_record(record, name)
            {
                self.fits_a_text(says, got, node);
            }
        }
    }

    /// The type of what is read there; none for a place, which has two or three components (LETTER-31).
    fn wanted_of_a_text(&mut self, says: Says) -> Option<Type> {
        Some(match says {
            Says::Text => LAYOUT,
            Says::Color => self.types.atom(Name::Vector(Vector::COLOR)),
            Says::Pose => self.spatial(Spatial::Pose),
            _ => return None,
        })
    }

    fn fits_a_text(&mut self, says: Says, got: Type, node: usize) {
        match self.wanted_of_a_text(says) {
            Some(want) => {
                self.expect(want, got, node, MISFIT);
            }
            None => self.soon(Later::At { got, node }),
        }
    }

    /// The place of a text is a `Vec2` or a `Vec3` (LETTER-31).
    pub(super) fn place_of_a_text(&mut self, got: Type, node: usize) {
        let is_one = match self.types.name(got) {
            Some(Name::Vector(of)) => [Vector::VEC2, Vector::VEC3].contains(&of),
            _ => self.types.is_any(got),
        };
        if !is_one {
            let (line, _) = self.blamed(node, MISFIT);
            self.report(MISFIT, line);
        }
    }

    /// An element without a field `text`, where the call has no `:text` (LETTER-40).
    pub(super) fn element_without_a_text(&mut self, node: usize, drawing: &Drawing, element: Type) {
        if drawing.option(Says::Text).is_some() || !self.is_known(element) {
            return;
        }
        let text = match self.types.name(element) {
            Some(Name::Defined(record)) => self.field_of_a_record(record, "text"),
            _ => None,
        };
        if text.is_none() {
            self.found_there("E-ZEICHNEN-05", self.line(node));
        }
    }

    /// The text shows another keyword behind `:align`, `:anchor` or `:digits`, one finding for each of them (LETTER-21).
    pub(super) fn another_setting(&mut self) {
        let tree = self.tree;
        for node in 0..self.scoped.roles.len() {
            let Some("layout" | "text") = self.scoped.form_at(tree, node) else {
                continue;
            };
            let Some((_, options)) = tree.options_apart(&tree.children(node)[1..]) else {
                continue;
            };
            for (word, value) in options {
                let sets = tree.keyword(word).and_then(Sets::of);
                let Some((choice, _)) = sets.and_then(Sets::choice) else {
                    continue;
                };
                let shown = shown_behind(tree, self.scoped, value);
                let mut words = shown.literals.iter().filter_map(|&k| tree.keyword(k));
                if words.any(|word| !choice.contains(&word)) {
                    self.found_there("E-SCHRIFT-01", self.line(node));
                }
            }
        }
    }
}
