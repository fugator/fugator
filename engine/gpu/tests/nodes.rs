//! The nodes that come with Fugator as files of Fuga (`../package/nodes`), over the shows that present them, their rasters
//! computed on the GPU and on the CPU. What they give is not stated here (AGENTS.md rule 30), only that both give the same
//! bits, where the GPU is made of software; a graphics card may round otherwise (AN-03).

#[path = "shared/gpus.rs"]
mod gpus;
#[path = "../../tests/shared/nodes.rs"]
mod nodes;

use fugator::{Outcome, Program, Recording, Size, Value, run_on};
use fugator_gpu::Compared;
use gpus::gpus;
use nodes::{SIMULATION, TICKS, shows};

/// The hint that something is computed in every tick (INCR-28), as a simulation has to be.
const EVERY_TICK: &str = "W-KOSTEN-02";

/// GPU-11, GPU-16, AN-03: every show computes on the GPU, wherever one of its Controls stands, and what the shader gives is
/// what the CPU gives.
#[test]
fn every_show_computes_on_the_gpu() {
    for gpu in gpus() {
        let mut compared = Compared::on(gpu);
        for (name, text) in shows() {
            let program = Program {
                text: &text,
                size: Size::Of(32, 18),
            };
            let before = compared.rasters;
            let outcome = run_on(&program, &Recording::of_block(&text, TICKS), &mut compared);
            let Outcome::Values { findings, ticks } = &outcome else {
                panic!("{name}: {outcome:?}");
            };
            let is_meant = |of: &str| of == EVERY_TICK && name.starts_with(SIMULATION);
            assert!(
                findings.iter().all(|of| is_meant(&of.code)),
                "{name}: {findings:?}"
            );
            assert_eq!(ticks.len(), TICKS, "{name}");
            let is_a_picture = |value: &Option<Value>| matches!(value, Some(Value::Raster { size, .. }) if size == &[32, 18]);
            assert!(ticks.iter().all(|of| is_a_picture(&of.value)), "{name}");
            assert!(compared.rasters > before, "{name} has a raster");
            let is_exact = compared.gpu().is_software();
            assert!(
                !compared.differs() || !is_exact,
                "{name}: {}",
                compared.counted()
            );
        }
        println!("{}", compared.counted());
    }
}

/// A fluid holds a record of rasters. In a tick the CPU waits for the GPU once for all of it, when that ends.
#[test]
fn a_fluid_lets_the_cpu_wait_once_a_tick() {
    let is_the_fluid = |(name, _): &(String, String)| name == "sim-fluid";
    let (_, text) = shows().into_iter().find(is_the_fluid).unwrap();
    let program = Program {
        text: &text,
        size: Size::Of(32, 18),
    };
    for gpu in gpus() {
        let mut gpu = gpu.that_waits();
        let mut in_ticks = |ticks| {
            let begun = gpu.handed_over();
            let outcome = run_on(&program, &Recording::of_block(&text, ticks), &mut gpu);
            assert!(matches!(outcome, Outcome::Values { .. }), "{outcome:?}");
            gpu.handed_over() - begun
        };
        let [five, nine] = [in_ticks(5), in_ticks(9)];
        assert_eq!(nine - five, 4);
    }
}
