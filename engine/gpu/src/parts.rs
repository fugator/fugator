//! What a cell takes of texels that lie on the card (`compute/taken.rs` of the engine): a part that is not finite is not
//! taken, and what stands at its place in another value takes its place.
//!
//! The shader looks at bits alone and copies them. So nothing here hangs on what a compiler makes of NaN and infinity.

use std::rc::Rc;
use std::sync::Arc;

use fugator::kernel::{Computed, Goes, Kind, NEVER, Parts, Refusal, Slice, There};

use crate::card::Card;
use crate::own::Laid;
use crate::pass::{Pass, refused, slice_of};
use crate::wgsl::{Shader, WORKGROUP};

/// The first words after the two that every shader is given: how many texels, how many numbers a part has, whether a part
/// goes that is not finite or only one that was never in a cell, what stands for its numbers, and whether something else
/// takes their place. Then follow the places of the texels, those of the others behind: each has a buffer of its own where
/// they lie in one.
const HEAD: usize = 7;

const SHADER: &str = "@group(0) @binding(0) var<storage, read> given: array<u32>;
@group(0) @binding(1) var<storage, read_write> result: array<u32>;
@group(0) @binding(2) var<storage, read_write> said: array<atomic<u32>>;
@group(0) @binding(3) var<storage, read> raster0: array<u32>;
@group(0) @binding(4) var<storage, read> raster1: array<u32>;

fn is_beyond(bits: u32) -> bool { return (bits & 0x7f800000u) == 0x7f800000u; }

@compute @workgroup_size(WORKGROUP)
fn compute(@builtin(global_invocation_id) place: vec3u, @builtin(num_workgroups) groups: vec3u) {
  let lane = place.x + place.y * groups.x * WORKGROUPu;
  let lanes = given[2];
  let numbers = given[3];
  if lane >= lanes { return; }
  var goes = false;
  for (var n = 0u; n < numbers; n++) {
    let bits = raster0[given[HEADu + n] + lane];
    goes |= select(bits == NEVERu, is_beyond(bits), given[4] != 0u);
  }
  for (var n = 0u; n < numbers; n++) {
    var bits = given[5];
    if !goes {
      bits = raster0[given[HEADu + n] + lane];
    } else if given[6] != 0u {
      bits = raster1[given[HEADu + numbers + n] + lane];
    }
    result[n * lanes + lane] = bits;
    if is_beyond(bits) { atomicMax(&said[0], select(1u, 2u, bits == NEVERu)); }
  }
}
";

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
            let brought = self.brought(all.iter().copied())?;
            for (place, texels) in &brought {
                all[*place] = slice_of(texels);
            }
            let mut given = vec![
                0,
                0,
                u32::try_from(lanes).map_err(|_| Refusal::TooLarge)?,
                parts.of.len() as u32,
                (parts.goes == Goes::NotFinite).into(),
                parts.instead.to_bits(),
                parts.others.is_some().into(),
            ];
            let mut laid = Laid::default();
            let mut end = HEAD + all.len();
            let (of, others) = all.split_at(parts.of.len());
            for texels in [of, others] {
                for place in laid.put(texels, &mut end) {
                    given.push(u32::try_from(place).map_err(|_| Refusal::TooLarge)?);
                }
            }
            let words = [
                ("WORKGROUP", WORKGROUP.to_string()),
                ("HEAD", HEAD.to_string()),
                ("NEVER", NEVER.to_string()),
            ];
            let text = |text: String, (word, by): &(&str, String)| text.replace(word, by);
            let passed = self.run(Pass {
                shader: Shader {
                    text: words.iter().fold(SHADER.to_string(), text),
                    own: laid.own.len(),
                },
                given: &given,
                rasters: &laid.rasters,
                own: &laid.own,
                groups: lanes.div_ceil(WORKGROUP),
                lanes,
                results: &vec![Kind::Float; parts.of.len()],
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
