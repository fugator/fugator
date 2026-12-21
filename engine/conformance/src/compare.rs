//! What the model says to a program, and how the engine's answer is judged against it (ADR-0054).

use fugator::{Effect, Finding, Outcome, Value};

use crate::json::{Json, parse};

/// What the model says to a program, as `model.py` writes it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Said {
    /// Values for each tick, with the findings of the checker; the examples add the effects of each tick.
    Values {
        findings: Vec<Finding>,
        values: Vec<String>,
        effects: Option<Vec<Vec<String>>>,
    },
    /// The checker reports an error.
    Error { findings: Vec<Finding> },
    /// The model is not determined: it stops at a box or an open question, maybe after findings.
    Open {
        question: String,
        findings: Vec<Finding>,
    },
    /// The model itself failed on the program.
    Crash { text: String },
}

/// One program of the comparison: where it comes from, its name there, its text, how long it runs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Case {
    pub source: String,
    pub case: String,
    pub program: String,
    pub ticks: usize,
    pub size: Option<(u32, u32)>,
    pub said: Said,
}

/// Reads one line `[source, case, program or null, ticks, size or null, verdict]` of `model.py`.
pub fn case_of(line: &str) -> Result<Case, String> {
    let value = parse(line)?;
    let [source, case, program, ticks, size, verdict] =
        value.as_list().ok_or("a line is not a list")?
    else {
        return Err("a line does not have six entries".to_string());
    };
    let text = |v: &Json, what: &str| {
        v.as_str()
            .map(str::to_string)
            .ok_or(format!("{what} is not a string"))
    };
    let case = text(case, "the case")?;
    let program = match program {
        Json::Null => case.clone(),
        other => text(other, "the program")?,
    };
    let ticks = ticks
        .as_int()
        .and_then(|n| usize::try_from(n).ok())
        .ok_or("the ticks are not a number")?;
    let size = match size {
        Json::Null => None,
        Json::List(pair) => match pair.as_slice() {
            [w, h] => Some((dimension(w)?, dimension(h)?)),
            _ => return Err("a size is not two numbers".to_string()),
        },
        _ => return Err("a size is neither null nor a list".to_string()),
    };
    Ok(Case {
        source: text(source, "the source")?,
        case,
        program,
        ticks,
        size,
        said: said_of(verdict)?,
    })
}

fn dimension(v: &Json) -> Result<u32, String> {
    v.as_int()
        .and_then(|n| u32::try_from(n).ok())
        .ok_or("a size is not two numbers".to_string())
}

fn said_of(verdict: &Json) -> Result<Said, String> {
    let items = verdict.as_list().ok_or("a verdict is not a list")?;
    let strings = |v: &Json| -> Result<Vec<String>, String> {
        let list = v.as_list().ok_or("values are not a list")?;
        list.iter()
            .map(|s| {
                s.as_str()
                    .map(str::to_string)
                    .ok_or("a value is not a string".to_string())
            })
            .collect()
    };
    match items {
        [Json::Str(kind), findings, values] if kind == "values" => Ok(Said::Values {
            findings: findings_of(findings)?,
            values: strings(values)?,
            effects: None,
        }),
        [Json::Str(kind), findings, values, effects] if kind == "values" => Ok(Said::Values {
            findings: findings_of(findings)?,
            values: strings(values)?,
            effects: Some(
                effects
                    .as_list()
                    .ok_or("effects are not a list")?
                    .iter()
                    .map(strings)
                    .collect::<Result<_, _>>()?,
            ),
        }),
        [Json::Str(kind), findings] if kind == "error" => Ok(Said::Error {
            findings: findings_of(findings)?,
        }),
        [Json::Str(kind), Json::Str(question), findings] if kind == "open" => Ok(Said::Open {
            question: question.clone(),
            findings: findings_of(findings)?,
        }),
        [Json::Str(kind), Json::Str(text)] if kind == "crash" => {
            Ok(Said::Crash { text: text.clone() })
        }
        _ => Err("a verdict of a kind the comparison does not know".to_string()),
    }
}

fn findings_of(v: &Json) -> Result<Vec<Finding>, String> {
    let list = v.as_list().ok_or("findings are not a list")?;
    list.iter()
        .map(|f| match f.as_list() {
            Some([Json::Str(code), Json::Int(line)]) => Ok(Finding {
                code: code.clone(),
                line: u32::try_from(*line).map_err(|_| format!("line {line}"))?,
            }),
            _ => Err("a finding is not a code and a line".to_string()),
        })
        .collect()
}

/// How the engine's answer to one program stands to the model's.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Judgement {
    /// The engine says what the model says (ADR-0054 sentences 2 and 3).
    Same,
    /// The model gives values or reports an error, and the engine stops for this reason, without a
    /// finding the model does not give; it holds only if the reason stands in the list (sentence 6).
    Stopped(String),
    /// The model is not determined, and the engine gives no value, no effect and no finding the model
    /// does not give (sentence 4); it may have stopped for this reason.
    Allowed(Option<String>),
    /// Any other answer: the comparison fails (sentence 7).
    Deviation(String),
}

