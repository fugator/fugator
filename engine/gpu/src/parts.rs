//! What a cell takes of texels that lie on the card (`compute/taken.rs` of the engine): a part that is not finite is not
//! taken, and what stands at its place in another value takes its place.
//!
//! The shader looks at bits alone and copies words, of which one of a colour holds two numbers. So nothing here hangs on what a
//! compiler makes of NaN and infinity.

use std::rc::Rc;
use std::sync::{Arc, LazyLock};

use fugator::kernel::{Computed, Goes, Kind, NEVER, Parts, Refusal, Slice, There, narrowed};

use crate::brought::Pairs;
use crate::card::Card;
use crate::own::Laid;
use crate::pass::{Pass, Plane, refused, slice_of};
use crate::wgsl::{HALVES, Shader, WORKGROUP};

/// The first words after the two that every shader is given: how many texels, how many words a part has, whether a part
/// goes that is not finite or only one that was never in a cell, what stands for its words, and whether something else
/// takes their place. Then follow the places of the words, those of the others behind: each has a buffer of its own where
/// they lie in one.
const HEAD: usize = 7;

const SHADER: &str = "@group(0) @binding(0) var<storage, read> given: array<u32>;
@group(0) @binding(1) var<storage, read_write> result: array<u32>;
@group(0) @binding(2) var<storage, read_write> said: array<atomic<u32>>;
@group(0) @binding(3) var<storage, read> raster0: array<u32>;
@group(0) @binding(4) var<storage, read> raster1: array<u32>;

@compute @workgroup_size(WORKGROUP)
fn compute(@builtin(global_invocation_id) place: vec3u, @builtin(num_workgroups) groups: vec3u) {
  let lane = place.x + place.y * groups.x * WORKGROUPu;
  let lanes = given[2];
  let words = given[3];
  if lane >= lanes { return; }
  var goes = false;
  for (var n = 0u; n < words; n++) {
    let bits = raster0[given[HEADu + n] + lane];
    goes |= select(was_never(bits), is_beyond(bits), given[4] != 0u);
  }
  for (var n = 0u; n < words; n++) {
    var bits = given[5];
    if !goes {
      bits = raster0[given[HEADu + n] + lane];
    } else if given[6] != 0u {
      bits = raster1[given[HEADu + words + n] + lane];
    }
    result[n * lanes + lane] = bits;
    if is_beyond(bits) { atomicMax(&said[0], select(1u, 2u, was_never(bits))); }
  }
}
";

/// Whether the number in a word is not finite, and whether it was never in a cell; or one of the two numbers of a colour.
const OF_A_NUMBER: &str = "
fn is_beyond(bits: u32) -> bool { return (bits & 0x7f800000u) == 0x7f800000u; }
fn was_never(bits: u32) -> bool { return bits == NEVERu; }
";
const OF_A_COLOR: &str = "
fn is_beyond(bits: u32) -> bool { return is_one_beyond(bits); }
fn was_never(bits: u32) -> bool { return (bits & 0xffffu) == NEVERu || (bits >> 16u) == NEVERu; }
";

/// The shader for numbers or for colours. The parts and what stands in their place have a buffer each.
fn shader(of_colors: bool) -> Shader {
    static ALL: LazyLock<[Shader; 2]> = LazyLock::new(|| {
        let of_a_color = [HALVES, OF_A_COLOR].concat();
        let never = narrowed(f32::from_bits(NEVER));
        [(OF_A_NUMBER, NEVER), (&of_a_color, never.into())].map(|(looks, never)| {
            let names = [
                ("WORKGROUP", WORKGROUP.to_string()),
                ("HEAD", HEAD.to_string()),
                ("NEVER", never.to_string()),
            ];
            let text = |text: String, (word, by): &(&str, String)| text.replace(word, by);
            Shader::new(names.iter().fold(format!("{SHADER}{looks}"), text), 2)
        })
    });
    ALL[usize::from(of_colors)].clone()
}

impl Card {
    /// See [`There::settled`].
    pub(crate) fn settled(
        self: &Arc<Card>,
        parts: Parts<'_>,
    ) -> Option<Result<Vec<Rc<dyn There>>, String>> {
        let lanes = parts.of[0].len();
        let others = parts.others.unwrap_or_default();
        let settled = || {
            let all = parts.of.iter().chain(others).copied();
            let mut all: Vec<Slice<'_>> = all.collect();
            // A part of a colour has two words in the place of four numbers, and so have those that take its place.
            let colors = (0..all.len()).step_by(4).filter(|_| parts.are_colors);
            let pairs = Pairs::of(colors.map(|k| [k, k + 1, k + 2, k + 3]));
            let brought = self.brought(&all, &pairs)?;
            for (place, texels) in &brought {
                all[*place] = slice_of(texels);
            }
            let (plane, words, instead) = match parts.are_colors {
                true => {
                    let instead = u32::from(narrowed(parts.instead));
                    (Plane::Halves, 2, instead | instead << 16)
                }
                false => {
                    let instead = parts.instead.to_bits();
                    (Plane::Of(Kind::Float), parts.of.len(), instead)
                }
            };
            let mut given = vec![
                0,
                0,
                u32::try_from(lanes).map_err(|_| Refusal::TooLarge)?,
                words as u32,
                (parts.goes == Goes::NotFinite).into(),
                instead,
                parts.others.is_some().into(),
            ];
            let mut laid = Laid::default();
            let (of, others) = all.split_at(parts.of.len());
            let mut end = HEAD + words * all.len() / of.len();
            for texels in [of, others] {
                // Of a colour the pairs of the first four stand for the others as well.
                let places = laid.put(texels, &pairs, &mut end);
                for place in places.into_iter().step_by(of.len() / words) {
                    given.push(u32::try_from(place).map_err(|_| Refusal::TooLarge)?);
                }
            }
            let passed = self.run(Pass {
                shader: shader(parts.are_colors),
                given: &given,
                rasters: &laid.rasters,
                own: &laid.own,
                groups: lanes.div_ceil(WORKGROUP),
                lanes,
                results: &vec![plane; words],
                together: 1,
                asks: false,
                stay: true,
            });
            passed.map_err(refused)
        };
        let results = match settled() {
            Ok((results, _)) => results.computed().into_iter(),
            // Then the CPU does it.
            Err(Refusal::TooLarge) => return None,
            Err(Refusal::Lost(why)) => return Some(Err(why)),
            Err(other) => unreachable!("{other:?}, where nothing is drawn"),
        };
        let results = results.map(|of| match of {
            Computed::There(there) => there,
            Computed::Here(_) => unreachable!("they were to stay there"),
        });
        Some(Ok(results.collect()))
    }
}
