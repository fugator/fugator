//! Points of all paths, the CSV of every point and the summary of every stroke.

use std::collections::HashMap;
use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::Path as FsPath;
use std::time::Instant;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub enum Path {
    Winit,
    Ink,
    Wintab,
}

impl Path {
    pub fn name(self) -> &'static str {
        match self {
            Path::Winit => "winit",
            Path::Ink => "ink",
            Path::Wintab => "wintab",
        }
    }

    pub fn parse(s: &str) -> Option<Path> {
        match s {
            "winit" => Some(Path::Winit),
            "ink" => Some(Path::Ink),
            "wintab" => Some(Path::Wintab),
            _ => None,
        }
    }
}

/// One point as one path reported it.
#[derive(Clone, Debug)]
pub struct Sample {
    pub path: Path,
    /// The path's own time: QPC ticks for Ink, milliseconds for WinTab, none for winit.
    pub own_time: Option<u64>,
    /// WinTab serial number or Windows Ink frame id.
    pub serial: Option<u64>,
    pub arrival: Instant,
    /// QueryPerformanceCounter at arrival (Windows only).
    pub arrival_qpc: Option<i64>,
    /// Client coordinates in pixels of the window.
    pub x: f32,
    pub y: f32,
    pub pressure_raw: Option<i64>,
    /// Pressure 0..1, none if the path gave none.
    pub pressure: Option<f32>,
    /// Raw tilt: winit tilt x/y (degrees), Ink tiltX/tiltY (degrees), WinTab azimuth/altitude (tenths of degrees).
    pub tilt: Option<(i64, i64)>,
    /// Buttons or contact flags as the path gave them.
    pub flags: String,
    /// The tip touches the surface.
    pub contact: bool,
}

#[derive(Default, Clone, Debug)]
pub struct Stats {
    pub points: u64,
    pub first: Option<Instant>,
    pub last: Option<Instant>,
    pub pressure_min: Option<i64>,
    pub pressure_max: Option<i64>,
    pub pressure_f_min: Option<f32>,
    pub pressure_f_max: Option<f32>,
    pub tilt: bool,
    pub gaps: u64,
    pub messages: u64,
    pub entries: u64,
    pub duplicates: u64,
}

impl Stats {
    fn add(&mut self, s: &Sample) {
        self.points += 1;
        self.first.get_or_insert(s.arrival);
        self.last = Some(s.arrival);
        if let Some(p) = s.pressure_raw {
            self.pressure_min = Some(self.pressure_min.map_or(p, |m| m.min(p)));
            self.pressure_max = Some(self.pressure_max.map_or(p, |m| m.max(p)));
        }
        if let Some(p) = s.pressure {
            self.pressure_f_min = Some(self.pressure_f_min.map_or(p, |m| m.min(p)));
            self.pressure_f_max = Some(self.pressure_f_max.map_or(p, |m| m.max(p)));
        }
        self.tilt |= s.tilt.is_some();
    }

    fn merge(&mut self, o: &Stats) {
        self.points += o.points;
        self.first = match (self.first, o.first) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (a, b) => a.or(b),
        };
        self.last = match (self.last, o.last) {
            (Some(a), Some(b)) => Some(a.max(b)),
            (a, b) => a.or(b),
        };
        self.pressure_min = merge_opt(self.pressure_min, o.pressure_min, i64::min);
        self.pressure_max = merge_opt(self.pressure_max, o.pressure_max, i64::max);
        self.pressure_f_min = merge_opt(self.pressure_f_min, o.pressure_f_min, f32::min);
        self.pressure_f_max = merge_opt(self.pressure_f_max, o.pressure_f_max, f32::max);
        self.tilt |= o.tilt;
        self.gaps += o.gaps;
        self.messages += o.messages;
        self.entries += o.entries;
        self.duplicates += o.duplicates;
    }

    fn duration(&self) -> f64 {
        match (self.first, self.last) {
            (Some(a), Some(b)) => b.duration_since(a).as_secs_f64(),
            _ => 0.0,
        }
    }
}

fn merge_opt<T: Copy>(a: Option<T>, b: Option<T>, f: fn(T, T) -> T) -> Option<T> {
    match (a, b) {
        (Some(a), Some(b)) => Some(f(a, b)),
        (a, b) => a.or(b),
    }
}

#[derive(Default)]
struct PathState {
    stroke: u32,
    seq: u64,
    in_stroke: bool,
    current: Stats,
    last_serial: Option<u64>,
    /// Counts of every stroke of this path, for the summary at exit.
    done: Vec<(u32, Stats)>,
    hover_points: u64,
    pending_msg: (u64, u64),
}