/// What the model shows of a value, for the values the engine computes.
pub fn shown_value(value: &Value) -> String {
    match *value {}
}

/// What the model shows of an effect, for the effects the engine computes.
pub fn shown_effect(effect: &Effect) -> String {
    match *effect {}
}

/// Judges the engine's answer against what the model says.
pub fn judge(said: &Said, outcome: &Outcome) -> Judgement {
    let (model, determined) = match said {
        Said::Values { findings, .. } | Said::Error { findings } => (findings.as_slice(), true),
        Said::Open { findings, .. } => (findings.as_slice(), false),
        Said::Crash { .. } => (&[][..], false),
    };
    match (said, outcome) {
        (_, Outcome::Stop { reason, findings }) => match foreign(findings, model) {
            Some(f) => Judgement::Deviation(format!(
                "the engine stops with {} in line {}, which the model does not give",
                f.code, f.line
            )),
            None if determined => Judgement::Stopped(reason.clone()),
            None => Judgement::Allowed(Some(reason.clone())),
        },
        (
            Said::Values {
                findings,
                values,
                effects,
            },
            Outcome::Values {
                findings: given,
                ticks,
            },
        ) => {
            if let Some(problem) = differ(findings, given) {
                return Judgement::Deviation(problem);
            }
            if ticks.len() != values.len() {
                return Judgement::Deviation(format!(
                    "the model gives {} ticks, the engine {}",
                    values.len(),
                    ticks.len()
                ));
            }
            for (k, (tick, value)) in ticks.iter().zip(values).enumerate() {
                let shown = shown_value(&tick.value);
                if &shown != value {
                    return Judgement::Deviation(format!(
                        "tick {}: the model gives {value}, the engine {shown}",
                        k + 1
                    ));
                }
                if let Some(effects) = effects {
                    let given: Vec<String> = tick.effects.iter().map(shown_effect).collect();
                    if effects.get(k) != Some(&given) {
                        return Judgement::Deviation(format!(
                            "tick {}: the model gives the effects {:?}, the engine {given:?}",
                            k + 1,
                            effects.get(k)
                        ));
                    }
                }
            }
            Judgement::Same
        }
        (Said::Error { findings }, Outcome::Error { findings: given }) => {
            match differ(findings, given) {
                Some(problem) => Judgement::Deviation(problem),
                None => Judgement::Same,
            }
        }
        (Said::Values { .. }, Outcome::Error { .. }) => Judgement::Deviation(
            "the engine reports an error where the model gives values".to_string(),
        ),
        (Said::Error { .. }, Outcome::Values { .. }) => Judgement::Deviation(
            "the engine gives values where the model reports an error".to_string(),
        ),
        (Said::Open { .. } | Said::Crash { .. }, Outcome::Values { .. }) => Judgement::Deviation(
            "the engine gives values where the model is not determined".to_string(),
        ),
        (Said::Open { .. } | Said::Crash { .. }, Outcome::Error { findings }) => {
            match foreign(findings, model) {
                Some(f) => Judgement::Deviation(format!(
                    "the engine reports {} in line {}, which the model does not give",
                    f.code, f.line
                )),
                None => Judgement::Allowed(None),
            }
        }
    }
}

/// The findings in their order, so that the order in which they were found does not count.
fn sorted(findings: &[Finding]) -> Vec<&Finding> {
    let mut out: Vec<&Finding> = findings.iter().collect();
    out.sort();
    out
}

/// What differs between the findings of the model and those of the engine, if anything.
fn differ(model: &[Finding], engine: &[Finding]) -> Option<String> {
    let (a, b) = (sorted(model), sorted(engine));
    (a != b).then(|| format!("the model finds {}, the engine {}", listed(&a), listed(&b)))
}

fn listed(findings: &[&Finding]) -> String {
    if findings.is_empty() {
        return "nothing".to_string();
    }
    findings
        .iter()
        .map(|f| format!("{} in line {}", f.code, f.line))
        .collect::<Vec<_>>()
        .join(", ")
}

