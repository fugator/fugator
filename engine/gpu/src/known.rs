//! What the device needs of a kernel beside what that takes from outside: its shader, and how its rasters and its results lie. A
//! program has mostly the same kernels in each tick, and to write a shader down takes longer than all else that the CPU does
//! for a pass.

use std::borrow::Cow;
use std::hash::{BuildHasher, BuildHasherDefault, DefaultHasher};
use std::sync::Arc;

use fugator::drawing::{Are, Drawing, Mixes, Takes};
use fugator::kernel::{self, Outside};

use crate::card::Lay;
use crate::kernel::{Kernel, Word};
use crate::lanes::Kind;
use crate::lately::Lately;
use crate::light::{self, Weight};
use crate::own::Own;
use crate::pass::Plane;
use crate::wgsl::{self, Shader, Widens};

/// All that a shader hangs on: the kernel, if there is one, and never the numbers that it takes from outside.
#[derive(Debug, PartialEq, Eq, Hash)]
pub(crate) struct Sort<'a> {
    kernel: Option<Cow<'a, kernel::Kernel>>,
    /// The types of the values and of the rasters that it takes from outside.
    values: Vec<Kind>,
    rasters: Vec<Kind>,
    /// Where the shader draws.
    draws: Option<Draws>,
    widens: Widens,
}

/// What the shader of a drawing hangs on beside its `:fragment`.
#[derive(Debug, PartialEq, Eq, Hash)]
pub(crate) struct Draws {
    pub(crate) fields: Vec<Mixes>,
    pub(crate) has_depths: bool,
    pub(crate) are: Are,
    pub(crate) needs_the_place: bool,
    /// As [`fugator::drawing::Fragment::takes`].
    takes: Vec<Option<Takes>>,
}

/// What was made of such a sort.
#[derive(Debug)]
pub(crate) struct Known {
    of: Sort<'static>,
    pub(crate) own: Own,
    pub(crate) shader: Shader,
    /// The words that it gives for each lane.
    pub(crate) gives: Vec<Plane>,
    /// Of how many marks it says whether a lane needs them.
    pub(crate) asks: usize,
    /// Of which rasters a texel reads only the one at its own place ([`kernel::Kernel::at_its_place`]).
    pub(crate) at_its_place: Vec<usize>,
    /// How many steps a texel needs.
    pub(crate) steps: usize,
    /// What it costs, where it is a light one.
    pub(crate) weight: Option<Weight>,
}

/// How many buffers the shader of a drawing has for rasters beside those of its `:fragment`: one for what the target holds
/// before, and one for the last picture.
pub(crate) const OF_THE_TARGET: usize = 2;

fn kinds(outside: Outside<'_>) -> [Vec<Kind>; 2] {
    let values = outside.values.iter().map(|value| value.kind());
    let rasters = outside.rasters.iter().map(|raster| raster.texels.kind());
    [values.collect(), rasters.collect()]
}

