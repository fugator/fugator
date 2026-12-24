//! Measures whole ticks on this computer: the same programs on the CPU and on the graphics card, and
//! where the time of a pass on the card goes. Writes each line as it comes into `tempo-ergebnis.txt` beside it,
//! so that what is there stays when somebody closes the window.
#[path = "../cpu.rs"]
#[allow(dead_code)]
mod cpu;

use std::fmt::Write as _;
use std::fs::File;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io::Write as _;
use std::ops::ControlFlow;
use std::time::{Duration, Instant};

use fugator::kernel::Device;
use fugator::{Outcome, Program, Recording, Size, Texels, Tick, Value, run_each};
use fugator_gpu::{Gpu, phases};

const PROGRAMS: [(&str, &str); 10] = [
    ("a1-bild-verlauf", include_str!("../../programs/a1-bild-verlauf.fuga")),
    ("a2-bild-wellen", include_str!("../../programs/a2-bild-wellen.fuga")),
    ("a3-bild-kette", include_str!("../../programs/a3-bild-kette.fuga")),
    ("g1-installation", include_str!("../../programs/g1-installation.fuga")),
    ("b1-pool-10000", include_str!("../../programs/b1-pool-10000.fuga")),
    ("b2-pool-zustand", include_str!("../../programs/b2-pool-zustand.fuga")),
    ("c1-aufrufe-300", include_str!("../../programs/c1-aufrufe-300.fuga")),
    ("d1-controls-inseln", include_str!("../../programs/d1-controls-inseln.fuga")),
    ("e2-fold-1000", include_str!("../../programs/e2-fold-1000.fuga")),
    ("f3-sensor", include_str!("../../programs/f3-sensor.fuga")),
];

struct Found {
    ms: Vec<f64>,
    first: f64,
    phases: Vec<[f64; 14]>,
    sum: u64,
    stop: Option<String>,
}

fn sum(value: &Value, h: &mut DefaultHasher) {
    match value {
        Value::Raster { texels, .. } => match texels {
            Texels::Float(t) => t.iter().for_each(|x| x.to_bits().hash(h)),
            other => format!("{other:?}").hash(h),
        },
        other => format!("{other:?}").hash(h),
    }
}

