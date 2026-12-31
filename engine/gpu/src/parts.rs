//! What a cell takes of texels that lie on the card (`compute/taken.rs` of the engine): a part that is not finite is not
//! taken, and what stands at its place in another value takes its place.
//!
//! The shader looks at bits alone and copies them. So nothing here hangs on what a compiler makes of NaN and infinity.

use std::rc::Rc;
use std::sync::Arc;

use fugator::kernel::{Computed, Goes, Kind, NEVER, Parts, Refusal, Slice, There};

use crate::card::Card;
use crate::pass::{Pass, refused, slice_of};
use crate::wgsl::WORKGROUP;

/// The first words after the two that every shader is given: how many texels, how many numbers a part has, whether a part
/// goes that is not finite or only one that was never in a cell, what stands for its numbers, and whether something else
/// takes their place. Then follow the places of the texels, those of the others behind.
const HEAD: usize = 7;

const SHADER: &str = "@group(0) @binding(0) var<storage, read> given: array<u32>;
@group(0) @binding(1) var<storage, read_write> result: array<u32>;
@group(0) @binding(2) var<storage, read_write> said: array<atomic<u32>>;

fn is_beyond(bits: u32) -> bool { return (bits & 0x7f800000u) == 0x7f800000u; }

@compute @workgroup_size(WORKGROUP)
fn compute(@builtin(global_invocation_id) place: vec3u, @builtin(num_workgroups) groups: vec3u) {
  let lane = place.x + place.y * groups.x * WORKGROUPu;
  let lanes = given[2];
  let numbers = given[3];
  if lane >= lanes { return; }
  var goes = false;
  for (var n = 0u; n < numbers; n++) {
    let bits = given[given[HEADu + n] + lane];
    goes |= select(bits == NEVERu, is_beyond(bits), given[4] != 0u);
  }
  for (var n = 0u; n < numbers; n++) {
    var at = HEADu + n;
    if goes { at += numbers; }
    var bits = given[5];
    if !goes || given[6] != 0u { bits = given[given[at] + lane]; }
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
        let of = || parts.of.iter().chain(parts.others.unwrap_or_default());
        let lanes = parts.of[0].len();
        let first = HEAD + of().count();
        let places = || (0..).map(|k| first + k * lanes);
        let mut given = vec![
            0,
            0,
            u32::try_from(lanes).ok()?,
            parts.of.len() as u32,
            (parts.goes == Goes::NotFinite).into(),
            parts.instead.to_bits(),
            parts.others.is_some().into(),
        ];
        for (_, place) in of().zip(places()) {
            given.push(u32::try_from(place).ok()?);
        }
        let rasters: Vec<(Slice<'_>, usize)> = of().copied().zip(places()).collect();
        let settled = self.brought(&rasters).and_then(|brought| {
            let mut rasters = rasters.clone();
            for (place, texels) in &brought {
                rasters[*place].0 = slice_of(texels);
            }
            let words = [
                ("WORKGROUP", WORKGROUP.to_string()),
                ("HEAD", HEAD.to_string()),
                ("NEVER", NEVER.to_string()),
            ];
            let text = |text: String, (word, by): &(&str, String)| text.replace(word, by);
            let passed = self.run(Pass {
                shader: words.iter().fold(SHADER.to_string(), text),
                given: &given,
                rasters: &rasters,
                groups: lanes.div_ceil(WORKGROUP),
                lanes,
                results: &vec![Kind::Float; parts.of.len()],
                together: 1,
                asks: false,
                stay: true,
            });
            passed.map_err(refused)
        });
        let results = match settled {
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