impl<'a> Sort<'a> {
    pub(crate) fn of_a_raster(
        kernel: &'a kernel::Kernel,
        outside: Outside<'_>,
        widens: Widens,
    ) -> Sort<'a> {
        Sort::with(Cow::Borrowed(kernel), kinds(outside), widens)
    }

    /// The same with the types of the values and of the rasters.
    pub(crate) fn with(
        kernel: Cow<'a, kernel::Kernel>,
        [values, rasters]: [Vec<Kind>; 2],
        widens: Widens,
    ) -> Sort<'a> {
        Sort {
            kernel: Some(kernel),
            values,
            rasters,
            draws: None,
            widens,
        }
    }

    pub(crate) fn of_a_drawing(drawing: &Drawing<'a>, widens: Widens) -> Sort<'a> {
        let fragment = drawing.fragment;
        let [values, rasters] = fragment.map_or_else(Default::default, |of| kinds(of.outside));
        Sort {
            kernel: fragment.map(|of| Cow::Borrowed(of.kernel)),
            values,
            rasters,
            draws: Some(Draws {
                fields: drawing.fields.to_vec(),
                has_depths: drawing.has_depths(),
                are: drawing.are(),
                needs_the_place: drawing.needs_the_place(),
                takes: fragment.map_or_else(Vec::new, |of| of.takes.to_vec()),
            }),
            widens,
        }
    }

    /// Whether all is the same but the kernel, of which this says nothing.
    fn is_alike_beside_the_kernel(&self, other: &Sort<'_>) -> bool {
        let Sort {
            kernel: _,
            values,
            rasters,
            draws,
            widens,
        } = other;
        (&self.values, &self.rasters, &self.draws, &self.widens) == (values, rasters, draws, widens)
    }

    /// For a device whose shaders can have so many buffers of their own.
    fn written(self, most: usize) -> Known {
        let kinds = [&self.values[..], &self.rasters[..]];
        let (own, shader, gives, asks);
        let (mut at_its_place, mut steps, mut weight) = (Vec::new(), 0, None);
        match &self.draws {
            None => {
                let kernel = self.kernel.as_deref().expect("nothing else computes");
                own = Own::of(kernel, (0, most), |_| true);
                let of = Kernel::of_a_raster(kernel, kinds, &own);
                shader = wgsl::shader(&of, self.values.len(), own.count(), self.widens);
                let words = of.words().into_iter().map(|word| match word {
                    Word::One(_, kind) => Plane::Of(kind),
                    Word::Two(_) => Plane::Halves,
                });
                gives = words.collect::<Vec<_>>();
                asks = of.asks().len();
                at_its_place = kernel.at_its_place();
                steps = kernel.used().iter().filter(|&&used| used).count();
                weight = light::weight(kernel, &own.pairs, gives.len());
            }
            Some(draws) => {
                let takes = &draws.takes[..];
                own = match self.kernel.as_deref() {
                    None => Own::behind(OF_THE_TARGET),
                    Some(kernel) => Own::of(kernel, (OF_THE_TARGET, most), |raster| {
                        takes.get(raster).copied().flatten().is_none()
                    }),
                };
                let kernel = self.kernel.as_deref();
                let kernel = kernel.map(|of| Kernel::of_a_fragment(of, kinds, takes, &own));
                let kernel = kernel.as_ref().map(|of| (of, takes));
                shader = wgsl::drawing(draws, kernel, own.count(), self.widens);
                gives = draws.planes();
                asks = 0;
            }
        }
        Known {
            own,
            shader,
            gives,
            asks,
            at_its_place,
            steps,
            weight,
            of: Sort {
                kernel: self.kernel.map(|kernel| Cow::Owned(kernel.into_owned())),
                values: self.values,
                rasters: self.rasters,
                draws: self.draws,
                widens: self.widens,
            },
        }
    }
}

impl Known {
    /// The kernel of a raster.
    pub(crate) fn kernel(&self) -> &kernel::Kernel {
        self.of.kernel.as_deref().expect("nothing else computes")
    }

    pub(crate) fn values(&self) -> &[Kind] {
        &self.of.values
    }

    pub(crate) fn rasters(&self) -> &[Kind] {
        &self.of.rasters
    }

    pub(crate) fn widens(&self) -> Widens {
        self.of.widens
    }

    /// Which of the values that it gives lies so in the plane of this number.
    pub(crate) fn value(&self, plane: usize, lay: Lay) -> usize {
        let before = self.gives[..plane].iter().map(|plane| plane.values().len());
        let mut lie = self.gives[plane].values().into_iter();
        let place = lie.position(|(_, lies)| lies == lay);
        before.sum::<usize>() + place.expect("it is one of these")
    }
}

impl Draws {
    /// The parts of all fields, and then the depths.
    fn planes(&self) -> Vec<Plane> {
        let planes = self.fields.iter().flat_map(|field| match field {
            Mixes::AsAColor => vec![Plane::Halves; 2],
            Mixes::AsNumbers(parts) | Mixes::Never(parts, _) => {
                vec![Plane::Of(field.kind()); *parts]
            }
        });
        let depths = self.has_depths.then_some(Plane::Of(Kind::Float));
        planes.chain(depths).collect()
    }
}

