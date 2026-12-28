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
            let mut dice = scenes::Dice::new(seed);
            let (text, [w, h]) = match std::env::var("NET").as_deref() {
                Ok("floor") => dice.floor(),
                Ok("level") => dice.level(),
                Ok("groups") => dice.groups(),
                Ok("colors") => dice.colors(),
                Ok("deep") => dice.deep(),
                Ok("rims") => dice.rims(),
                Ok("tiny") => dice.tiny(),
                Ok("texts") => dice.texts(),
                Ok(_) => dice.closed_net(),
                _ => match std::env::var("MODE") {
                    Ok(mode) => review(seed, &mode),
                    Err(_) => dice.scene(),
                },
            };
            let program = Program {
                size: Size::Of(w, h),
                ..Program::new(&text)
            };
            let before = c.drawn;
            let out = run_on(&program, &Recording::ticks(1), &mut c);
            let is_ok = matches!(out, fugator::Outcome::Values { .. });
            if c.drawn.rounded > before.rounded && std::env::var("LAST").is_ok() {
                println!(
                    "last {seed} {} sin {}",
                    c.drawn.rounded - before.rounded,
                    text.contains("sin")
                );
            }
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
                    "seed {seed} {w}x{h} other {} near {} {} {}",
                    c.drawn.other - before.other,
                    c.drawn.near_an_edge - before.near_an_edge,
                    if is_ok {
                        String::new()
                    } else {
                        format!("{out:?}")
                    },
                    if std::env::var("FULL").is_ok() {
                        text.clone()
                    } else {
                        let of = |k: &str| text.matches(k).count();
                        let f = text.find(":fragment").map_or("", |k| &text[k..]);
                        format!(
                            "V {} T {} S {} depth {} | {}",
                            of("(V "),
                            of("(T "),
                            of("(S "),
                            of(":depth"),
                            &f[..f.len().min(230)]
                        )
                    }
                );
                if shown > 9 {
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
    let mut gpu = Gpu::all().remove(0).unwrap().that_waits();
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

struct D(u64);
impl D {
    fn below(&mut self, end: usize) -> usize {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        (self.0.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 33) as usize % end
    }
    fn b(&mut self, l: f64, h: f64) -> f64 {
        l + (h - l) * self.below(1 << 24) as f64 / f64::from(1 << 24)
    }
    fn of<T: Copy>(&mut self, of: &[T]) -> T {
        of[self.below(of.len())]
    }
}

fn review(seed: u64, mode: &str) -> (String, [u32; 2]) {
    let mut d = D(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    let sides = [1 + d.below(250), 1 + d.below(140)];
    let scale = match mode {
        "scale" => 10f64.powf(d.b(-4.0, 3.0)),
        _ => 1.0,
    };
    let shift = match mode {
        "far" => [
            d.b(-9000.0, 9000.0),
            d.b(-9000.0, 9000.0),
            d.b(-900.0, 900.0),
        ],
        _ => [0.0; 3],
    };
    let v = |p: [f64; 3]| {
        format!(
            "(vec3 {:.12} {:.12} {:.12})",
            p[0] * scale + shift[0],
            p[1] * scale + shift[1],
            p[2] * scale + shift[2]
        )
    };
    let color = |d: &mut D| {
        let a = if d.below(2) == 0 { 1.0 } else { d.b(0.0, 1.0) };
        format!(
            "(rgba {:.4} {:.4} {:.4} {a:.4})",
            d.b(0.0, 1.0),
            d.b(0.0, 1.0),
            d.b(0.0, 1.0)
        )
    };
    let mut shapes = String::new();
    let mesh = mode == "mesh" || (mode != "ids" && d.below(2) == 0);
    let ids = if mode == "ids" { 3 } else { 1000 };
    let r = d.of(&[1.0, 2.0, 5.0]);
    let pt = |d: &mut D| {
        [
            d.b(-r, r),
            d.b(-r, r),
            if d.below(3) == 0 {
                d.b(-20.0, 9.0)
            } else {
                d.b(-1.0, 1.0)
            },
        ]
    };
    if mesh {
        for _ in 0..1 + d.below(12) {
            // Often long and thin, or seen from its edge.
            let a = pt(&mut d);
            let b = pt(&mut d);
            let mut c = pt(&mut d);
            if d.below(3) == 0 {
                let e = d.of(&[1e-6, 1e-4, 1e-2]);
                let s = d.b(-1.0, 2.0);
                c = [0, 1, 2].map(|n| a[n] + (b[n] - a[n]) * s + d.b(-e, e));
            }
            for p in [a, b, c] {
                let c = color(&mut d);
                shapes += &format!(" (V :pos {} :color {c})", v(p));
            }
        }
        shapes = format!("draw (mesh [{shapes}])");
    } else {
        for _ in 0..1 + d.below(8) {
            let (a, b, c, e) = (pt(&mut d), pt(&mut d), pt(&mut d), pt(&mut d));
            let ps = if d.below(2) == 0 {
                [a, a, b, b]
            } else {
                [a, b, c, e]
            };
            let ps = ps.map(v).join(" ");
            let w = match d.below(5) {
                0 => 0.0,
                1 => d.b(0.0, 0.01),
                2 => d.b(1.0, 8.0),
                _ => d.b(0.0, 1.0),
            } * scale;
            let id = d.below(ids);
            let c = color(&mut d);
            shapes += &format!(" (S :curve (curve [{ps}]) :width {w:.12} :color {c} :id {id})");
        }
        shapes = format!("draw-strokes [{shapes}]");
    }
    let mut more = String::new();
    if mode != "ids" {
        let far = d.of(&[0.3, 3.0, 9.0, 100.0]);
        let eye = [d.b(-far, far), d.b(-far, far), d.b(-far, far)];
        let at = [d.b(-1.0, 1.0), d.b(-1.0, 1.0), d.b(-1.0, 1.0)];
        let fov = match d.below(4) {
            0 => d.b(0.001, 0.5),
            1 => d.b(100.0, 178.0),
            _ => d.b(5.0, 90.0),
        };
        let near = d.of(&[0.0001, 0.01, 1.0, 5.0]) * scale;
        let end = near * d.of(&[1.5, 10.0, 1000.0, 100000.0]);
        more = format!(
            " :camera (camera :eye {} :target {} :up (vec3 0.1 1.0 0.2) :fov {fov:.6} :near {near:.12} :far {end:.12})",
            v(eye),
            v(at)
        );
    }
    more += d.of(&[
        "",
        " :blend :add",
        " :blend :max",
        " :blend :replace",
        " :into (generate (rel 1.0) (fn [p] (rgba p.uv.x p.uv.y 0.5 0.5)))",
    ]);
    (
        format!(
            "(defrecord V (pos Vec3) (color Color))\n(defrecord S (curve (Curve Vec3)) (width Float) (color Color) (id Int))\n({shapes}{more})"
        ),
        sides.map(|s| s as u32),
    )
}
