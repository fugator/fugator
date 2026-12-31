//! What the state of an island holds as bytes ([`crate::bytes`]), for the next start of the program (STORE-22).

use super::cells::{
    Automaton, Branch, CaseName, Cells, Computed, Element, ElementKey, Entry, Fading, Retained,
    Standing,
};
use crate::bytes::{In, InBytes, Out, Puts, in_bytes};
use crate::island::Lapse;

/// Why the engine does not keep the state of an island.
const RESIZED: &str =
    "it holds a raster of another size, which nothing has read since the version before";

in_bytes!(ElementKey: 0 Int(of), 1 String(of), 2 Id(of), 3 Case(case, parts), 4 Place(place, generation), 5 Some);
in_bytes!(Element { around, key, rank });
in_bytes!(Computed: 0 All(tick), 1 Each(ticks));
in_bytes!(Branch {
    was,
    entered,
    known
});
in_bytes!(Fading {
    case,
    value,
    weight,
    last
});
in_bytes!(Lapse { dt, whole, beat });
in_bytes!(Retained { values, entries });
in_bytes!(Entry {
    key,
    rank,
    missing,
    weight
});
in_bytes!(Standing: 0 Not, 1 Since { ago, owed }, 2 Lasting, 3 Over(ago), 4 Rounds(left), 5 Before);
in_bytes!(Automaton {
    state,
    time,
    waiting,
    past,
    owed
});

impl InBytes for CaseName {
    fn puts(&self, out: &mut Out) -> Puts {
        self.of.puts(out)?;
        self.case.puts(out)
    }

    fn takes(from: &mut In<'_>) -> Option<CaseName> {
        let of = from.names()?;
        let case = usize::takes(from)?;
        (case < of.parts.len()).then_some(CaseName { of, case })
    }
}

impl InBytes for Cells {
    fn puts(&self, out: &mut Out) -> Puts {
        if self.open.is_some() {
            return self.settled().puts(out);
        }
        let Cells {
            ways,
            elements,
            came,
            values,
            readbacks,
            counts,
            sums,
            branches,
            fades,
            retained,
            steps,
            automata,
            taken,
            seen,
            ticks,
            forced,
            partly,
            computed,
            unread,
            resized,
            open: _,
            // What follows is no state: without it the next tick computes the same.
            arranged: _,
            stood: _,
            coming: _,
            restless: _,
            pictures: _,
            meshes: _,
            habits: _,
            folds: _,
            literals: _,
            frames: _,
            kernels: _,
            settling: _,
            // That is for whoever reads them to say.
            keeps: _,
            // Only while versions change.
            alone: _,
        } = self;
        if unread.values().any(|all| !all.is_empty()) {
            return Err(RESIZED);
        }
        ways.puts(out)?;
        elements.puts(out)?;
        came.puts(out)?;
        values.puts(out)?;
        readbacks.puts(out)?;
        counts.puts(out)?;
        sums.puts(out)?;
        branches.puts(out)?;
        fades.puts(out)?;
        retained.puts(out)?;
        steps.puts(out)?;
        automata.puts(out)?;
        taken.puts(out)?;
        seen.puts(out)?;
        ticks.puts(out)?;
        forced.puts(out)?;
        partly.puts(out)?;
        computed.puts(out)?;
        resized.puts(out)
    }

    fn takes(from: &mut In<'_>) -> Option<Cells> {
        Some(Cells {
            ways: InBytes::takes(from)?,
            elements: InBytes::takes(from)?,
            came: InBytes::takes(from)?,
            values: InBytes::takes(from)?,
            readbacks: InBytes::takes(from)?,
            counts: InBytes::takes(from)?,
            sums: InBytes::takes(from)?,
            branches: InBytes::takes(from)?,
            fades: InBytes::takes(from)?,
            retained: InBytes::takes(from)?,
            steps: InBytes::takes(from)?,
            automata: InBytes::takes(from)?,
            taken: InBytes::takes(from)?,
            seen: InBytes::takes(from)?,
            ticks: InBytes::takes(from)?,
            forced: InBytes::takes(from)?,
            partly: InBytes::takes(from)?,
            computed: InBytes::takes(from)?,
            resized: InBytes::takes(from)?,
            ..Cells::new(true)
        })
    }
}
