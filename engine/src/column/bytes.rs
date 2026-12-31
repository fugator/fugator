//! Columns as bytes ([`crate::bytes`]).

use std::sync::Arc;

use super::{
    Away, Column, Data, Extent, Function, Lists, Names, Of, Origin, Past, Place, Pools, Raster,
    Score, TexelPlace,
};
use crate::bytes::{In, InBytes, Out, Puts, in_bytes};
use crate::collection::PoolKind;
use crate::row::Row;
use crate::scope::Geometry;

in_bytes!(Names { name, parts, of });
in_bytes!(Of: 0 Named, 1 Vector, 2 Pair, 3 Map, 4 Geometry(of), 5 Rasters);
in_bytes!(Geometry: 0 Curve, 1 Mesh, 2 Anim);
in_bytes!(Lists { spans, of });
in_bytes!(Pools {
    values,
    spans,
    places,
    kinds,
    pasts
});
in_bytes!(Past { come, order, lost });
in_bytes!(Place {
    filled,
    generation,
    since,
    awaits
});
in_bytes!(PoolKind { ring, on_the_gpu });
in_bytes!(Extent { sides });
in_bytes!(TexelPlace { size, texel });
in_bytes!(Function { origin, lane });
in_bytes!(Origin {
    node,
    instance,
    branch,
    reader,
    slower
});
in_bytes!(Column { data, active });

/// How its clips lie in leaves is found out again.
impl InBytes for Score {
    fn puts(&self, out: &mut Out) -> Puts {
        self.clips().puts(out)?;
        self.free().puts(out)?;
        self.reach().puts(out)
    }

    fn takes(from: &mut In<'_>) -> Option<Score> {
        let (clips, free) = (Data::takes(from)?, InBytes::takes(from)?);
        Some(Score::restored(&clips, free, InBytes::takes(from)?))
    }
}

/// What is known of its texels is found out again when someone asks.
impl InBytes for Raster {
    fn puts(&self, out: &mut Out) -> Puts {
        let Raster {
            size,
            whole,
            known: _,
            fields,
            other,
            laid,
        } = self;
        size.puts(out)?;
        whole.puts(out)?;
        fields.puts(out)?;
        other.puts(out)?;
        laid.puts(out)
    }

    fn takes(from: &mut In<'_>) -> Option<Raster> {
        Some(Raster {
            size: InBytes::takes(from)?,
            whole: InBytes::takes(from)?,
            known: Arc::default(),
            fields: InBytes::takes(from)?,
            other: InBytes::takes(from)?,
            laid: InBytes::takes(from)?,
        })
    }
}

impl InBytes for Data {
    fn puts(&self, out: &mut Out) -> Puts {
        fn puts<T: InBytes>(number: u8, of: &T, out: &mut Out) -> Puts {
            number.puts(out)?;
            of.puts(out)
        }
        match self {
            Data::Int(of) => puts(0, of, out),
            Data::Float(of) => puts(1, of, out),
            Data::Bool(of) => puts(2, of, out),
            Data::String(of) => puts(3, of, out),
            Data::Keyword(of) => puts(4, of, out),
            Data::Function(of) => puts(5, of, out),
            Data::Unit(of) => puts(6, of, out),
            Data::ShowTime(of) => puts(7, of, out),
            Data::Duration(of) => puts(8, of, out),
            Data::Civil(of, counts) => {
                puts(9, of, out)?;
                counts.puts(out)
            }
            Data::Id(of) => puts(10, of, out),
            Data::Events(of) => puts(11, of, out),
            Data::Record(of) => {
                puts(12, &of.names, out)?;
                of.fields.puts(out)?;
                of.lanes.puts(out)
            }
            Data::Case(of) => {
                puts(13, &of.names, out)?;
                of.case.puts(out)?;
                of.payloads.puts(out)
            }
            Data::List(of) => puts(14, of, out),
            Data::Pool(of) => puts(15, of, out),
            Data::Size(of) => puts(16, of, out),
            Data::TexelPlace(of) => puts(17, of, out),
            Data::Raster(of) => puts(18, of, out),
            Data::Audio(of) => puts(19, of, out),
            Data::Layout(of) => puts(20, of, out),
            Data::ToWrite(of) => puts(21, of, out),
            Data::OscMessage(of) => puts(22, of, out),
            Data::Score(of) => puts(23, of, out),
            // The next start has them on the CPU, and what computes there brings them to the device again.
            Data::Away(of) => {
                Away::bring(&[of])?;
                self.here().puts(out)
            }
        }
    }

    fn takes(from: &mut In<'_>) -> Option<Data> {
        Some(match u8::takes(from)? {
            0 => Data::Int(InBytes::takes(from)?),
            1 => Data::Float(InBytes::takes(from)?),
            2 => Data::Bool(InBytes::takes(from)?),
            3 => Data::String(InBytes::takes(from)?),
            4 => Data::Keyword(InBytes::takes(from)?),
            5 => Data::Function(InBytes::takes(from)?),
            6 => Data::Unit(InBytes::takes(from)?),
            7 => Data::ShowTime(InBytes::takes(from)?),
            8 => Data::Duration(InBytes::takes(from)?),
            9 => Data::Civil(InBytes::takes(from)?, InBytes::takes(from)?),
            10 => Data::Id(InBytes::takes(from)?),
            11 => Data::Events(InBytes::takes(from)?),
            12 => {
                let (names, fields) = (from.names()?, Vec::takes(from)?);
                Data::record(&names, fields, usize::takes(from)?)
            }
            13 => {
                let (names, case) = (from.names()?, Vec::takes(from)?);
                Data::of_cases(&names, case, Vec::takes(from)?)
            }
            14 => Data::List(InBytes::takes(from)?),
            15 => Data::Pool(InBytes::takes(from)?),
            16 => Data::Size(InBytes::takes(from)?),
            17 => Data::TexelPlace(InBytes::takes(from)?),
            18 => Data::Raster(InBytes::takes(from)?),
            19 => Data::Audio(InBytes::takes(from)?),
            20 => Data::Layout(InBytes::takes(from)?),
            21 => Data::ToWrite(InBytes::takes(from)?),
            22 => Data::OscMessage(InBytes::takes(from)?),
            23 => Data::Score(InBytes::takes(from)?),
            _ => return None,
        })
    }
}

macro_rules! rows {
    ($($of:ty: $many:literal),*) => {$(
        impl InBytes for Row<$of> {
            fn puts(&self, out: &mut Out) -> Puts {
                self.len().puts(out)?;
                out.row(self.iter().map(|number| number.to_le_bytes()));
                Ok(())
            }

            fn takes(from: &mut In<'_>) -> Option<Row<$of>> {
                let many = usize::takes(from)?;
                let numbers = from.row::<$many>(many)?;
                Some(numbers.iter().map(|&number| <$of>::from_le_bytes(number)).collect())
            }
        }
    )*};
}
rows!(i32: 4, f32: 4);

impl InBytes for Row<bool> {
    fn puts(&self, out: &mut Out) -> Puts {
        self.len().puts(out)?;
        out.row(self.iter().map(|&bit| [u8::from(bit)]));
        Ok(())
    }

    fn takes(from: &mut In<'_>) -> Option<Row<bool>> {
        let many = usize::takes(from)?;
        Some(from.bytes(many)?.iter().map(|&bit| bit != 0).collect())
    }
}
