//! Reading a raster at a place (`67-rasters`, "Lesen"): what `texel` and `sample` take beside the
//! raster and the place, and which texels they read. The CPU computes with these; the part for the
//! GPU writes the same as a shader.

/// What a reading gives outside the raster (RASTER-42).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Edge {
    /// `:clamp`: the nearest texel at the edge (RASTER-43). It holds where none is written.
    Clamp,
    /// `:zero`: the neutral value of the texels (RASTER-44).
    Zero,
    /// `:wrap`: the texel at the index modulo the size (RASTER-45).
    Wrap,
    /// `:mirror`: the texel that is mirrored, that at the edge twice (RASTER-46).
    Mirror,
}

impl Edge {
    /// The rule that this keyword after `:edge` names.
    pub(crate) fn of(word: &str) -> Option<Edge> {
        Some(match word {
            ":clamp" => Edge::Clamp,
            ":zero" => Edge::Zero,
            ":wrap" => Edge::Wrap,
            ":mirror" => Edge::Mirror,
            _ => return None,
        })
    }

    /// The texel that is read at `index` in a direction of `side` texels; none for the neutral value.
    pub(crate) fn texel(self, index: i64, side: u32) -> Option<usize> {
        let n = i64::from(side);
        debug_assert!(n > 0, "a raster has a texel in each direction (RASTER-20)");
        let texel = match self {
            Edge::Clamp => index.clamp(0, n - 1),
            Edge::Zero if (0..n).contains(&index) => index,
            Edge::Zero => return None,
            Edge::Wrap => index.rem_euclid(n),
            Edge::Mirror => {
                let at = index.rem_euclid(2 * n);
                if at < n { at } else { 2 * n - 1 - at }
            }
        };
        Some(usize::try_from(texel).expect("it lies in the raster"))
    }
}

/// How the place says which texels are read, and what is made of them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Filter {
    /// `texel`: the place is that of the texel, as `p.px`.
    None,
    /// `sample` with `:filter :nearest`: the texel under a place between 0 and 1 (RASTER-61).
    Nearest,
    /// `sample`: the nearest texels, mixed (RASTER-49).
    Linear,
}

/// A `texel` or a `sample` with what it says after its two arguments.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reading {
    /// The rule at the edge.
    pub edge: Edge,
    /// The filter.
    pub filter: Filter,
}

impl Reading {
    /// None where no text names one of the two.
    pub(crate) fn of(edge: Option<Edge>, filter: Option<Filter>) -> Option<Reading> {
        let (edge, filter) = (edge?, filter?);
        Some(Reading { edge, filter })
    }
}

/// In one direction the texel that lies under the place `u`, ⌊u · n⌋ in binary32 (RASTER-61); none
/// where the product is no finite number.
pub(crate) fn under(u: f32, side: u32) -> Option<i64> {
    let at = u * side as f32;
    at.is_finite().then(|| index(at.floor(), side))
}

/// The number of the texel that an index in each direction means, counted along the rows and then the
/// layers; none where the edge rule gives the neutral value (RASTER-42, RASTER-55).
pub(crate) fn texel(
    index: impl IntoIterator<Item = i64>,
    sides: &[u32],
    edge: Edge,
) -> Option<usize> {
    let (mut texel, mut step) = (0, 1);
    for (index, &side) in index.into_iter().zip(sides) {
        texel += edge.texel(index, side)? * step;
        step *= side as usize;
    }
    Some(texel)
}

/// The index of this whole number in a direction of `side` texels. One that is too large for an index
/// gives another that every edge rule reads alike: on the same side of the raster, and with the same
/// rest over twice its length.
pub(crate) fn index(whole: f32, side: u32) -> i64 {
    const FAR: f64 = (1_u64 << 48) as f64;
    let whole = f64::from(whole);
    if whole.abs() < FAR {
        return whole as i64;
    }
    // The rest of two binary64 is exact, and so is what follows: all of it lies below 2^53.
    let period = 2.0 * f64::from(side);
    let rounds = whole.signum() * (1_u64 << 18) as f64;
    (whole.rem_euclid(period) + rounds * period) as i64
}

/// In one direction the texel before the place `u` and how far it is on the way to the next one:
/// t = u · n − 0.5, i = ⌊t⌋, f = t − i, all in binary32 (RASTER-49); none where a step is no finite
/// number.
pub(crate) fn between(u: f32, side: u32) -> Option<(i64, f32)> {
    let t = u * side as f32 - 0.5;
    t.is_finite()
        .then(|| (index(t.floor(), side), t - t.floor()))
}

/// `a · (1 − f) + b · f`, each step in binary32 (RASTER-49).
pub(crate) fn mixed(a: f32, b: f32, f: f32) -> f32 {
    a * (1.0 - f) + b * f
}