/// Those that came lately, by what their sorts hash to.
#[derive(Debug, Default)]
pub(crate) struct AllKnown {
    all: Lately<u64, Arc<Known>>,
    /// The same by the marks of the kernels with which they came, each with that hash: most kernels stay from tick to tick.
    by_mark: Lately<u64, (u64, Arc<Known>)>,
    /// How many shaders it has written down so far.
    pub(crate) written: u64,
    /// How many times it has gone over the steps of a kernel to find one.
    pub(crate) gone_over: u64,
}

impl AllKnown {
    /// What is known of this sort, for a device as [`Sort::written`] has it.
    pub(crate) fn of(&mut self, sort: Sort<'_>, most: usize) -> Arc<Known> {
        // One that nobody else has comes only once.
        let mark = match &sort.kernel {
            Some(Cow::Borrowed(kernel)) => Some(kernel.mark()),
            _ => None,
        };
        if let Some((hash, known)) = mark.and_then(|mark| self.by_mark.get(&mark))
            && known.of.is_alike_beside_the_kernel(&sort)
        {
            // It is needed there, too: a kernel with the same steps can come, such as after a swap.
            if self.all.get(hash).is_none() {
                self.all.put(*hash, Arc::clone(known));
            }
            return Arc::clone(known);
        }
        self.gone_over += 1;
        let hash = BuildHasherDefault::<DefaultHasher>::default().hash_one(&sort);
        let known = self.all.get(&hash).filter(|known| known.of == sort);
        let known = known.cloned().unwrap_or_else(|| {
            self.written += 1;
            let known = Arc::new(sort.written(most));
            self.all.put(hash, Arc::clone(&known));
            known
        });
        if let Some(mark) = mark {
            self.by_mark.put(mark, (hash, Arc::clone(&known)));
        }
        known
    }

    pub(crate) fn end_a_tick(&mut self) {
        self.all.end_a_tick();
        self.by_mark.end_a_tick();
    }
}

/// The same kernel gets another shader where something else of what that hangs on is another one, and finds each of them again.
#[test]
fn a_mark_says_nothing_but_which_kernel_it_is() {
    use crate::gpu::Gpu;
    use fugator::kernel::{Device, Given, Kept, Refusal};
    use fugator::{Program, Recording, Size, run_on};

    struct Asks(AllKnown, Gpu);
    impl Device for Asks {
        fn texels(
            &mut self,
            kernel: &kernel::Kernel,
            sides: &[u32],
            outside: Outside<'_>,
        ) -> Result<Given, Refusal> {
            self.1.texels(kernel, sides, outside)
        }

        fn keep(
            &mut self,
            kernel: &kernel::Kernel,
            sides: &[u32],
            outside: Outside<'_>,
        ) -> Result<Kept, Refusal> {
            let begun = self.0.written;
            let mut of = |widens, more: &[Kind]| {
                let [mut values, rasters] = kinds(outside);
                values.extend(more);
                let sort = Sort::with(Cow::Borrowed(kernel), [values, rasters], widens);
                self.0.of(sort, 8)
            };
            let first = of(Widens::AtOnce, &[]);
            for (widens, more) in [
                (Widens::InSteps, &[][..]),
                (Widens::AtOnce, &[Kind::Float][..]),
                (Widens::InSteps, &[][..]),
            ] {
                let other = of(widens, more);
                assert!(!Arc::ptr_eq(&first, &other) && other.of != first.of);
                assert!(Arc::ptr_eq(&other, &of(widens, more)));
                assert!(Arc::ptr_eq(&first, &of(Widens::AtOnce, &[])));
            }
            assert!(self.0.written <= begun + 3);
            self.1.keep(kernel, sides, outside)
        }
    }
    let text = "(let [t (+ (prev t 0) 1)] (generate (rel 1.0) (fn [p] (* (float t) p.uv.x))))";
    let program = Program {
        size: Size::Of(8, 6),
        ..Program::new(text)
    };
    for gpu in Gpu::all() {
        let mut asks = Asks(AllKnown::default(), gpu.unwrap());
        run_on(&program, &Recording::ticks(3), &mut asks);
        assert_eq!(asks.0.written, 3);
    }
}
