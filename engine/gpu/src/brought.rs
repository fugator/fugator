//! Rasters on their way to a shader. The text of a shader says of each raster whether its numbers take a word each, or are two
//! channels of a colour in a word. What lies elsewhere comes here, and of a channel that is read as a raster of its own the
//! card makes one.

use std::collections::HashMap;
use std::sync::{Arc, LazyLock};

use fugator::kernel::{Channel, Computed, Refusal, Slice, There};

use crate::came;
use crate::card::{Card, Lay, OnTheCard};
use crate::lanes::Kind;
use crate::own::{Lying, memory};
use crate::pass::{Pass, Plane, refused};
use crate::wgsl::{HALVES, Shader, WORKGROUP};

/// Of some rasters those that share words, two by two, by their numbers: the reds and the greens of colours, and their blues
/// and opacities.
#[derive(Clone, Debug, Default)]
pub(crate) struct Pairs {
    all: Vec<[usize; 2]>,
    /// For each raster in which of them it is, and there the first one or the second one; none for those behind the last one.
    places: Vec<Option<(usize, usize)>>,
}

impl Pairs {
    /// Those of colours, each of which has these rasters for its channels.
    pub(crate) fn of(colors: impl IntoIterator<Item = [usize; 4]>) -> Pairs {
        let colors = colors.into_iter();
        let all: Vec<_> = colors.flat_map(|[r, g, b, a]| [[r, g], [b, a]]).collect();
        let most = all.iter().flatten().max().map_or(0, |last| last + 1);
        let mut places = vec![None; most];
        for (pair, two) in all.iter().enumerate() {
            for (which, &raster) in two.iter().enumerate() {
                places[raster] = Some((pair, which));
            }
        }
        Pairs { all, places }
    }

    pub(crate) fn all(&self) -> &[[usize; 2]] {
        &self.all
    }

    /// Both of the two of which this raster is one, and which one it is; none where it has its words alone.
    pub(crate) fn with(&self, raster: usize) -> Option<([usize; 2], usize)> {
        let (pair, which) = (*self.places.get(raster)?)?;
        Some((self.all[pair], which))
    }
}

/// Of two numbers of binary16 in each word the one that begins at this bit, in all 32 bits of a word.
const SHADER: &str = "@group(0) @binding(0) var<storage, read> given: array<u32>;
@group(0) @binding(1) var<storage, read_write> result: array<u32>;
@group(0) @binding(2) var<storage, read_write> said: array<atomic<u32>>;
@group(0) @binding(3) var<storage, read> raster0: array<u32>;

@compute @workgroup_size(WORKGROUP)
fn compute(@builtin(global_invocation_id) place: vec3u, @builtin(num_workgroups) groups: vec3u) {
  let lane = place.x + place.y * groups.x * WORKGROUPu;
  if lane >= given[2] { return; }
  result[lane] = widened((raster0[given[3] + lane] >> given[4]) & 0xffffu);
}
";

/// What stands in the place of some rasters, by their numbers.
type Brought = Vec<(usize, Arc<Computed>)>;

fn channel(of: Slice<'_>) -> Option<&Channel> {
    match of {
        Slice::There(there) => there.as_any().downcast_ref(),
        _ => None,
    }
}

fn same(of: &Arc<OnTheCard>) -> Arc<Computed> {
    Arc::new(Computed::There(Arc::clone(of) as Arc<dyn There>))
}

