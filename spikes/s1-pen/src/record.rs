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
    /// Some tilt value of the stroke is not zero (from the points, not from a capability).
    pub tilt: bool,
    pub tilt_1: Option<(i64, i64)>,
    pub tilt_2: Option<(i64, i64)>,
    pub gaps: u64,
    pub messages: u64,
    pub entries: u64,
    pub duplicates: u64,
    /// Points whose pressure equals that of the point before in the stroke.
    pub pressure_repeats: u64,
    /// winit only: points that came from the same pointer message as the point before.
    pub same_message: u64,
    prev_pressure: Option<f32>,
    prev_serial: Option<u64>,
    own_first: Option<u64>,
    own_last: Option<u64>,
    own_hz: Option<f64>,
    /// Set when the stroke is closed: its span in seconds and its number of intervals (points - 1).
    /// `merge` sums them, so the `all` row counts the time the pen was drawing, not the pauses.
    pub busy_s: f64,
    pub intervals: u64,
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
        if let Some((a, b)) = s.tilt {
            self.tilt |= a != 0 || b != 0;
            self.tilt_1 = Some(widen(self.tilt_1, a));
            self.tilt_2 = Some(widen(self.tilt_2, b));
        }
        if let (Some(p), Some(q)) = (s.pressure, self.prev_pressure)
            && p == q
        {
            self.pressure_repeats += 1;
        }
        self.prev_pressure = s.pressure;
        if s.path == Path::Winit && s.serial.is_some() && s.serial == self.prev_serial {
            self.same_message += 1;
        }
        self.prev_serial = s.serial;
        if let Some(t) = s.own_time {
            self.own_first.get_or_insert(t);
            self.own_last = Some(t);
            self.own_hz = own_hz(s.path);
        }
    }

    /// Fixes the span and the number of intervals of a finished stroke.
    pub fn close(&mut self) {
        self.busy_s = self.span();
        self.intervals = self.points.saturating_sub(1);
    }

    /// Seconds from the first to the last point of one stroke: on the path's own time where it has
    /// one (Ink QPC, WinTab ms), on arrival otherwise.
    fn span(&self) -> f64 {
        if let (Some(a), Some(b), Some(hz)) = (self.own_first, self.own_last, self.own_hz)
            && b >= a
        {
            return (b - a) as f64 / hz;
        }
        match (self.first, self.last) {
            (Some(a), Some(b)) => b.duration_since(a).as_secs_f64(),
            _ => 0.0,
        }
    }

    fn merge(&mut self, o: &Stats) {
        self.points += o.points;
        self.busy_s += o.busy_s;
        self.intervals += o.intervals;
        self.pressure_repeats += o.pressure_repeats;
        self.same_message += o.same_message;
        self.pressure_min = merge_opt(self.pressure_min, o.pressure_min, i64::min);
        self.pressure_max = merge_opt(self.pressure_max, o.pressure_max, i64::max);
        self.pressure_f_min = merge_opt(self.pressure_f_min, o.pressure_f_min, f32::min);
        self.pressure_f_max = merge_opt(self.pressure_f_max, o.pressure_f_max, f32::max);
        self.tilt |= o.tilt;
        self.tilt_1 = merge_range(self.tilt_1, o.tilt_1);
        self.tilt_2 = merge_range(self.tilt_2, o.tilt_2);
        self.gaps += o.gaps;
        self.messages += o.messages;
        self.entries += o.entries;
        self.duplicates += o.duplicates;
    }
}

fn widen(r: Option<(i64, i64)>, v: i64) -> (i64, i64) {
    r.map_or((v, v), |(a, b)| (a.min(v), b.max(v)))
}

fn merge_range(a: Option<(i64, i64)>, b: Option<(i64, i64)>) -> Option<(i64, i64)> {
    merge_opt(a, b, |x, y| (x.0.min(y.0), x.1.max(y.1)))
}

