//! The comparison with the model as a test, so that a mutation run sees a fault that only a program shows.
//! `run.py` sets the two variables; `cargo test` alone leaves this file out (`answers` in
//! `../conformance/Cargo.toml`), because it does not know what the model says.

use std::process::Command;

#[test]
fn the_report_is_the_one_without_a_fault() {
    let file = |name: &str| {
        std::env::var(name).unwrap_or_else(|_| panic!("{name} is not set: use run.py"))
    };
    let out = Command::new(env!("CARGO_BIN_EXE_conformance"))
        .args([&file("ANSWERS"), "--report"])
        .output()
        .unwrap();
    let report = std::fs::read(file("REPORT")).unwrap();
    assert!(
        out.stdout == report,
        "{}\ninstead of\n{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&report)
    );
}