impl Card {
    /// What takes the place of those of these rasters that a shader cannot read as they are. Then each lies on this card with a
    /// word for each number, or together with the other one of a pair two by two in the same words; or the CPU has it, and both
    /// of a pair.
    pub(crate) fn brought(
        self: &Arc<Card>,
        rasters: &[Slice<'_>],
        pairs: &Pairs,
    ) -> Result<Brought, Refusal> {
        // Which channels of a picture are read at all.
        let mut pictures = HashMap::new();
        for (k, channel) in rasters.iter().map(|&of| channel(of)).enumerate() {
            let Some(channel) = channel.filter(|_| pairs.with(k).is_some()) else {
                continue;
            };
            let read: &mut [bool; 2] = pictures.entry(channel.picture()).or_default();
            read[channel.number() / 2] = true;
        }
        let read = |channel: &Channel| {
            let mut read = pictures.get(&channel.picture()).copied();
            let read = read.get_or_insert_default();
            read[channel.number() / 2] = true;
            *read
        };
        let mut brought = Vec::new();
        // One that is there twice comes once.
        let mut known = HashMap::new();
        for pair in pairs.all() {
            let two = pair.map(|k| rasters[k]);
            if self.has_together(two) {
                continue;
            }
            let key = two.map(|of| (memory(of), of.len()));
            let found = match known.get(&key) {
                Some(found) => found,
                None => known.entry(key).or_insert(self.both(two, &read)?),
            };
            let found = pair.iter().zip(found);
            brought.extend(found.filter_map(|(&k, of)| Some((k, Arc::clone(of.as_ref()?)))));
        }
        let mut known = HashMap::new();
        for (k, &of) in rasters.iter().enumerate() {
            if of.is_empty() || pairs.with(k).is_some() || self.has_whole(of) {
                continue;
            }
            let key = (memory(of), of.len());
            let found = match known.get(&key) {
                Some(found) => found,
                None => known.entry(key).or_insert(self.alone(of, &read)?),
            };
            brought.extend(found.iter().map(|of| (k, Arc::clone(of))));
        }
        Ok(brought)
    }

    /// Whether these two share their words as a shader reads them, or the CPU has what there is of them: then none has to come. One
    /// may have no texels, as nobody reads it.
    fn has_together(self: &Arc<Card>, two: [Slice<'_>; 2]) -> bool {
        let all = |is_it: &dyn Fn(usize) -> bool| (0..2).all(|k| two[k].is_empty() || is_it(k));
        let here = two.map(|of| self.here(of));
        let shares = |k: usize, lay: Lay| {
            let of = here[k].filter(|of| of.lay == lay);
            of.is_some_and(|of| here.iter().flatten().all(|other| of.shares_words(other)))
        };
        all(&|k| !matches!(two[k], Slice::There(_))) || all(&|k| shares(k, Lay::HALVES[k]))
    }

    /// Whether it has all 32 bits of a word for each number, or the CPU has it.
    fn has_whole(self: &Arc<Card>, of: Slice<'_>) -> bool {
        match self.here(of) {
            Some(there) => there.lay == Lay::Whole,
            None => !matches!(of, Slice::There(_)),
        }
    }

    /// Two that are to share their words and do not yet ([`has_together`](Card::has_together)).
    fn both(
        self: &Arc<Card>,
        two: [Slice<'_>; 2],
        read: &impl Fn(&Channel) -> [bool; 2],
    ) -> Result<[Option<Arc<Computed>>; 2], Refusal> {
        let is_there = two.map(|of| !of.is_empty());
        let only = |two: [Arc<Computed>; 2]| {
            let mut two = two.map(Some);
            for (of, is_there) in two.iter_mut().zip(is_there) {
                of.take_if(|_| !is_there);
            }
            two
        };
        let all = |is_it: &dyn Fn(usize) -> bool| (0..2).all(|k| !is_there[k] || is_it(k));
        let channels = two.map(channel);
        let picture = channels.iter().flatten().next();
        if let Some(picture) = picture
            && all(&|k| {
                channels[k].is_some_and(|of| {
                    of.picture() == picture.picture() && of.number() == picture.number() / 2 * 2 + k
                })
            })
        {
            let two = came::brought(self, picture, read(picture))?;
            return Ok(only(two.each_ref().map(same)));
        }
        // Nothing that the engine gives lies otherwise, but then the CPU makes two of a word.
        let mut brought = [None, None];
        for (k, of) in two.into_iter().enumerate() {
            if let Slice::There(there) = of
                && is_there[k]
            {
                let texels = there.read().map_err(Refusal::Lost)?;
                brought[k] = Some(Arc::new(Computed::Here(texels)));
            }
        }
        Ok(brought)
    }

    /// One that is to have all 32 bits of a word for each number and has not yet ([`has_whole`](Card::has_whole)).
    fn alone(
        self: &Arc<Card>,
        of: Slice<'_>,
        read: &impl Fn(&Channel) -> [bool; 2],
    ) -> Result<Option<Arc<Computed>>, Refusal> {
        if let Some(there) = self.here(of) {
            return match there.lay {
                Lay::Whole => Ok(None),
                Lay::Low | Lay::High => Ok(Some(same(&self.whole(there)?))),
            };
        }
        if let Some(channel) = channel(of) {
            let two = came::brought(self, channel, read(channel))?;
            let whole = self.whole(&two[channel.number() % 2])?;
            return Ok(Some(same(&whole)));
        }
        match of {
            Slice::There(there) => {
                let texels = there.read().map_err(Refusal::Lost)?;
                Ok(Some(Arc::new(Computed::Here(texels))))
            }
            _ => Ok(None),
        }
    }

    /// These texels, where they lie on this card.
    fn here<'r>(self: &Arc<Card>, of: Slice<'r>) -> Option<&'r OnTheCard> {
        let Slice::There(there) = of else {
            return None;
        };
        let of = there.as_any().downcast_ref::<OnTheCard>()?;
        of.is_on(self).then_some(of)
    }

    /// The numbers of this channel of a colour with a word for each. They come of it once.
    fn whole(self: &Arc<Card>, half: &OnTheCard) -> Result<Arc<OnTheCard>, Refusal> {
        if let Some(whole) = half.whole.get().filter(|whole| whole.result.are_on(self)) {
            return Ok(Arc::clone(whole));
        }
        let word = |of: usize| u32::try_from(of).map_err(|_| Refusal::TooLarge);
        let bit = if half.lay == Lay::High { 16 } else { 0 };
        let lying = Lying {
            words: Arc::clone(&half.result),
            end: half.first + half.len,
        };
        static WIDENS: LazyLock<Shader> = LazyLock::new(|| {
            let text = SHADER.replace("WORKGROUP", &WORKGROUP.to_string());
            Shader::new(format!("{text}{HALVES}"), 1)
        });
        let passed = self.run(Pass {
            shader: WIDENS.clone(),
            given: &[0, 0, word(half.len)?, word(half.first)?, bit],
            rasters: &[],
            own: &[Some(lying)],
            groups: half.len.div_ceil(WORKGROUP),
            lanes: half.len,
            results: &[Plane::Of(Kind::Float)],
            // Nobody asks these whether they are finite, but those that they stand for.
            together: 1,
            asks: false,
            stay: true,
        });
        let (results, _) = passed.map_err(refused)?;
        let whole = Arc::new(results.there().remove(0));
        // Where those that came first are gone others come each time.
        let _ = half.whole.set(Arc::clone(&whole));
        Ok(whole)
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use fugator::Texels;
    use fugator::kernel::{Computed, Slice, There, narrowed, widened};

    use super::Pairs;
    use crate::card::{Card, Lay, OnTheCard};
    use crate::gpu::{Gpu, Then, ticks};
    use crate::lanes::Kind;
    use crate::own::{Put, words_of};
    use crate::pass::slice_of;
    use crate::wgsl::{BUFFERS, HALVES, WORKGROUP};

    /// What this expression over the word `x` gives for each of these.
    fn given(gpu: &mut Gpu, expression: &str, words: &[u32]) -> Vec<u32> {
        let shader = format!(
            "{BUFFERS}{HALVES}
@compute @workgroup_size({WORKGROUP})
fn compute(@builtin(global_invocation_id) id: vec3u, @builtin(num_workgroups) groups: vec3u) {{
  let lane = id.y * groups.x * {WORKGROUP}u + id.x;
  if lane >= arrayLength(&result) {{ return; }}
  let x = given[2u + lane];
  result[lane] = {expression};
}}"
        );
        let all = [&[0, 0], words].concat();
        gpu.words(shader.into(), &all, words.len()).unwrap()
    }

    /// RASTER-50: a shader makes the same of each number of binary16 as the CPU, to the bit, also of the smallest, the infinite
    /// ones and NaN, and the same number of binary16 of each number on both sides of a middle between two of them, and of
    /// those that are larger than all or smaller.
    #[test]
    fn a_shader_knows_every_number_of_binary16() {
        let halves: Vec<u32> = (0..=0xffff).collect();
        let due = halves.iter().map(|&half| widened(half as u16).to_bits());
        let due: Vec<u32> = due.collect();
        let middles = halves.iter().filter(|&half| half & 0x7fff < 0x7c00);
        let middles = middles.map(|&half| {
            let [low, high] = [half, half + 1].map(|half| f64::from(widened(half as u16)));
            // The next one behind the largest has the place that infinity takes.
            let high = if half & 0x7fff == 0x7bff {
                1.0f64.copysign(low) * 65536.0
            } else {
                high
            };
            ((low + high) / 2.0) as f32
        });
        let far = [
            f32::MAX,
            f32::MIN_POSITIVE,
            f32::from_bits(1),
            65536.0,
            1e-20,
        ];
        let near = middles.flat_map(|x| [x.next_down(), x, x.next_up()]);
        let near: Vec<u32> = (near.chain(far.into_iter().flat_map(|x| [x, -x])))
            .map(f32::to_bits)
            .collect();
        // The next even one, as the CPU rounds a colour.
        let nearest = near.iter().map(|&x| {
            let program = f32::from_bits(x);
            u32::from(narrowed(rounded(program)))
        });
        let nearest: Vec<u32> = nearest.collect();
        for gpu in Gpu::all() {
            let mut gpu = gpu.unwrap();
            assert_eq!(given(&mut gpu, "widened(x)", &halves), due);
            let narrow = "narrowed(x)";
            let back = given(&mut gpu, narrow, &due);
            let calm = |half: &u32| half | u32::from(half & 0x7fff > 0x7c00) << 9;
            assert!(
                back.iter()
                    .eq(halves.iter().map(calm).collect::<Vec<_>>().iter())
            );
            assert_eq!(given(&mut gpu, narrow, &near), nearest);
        }
    }

    /// The texels that the last kernel of this body gives in its first tick, on 5 by 3 texels, and the card where they lie.
    fn there(gpu: Gpu, body: &str) -> (Vec<Arc<dyn There>>, Arc<Card>) {
        let kept = Arc::new(Mutex::new((Vec::new(), None)));
        let keeps = Arc::clone(&kept);
        let looks = move |gpu: &mut Gpu, given: fugator::kernel::Kept| {
            let texels = given.texels.iter().map(|of| match of {
                Computed::There(there) => Arc::clone(there),
                Computed::Here(_) => panic!("they did not stay there"),
            });
            *keeps.lock().unwrap() = (texels.collect(), Some(gpu.card.clone()));
            Some(given)
        };
        let [given, due] = ticks(1, body, &mut Then(gpu, looks));
        assert_eq!(given, due, "{body}");
        let (texels, card) = std::mem::take(&mut *kept.lock().unwrap());
        (texels, card.expect("a kernel gives some"))
    }

    fn on_the_card(of: &Arc<dyn There>) -> &OnTheCard {
        of.as_any().downcast_ref().expect("a pass gives them")
    }

    fn floats(of: &Texels) -> Vec<f32> {
        match of {
            Texels::Float(of) => of.clone(),
            other => panic!("{other:?}"),
        }
    }

    /// RASTER-50: a colour takes eight bytes for each texel on the card, two channels in a word, and as many come back; also one
    /// in a record. All else has a word for each number.
    #[test]
    fn a_colour_takes_eight_bytes() {
        use Lay::{High, Low, Whole};
        const TEXELS: usize = 15;
        let color = "(rgba p.uv.x 0.25 p.uv.y 0.5)";
        let bodies = [
            (
                color.to_string(),
                vec![(Low, 0), (High, 0), (Low, 1), (High, 1)],
            ),
            (
                "(vec3 p.uv.x 0.25 p.uv.y)".to_string(),
                vec![(Whole, 0), (Whole, 1), (Whole, 2)],
            ),
            // The same one twice.
            (
                format!("(let [c {color}] (E :a c :b c))"),
                (0..4).flat_map(|k| [(Low, k), (High, k)]).collect(),
            ),
            (
                format!("(D :at p.uv :of {color} :n p.px.x)"),
                vec![
                    (Whole, 0),
                    (Whole, 1),
                    (Low, 2),
                    (High, 2),
                    (Low, 3),
                    (High, 3),
                    (Whole, 4),
                ],
            ),
        ];
        for at in 0..Gpu::all().len() {
            for (body, due) in &bodies {
                let gpu = Gpu::all().remove(at).unwrap();
                let text = format!(
                    "(defrecord D (at Vec2) (of Color) (n Int)) (defrecord E (a Color) (b Color))\n(generate (rel 1.0) (fn [p] {body}))"
                );
                let (texels, card) = there(gpu, &text);
                let lie = texels.iter().map(on_the_card);
                let lie: Vec<_> = lie.map(|of| (of.lay, of.first / TEXELS)).collect();
                assert_eq!(&lie, due, "{body}");
                let before = card.travelled().down;
                let all: Vec<_> = texels.iter().collect();
                assert_eq!(texels[0].read_all(&all).unwrap().len(), due.len());
                let words = 1 + due.last().expect("there are some").1;
                let down = card.travelled().down - before;
                let rest = down.checked_sub((4 * words * TEXELS) as u64);
                assert!(
                    rest.is_some_and(|rest| rest < 32),
                    "{body}: {down} bytes come back"
                );
            }
        }
    }

    /// GPU-09: a channel of a colour that a shader reads as a raster of its own gets its words once, and two channels that a
    /// shader looks for in one word come so, wherever they lie.
    #[test]
    fn channels_come_as_a_shader_reads_them() {
        let body = "(generate (rel 1.0) (fn [p] (rgba (/ p.uv.x (- 0.5 p.uv.y)) p.uv.y (- p.uv.x) 0.125)))";
        for gpu in Gpu::all() {
            let (texels, card) = there(gpu.unwrap(), body);
            let read = |of: &Arc<dyn There>| {
                let bits = floats(&of.read().unwrap()).into_iter();
                bits.map(f32::to_bits).collect::<Vec<_>>()
            };
            let due: Vec<Vec<u32>> = texels.iter().map(read).collect();
            for (of, due) in texels.iter().zip(&due) {
                let alone = || {
                    let mut brought = card
                        .brought(&[Slice::There(of)], &Pairs::default())
                        .unwrap();
                    let Computed::There(there) = &*brought.remove(0).1 else {
                        panic!("it stays there");
                    };
                    Arc::clone(there)
                };
                let [first, second] = [alone(), alone()];
                assert!(Arc::ptr_eq(&first, &second));
                assert_eq!(on_the_card(&first).lay, Lay::Whole);
                assert_eq!(&read(&first), due);
            }
            let here = floats(&texels[1].read().unwrap());
            let [r, g, b, a] = [0, 1, 2, 3].map(|k| Slice::There(&texels[k]));
            let none = Slice::Float(&[]);
            for (two, comes) in [
                ([r, g], 0),
                ([b, a], 0),
                ([none, a], 0),
                ([b, none], 0),
                ([Slice::Float(&here), none], 0),
                // These do not share a word, or not so.
                ([g, r], 2),
                ([r, a], 2),
                ([a, none], 1),
                ([Slice::Float(&here), g], 1),
            ] {
                let pairs = Pairs {
                    all: vec![[0, 1]],
                    places: vec![Some((0, 0)), Some((0, 1))],
                };
                let brought = card.brought(&two, &pairs).unwrap();
                assert_eq!(brought.len(), comes);
                let mut all = two;
                for (k, of) in &brought {
                    all[*k] = slice_of(of);
                }
                // What the shader finds in the word of both.
                for (k, words) in words_of(&all, &pairs).into_iter().enumerate() {
                    let of = |of: Slice<'_>| match of {
                        Slice::There(there) => read(there),
                        Slice::Float(of) => of.iter().map(|x| x.to_bits()).collect(),
                        other => panic!("{other:?}"),
                    };
                    let found = match words {
                        Put::Two(two) => of(Slice::Float(two[k])),
                        Put::One(Slice::There(there)) => {
                            let OnTheCard {
                                result, first, len, ..
                            } = on_the_card(there);
                            let lies = (Kind::Float, Lay::HALVES[k]);
                            read(
                                &(Arc::new(OnTheCard::new(&card, result, *first, *len, lies)) as _),
                            )
                        }
                        other => panic!("{other:?}"),
                    };
                    assert!(two[k].is_empty() || found == of(two[k]));
                }
            }
        }
    }

    /// Rounded to eleven digits, or to the smallest number of binary16, at a tie to an even one.
    fn rounded(x: f32) -> f32 {
        let power = (x.abs().to_bits() >> 23) as i32 - 127;
        let last = 2f64.powi(power.max(-14) - 10);
        let rounded = ((f64::from(x) / last).round_ties_even() * last) as f32;
        match rounded.abs() < 65536.0 {
            true => rounded,
            false => f32::INFINITY.copysign(x),
        }
    }
}