/// Ticks per second of the path's own time, none for winit.
fn own_hz(path: Path) -> Option<f64> {
    match path {
        Path::Winit => None,
        Path::Ink => qpc_frequency().map(|f| f as f64),
        Path::Wintab => Some(1000.0),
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
    /// Every Ink message with the entries it carried, hover included: (messages, entries, duplicates).
    msg_total: (u64, u64, u64),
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
        let mut counted = false;
        if let Some((entries, dups)) = msg {
            let st = self.paths.entry(path).or_default();
            st.msg_total.0 += 1;
            st.msg_total.1 += entries;
            st.msg_total.2 += dups;
        }
        for s in samples {
            let st = self.paths.entry(path).or_default();
            if s.contact && !st.in_stroke {
                st.stroke += 1;
                st.in_stroke = true;
                st.current = Stats::default();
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
                if let Some((_, dups)) = msg {
                    // Only entries that became points of this stroke count for it; hover entries
                    // before the tip touches or after it lifts do not.
                    st.current.entries += 1;
                    if !counted {
                        counted = true;
                        st.current.messages += 1;
                        st.current.duplicates += dups;
                        st.current.entries += dups;
                    }
                }
                if !s.contact {
                    // Pen up: this point closes the stroke.
                    st.in_stroke = false;
                    let mut stats = std::mem::take(&mut st.current);
                    stats.close();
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
                let mut stats = std::mem::take(&mut st.current);
                stats.close();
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
            if path == Path::Ink {
                println!(
                    "TOTAL ink: {} messages with {} history entries, {} of them already seen (hover included)",
                    st.msg_total.0, st.msg_total.1, st.msg_total.2
                );
            }
            rows.push((path, "all".to_string(), total));
        }
        let mut f = BufWriter::new(File::create(&self.summary_path)?);
        writeln!(
            f,
            "path,stroke,points,duration_s,points_per_s,pressure_raw_min,pressure_raw_max,pressure_min,pressure_max,pressure_repeats,same_message,tilt,tilt_1_min,tilt_1_max,tilt_2_min,tilt_2_max,serial_gaps,messages,history_entries,duplicates,qpc_hz"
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

/// Points per second of a stroke, or of all strokes of a path: intervals (points - 1) over the
/// time the pen was drawing (sum of the spans of the strokes, pauses between strokes left out).
fn rate(s: &Stats) -> f64 {
    if s.busy_s > 0.0 {
        s.intervals as f64 / s.busy_s
    } else {
        0.0
    }
}

fn stats_fields(s: &Stats) -> String {
    let o = |v: Option<String>| v.unwrap_or_default();
    let r = |v: Option<(i64, i64)>| (o(v.map(|t| t.0.to_string())), o(v.map(|t| t.1.to_string())));
    let (t1a, t1b) = r(s.tilt_1);
    let (t2a, t2b) = r(s.tilt_2);
    format!(
        "{},{:.4},{:.1},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
        s.points,
        s.busy_s,
        rate(s),
        o(s.pressure_min.map(|v| v.to_string())),
        o(s.pressure_max.map(|v| v.to_string())),
        o(s.pressure_f_min.map(|v| format!("{v:.4}"))),
        o(s.pressure_f_max.map(|v| format!("{v:.4}"))),
        s.pressure_repeats,
        s.same_message,
        s.tilt,
        t1a,
        t1b,
        t2a,
        t2b,
        s.gaps,
        s.messages,
        s.entries,
        s.duplicates,
        o(qpc_frequency().map(|f| f.to_string()))
    )
}

fn print_stroke(path: Path, n: u32, s: &Stats) {
    let range = match (s.pressure_f_min, s.pressure_f_max) {
        (Some(a), Some(b)) => format!("{a:.3}..{b:.3}"),
        _ => "none".to_string(),
    };
    let mut line = format!(
        "stroke {:>6} #{}: {} points, {:.3} s, {:.1} points/s, pressure {}, pressure repeats {}, tilt {}",
        path.name(),
        n,
        s.points,
        s.busy_s,
        rate(s),
        range,
        s.pressure_repeats,
        if s.tilt { "yes" } else { "no" }
    );
    match path {
        Path::Wintab => line.push_str(&format!(", serial gaps {}", s.gaps)),
        Path::Ink => line.push_str(&format!(
            ", messages {}, history entries {}, duplicates dropped {}",
            s.messages, s.entries, s.duplicates
        )),
        Path::Winit => line.push_str(&format!(", points of the same message {}", s.same_message)),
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

/// QueryPerformanceFrequency: the unit of `own_time` for Ink and of `arrival_qpc`.
#[cfg(windows)]
pub fn qpc_frequency() -> Option<i64> {
    let mut v = 0i64;
    // SAFETY: `v` is a valid out pointer for the call.
    unsafe { windows::Win32::System::Performance::QueryPerformanceFrequency(&mut v) }
        .ok()
        .map(|()| v)
}

#[cfg(not(windows))]
pub fn qpc_frequency() -> Option<i64> {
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

    #[test]
    fn all_row_counts_busy_time_and_repeats() {
        let dir = std::env::temp_dir().join(format!("s1-pen-test2-{}", std::process::id()));
        let mut r = Recorder::new(&dir, Instant::now()).expect("recorder");
        // two strokes of 3 points on WinTab time (ms): 0..20 and 1000..1020, so 4 intervals in 40 ms
        for base in [0u64, 1000] {
            let samples: Vec<Sample> = [(0, 100), (10, 100), (20, 0)]
                .iter()
                .enumerate()
                .map(|(i, (t, p))| {
                    let mut s = sample(Path::Wintab, base + i as u64, i < 2, *p);
                    s.own_time = Some(base + t);
                    s
                })
                .collect();
            r.batch(Path::Wintab, &samples, None);
        }
        let done = &r.paths[&Path::Wintab].done;
        let mut all = Stats::default();
        for (_, s) in done {
            all.merge(s);
        }
        assert_eq!(done[0].1.pressure_repeats, 1);
        assert_eq!(all.intervals, 4);
        assert!((all.busy_s - 0.04).abs() < 1e-9);
        assert!((rate(&all) - 100.0).abs() < 1e-6);
        let _ = std::fs::remove_dir_all(dir);
    }
}
