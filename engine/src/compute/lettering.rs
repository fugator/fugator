//! Text that is set (`96-lettering`) in a tick: `layout`, what `text` sets for itself, and `hud`, which draws one into a
//! picture. What else draws a text stands with the drawings (`draw.rs`, `texts.rs`).

use std::rc::Rc;

use super::Walk;
use super::cells::Key;
use super::kernel::NO_KERNEL;
use super::lacking::Lacks;
use super::target::Target;
use super::texts::Texts;
use crate::Lack;
use crate::check::BLENDS;
use crate::column::{Column, Data, Mask, Piece};
use crate::draw::{Blend, Kind, View};
use crate::lettering::{ALIGN, ANCHOR, Fonts, Layout, Setting, set};
use crate::library::Vector;
use crate::scope::{Drawing, Lettering, Says, Sets};
use crate::typeface::Faces;

/// How many steps it takes to set a byte of a text: to find the clusters of it, and where they stand.
const STEPS_OF_A_BYTE: usize = 24;

/// How large the text of `hud` is, and how far it lies from the edges of the world (LETTER-43).
const SIZE_OF_A_HUD: f32 = 0.05;
const FROM_THE_EDGE: f32 = 0.05;
/// How much larger than the text the field behind it is, on each side (LETTER-44).
const AROUND: f32 = 0.02;
const FIELD: [f32; 4] = [0.0, 0.0, 0.0, 0.5];
const WHITE: [f32; 4] = [1.0; 4];

/// An option whose value is a keyword: where it stands, which there are, and what the error says where it is another.
type Chosen = (usize, &'static [&'static str], &'static str);

