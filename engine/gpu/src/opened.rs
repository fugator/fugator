//! The GPU as the device of a command, which says on standard error what becomes of it.

use std::any::Any;
use std::sync::Arc as Rc;
use std::sync::Arc;

use fugator::Texels;
use fugator::command::Opened;
use fugator::drawing::Drawing;
use fugator::kernel::{Computed, Device, Given, Kept, Kernel, Kind, Outside, Refusal, There};
use fugator::line::aside;

use crate::Gpu;

/// The GPU, told on standard error. Without one nothing computes in its place (GPU-09).
pub fn open() -> Result<Opened, String> {
    open_telling(|line| aside(&format!("{line}\n")))
}

/// The GPU, and to whom a line is told about each one that is passed over, the one that is taken, and why that is gone.
pub fn open_telling(tell: fn(&str)) -> Result<Opened, String> {
    let passed_over = |of: &str| tell(&format!("no use   {of}"));
    let gpu = Gpu::best(passed_over).map_err(|problem| {
        format!("{problem}, so nothing was computed; the program fugator computes on the CPU")
    })?;
    let in_software = match gpu.is_software() {
        true => ", which is software and no graphics card",
        false => "",
    };
    let teller = Teller {
        name: gpu.name().into(),
        tell,
    };
    tell(&format!("device   {}{in_software}", teller.name));
    Ok(Box::new(Told { gpu, teller }))
}

/// Who tells why a GPU is gone.
#[derive(Clone, Debug)]
struct Teller {
    name: Arc<str>,
    tell: fn(&str),
}

impl Teller {
    fn lost(&self, why: &str) {
        (self.tell)(&format!("lost     {}: {why}", self.name));
    }

    /// Lets these tell, too, where they are gone once someone reads them.
    fn hears_of(&self, texels: &mut [Computed]) {
        for of in texels {
            if let Computed::There(there) = of {
                let there = ToldThere {
                    there: Rc::clone(there),
                    teller: self.clone(),
                };
                *of = Computed::There(Rc::new(there));
            }
        }
    }
}

/// A GPU that tells why it is gone: the answer has only that it is.
struct Told {
    gpu: Gpu,
    teller: Teller,
}

impl Device for Told {
    fn texels(
        &mut self,
        kernel: &Kernel,
        sides: &[u32],
        outside: Outside<'_>,
    ) -> Result<Given, Refusal> {
        let given = self.gpu.texels(kernel, sides, outside);
        if let Err(Refusal::Lost(why)) = &given {
            self.teller.lost(why);
        }
        given
    }

    fn keep(
        &mut self,
        kernel: &Kernel,
        sides: &[u32],
        outside: Outside<'_>,
    ) -> Result<Kept, Refusal> {
        let mut kept = self.gpu.keep(kernel, sides, outside);
        match &mut kept {
            Err(Refusal::Lost(why)) => self.teller.lost(why),
            Err(_) => {}
            Ok(kept) => self.teller.hears_of(&mut kept.texels),
        }
        kept
    }

    fn draw(&mut self, drawing: &Drawing<'_>) -> Result<Vec<Computed>, Refusal> {
        let mut drawn = self.gpu.draw(drawing);
        match &mut drawn {
            Err(Refusal::Lost(why)) => self.teller.lost(why),
            Err(_) => {}
            Ok(texels) => self.teller.hears_of(texels),
        }
        drawn
    }

    fn takes_channels(&self) -> bool {
        self.gpu.takes_channels()
    }
}

/// Texels on such a GPU.
#[derive(Debug)]
struct ToldThere {
    there: Rc<dyn There>,
    teller: Teller,
}

impl There for ToldThere {
    fn kind(&self) -> Kind {
        self.there.kind()
    }

    fn len(&self) -> usize {
        self.there.len()
    }

    fn read(&self) -> Result<Texels, String> {
        self.there.read().inspect_err(|why| self.teller.lost(why))
    }

    fn as_any(&self) -> &dyn Any {
        self.there.as_any()
    }
}
