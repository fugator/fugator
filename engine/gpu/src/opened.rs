//! The GPU as the device of a command, which says on standard error what becomes of it.

use std::any::Any;
use std::rc::Rc;
use std::sync::Arc;

use fugator::Texels;
use fugator::command::Opened;
use fugator::drawing::Drawing;
use fugator::kernel::{
    Beyond, Computed, Device, Given, Kept, Kernel, Kind, Outside, Parts, Refusal, There,
};
use fugator::line::aside;
use fugator::picture::Lies;

use crate::Gpu;

/// The GPU, told on standard error. Without one nothing computes in its place (GPU-09).
pub fn open() -> Result<Opened, String> {
    open_telling(|line| aside(&format!("{line}\n")))
}

/// The GPU, and to whom a line is told about each one that is passed over, the one that is taken, and why that is gone.
pub fn open_telling(tell: fn(&str)) -> Result<Opened, String> {
    opened(|passed_over| Gpu::best(passed_over), tell)
}

/// The same for a program that windows show: they have the same device, so that its pictures stay there.
pub fn open_to_show(tell: fn(&str)) -> Result<Opened, String> {
    opened(|passed_over| Gpu::best_to_show(passed_over), tell)
}

fn opened(
    best: impl FnOnce(&mut dyn FnMut(&str)) -> Result<Gpu, String>,
    tell: fn(&str),
) -> Result<Opened, String> {
    let mut passed_over = |of: &str| tell(&format!("no use   {of}"));
    let gpu = best(&mut passed_over).map_err(|problem| {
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
                *of = Computed::There(self.told(Rc::clone(there)));
            }
        }
    }

    fn told(&self, there: Rc<dyn There>) -> Rc<dyn There> {
        let teller = self.clone();
        Rc::new(ToldThere { there, teller })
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

    fn end_a_tick(&mut self) -> Result<(), String> {
        let ended = self.gpu.end_a_tick();
        ended.inspect_err(|why| self.teller.lost(why))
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

    fn read_all(&self, all: &[&Rc<dyn There>]) -> Result<Vec<Texels>, String> {
        let read = self.there.read_all(all);
        read.inspect_err(|why| self.teller.lost(why))
    }

    fn lie(&self, all: &[&Rc<dyn There>]) -> Option<Arc<dyn Lies>> {
        self.there.lie(all)
    }

    fn beyond(&self) -> Beyond {
        self.there.beyond()
    }

    fn settled(&self, parts: Parts<'_>) -> Option<Result<Vec<Rc<dyn There>>, String>> {
        let settled = self.there.settled(parts)?;
        let settled = settled.inspect_err(|why| self.teller.lost(why));
        Some(settled.map(|all| {
            all.into_iter()
                .map(|there| self.teller.told(there))
                .collect()
        }))
    }

    fn as_any(&self) -> &dyn Any {
        self.there.as_any()
    }
}

/// It tells why a GPU is gone, to whoever reads texels and at the end of a tick in which nobody does.
#[test]
fn it_tells_why_a_gpu_is_gone() {
    use std::cell::RefCell;

    use crate::gpu::{Then, finds_no_memory, ticks};
    thread_local! {
        static LINES: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    }
    let ends = |body: &str, goes: fn(&Gpu)| {
        for gpu in Gpu::all() {
            let gpu = gpu.unwrap();
            let teller = Teller {
                name: gpu.name().into(),
                tell: |line| LINES.with_borrow_mut(|lines| lines.push(line.to_string())),
            };
            let begins = format!("lost     {}: ", gpu.name());
            let goes = move |told: &mut Told, kept: Kept| {
                goes(&told.gpu);
                Some(kept)
            };
            let [given, _] = ticks(1, body, &mut Then(Told { gpu, teller }, goes));
            assert!(matches!(given, fugator::Outcome::Stop { .. }), "{given:?}");
            let lines = LINES.take();
            let is_told = |line: &String| line.len() > begins.len() && line.starts_with(&begins);
            assert!(!lines.is_empty() && lines.iter().all(is_told), "{lines:?}");
        }
    };
    let texels = "(generate (rel 1.0) (fn [p] p.uv.x))";
    ends(texels, finds_no_memory);
    let nobody_reads = format!("(let [r {texels} s (prev r r)] (size-of s))");
    ends(&nobody_reads, Gpu::destroy);
}
