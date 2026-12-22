use fugator::*;
use fugator_gpu::*;
use std::collections::BTreeMap;
use std::io::*;
fn main() {
    let mut all = String::new();
    stdin().read_to_string(&mut all).unwrap();
    for gpu in Gpu::all() {
        let mut device = Compared::on(gpu.unwrap());
        let mut counts: BTreeMap<String, (usize, String)> = BTreeMap::new();
        let mut shown = 0;
        for block in all.split('\u{1}').filter(|b| !b.is_empty()) {
            let (head, text) = block.split_once('\n').unwrap();
            let (size, ticks) = head.split_once(' ').unwrap();
            let size = match size {
                "-" => Size::Without, "?" => Size::Unknown,
                s => { let (w, h) = s.split_once('x').unwrap(); Size::Of(w.parse().unwrap(), h.parse().unwrap()) }
            };
            let program = Program { text, size };
            let recording = Recording::ticks(ticks.parse().unwrap());
            let a = run(&program, &recording);
            if !matches!(a, Outcome::Values{..}) && !matches!(&a, Outcome::Stop{reason, ..} if reason == "non-finite") { continue }
            let (o, n) = (device.other, device.only_one);
            let b = run_on(&program, &recording, &mut device);
            if (device.other > o || device.only_one > n) && shown < 12 { shown += 1; println!("DIFF +{} +{}: {size:?} {text}", device.other - o, device.only_one - n); }
            let key = if a == b { "same outcome".to_string() } else if let Outcome::Stop{reason, ..} = &b { format!("stop {reason}") } else { "DIFFERENT".into() };
            let e = counts.entry(key).or_insert((0, text.to_string())); e.0 += 1;
        }
        for (k, (n, first)) in counts { println!("{n:7} {k}   {}", if k.starts_with("same") { "" } else { &first }); }
        println!("{}", device.counted());
    }
}