impl Walk<'_, '_, '_> {
    /// `(layout s …)` (LETTER-08).
    pub(super) fn compute_layout(
        &mut self,
        (instance, id): Key,
        of: &Lettering,
        active: Mask,
    ) -> Result<Column, &'static str> {
        let fonts = self.fonts_of(id);
        let choices = of.options.iter().filter_map(|&(sets, value)| {
            let (choice, why) = sets.choice()?;
            Some((value, choice, why))
        });
        let fails = self.chooses_none(instance, choices.collect(), &active);
        let empty = Rc::new(Layout::empty());
        let mut texts = vec![empty; active.len()];
        for lane in (0..active.len()).filter(|&lane| active[lane] && !fails[lane]) {
            texts[lane] = Rc::new(self.set(instance, of, &fonts, lane)?);
        }
        Ok(Column::new(Data::Layout(texts), active))
    }

    /// The fonts for the text of this call. One that the program names is loaded when it waits for that, and until then
    /// the one that is brought along stands in its place (LETTER-03). A recording says only that one is there.
    pub(super) fn fonts_of(&self, id: usize) -> Fonts {
        let named = self.scoped.fonts.get(&id).copied().flatten();
        let content = named.and_then(|font| Some((font, self.content_of(font)?)));
        let Faces { brought, read } = &self.scoped.faces;
        let named = content.and_then(|(font, content)| {
            let name = &self.scoped.outside.sources.devices[font].name;
            content.face().or_else(|| read.get(name)).cloned()
        });
        Fonts::new(named, brought.clone())
    }

    /// The text in this lane.
    pub(super) fn set(
        &mut self,
        instance: usize,
        of: &Lettering,
        fonts: &Fonts,
        lane: usize,
    ) -> Result<Layout, &'static str> {
        let string = |node: usize| match &self.computed((instance, node)).data {
            Data::String(texts) | Data::Keyword(texts) => Rc::clone(&texts[lane]),
            _ => unreachable!("the checker gives a String or a Keyword"),
        };
        let number = |node: usize| match &self.computed((instance, node)).data {
            Data::Float(numbers) => numbers[lane],
            _ => unreachable!("the checker gives a Float"),
        };
        let mut setting = Setting::default();
        for &(sets, value) in &of.options {
            match (sets, sets.choice()) {
                (_, Some((choice, _))) => {
                    let set = setting.with(choice, &string(value));
                    setting = set.expect("another keyword fails before");
                }
                (Sets::Size, _) => setting.size = number(value),
                (Sets::Width, _) => setting.width = Some(number(value)),
                _ => setting.line = number(value),
            }
        }
        let text = string(of.text);
        self.more_steps(text.len().saturating_mul(STEPS_OF_A_BYTE))?;
        self.more_elements(text.len())?;
        set(&text, setting, fonts)
    }

    /// In which of these lanes one of the options has a keyword that it does not know: the call has no value there, and
    /// of several the first in the text says why (DRAW-96, LETTER-22, LETTER-65).
    fn chooses_none(
        &mut self,
        instance: usize,
        choices: Vec<Chosen>,
        active: &[bool],
    ) -> Vec<bool> {
        let mut why: Lacks = vec![None; active.len()];
        for (value, choice, text) in choices {
            let Data::Keyword(words) = &self.computed((instance, value)).data else {
                unreachable!("the checker gives it the type Keyword")
            };
            for (lane, why) in why.iter_mut().enumerate() {
                if active[lane] && why.is_none() && !choice.contains(&&*words[lane]) {
                    *why = Some(Lack::of(text));
                }
            }
        }
        let fails = why.iter().map(Option::is_some).collect();
        self.fails_so(why);
        fails
    }

    /// Whether a drawing names in some lane a way to mix, or to set its text, that there is not: then it has no value
    /// there.
    pub(super) fn draws_in_no_way(
        &mut self,
        instance: usize,
        drawing: &Drawing,
        active: &[bool],
    ) -> bool {
        let choices = drawing.options.iter().filter_map(|&(says, value)| {
            let (choice, why) = match says? {
                Says::Blend => (&BLENDS[..], "blend"),
                Says::Sets(sets) => sets.choice()?,
                _ => return None,
            };
            Some((value, choice, why))
        });
        let fails = self.chooses_none(instance, choices.collect(), active);
        fails.contains(&true)
    }

    /// `(hud b s)` (LETTER-43): the picture as it is where the text has no value (LETTER-45).
    pub(super) fn compute_hud(
        &mut self,
        instance: usize,
        [picture, text]: [usize; 2],
        active: Mask,
    ) -> Result<Column, &'static str> {
        if self.turn.by.is_a_device() {
            return Err(NO_KERNEL);
        }
        let before = self.computed((instance, picture)).data.clone();
        let mut given: Vec<Option<Data>> = vec![None; active.len()];
        for lane in (0..active.len()).filter(|&lane| active[lane]) {
            let of = (instance, text);
            if self.lack(of, lane).is_none() {
                given[lane] = Some(self.hud(&before, of, lane)?);
            }
        }
        let pieces = given.iter().enumerate().map(|(lane, given)| match given {
            Some(given) => (given, 0, 1),
            None => (&before, lane, 1),
        });
        let data = Data::joined(&pieces.collect::<Vec<Piece<'_>>>());
        Ok(Column::new(data, active))
    }

    fn hud(
        &mut self,
        before: &Data,
        (instance, text): Key,
        lane: usize,
    ) -> Result<Data, &'static str> {
        let Data::String(texts) = &self.computed((instance, text)).data else {
            unreachable!("the checker gives a String")
        };
        let text = Rc::clone(&texts[lane]);
        self.more_steps(text.len().saturating_mul(STEPS_OF_A_BYTE))?;
        let setting = Setting::default().with(ALIGN, ":left");
        let setting = setting.and_then(|setting| setting.with(ANCHOR, ":top"));
        let mut setting = setting.expect("there are these");
        setting.size = SIZE_OF_A_HUD;
        let text = set(
            &text,
            setting,
            &Fonts::new(None, self.scoped.faces.brought.clone()),
        )?;
        let color = (None, Some(Kind::Vector(Vector::COLOR)));
        let target = Target::with_the_content(before, lane, false, &[color], Blend::Over);
        let rays = target.rays(View::CANVAS);
        let at = [FROM_THE_EDGE - rays.aspect(), 1.0 - FROM_THE_EDGE, 0.0];
        let [width, height] = text.extent;
        let field = [[-AROUND, width + AROUND], [-(height + AROUND), AROUND]];
        let texts = Texts::before_a_field(at, (&text, WHITE), (field, FIELD));
        self.paints_texts(texts, target, rays)
    }
}