pub struct Recorder {
    start: Instant,
    csv: BufWriter<File>,
    summary_path: std::path::PathBuf,
    paths: HashMap<Path, PathState>,
}

impl Recorder {
    pub fn new(out: &FsPath, start: Instant) -> std::io::Result<Recorder> {
        std::fs::create_dir_all(out)?;
        let mut csv = BufWriter::new(File::create(out.join("points.csv"))?);
        writeln!(
            csv,
            "path,stroke,seq,own_time,serial,arrival_s,arrival_qpc,x,y,pressure_raw,pressure,tilt_1,tilt_2,flags"
        )?;
        Ok(Recorder {
            start,
            csv,
            summary_path: out.join("summary.csv"),
            paths: HashMap::new(),
        })
    }

    /// Hands over what one message or one poll brought, oldest first. `msg` is, for Windows Ink,
    /// (history entries the message carried, entries dropped as already seen).
    /// Returns the points that touch the surface, for drawing.
    pub fn batch(
        &mut self,
        path: Path,
        samples: &[Sample],
        msg: Option<(u64, u64)>,
    ) -> Vec<Sample> {
        let mut touching = Vec::new();
        if let Some((entries, dups)) = msg {
            // The message belongs to the stroke its points belong to.
            let st = self.paths.entry(path).or_default();
            if st.in_stroke {
                st.current.messages += 1;
                st.current.entries += entries;
                st.current.duplicates += dups;
            } else if samples.iter().any(|s| s.contact) {
                st.pending_msg = (entries, dups);
            }
        }
        for s in samples {
            let st = self.paths.entry(path).or_default();
            if s.contact && !st.in_stroke {
                st.stroke += 1;
                st.in_stroke = true;
                st.current = Stats::default();
                if st.pending_msg != (0, 0) {
                    st.current.messages = 1;
                    st.current.entries = st.pending_msg.0;
                    st.current.duplicates = st.pending_msg.1;
                    st.pending_msg = (0, 0);
                }
            }
            let stroke = if st.in_stroke { st.stroke } else { 0 };
            if stroke == 0 {
                st.hover_points += 1;
            }
            if let (Some(serial), true) = (s.serial, path == Path::Wintab) {
                if let Some(last) = st.last_serial
                    && serial > last + 1
                    && st.in_stroke
                {
                    st.current.gaps += serial - last - 1;
                }
                st.last_serial = Some(serial);
            }
            st.seq += 1;
            let seq = st.seq;
            if stroke != 0 {
                st.current.add(s);
                if !s.contact {
                    // Pen up: this point closes the stroke.
                    st.in_stroke = false;
                    let stats = std::mem::take(&mut st.current);
                    print_stroke(path, stroke, &stats);
                    st.done.push((stroke, stats));
                }
            }
            if s.contact {
                touching.push(s.clone());
            }
            let _ = self.write_line(stroke, seq, s);
        }
        touching
    }

    fn write_line(&mut self, stroke: u32, seq: u64, s: &Sample) -> std::io::Result<()> {
        let opt = |v: Option<String>| v.unwrap_or_default();
        writeln!(
            self.csv,
            "{},{},{},{},{},{:.6},{},{:.2},{:.2},{},{},{},{},{}",
            s.path.name(),
            stroke,
            seq,
            opt(s.own_time.map(|v| v.to_string())),
            opt(s.serial.map(|v| v.to_string())),
            s.arrival.duration_since(self.start).as_secs_f64(),
            opt(s.arrival_qpc.map(|v| v.to_string())),
            s.x,
            s.y,
            opt(s.pressure_raw.map(|v| v.to_string())),
            opt(s.pressure.map(|v| format!("{v:.4}"))),
            opt(s.tilt.map(|t| t.0.to_string())),
            opt(s.tilt.map(|t| t.1.to_string())),
            s.flags,
        )
    }

