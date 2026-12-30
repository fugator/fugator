//! One of several rasters that a texel chooses by a number, such as a picture of a folder. To whoever asks which one it is
//! it is chosen between two, one after the other ([`What::Either`]); a step that reads one of its texels reads that raster
//! alone ([`Chosen`]).

use std::rc::Rc;
use std::sync::Arc;

use super::held::{Held, What};
use super::kernel::{Builder, NO_KERNEL};
use super::outside::Shape;
use crate::kernel::Chosen;

/// Such a choice.
pub(super) struct Pick {
    /// What stands for it, by which one finds it again.
    two: Rc<[Held; 2]>,
    /// The step of its number.
    place: usize,
    /// The rasters, by the numbers of their images.
    images: Rc<[usize]>,
}

/// What a step reads of a choice.
pub(super) struct Picked {
    /// The first of its rasters, each with the same ones of the others behind it.
    pub(super) shape: Rc<Shape>,
    pub(super) chosen: Chosen,
}

impl Builder<'_, '_, '_, '_> {
    /// `held`, which is the one of the rasters of these images that has the number of this step: nothing else is computed
    /// on the way to it.
    pub(super) fn as_a_pick(&mut self, mut held: Held, place: usize, images: Rc<[usize]>) -> Held {
        if let What::Either(_, two) = &held.what {
            self.picks.push(Pick {
                two: Rc::clone(two),
                place,
                images,
            });
            held.step = Some(place);
        }
        held
    }

    /// The choice that this raster is, where one step can read it.
    pub(super) fn picked(&mut self, two: &Rc<[Held; 2]>) -> Result<Option<Picked>, &'static str> {
        let Some(pick) = self.picks.iter().rfind(|pick| Rc::ptr_eq(&pick.two, two)) else {
            return Ok(None);
        };
        let (place, images) = (pick.place, Rc::clone(&pick.images));
        let count = images.len();
        let shape = match self.behind_each_other.get(&images) {
            Some(shape) => shape.clone(),
            None => {
                let shape = self.behind_each_other(&images)?;
                self.behind_each_other.insert(images, shape.clone());
                shape
            }
        };
        Ok(shape.map(|shape| Picked {
            shape,
            chosen: Chosen { place, count },
        }))
    }

    /// The rasters of these images once more, so that those that one step reads stand behind each other: all that hold the
    /// first part of a texel, then those of the next one. None where they are not made alike.
    fn behind_each_other(&mut self, images: &[usize]) -> Result<Option<Rc<Shape>>, &'static str> {
        let shapes = images
            .iter()
            .map(|&image| Rc::clone(&self.image_of(image).shape));
        let shapes: Vec<Rc<Shape>> = shapes.collect();
        let parts = shapes.iter().map(|shape| {
            let mut parts = Vec::new();
            parts_of(shape, &mut parts).then_some(parts)
        });
        let Some(parts) = parts.collect::<Option<Vec<Vec<usize>>>>() else {
            return Ok(None);
        };
        let looks = |builder: &Self, of: &[usize]| {
            let looks = of.iter().map(|&raster| {
                let raster = builder.raster_of(raster);
                (raster.texels().kind(), raster.size.sides().len())
            });
            looks.collect::<Vec<_>>()
        };
        let first = looks(self, &parts[0]);
        if first.is_empty() || parts.iter().any(|of| looks(self, of) != first) {
            return Ok(None);
        }
        self.more_parts(images.len() * first.len())?;
        // Those of a colour among the parts are that in the copies, too.
        let is_a_color = |of: &[usize]| self.colors.iter().any(|color| color[..] == *of);
        let colors = (0..first.len()).filter(|&part| {
            let four = parts[0].get(part..part + 4);
            four.is_some_and(is_a_color)
        });
        let colors: Vec<usize> = colors.collect();
        let mut begins = Vec::new();
        for part in 0..first.len() {
            for (k, of) in parts.iter().enumerate() {
                let raster = self.raster_of(of[part]).clone();
                let copy = self.raster(raster);
                self.copies.push((copy, of[part]));
                if k == 0 {
                    begins.push(copy);
                }
            }
        }
        for part in colors {
            let of = |k: usize| [0, 1, 2, 3].map(|channel| begins[part + channel] + k);
            self.colors.extend((0..images.len()).map(of));
        }
        let shape = with_these(&shapes[0], &mut begins.into_iter()).ok_or(NO_KERNEL)?;
        Ok(Some(Rc::new(shape)))
    }
}

/// The numbers of their images where all of these are rasters alone.
pub(super) fn images_of(of: &[Held]) -> Option<Rc<[usize]>> {
    let image = |one: &Held| match one.what {
        What::Raster(image) if one.step.is_none() => Some(image),
        _ => None,
    };
    of.iter().map(image).collect()
}

/// Adds the rasters that a texel of this shape is made of; false where that says too little of it.
fn parts_of(shape: &Shape, parts: &mut Vec<usize>) -> bool {
    match shape {
        Shape::Value(raster) => {
            parts.push(*raster);
            true
        }
        Shape::Record(_, fields) => fields.iter().all(|field| parts_of(field, parts)),
        _ => false,
    }
}

/// The same shape of these rasters.
fn with_these(shape: &Shape, rasters: &mut impl Iterator<Item = usize>) -> Option<Shape> {
    Some(match shape {
        Shape::Value(_) => Shape::Value(rasters.next()?),
        Shape::Record(names, fields) => {
            let fields = fields.iter().map(|field| with_these(field, rasters));
            Shape::Record(Arc::clone(names), fields.collect::<Option<_>>()?)
        }
        _ => return None,
    })
}
