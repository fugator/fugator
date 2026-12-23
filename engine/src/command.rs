//! What one can ask the engine for, whoever asks: the command line now, and later a language model
//! or an editor (ADR-0120 sentence 4). A command takes data and answers with data.

use std::ops::ControlFlow;

use crate::json::Json;
use crate::picture::Picture;
use crate::project::Project;
use crate::shown::shortened_value;
use crate::{Finding, Outcome, Program, Recording, Size, Tick, Value, run_each};

/// The most texels of a raster that an answer writes out.
const TEXELS: usize = 64;

/// A rehearsal of a program: it is computed as fast as the engine can, and what happens outside is
/// what the lines `;; @` of its file say (ADR-0091).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rehearsal {
    /// How many ticks it takes.
    pub ticks: usize,
    /// How large the picture of the program is.
    pub size: Size,
}

/// What the engine says to a program.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Answer {
    pub findings: Vec<Placed>,
    /// Each tick that was computed, in order; none where a finding is an error. Where the engine
    /// stops in a later tick, those before it are what a shorter run gives.
    pub ticks: Vec<Shown>,
    /// What the engine lacks to go on, where it stopped.
    pub stops: Option<String>,
}

/// A finding in its file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Placed {
    pub code: String,
    /// The name of the file.
    pub file: String,
    /// The line of that file, counted from 1.
    pub line: u32,
    /// Whether it is an error and not a hint.
    pub error: bool,
}

/// What a tick gives, as text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shown {
    /// The value of the program; none where it has no expression.
    pub value: Option<String>,
    /// Each value that is sent, with the name of where it goes.
    pub effects: Vec<(String, String)>,
    /// Where its picture is, if one was taken.
    pub picture: Option<String>,
}

/// What keeps the picture of a tick, by the number of the tick, counted from 1: it says where the
/// picture is, or why it cannot be kept.
pub type Keep<'k> = &'k mut dyn FnMut(usize, Picture) -> Result<String, String>;

/// Rehearses a program and shows its values in this way. With a `keep`, each tick whose value is a
/// picture gives it that; where it fails, the rehearsal ends without an answer.
pub fn rehearse(
    project: &Project,
    rehearsal: Rehearsal,
    show: fn(&Value) -> String,
    mut keep: Option<Keep<'_>>,
) -> Result<Answer, String> {
    let program = Program {
        text: project.text(),
        size: rehearsal.size,
    };
    let recording = Recording::of_block(&project.program().text, rehearsal.ticks);
    let mut ticks = Vec::new();
    let mut failed = None;
    let outcome = run_each(
        &program,
        &recording,
        None,
        &mut |Tick { value, effects }| {
            let mut picture = None;
            if let Some(keep) = &mut keep
                && let Some(taken) = value.as_ref().and_then(Picture::of)
            {
                match keep(ticks.len() + 1, taken) {
                    Ok(place) => picture = Some(place),
                    Err(problem) => {
                        failed = Some(problem);
                        return ControlFlow::Break(());
                    }
                }
            }
            let effects = effects.into_iter();
            ticks.push(Shown {
                value: value.as_ref().map(show),
                effects: effects.map(|of| (show(&of.value), of.target)).collect(),
                picture,
            });
            ControlFlow::Continue(())
        },
    );
    if let Some(problem) = failed {
        return Err(problem);
    }
    let (findings, stops) = match outcome {
        Outcome::Error { findings } | Outcome::Values { findings, .. } => (findings, None),
        Outcome::Stop { reason, findings } => (findings, Some(reason)),
    };
    let placed = |of: &Finding| {
        let (file, line) = project.place(of.line);
        Placed {
            code: of.code.clone(),
            file: file.name.clone(),
            line,
            error: of.is_error(),
        }
    };
    Ok(Answer {
        findings: findings.iter().map(placed).collect(),
        ticks,
        stops,
    })
}

/// A value as an answer shows it: as the vault does, a large raster by its size alone.
pub fn in_short(value: &Value) -> String {
    shortened_value(value, TEXELS)
}

impl Answer {
    /// The answer as JSON, with the names and the texts that the model uses in its answers over MCP
    /// (`model/mcp_server.py`): what the engine lacks stands under `stops`, what a finding means it
    /// does not say. Without a picture and without a stop their names are left out.
    pub fn json(&self) -> Json {
        let findings = Json::list(&self.findings, |of| {
            Json::Object(vec![
                ("code", of.code.as_str().into()),
                ("file", of.file.as_str().into()),
                ("line", Json::Int(of.line.into())),
                ("error", Json::Bool(of.error)),
            ])
        });
        let ticks = Json::list(&self.ticks, |of| {
            let value = of.value.as_deref().map_or(Json::Null, Json::from);
            let effects = Json::list(&of.effects, |(value, target)| {
                Json::Text(format!("{value}->{target}"))
            });
            let mut entries = vec![("value", value), ("effects", effects)];
            entries.extend(of.picture.as_deref().map(|at| ("picture", at.into())));
            Json::Object(entries)
        });
        let mut entries = vec![("findings", findings), ("ticks", ticks)];
        entries.extend(self.stops.as_deref().map(|reason| ("stops", reason.into())));
        Json::Object(entries)
    }
}
