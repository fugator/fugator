// scratch, never committed: probe FILE W H [TICKS]
#[path = "../../../tests/shared/scenes.rs"]
mod scenes;
use fugator::{Program, Recording, Size, run, run_on};
use fugator_gpu::{Compared, Gpu};
use std::time::Instant;
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    if a[0] == "scenes" {
        let n = |k: usize| a[k].parse::<u64>().unwrap();
        let mut c = Compared::on(Gpu::all().remove(0).unwrap());
        let mut shown = 0;
        for seed in n(1)..n(2) {
            let net = std::env::var("NET").is_ok();
            let (text, [w, h]) = if net {
                scenes::Dice::new(seed).closed_net()
            } else {
                scenes::Dice::new(seed).scene()
            };
            let program = Program {
                size: Size::Of(w, h),
                ..Program::new(&text)
            };
            let before = c.drawn;
            let out = run_on(&program, &Recording::ticks(1), &mut c);
            let is_ok = matches!(out, fugator::Outcome::Values { .. });
            if c.drawn.refused > before.refused && std::env::var("REFUSED").is_ok() {
                println!(
                    "refused {seed} {}",
                    &text[text.find("(draw").unwrap()..][..14]
                );
            }
            if !is_ok
                || c.drawn.other > before.other
                || net && c.drawn.near_an_edge > before.near_an_edge
                || std::env::var("SHOW").is_ok()
            {
                shown += 1;
                println!(
                    "seed {seed} {w}x{h} other {} near {} {}\n{text}",
                    c.drawn.other - before.other,
                    c.drawn.near_an_edge - before.near_an_edge,
                    if is_ok {
                        String::new()
                    } else {
                        format!("{out:?}")
                    }
                );
                if shown > 5 {
                    break;
                }
            }
        }
        println!("{}", c.counted());
        return;
    }
    let text = std::fs::read_to_string(&a[0]).unwrap();
    let n = |k: usize| a.get(k).map_or(1, |x| x.parse::<u32>().unwrap());
    let program = Program {
        size: Size::Of(n(1), n(2)),
        ..Program::new(&text)
    };
    let rec = Recording::ticks(n(3) as usize);
    if std::env::var("TIMES").is_err() {
        let mut c = Compared::on(Gpu::all().remove(0).unwrap());
        let out = run_on(&program, &rec, &mut c);
        let s = format!("{out:?}");
        println!("{}", &s[..s.len().min(100)]);
        println!("{}", c.counted());
    }
    let mut gpu = Gpu::all().remove(0).unwrap();
    for _ in 0..3 {
        let t = Instant::now();
        let _ = run(&program, &rec);
        print!(
            "cpu {:.1} ms  ",
            t.elapsed().as_secs_f64() * 1e3 / n(3) as f64
        );
        let t = Instant::now();
        let _ = run_on(&program, &rec, &mut gpu);
        println!(
            "gpu {:.1} ms",
            t.elapsed().as_secs_f64() * 1e3 / n(3) as f64
        );
    }
}