/// So many ticks at most, and no more after two seconds, or on a slow card after ten with one that counts. The sum is
/// that of the first four ticks.
fn measure(text: &str, size: Size, ticks: usize, device: Option<&mut (dyn Device + 'static)>) -> Found {
    let warm = 4;
    let recording = Recording::of_block(text, ticks + warm);
    let mut found = Found { ms: Vec::new(), first: 0.0, phases: Vec::new(), sum: 0, stop: None };
    let (mut n, mut h) = (0, DefaultHasher::new());
    phases::take();
    let begun = Instant::now();
    let mut last = begun;
    let outcome = run_each(&Program { text, size }, &recording, device, &mut |tick: Tick| {
        let ms = last.elapsed().as_secs_f64() * 1e3;
        let of = phases::take();
        if n == 0 {
            found.first = ms;
        }
        if n < warm {
            tick.value.iter().for_each(|value| sum(value, &mut h));
            tick.effects.iter().for_each(|effect| sum(&effect.value, &mut h));
        } else {
            found.ms.push(ms);
            found.phases.push(of);
        }
        n += 1;
        drop(tick);
        last = Instant::now();
        let long = |seconds| begun.elapsed() > Duration::from_secs(seconds);
        match n > warm + 3 && long(2) || n > warm && long(10) {
            true => ControlFlow::Break(()),
            false => ControlFlow::Continue(()),
        }
    });
    match outcome {
        Outcome::Stop { reason, .. } => found.stop = Some(reason),
        Outcome::Error { findings } => found.stop = Some(format!("{findings:?}")),
        Outcome::Values { .. } => {}
    }
    found.sum = h.finish();
    found.ms.sort_by(f64::total_cmp);
    found
}

/// The file, or none where it cannot be written.
type Out = Option<File>;

fn line(out: &mut Out, text: String) {
    println!("{text}");
    if let Some(file) = out
        && let Err(why) = writeln!(file, "{text}\r").and_then(|()| file.sync_data())
    {
        println!("Die Datei geht nicht weiter zu schreiben: {why}");
        *out = None;
    }
}

fn told(found: &Found) -> String {
    if let Some(stop) = &found.stop {
        return format!("angehalten: {stop}");
    }
    let at = |q: f64| found.ms[((found.ms.len() - 1) as f64 * q) as usize];
    format!("min {:8.3}   mitte {:8.3}   95% {:8.3} ms   erster Tick {:7.1} ms   ({} Ticks)", at(0.0), at(0.5), at(0.95), found.first, found.ms.len())
}

fn main() {
    let beside = std::env::current_exe().ok();
    let beside = beside.as_deref().and_then(std::path::Path::parent);
    let path = beside.unwrap_or(std::path::Path::new(".")).join("tempo-ergebnis.txt");
    let mut out = match File::create(&path) {
        Ok(file) => {
            println!("Alles steht auch in {}, Zeile fuer Zeile.\n", path.display());
            Some(file)
        }
        Err(why) => {
            println!("{} geht nicht zu schreiben: {why}\nBitte den Text hier kopieren.\n", path.display());
            None
        }
    };
    let quick = std::env::args().any(|a| a == "--kurz");
    let ticks = if quick { 6 } else { 200 };
    let cores = std::thread::available_parallelism().map_or(1, usize::from);
    line(&mut out, format!("Tempo der Engine, {} {}, {cores} Prozessor-Threads", std::env::consts::OS, std::env::consts::ARCH));
    let mut card = Gpu::best(|passed| println!("  (nicht benutzt: {passed})"));
    match &card {
        Ok(card) => line(&mut out, format!("Grafik: {}", card.name())),
        Err(why) => line(&mut out, format!("Keine Grafik: {why}")),
    }
    let sizes = [("640x360", Size::Of(640, 360)), ("1920x1080", Size::Of(1920, 1080)), ("3840x2160", Size::Of(3840, 2160))];

    line(&mut out, "\n== CPU, die Engine wie sie heute ist".into());
    for (name, text) in PROGRAMS {
        let slow = name.starts_with('a') || name.starts_with('g');
        let found = measure(text, sizes[0].1, if slow { ticks.min(20) } else { ticks }, None);
        line(&mut out, format!("{name:20} {:9} {}", sizes[0].0, told(&found)));
    }

    line(&mut out, "\n== CPU, Bilder und Pools als Kernel in Bloecken".into());
    let mut sums = std::collections::BTreeMap::new();
    for (name, text) in &PROGRAMS[..6] {
        for (size_name, size) in &sizes[..if name.starts_with('b') { 1 } else { 3 }] {
            let mut many = vec![1, 4, cores.min(16)];
            many.sort_unstable();
            many.dedup();
            for threads in many {
                let mut quick = cpu::Cpu { threads, slow: 0, blocks: 0, hoist: true };
                let found = measure(text, *size, ticks, Some(&mut quick));
                line(&mut out, format!("{name:20} {size_name:9} {threads:2} Threads  {}", told(&found)));
                sums.insert((*name, *size_name), found.sum);
            }
        }
    }

    if let Ok(card) = &mut card {
        for how in 0..3u8 {
            card.how = how;
            let what = ["wie heute", "einmal kopiert, Speicher wieder benutzt", "dazu bleiben Raster auf der Karte"][usize::from(how)];
            line(&mut out, format!("\n== Grafikkarte, {what}"));
            for (name, text) in &PROGRAMS[..6] {
                for (size_name, size) in &sizes[..if name.starts_with('b') { 1 } else { 3 }] {
                    let found = measure(text, *size, ticks, Some(card));
                    let same = match sums.get(&(*name, *size_name)) {
                        Some(sum) if *sum == found.sum => "Werte wie CPU",
                        _ => "WERTE ANDERS ALS CPU",
                    };
                    line(&mut out, format!("{name:20} {size_name:9} {}   {same}", told(&found)));
                    if found.phases.is_empty() {
                        continue;
                    }
                    let mut parts = String::from("   ");
                    for (k, name) in phases::NAMES.iter().enumerate() {
                        let mut of: Vec<f64> = found.phases.iter().map(|p| p[k]).collect();
                        of.sort_by(f64::total_cmp);
                        let middle = of[of.len() / 2];
                        let shown = if k < 11 { format!("{:.3}", middle / 1e6) } else { format!("{middle:.0}") };
                        write!(parts, " {name} {shown};").unwrap();
                    }
                    line(&mut out, parts);
                }
            }
        }
    }
    line(&mut out, "\nFertig.".into());
    if !quick {
        println!("Mit Enter schliessen.");
        let _ = std::io::stdin().read_line(&mut String::new());
    }
}