    /// Closes an open stroke of every path, prints the totals and writes the summary CSV.
    pub fn finish(&mut self) -> std::io::Result<()> {
        let mut rows: Vec<(Path, String, Stats)> = Vec::new();
        let mut keys: Vec<Path> = self.paths.keys().copied().collect();
        keys.sort();
        for path in keys {
            let st = self.paths.get_mut(&path).expect("key exists");
            if st.in_stroke {
                let stats = std::mem::take(&mut st.current);
                let n = st.stroke;
                st.in_stroke = false;
                print_stroke(path, n, &stats);
                st.done.push((n, stats));
            }
            let mut total = Stats::default();
            for (n, stats) in &st.done {
                total.merge(stats);
                rows.push((path, n.to_string(), stats.clone()));
            }
            println!(
                "TOTAL {}: {} strokes, {} contact points, {} hover points",
                path.name(),
                st.done.len(),
                total.points,
                st.hover_points
            );
            rows.push((path, "all".to_string(), total));
        }
        let mut f = BufWriter::new(File::create(&self.summary_path)?);
        writeln!(
            f,
            "path,stroke,points,duration_s,points_per_s,pressure_raw_min,pressure_raw_max,pressure_min,pressure_max,tilt,serial_gaps,messages,history_entries,duplicates"
        )?;
        for (path, stroke, s) in &rows {
            writeln!(f, "{},{},{}", path.name(), stroke, stats_fields(s))?;
        }
        f.flush()?;
        self.csv.flush()?;
        println!("summary: {}", self.summary_path.display());
        Ok(())
    }
}

fn stats_fields(s: &Stats) -> String {
    let d = s.duration();
    let pps = if d > 0.0 { s.points as f64 / d } else { 0.0 };
    let o = |v: Option<String>| v.unwrap_or_default();
    format!(
        "{},{:.4},{:.1},{},{},{},{},{},{},{},{},{}",
        s.points,
        d,
        pps,
        o(s.pressure_min.map(|v| v.to_string())),
        o(s.pressure_max.map(|v| v.to_string())),
        o(s.pressure_f_min.map(|v| format!("{v:.4}"))),
        o(s.pressure_f_max.map(|v| format!("{v:.4}"))),
        s.tilt,
        s.gaps,
        s.messages,
        s.entries,
        s.duplicates
    )
}

fn print_stroke(path: Path, n: u32, s: &Stats) {
    let d = s.duration();
    let pps = if d > 0.0 { s.points as f64 / d } else { 0.0 };
    let range = match (s.pressure_f_min, s.pressure_f_max) {
        (Some(a), Some(b)) => format!("{a:.3}..{b:.3}"),
        _ => "none".to_string(),
    };
    let mut line = format!(
        "stroke {:>6} #{}: {} points, {:.3} s, {:.1} points/s, pressure {}, tilt {}",
        path.name(),
        n,
        s.points,
        d,
        pps,
        range,
        if s.tilt { "yes" } else { "no" }
    );
    match path {
        Path::Wintab => line.push_str(&format!(", serial gaps {}", s.gaps)),
        Path::Ink => line.push_str(&format!(
            ", messages {}, history entries {}, duplicates dropped {}",
            s.messages, s.entries, s.duplicates
        )),
        Path::Winit => {}
    }
    println!("{line}");
}

/// QueryPerformanceCounter, on Windows.
#[cfg(windows)]
pub fn qpc() -> Option<i64> {
    let mut v = 0i64;
    // SAFETY: `v` is a valid out pointer for the call.
    unsafe { windows::Win32::System::Performance::QueryPerformanceCounter(&mut v) }
        .ok()
        .map(|()| v)
}

#[cfg(not(windows))]
pub fn qpc() -> Option<i64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(path: Path, serial: u64, contact: bool, pressure_raw: i64) -> Sample {
        Sample {
            path,
            own_time: None,
            serial: Some(serial),
            arrival: Instant::now(),
            arrival_qpc: None,
            x: 0.0,
            y: 0.0,
            pressure_raw: Some(pressure_raw),
            pressure: Some(pressure_raw as f32 / 1024.0),
            tilt: None,
            flags: String::new(),
            contact,
        }
    }

    #[test]
    fn stroke_counts_points_and_serial_gaps() {
        let dir = std::env::temp_dir().join(format!("s1-pen-test-{}", std::process::id()));
        let mut r = Recorder::new(&dir, Instant::now()).expect("recorder");
        // serials 1, 2, then 5 (3 and 4 lost); the pen goes up with serial 6
        let samples = [
            sample(Path::Wintab, 1, true, 100),
            sample(Path::Wintab, 2, true, 900),
            sample(Path::Wintab, 5, true, 500),
            sample(Path::Wintab, 6, false, 0),
        ];
        let touching = r.batch(Path::Wintab, &samples, None);
        assert_eq!(touching.len(), 3);
        let st = &r.paths[&Path::Wintab];
        assert_eq!(st.done.len(), 1);
        let s = &st.done[0].1;
        assert_eq!((s.points, s.gaps), (4, 2));
        assert_eq!((s.pressure_min, s.pressure_max), (Some(0), Some(900)));
        let _ = std::fs::remove_dir_all(dir);
    }
}
