//! `compare PROGRAMS`: runs every program of a file that `engine/conformance/model.py` writes, its
//! rasters computed on each GPU of this computer and on the CPU, and compares them texel by texel.
//! The file says for each program what the model gives; here only the programs are read, since the
//! comparison of the CPU with the model is `engine/conformance/`.

#[path = "../../../conformance/src/json.rs"]
mod json;

use std::collections::BTreeMap;
use std::process::ExitCode;

use fugator::{Outcome, Program, Recording, Size, run, run_on};
use fugator_gpu::{Compared, Gpu};
use json::Json;

const USAGE: &str = "usage: compare PROGRAMS   (a file that engine/conformance/model.py writes)";

/// How many programs that differ are shown.
const SHOWN: usize = 10;

/// The reasons that may stop a program only with the GPU, each with the issue that brings what is
/// lacking.
const LACKING: [(&str, &str); 2] = [
    ("GPU body without a kernel", "#501"),
    ("types of rasters", "#361"),
];

/// Two reasons at one place, on the CPU and with the GPU: at a `sum` over nothing, where no one knows
/// whether it is `0` or `0.0` (#361), a kernel says what it says of a number that is not finite.
const ALIKE: (&str, &str) = ("types of rasters", "non-finite");

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let compared = match &args[..] {
        [file] => programs(file).and_then(|programs| compare(&programs)),
        _ => Err(USAGE.to_string()),
    };
    match compared {
        Ok(true) => {
            println!("Result: ok");
            ExitCode::SUCCESS
        }
        Ok(false) => {
            println!("Result: FAIL");
            ExitCode::FAILURE
        }
        Err(problem) => {
            eprintln!("{problem}");
            ExitCode::from(2)
        }
    }
}

struct Case {
    text: String,
    ticks: usize,
    size: Size,
}

impl Case {
    fn program(&self) -> Program<'_> {
        Program {
            text: &self.text,
            size: self.size,
        }
    }

    fn recording(&self) -> Recording {
        Recording::of_block(&self.text, self.ticks)
    }
}

/// The programs of the file.
fn programs(file: &str) -> Result<Vec<Case>, String> {
    let lines = std::fs::read_to_string(file).map_err(|e| format!("{file}: {e}"))?;
    let read = |(k, line)| case(line).ok_or_else(|| format!("{file}, line {}: no program", k + 1));
    lines.lines().enumerate().map(read).collect()
}

/// One line `[source, case, program or null, ticks, size or null, verdict]`.
fn case(line: &str) -> Option<Case> {
    let line = json::parse(line).ok()?;
    let [_, case, program, ticks, size, _] = line.as_list()? else {
        return None;
    };
    let side = |side: &Json| u32::try_from(side.as_int()?).ok();
    Some(Case {
        text: program.as_str().or(case.as_str())?.to_string(),
        ticks: usize::try_from(ticks.as_int()?).ok()?,
        size: match size.as_list() {
            None => Size::Unknown,
            Some([]) => Size::Without,
            Some([width, height]) => Size::Of(side(width)?, side(height)?),
            Some(_) => return None,
        },
    })
}

/// Whether every GPU made of software gives what the CPU gives, and some raster was compared. A stop
/// that only the GPU has is a difference too, unless its reason stands in [`LACKING`]. Of a graphics
/// card it only says how many texels differ (AN-03).
fn compare(programs: &[Case]) -> Result<bool, String> {
    let mut ok = true;
    // What the CPU computes; at the others no raster is reached.
    let computed: Vec<(&Case, Outcome)> = programs
        .iter()
        .map(|case| (case, run(&case.program(), &case.recording())))
        .filter(|(_, outcome)| !matches!(outcome, Outcome::Error { .. }))
        .collect();
    let gpus = Gpu::all();
    if gpus.is_empty() {
        return Err("wgpu finds no GPU, so nothing was compared (README.md)".to_string());
    }
    for gpu in gpus {
        let gpu = gpu.map_err(|error| format!("a GPU gives no device: {error:?}"))?;
        println!("{}", gpu.name());
        let mut compared = Compared::on(gpu);
        let (mut reached, mut differ, mut lacking, mut alike) = (0, 0, 0, 0);
        // The reasons that keep a program from the GPU, the engine's own and those of the GPU.
        let mut stops: [BTreeMap<String, usize>; 2] = Default::default();
        for (case, on_the_cpu) in &computed {
            let before = (compared.rasters, compared.other + compared.only_one);
            let outcome = run_on(&case.program(), &case.recording(), &mut compared);
            let has_raster = compared.rasters > before.0;
            reached += usize::from(has_raster);
            // By what is shown, so that 0.0 and -0.0 are two.
            let mut same = format!("{outcome:?}") == format!("{on_the_cpu:?}");
            if let (Outcome::Stop { reason: cpu, .. }, Outcome::Stop { reason: gpu, .. }) =
                (on_the_cpu, &outcome)
                && (&**cpu, &**gpu) == ALIKE
            {
                alike += 1;
                same = true;
            }
            if let Outcome::Stop { reason, .. } = outcome
                && (!same || !has_raster)
            {
                let mut names = LACKING.iter();
                let issue = names.find(|&&(name, _)| !same && name == reason);
                let reason = match issue {
                    Some((_, issue)) => format!("{reason} {issue}"),
                    None => reason.clone(),
                };
                *stops[usize::from(!same)].entry(reason).or_default() += 1;
                lacking += usize::from(issue.is_some());
                same |= issue.is_some();
            }
            if !same || compared.other + compared.only_one > before.1 {
                differ += 1;
                if differ <= SHOWN {
                    println!("  differs: {:?}", case.text);
                }
            }
        }
        println!(
            "  {} programs with a value or a stop on the CPU",
            computed.len()
        );
        println!("  {reached} of them with a raster on the GPU");
        for (stops, whose) in stops.iter().zip(["before any raster", "only with the GPU"]) {
            for (reason, count) in stops {
                println!("  {count} stop {whose}: {reason}");
            }
        }
        println!(
            "  {alike} programs stop for `{}` on the CPU and for `{}` with the GPU",
            ALIKE.0, ALIKE.1
        );
        println!("  {differ} programs differ, {lacking} lack a part of the GPU");
        println!("  {}", compared.counted());
        ok &= reached > 0 && (differ == 0 || !compared.gpu().is_software());
    }
    Ok(ok)
}
