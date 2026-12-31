//! What the engine lists as unfinished in a program, beside what `check` lists in the model (HOLE-02): the engine says what
//! it is, and here that becomes the sentence of the model.

use fugator::unfinished::{Expected, Lacking, Unfinished, Written, unfinished};
use fugator::{Outcome, Program, Recording, Tick, Value, run};

/// What the engine lists of a program: the value of each tick is a text as `model.py` writes it.
pub fn answer(program: &Program<'_>) -> Outcome {
    let said = unfinished(program).and_then(|found| {
        let found = found.into_iter();
        let found = found.map(|Unfinished { line, what }| Ok((line, sentence(&what)?)));
        found.collect::<Result<Vec<_>, String>>()
    });
    match said {
        Ok(mut found) => {
            // The model sorts what stands in one line by the text.
            found.sort();
            let ticks = found.into_iter().map(|(line, says)| Tick {
                value: Some(Value::String(format!("{line}: {says}"))),
                lack: None,
                effects: Vec::new(),
                is_dark: false,
            });
            Outcome::Values {
                findings: Vec::new(),
                ticks: ticks.collect(),
            }
        }
        // Which line it refuses the engine says where it runs the program.
        Err(reason) => match run(program, &Recording::default()) {
            Outcome::Stop {
                reason: other, at, ..
            } if other == reason => Outcome::Stop {
                reason,
                findings: Vec::new(),
                at,
            },
            _ => Outcome::Stop {
                reason,
                findings: Vec::new(),
                at: None,
            },
        },
    }
}

fn sentence(what: &Lacking) -> Result<String, String> {
    Ok(match what {
        Lacking::Expression(of) => format!("_, erwartet: {}", expected(of)?),
        Lacking::Operator(of) => {
            let expected = expected(of)?;
            format!("_ am Kopf eines Aufrufs, für den Aufruf erwartet: {expected}")
        }
        Lacking::Field => format!("_, erwartet: {UNKNOWN}"),
        Lacking::Branches { form, cases } => format!("einem {form} fehlt {}", cases.join(", ")),
    })
}

fn expected(of: &Expected) -> Result<String, String> {
    let written = match of {
        Expected::Anything => return Ok("ein beliebiger Typ".to_string()),
        Expected::Type(of) => return Ok(in_the_model(of)),
        Expected::Unsaid(reason) => return Err(reason.clone()),
        Expected::Size => return Ok("eine Größe mit zwei Achsen".to_string()),
        Expected::Unknown => return Ok(UNKNOWN.to_string()),
        Expected::Written(of) => match of {
            Written::Int => "Int",
            Written::Float => "Float",
            Written::String => "String",
            Written::Type => "ein Typ",
            Written::Word => "ein Wort",
        },
    };
    Ok(format!("{written} im Text"))
}

/// What the model says where its checker asks for no type.
const UNKNOWN: &str = "was das Modell nicht kennt";

/// The types that no program writes, and what the model calls them.
const NEVER_WRITTEN: [(&str, &str); 4] = [
    ("the size of a Texture", "Größe einer Textur"),
    ("the size of a Volume", "Größe eines Volumens"),
    ("a place in a Texture", "Stelle einer Textur"),
    ("a place in a Volume", "Stelle eines Volumens"),
];

fn in_the_model(of: &str) -> String {
    let names = NEVER_WRITTEN.iter();
    names.fold(of.to_string(), |of, (name, model)| of.replace(name, model))
}
