//! When each picture of a film is shown. The engine counts them by a rate that stays the same (FILE-15 and the lines of
//! a script); a film whose pictures last differently long, such as one from a telephone, gets a fine grid of its own.

use crate::container::Track;

/// How many places the grid of an uneven film has in a second.
const GRID: u32 = 240;

/// The rates that films have, as fractions: a file that rounds its times means one of them.
const RATES: [[u32; 2]; 11] = [
    [24000, 1001],
    [24, 1],
    [25, 1],
    [30000, 1001],
    [30, 1],
    [48, 1],
    [50, 1],
    [60000, 1001],
    [60, 1],
    [100, 1],
    [120, 1],
];

/// The pictures of a film in the order in which they are shown.
#[derive(Debug)]
pub(crate) struct Plan {
    /// How many numbers stand in a second, as a fraction, and how many there are.
    pub(crate) rate: [u32; 2],
    pub(crate) count: u32,
    /// The place of the first picture that is shown, among all the file has.
    first: usize,
    /// How many are shown.
    shown: usize,
    /// For an uneven film the picture at each number, counted from the first one.
    grid: Vec<u32>,
}

impl Plan {
    /// `order`: the pictures of the track as they follow each other when they are shown.
    pub(crate) fn of(track: &Track, order: &[u32]) -> Result<Plan, String> {
        let scale = f64::from(track.scale);
        let sample = |k: usize| &track.samples[order[k] as usize];
        let begins = |k: usize| sample(k).shown as f64 / scale;
        let ends = |k: usize| begins(k) + f64::from(sample(k).lasts) / scale;
        // The times of a file are whole numbers of its units.
        let near = 0.75 / scale;
        let from = track.cut.from;
        let to = track.cut.lasts.map_or(f64::INFINITY, |lasts| from + lasts);
        // One is shown until the next one begins, whatever it says itself.
        let end_of = |k: usize| {
            if k + 1 < order.len() {
                begins(k + 1)
            } else {
                ends(k)
            }
        };
        let first = (0..order.len()).find(|&k| end_of(k) > from + near);
        let first = first.ok_or("it shows no picture")?;
        let behind = (first..order.len()).find(|&k| begins(k) + near >= to);
        let shown = behind.unwrap_or(order.len()) - first;
        if shown == 0 {
            return Err("it shows no picture".to_string());
        }
        // Since when each stands, from the begin of the film on.
        let waits = track.cut.waits;
        let since = |k: usize| {
            if k == 0 {
                0.0
            } else {
                waits + begins(first + k) - from
            }
        };
        let end = waits + end_of(first + shown - 1).min(to) - from;
        if let Some(rate) = steady(track.scale, shown, end, &since) {
            let count = u32::try_from(shown).map_err(|_| "it is too long")?;
            return Ok(Plan {
                rate,
                count,
                first,
                shown,
                grid: Vec::new(),
            });
        }
        let count = (end * f64::from(GRID)).round().max(1.0);
        if count > f64::from(1 << 28) {
            return Err("it is too long".to_string());
        }
        let mut grid = Vec::with_capacity(count as usize);
        let mut k = 0;
        for number in 0..count as u32 {
            // The nearest place, not the one behind.
            let now = (f64::from(number) + 0.5) / f64::from(GRID);
            while k + 1 < shown && since(k + 1) <= now {
                k += 1;
            }
            grid.push(k as u32);
        }
        Ok(Plan {
            rate: [GRID, 1],
            count: count as u32,
            first,
            shown,
            grid,
        })
    }

    /// The number of the picture that stands at this time.
    pub(crate) fn number_at(&self, seconds: f64) -> usize {
        let [pictures, lasts] = self.rate.map(f64::from);
        // In the middle of the picture, whatever the rounding does.
        (seconds * pictures / lasts + 0.01).max(0.0) as usize
    }

    /// The same so long after its begin, also behind its end: there it stands at its last picture, or begins again.
    pub(crate) fn number_in(&self, seconds: f64, loops: bool) -> usize {
        let number = self.number_at(seconds);
        match loops {
            true => number % self.count as usize,
            false => number.min(self.count as usize - 1),
        }
    }

    /// The place of the picture of this number, counted from the first one that is shown.
    pub(crate) fn place(&self, number: usize) -> usize {
        match self.grid.is_empty() {
            true => number.min(self.shown - 1),
            false => self.grid[number.min(self.grid.len() - 1)] as usize,
        }
    }

    /// The first number of the picture at this place: it is one picture as long as it stands.
    pub(crate) fn number(&self, place: usize) -> usize {
        match self.grid.is_empty() {
            true => place,
            false => self.grid.partition_point(|&of| (of as usize) < place),
        }
    }

    /// How many pictures are shown.
    pub(crate) fn shown(&self) -> usize {
        self.shown
    }

    /// The place among all pictures of the file.
    pub(crate) fn in_the_file(&self, place: usize) -> usize {
        self.first + place
    }
}

/// The rate of a film each of whose pictures stands equally long, as far as the times of the file are exact.
fn steady(scale: u32, shown: usize, end: f64, since: &impl Fn(usize) -> f64) -> Option<[u32; 2]> {
    let is_so = |&[pictures, seconds]: &[u32; 2]| {
        let lasts = f64::from(seconds) / f64::from(pictures);
        // By a unit of the file, and at most by an eighth of a picture.
        let near = (1.01 / f64::from(scale)).min(lasts / 8.0);
        (0..shown).all(|k| (since(k) - k as f64 * lasts).abs() <= near)
            && (end - shown as f64 * lasts).abs() <= lasts / 2.0
    };
    let units = (end * f64::from(scale) / shown as f64).round().max(1.0) as u32;
    // The rate that the units give exactly comes first.
    let exact = [scale, units];
    std::iter::once(exact).chain(RATES).find(|rate| is_so(rate))
}