/// A finding of the engine that the model does not give, counting each as often as it comes.
fn foreign<'a>(engine: &'a [Finding], model: &[Finding]) -> Option<&'a Finding> {
    let mut left: Vec<&Finding> = model.iter().collect();
    engine
        .iter()
        .find(|f| match left.iter().position(|m| m == f) {
            Some(k) => {
                left.swap_remove(k);
                false
            }
            None => true,
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(code: &str, line: u32) -> Finding {
        Finding {
            code: code.to_string(),
            line,
        }
    }

    fn stop(reason: &str, findings: Vec<Finding>) -> Outcome {
        Outcome::Stop {
            reason: reason.to_string(),
            findings,
        }
    }

    #[test]
    fn reads_every_kind_of_verdict() {
        let line = r#"["examples", "program-a", null, 6, [4, 3], ["values", [["W-A-01", 2]], ["v1", "v2"], [["e"], []]]]"#;
        let case = case_of(line).unwrap();
        assert_eq!(
            (case.program.as_str(), case.ticks, case.size),
            ("program-a", 6, Some((4, 3)))
        );
        assert_eq!(
            case.said,
            Said::Values {
                findings: vec![found("W-A-01", 2)],
                values: vec!["v1".into(), "v2".into()],
                effects: Some(vec![vec!["e".into()], vec![]]),
            }
        );
        let line = r#"["korpus", "file-b", "text-b", 4, null, ["open", "box-c", []]]"#;
        let case = case_of(line).unwrap();
        assert_eq!(
            (case.case.as_str(), case.program.as_str()),
            ("file-b", "text-b")
        );
        assert_eq!(
            case.said,
            Said::Open {
                question: "box-c".into(),
                findings: vec![]
            }
        );
        assert!(matches!(
            case_of(r#"["small", "p", null, 4, null, ["error", [["E-A-01", 1]]]]"#)
                .unwrap()
                .said,
            Said::Error { .. }
        ));
        assert!(matches!(
            case_of(r#"["small", "p", null, 4, null, ["crash", "boom"]]"#)
                .unwrap()
                .said,
            Said::Crash { .. }
        ));
        for bad in [
            r#"["small", "p", null, 4, null]"#,
            r#"["small", "p", null, -1, null, ["crash", "x"]]"#,
            r#"["small", "p", null, 4, null, ["maybe"]]"#,
        ] {
            assert!(case_of(bad).is_err(), "{bad} was read");
        }
    }

    #[test]
    fn a_stop_is_never_wrong_only_listed_or_not() {
        let values = Said::Values {
            findings: vec![found("W-A-01", 1)],
            values: vec![],
            effects: None,
        };
        let error = Said::Error {
            findings: vec![found("E-A-01", 1)],
        };
        let open = Said::Open {
            question: "q".into(),
            findings: vec![],
        };
        assert_eq!(
            judge(&values, &stop("r", vec![found("W-A-01", 1)])),
            Judgement::Stopped("r".into())
        );
        assert_eq!(
            judge(&error, &stop("r", vec![])),
            Judgement::Stopped("r".into())
        );
        assert_eq!(
            judge(&open, &stop("r", vec![])),
            Judgement::Allowed(Some("r".into()))
        );
        assert_eq!(
            judge(&Said::Crash { text: "t".into() }, &stop("r", vec![])),
            Judgement::Allowed(Some("r".into()))
        );
    }

    #[test]
    fn a_finding_the_model_does_not_give_is_a_deviation() {
        let values = Said::Values {
            findings: vec![found("W-A-01", 1)],
            values: vec![],
            effects: None,
        };
        let open = Said::Open {
            question: "q".into(),
            findings: vec![found("W-A-01", 1)],
        };
        for said in [&values, &open] {
            assert!(matches!(
                judge(said, &stop("r", vec![found("W-A-01", 2)])),
                Judgement::Deviation(_)
            ));
            assert!(matches!(
                judge(
                    said,
                    &stop("r", vec![found("W-A-01", 1), found("W-A-01", 1)])
                ),
                Judgement::Deviation(_)
            ));
        }
        let error = Outcome::Error {
            findings: vec![found("E-A-01", 1)],
        };
        assert!(matches!(judge(&open, &error), Judgement::Deviation(_)));
        assert!(matches!(judge(&values, &error), Judgement::Deviation(_)));
    }

    #[test]
    fn findings_count_without_their_order() {
        let error = Said::Error {
            findings: vec![found("E-A-01", 1), found("E-B-01", 1)],
        };
        let same = Outcome::Error {
            findings: vec![found("E-B-01", 1), found("E-A-01", 1)],
        };
        let other = Outcome::Error {
            findings: vec![found("E-A-01", 1), found("E-B-01", 2)],
        };
        assert_eq!(judge(&error, &same), Judgement::Same);
        assert!(matches!(judge(&error, &other), Judgement::Deviation(_)));
        assert!(matches!(
            judge(
                &error,
                &Outcome::Values {
                    findings: vec![],
                    ticks: vec![]
                }
            ),
            Judgement::Deviation(_)
        ));
    }

    #[test]
    fn values_where_the_model_is_not_determined_are_a_deviation() {
        let open = Said::Open {
            question: "q".into(),
            findings: vec![],
        };
        let none = Outcome::Values {
            findings: vec![],
            ticks: vec![],
        };
        assert!(matches!(judge(&open, &none), Judgement::Deviation(_)));
        let values = Said::Values {
            findings: vec![],
            values: vec!["v".into()],
            effects: None,
        };
        assert!(matches!(judge(&values, &none), Judgement::Deviation(_)));
    }
}
