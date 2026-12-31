//! The comparison must fail where it has to: this runs the finished program on answers of the model
//! made up here. No expectation about Fuga stands in them (AGENTS.md rule 30): they are the engine's
//! own answer to a text, taken as it is, where the comparison must pass, or changed in one place,
//! where it must not; and where the engine stops, a finding that no program has.

use std::path::PathBuf;
use std::process::Command;

use fugator::lettering::{Layout, Sign};
use fugator::unfinished::{Expected, Lacking, Unfinished, unfinished};
use fugator::{Civil, Events, Outcome, Program, Recording, Texels, Value, Voice, run};

/// Texts to take answers from. Which of them the engine reports an error at and which it stops at does
/// not matter here, as long as it does each at one; if it does no longer, another text belongs here.
const TEXTS: &[&str] = &[
    "(",
    "\n)",
    "1",
    "π",
    ";; === swap 1",
    "(camera)",
    "{}",
    "(\n(",
];

/// Texts to take values from, for every kind of value the engine gives, one that changes from tick to
/// tick, one with a warning and none at all. Which values they are does not matter here either, as
/// long as it computes each text.
const VALUES: &[&str] = &[
    "",
    "(let [n (+ (prev n 0) 1)] n)",
    "(let [t (+ (prev t 0) 1)]\n  (reset-when (= t 6) (every 2 t)))",
    "7",
    "-7",
    "true",
    "false",
    "0.1",
    "-0.0",
    "2.0",
    "(+ 1 2)",
    "(* 0.1 0.1)",
    ":k",
    ":1.0",
    "\"\"",
    "\"7\"",
    "\"π 7.0\"",
    "\"a\\\" 7.0 \\\\ \\n\\r\\t\"",
    "(vox 2 1 3)",
    "(generate (vox 2 3 2) (fn [p] (* p.uvw.x (+ p.uvw.y p.uvw.z))))",
    "(generate (vox 1 2 2) (fn [p] (- p.px.y p.px.z)))",
    "(generate (vox 3 1 1) (fn [p] (= p.px.x 1)))",
    "(sum (generate (vox 3 1 1) (fn [p] (+ (* p.uvw.x p.uvw.x) 0.1))))",
    "(generate (vox 3 2 1) (fn [p] (vec3 p.uvw.x 0.1 -7.0)))",
    "(let [n (+ (prev n 0) 1)] (sum (generate (vox 3 2 1) (fn [p] (ivec2 p.px.x n)))))",
    "(let [n (+ (prev n 0) 1)] (texel (generate (vox 9 1 1) (fn [p] (* p.px.x p.px.x))) (ivec3 n 0 0)))",
    "(any (generate (vox 3 1 1) (fn [p] (= p.px.x 1))))",
    "(vec3 0.1 (prev 0.5 -0.0) 7.0)",
    "(let [n (+ (prev n 0) 1)] [(ivec2 n 2) (ivec2 1)])",
    "(defrecord P (a Int) (b Float))\n(let [n (+ (prev n 0) 1)] (with (P :b 0.1 :a 7) :a n))",
    "(defenum E (A) (B Int (x Float)))\n(if (prev true false) (B 7 0.1) (A))",
    "(defrecord P (a Bool) (b E))\n(defenum E (B String Q))\n(defrecord Q (k Keyword))\n(let [q (Q :k :k)] (P :a true :b (B \"7.0) (\" q)))",
    "(nothing)",
    "now",
    "tick-dt",
    "(seconds -2.5)",
    "2026-12-24",
    "(if (prev true false) 0001-03-01 9999-12-31)",
    "(if (prev true false) 23:59:59 00:00)",
    "wall-clock.time\n;; @ 0 wall-clock 2026-12-24T23:59:59.99+05:30",
    "wall-clock\n;; @ 0 wall-clock 1969-12-31T23:59:59.5Z\n;; @ 2 wall-clock 2026-12-31T23:59:59.99Z",
    "[(Some 18:30) (None)]",
    "(let [d 2026-12-24] d.weekday)",
    "(id-of 1)",
    "(let [x (+ (prev x 0.5) 1)] [0.1 x -0.0])",
    "[(list Int) [7] [1 2]]",
    "[\"7.0|\" \"]\"]",
    "(defrecord P (a (List Int)))\n[(P :a [1 2]) (P :a (list Int))]",
    "(append (pool Float :domain :cpu :capacity 4) [0.1 7])",
    "(filter (pool Int :domain :cpu :capacity 3 :init (fn [i] i)) (fn [x] (not (= x 1))))",
    "(defrecord P (a Int))\n(pool P :domain :cpu :capacity 2 :init (fn [i] (P :a i)))",
    "(let [n (+ (prev n 0) 1)] (pair n (pair \"7.0} \" [0.1 -0.0])))",
    "(let [n (+ (prev n 0) 1)] {n 7 2 n (* n 5) 1})",
    "[{} {\"a} \" (Some 0.1) \"|b\" (None)}]",
    "(defrecord W (t Duration) (v Float))\n(anim [(W :t (seconds 0) :v 0.1) (W :t (seconds 2) :v -7.0)])",
    "(defisland a :tick 240 :out [(e (Events Float))]\n  (let [c (+ (prev c 0.0) 0.1)] (send c -> e)))\n(port a e)",
    "(defisland a :tick 120 :out [(e (Events String))] (send \"7.0|\" -> e))\n(port a e)",
    "(silence)",
    "(Sound a :file \"a.wav\")\n(let [n (+ (prev n 0) 1)] (+ (* 0.1 (audio a)) (audio a (seconds 0.5))))\n;; @ 0 a (Sound :duration 7)",
    "[(WriteText \"7.0\" \"a|\") (WriteText \"a\" \"\")]",
    "[(osc \"/7.0\") (osc \"/a\" 7 0.1 \"b|\" true (vec2 0.1 -0.0))]",
    "(let [] (WriteImage \"a.png\" (fill (pixels 2 1) (rgb 0.1 0.5 7.0))))",
    "(let [n (+ (prev n 0.0) 0.1)] [(layout \"a7 .\" :size n) (layout \"\")])",
    "[(score Int) (score [(clip 7 (seconds 1)) (clip 1 (seconds 0) :until (Some (seconds 7)))])]",
    "(let [n (+ (prev n 0.0) 0.1)\n      s (record (prev s (score Float)) (seconds n) n)]\n  s)",
];

/// The first text the engine reports an error at, with the findings as `model.py` writes them.
fn an_error() -> (&'static str, Vec<(String, u32)>) {
    TEXTS
        .iter()
        .find_map(
            |text| match run(&Program::new(text), &Recording::ticks(4)) {
                Outcome::Error { findings } => Some((
                    *text,
                    findings.into_iter().map(|f| (f.code, f.line)).collect(),
                )),
                _ => None,
            },
        )
        .expect("the engine reports an error at one of the texts")
}

/// The first text the engine stops at without a finding, with its reason.
fn a_stop() -> (&'static str, String) {
    TEXTS
        .iter()
        .find_map(
            |text| match run(&Program::new(text), &Recording::ticks(4)) {
                Outcome::Stop {
                    reason, findings, ..
                } if findings.is_empty() => Some((*text, reason)),
                _ => None,
            },
        )
        .expect("the engine stops at one of the texts")
}

/// A line of `model.py` for a small program.
fn line(text: &str, verdict: &str) -> String {
    format!("[\"small\", {text:?}, null, 4, null, {verdict}]\n")
}

/// Findings as `model.py` writes them.
fn listed(findings: &[(String, u32)]) -> String {
    let findings: Vec<String> = findings
        .iter()
        .map(|(code, line)| format!("[{code:?}, {line}]"))
        .collect();
    format!("[{}]", findings.join(", "))
}

/// The verdict of a model that reports an error with these findings.
fn error(findings: &[(String, u32)]) -> String {
    format!("[\"error\", {}]", listed(findings))
}

/// A string of JSON. A string of Fuga is shown with the same signs (READ-10).
fn json(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' | '\\' => out.extend(['\\', c]),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out + "\""
}

/// The verdict of a model that gives these findings and values, and these effects where it names any.
fn values(findings: &[(String, u32)], shown: &[String], effects: Option<&str>) -> String {
    let shown: Vec<String> = shown.iter().map(|v| json(v)).collect();
    let effects = effects.map_or(String::new(), |e| format!(", {e}"));
    let findings = listed(findings);
    format!("[\"values\", {findings}, [{}]{effects}]", shown.join(", "))
}

/// The findings and values the engine gives a text in four ticks, `None` in a tick without a value.
/// It gives no effect at any of these texts: the test below says so to the comparison.
fn given(text: &str) -> (Vec<(String, u32)>, Vec<Option<Value>>) {
    match run(&Program::new(text), &Recording::of_block(text, 4)) {
        Outcome::Values { findings, ticks } if ticks.iter().all(|t| t.effects.is_empty()) => (
            findings.into_iter().map(|f| (f.code, f.line)).collect(),
            ticks.into_iter().map(|tick| tick.value).collect(),
        ),
        other => panic!("the engine gives no values to {text:?}: {other:?}"),
    }
}

/// A value as `model.py` writes it (`README.md`), written here a second time. A Float has more than
/// one text there, so this takes another than the comparison does.
fn shown(value: &Option<Value>) -> String {
    match value {
        None => "None".to_string(),
        Some(Value::Int(n)) => n.to_string(),
        Some(Value::Float(x)) => format!("{:.60}", f64::from(*x)),
        Some(Value::Bool(b)) => b.to_string(),
        Some(Value::String(text)) => json(text),
        Some(Value::Keyword(text)) => text.clone(),
        Some(Value::Size(sides)) => sides
            .iter()
            .map(u32::to_string)
            .collect::<Vec<_>>()
            .join("x"),
        Some(Value::Raster { size, texels }) => raster(size, &each(texels)),
        Some(Value::Record { name, fields }) => {
            let fields = fields.iter();
            let fields: String = fields
                .map(|(field, v)| format!(" :{field} {}", one(v)))
                .collect();
            format!("({name}{fields})")
        }
        Some(Value::Vector(components) | Value::Stereo(components)) => {
            let components: Vec<String> = components.iter().map(one).collect();
            format!("({})", components.join(" "))
        }
        Some(Value::Layers(fields)) => {
            let fields = fields
                .iter()
                .map(|(field, v)| format!(":{field} {}", one(v)));
            format!("({})", fields.collect::<Vec<_>>().join(" "))
        }
        Some(Value::Curve(vertices)) => {
            String::from("curve") + &in_a_row(vertices.iter().map(one).collect())
        }
        Some(Value::Score { clips, free, reach }) => {
            let reach = reach.iter().map(|reach| format!("@{reach}"));
            let clips = in_a_row(clips.iter().map(one).collect());
            format!("score{clips}+{free}{}", reach.collect::<String>())
        }
        Some(Value::Mesh(vertices)) => {
            String::from("mesh") + &in_a_row(vertices.iter().map(one).collect())
        }
        Some(Value::Anim(keys)) => String::from("anim") + &in_a_row(keys.iter().map(one).collect()),
        Some(Value::Case { name, payload }) => {
            let payload: String = payload.iter().map(|v| format!(" {}", one(v))).collect();
            format!("({name}{payload})")
        }
        Some(Value::Pair(parts)) => format!("(pair {} {})", one(&parts[0]), one(&parts[1])),
        Some(Value::Map(entries)) => {
            let entries = entries
                .iter()
                .map(|(k, v)| format!("{} {}", one(k), one(v)));
            format!("{{{}}}", entries.collect::<Vec<_>>().join(" "))
        }
        Some(Value::List(values)) => in_a_row(values.iter().map(one).collect()),
        Some(Value::Pool { places, on_the_gpu }) => {
            let of = if *on_the_gpu { "gpu" } else { "" };
            of.to_string() + &in_places(places.iter().map(place).collect())
        }
        Some(Value::Unit) => "()".to_string(),
        Some(Value::ShowTime(units)) => format!("(ShowTime {units})"),
        Some(Value::Duration(units)) => format!("(Duration {units})"),
        Some(Value::Civil(Civil::Date, days)) => day(*days),
        Some(Value::Civil(Civil::TimeOfDay, micros)) => time_of_day(*micros),
        Some(Value::Civil(Civil::WallTime, micros)) => {
            let of_a_day = 86_400_000_000;
            let (days, time) = (micros.div_euclid(of_a_day), micros.rem_euclid(of_a_day));
            format!("{}T{}Z", day(days), time_of_day(time))
        }
        Some(Value::Id(_)) => "Id".to_string(),
        Some(Value::Events(events)) => in_a_row(events.values.iter().map(one).collect()),
        Some(Value::Audio(voices)) => sounds(voices.iter().map(voice).collect()),
        Some(Value::Layout(text)) => lettering(text),
        Some(Value::ToWrite { name, content }) => to_write(content, &json(name), &one(content)),
        Some(Value::OscMessage { address, arguments }) => {
            message(address, arguments.iter().map(one).collect())
        }
        Some(of @ Value::Medium(_)) => unreachable!("no text here gives {of:?}"),
    }
}

/// The day so many days after 1970-01-01, found by going there year by year and month by month.
fn day(days: i64) -> String {
    let is_a_leap_year = |year: i64| year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let (mut year, mut left) = (1970, days);
    let length = |year| 365 + i64::from(is_a_leap_year(year));
    while left < 0 {
        year -= 1;
        left += length(year);
    }
    while left >= length(year) {
        left -= length(year);
        year += 1;
    }
    let february = 28 + i64::from(is_a_leap_year(year));
    let mut month = 1;
    for length in [31, february, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31] {
        if left < length {
            break;
        }
        left -= length;
        month += 1;
    }
    format!("{year:04}-{month:02}-{:02}", left + 1)
}

/// A time of day of so many microseconds, without zeros at the end of a fraction.
fn time_of_day(micros: i64) -> String {
    let seconds = micros / 1_000_000;
    let [hour, minute, second] = [seconds / 3600, seconds / 60 % 60, seconds % 60];
    let whole = format!("{hour:02}:{minute:02}:{second:02}");
    match micros % 1_000_000 {
        0 => whole,
        rest => format!("{whole}.{}", format!("{rest:06}").trim_end_matches('0')),
    }
}

/// The text of a value that is there.
fn one(value: &Value) -> String {
    shown(&Some(value.clone()))
}

/// The units of time in a second (TIME-01).
const SECOND: i128 = 254_016_000_000;

/// A voice as the model writes it: how loud it is, whose it is and where it begins.
fn voice(of: &Voice) -> String {
    let begin = one(&Value::Float((of.time as f64 / SECOND as f64) as f32));
    let factor = match of.factor == 1.0 {
        true => String::new(),
        false => one(&Value::Float(of.factor)) + "*",
    };
    let places = of
        .places
        .iter()
        .map(|&place| format!("({})", one(&Value::Float(place))));
    format!("{factor}{}@{begin}{}", of.name, places.collect::<String>())
}

/// A sound as the model writes it, from the texts of its voices.
fn sounds(voices: Vec<String>) -> String {
    format!("Ton[{}]", voices.join("|"))
}

/// A text that is set: how large it is, and each sign with the left lower corner of its box.
fn lettering(text: &Layout) -> String {
    let float = |x: f32| shown(&Some(Value::Float(x)));
    let sign = |of: &Sign| format!("|{}@{}/{}", of.text, float(of.across[0]), float(of.up[0]));
    let signs: String = text.signs.iter().map(sign).collect();
    format!("Satz[{}{signs}]", float(text.size))
}

/// What a folder takes, as the model writes it, from the texts of its name and of what it holds.
fn to_write(content: &Value, name: &str, whole: &str) -> String {
    let kind = match content {
        Value::Raster { .. } => "WriteImage",
        _ => "WriteText",
    };
    format!("{kind}[{name}|{whole}]")
}

/// A message for the network as the model writes it, from the texts of its arguments.
fn message(address: &str, arguments: Vec<String>) -> String {
    match arguments.is_empty() {
        true => address.to_string(),
        false => address.to_string() + &in_a_row(arguments),
    }
}

/// The text of a place of a pool, which can be empty.
fn place(value: &Option<Value>) -> String {
    value.as_ref().map_or("_".to_string(), one)
}

/// A list or events as `model.py` writes them, from the texts of their values.
fn in_a_row(shown: Vec<String>) -> String {
    format!("[{}]", shown.join("|"))
}

/// A pool as `model.py` writes it, from the texts of its places.
fn in_places(shown: Vec<String>) -> String {
    format!("<{}>", shown.join("|"))
}

/// The whole made of these values, each time with one of them changed to a text of another.
fn with_another_part(values: &[Value], whole: impl Fn(&[String]) -> String) -> Vec<String> {
    let texts: Vec<String> = values.iter().map(one).collect();
    let mut wrong = Vec::new();
    for (k, value) in values.iter().enumerate() {
        for other in others(&Some(value.clone())) {
            wrong.push(whole(&with(&texts, k, &other)));
        }
    }
    wrong
}

/// What a curve, a mesh or an animation is not: one with other vertices, another of them, and a list.
fn with_other_vertices(vertices: &[Value], of: &str, other: &str) -> Vec<String> {
    let row = in_a_row(vertices.iter().map(one).collect());
    let list = others(&Some(Value::List(vertices.to_vec())));
    let mut wrong: Vec<String> = list.iter().map(|list| format!("{of}{list}")).collect();
    wrong.extend([format!("{other}{row}"), row]);
    wrong
}

/// The texels of a raster, each as its own value is written.
fn each(texels: &Texels) -> Vec<String> {
    let of = |value| shown(&Some(value));
    match texels {
        Texels::Int(texels) => texels.iter().map(|&n| of(Value::Int(n))).collect(),
        Texels::Float(texels) => texels.iter().map(|&x| of(Value::Float(x))).collect(),
        Texels::Bool(texels) => texels.iter().map(|&b| of(Value::Bool(b))).collect(),
        Texels::Vector(components) => {
            let components: Vec<Vec<String>> = components.iter().map(each).collect();
            let texel =
                |k: usize| -> Vec<&str> { components.iter().map(|of| &of[k][..]).collect() };
            let texels = 0..components[0].len();
            texels
                .map(|k| format!("({})", texel(k).join(" ")))
                .collect()
        }
        Texels::Others(texels) => texels.iter().map(|value| of(value.clone())).collect(),
    }
}

/// A raster as the model writes it, with these texts for its texels. One of no dimension is a value
/// on the GPU.
fn raster(size: &[u32], texels: &[String]) -> String {
    if size.is_empty() {
        return format!("gpu[{}]", texels.join(";"));
    }
    let mut out = shown(&Some(Value::Size(size.to_vec()))) + "[";
    let (row, layer) = (size[0] as usize, (size[0] * size[1]) as usize);
    for (k, texel) in texels.iter().enumerate() {
        out += match k {
            0 => "",
            _ if k % layer == 0 => "||",
            _ if k % row == 0 => "|",
            _ => ";",
        };
        out += texel;
    }
    out + "]"
}

/// The texts with another one at `k`.
fn with(texts: &[String], k: usize, other: &str) -> Vec<String> {
    let mut texts = texts.to_vec();
    texts[k] = other.to_string();
    texts
}

/// The texts of a list, of events or of the places of a pool, wrong in their number, in their order
/// or without what holds them together.
fn another_row(texts: &[String], whole: impl Fn(Vec<String>) -> String) -> Vec<String> {
    vec![
        whole([texts, &["0".to_string()]].concat()),
        whole(texts.iter().skip(1).cloned().collect()),
        whole(texts.iter().rev().cloned().collect()),
        texts.join("|"),
        "None".to_string(),
    ]
}

/// Texts that show another value, each as near to this one as its kind has one.
fn others(value: &Option<Value>) -> Vec<String> {
    let mut others = match value {
        None => vec![String::new(), "0".to_string(), json("None")],
        Some(Value::Int(n)) => vec![(n + 1).to_string(), (-n).to_string(), format!("{n}.0")],
        Some(Value::Float(x)) => vec![
            shown(&Some(Value::Float(x.next_up()))),
            shown(&Some(Value::Float(-x))),
            format!("{:?}", f64::from(*x).next_down()),
            format!("{x:.0}"),
        ],
        Some(Value::Bool(b)) => vec![(!b).to_string(), json(&b.to_string())],
        // A number in a string is text: 7.0 and 7.00 are not the same there.
        Some(Value::String(text)) => vec![
            json(&format!("{text} ")),
            json(&format!("{text}0")),
            json(&text.replace("7.0", "7.00")),
            text.clone() + ".",
        ],
        Some(Value::Keyword(text)) => {
            // So it is in a keyword: :1.0 and :1.00 are two.
            vec![
                format!("{text}2"),
                format!("{text}0"),
                text[1..].to_string(),
                json(text),
            ]
        }
        Some(Value::Size(sides)) => {
            let mut turned = sides.clone();
            turned.reverse();
            let mut wider = sides.clone();
            wider[0] += 1;
            [turned, wider, sides[1..].to_vec()]
                .map(|sides| shown(&Some(Value::Size(sides))))
                .to_vec()
        }
        Some(Value::Raster { size, texels }) => {
            let given = each(texels);
            let mut others = vec![
                shown(value).replacen('[', "", 1),
                shown(value).replacen(';', "|", 1),
                shown(value).replacen("||", "|", 1),
                raster(size, &given[1..]),
                // As a value of the CPU, and as a raster of one texel.
                given.concat(),
                raster(&[1, 1], &given[..1]),
            ];
            let mut turned = given.clone();
            turned.reverse();
            others.push(raster(size, &turned));
            // Each texel counts, the last as the first.
            for k in [0, given.len() - 1] {
                for other in self::others(&Some(texels.value(k))) {
                    let mut given = given.clone();
                    given[k] = other;
                    others.push(raster(size, &given));
                }
            }
            others
        }
        Some(Value::Record { name, fields }) => {
            let (names, parts): (Vec<String>, Vec<Value>) = fields.iter().cloned().unzip();
            let whole = |name: &str, names: &[String], texts: &[String]| {
                let fields = names.iter().zip(texts);
                let fields: String = fields.map(|(f, v)| format!(" :{f} {v}")).collect();
                format!("({name}{fields})")
            };
            let texts: Vec<String> = parts.iter().map(one).collect();
            let mut others = with_another_part(&parts, |texts| whole(name, &names, texts));
            others.push(whole(&format!("{name}x"), &names, &texts));
            others.push(whole(name, &names[1..], &texts[1..]));
            // The fields stand in the order of the definition.
            let turned = |of: &[String]| of.iter().rev().cloned().collect::<Vec<String>>();
            others.push(whole(name, &turned(&names), &turned(&texts)));
            others.push(whole(name, &turned(&names), &texts));
            others.push(texts.join(" "));
            others
        }
        Some(Value::Vector(components) | Value::Stereo(components)) => {
            let whole = |texts: &[String]| format!("({})", texts.join(" "));
            let texts: Vec<String> = components.iter().map(one).collect();
            let mut others = with_another_part(components, whole);
            others.push(whole(&texts[1..]));
            others.push(whole(&[&texts[..], &["0".to_string()]].concat()));
            // As a list, as a record, and without its brackets.
            others.push(in_a_row(texts.clone()));
            others.push(format!("(Vec{} {})", texts.len(), texts.join(" ")));
            others.push(texts.join(" "));
            others
        }
        Some(Value::Layers(fields)) => {
            let (names, parts): (Vec<String>, Vec<Value>) = fields.iter().cloned().unzip();
            let whole = |names: &[String], texts: &[String]| {
                let fields = names.iter().zip(texts).map(|(f, v)| format!(":{f} {v}"));
                format!("({})", fields.collect::<Vec<_>>().join(" "))
            };
            let texts: Vec<String> = parts.iter().map(one).collect();
            let mut others = with_another_part(&parts, |texts| whole(&names, texts));
            others.push(whole(&names[1..], &texts[1..]));
            // The fields stand in the order of the target.
            let turned = |of: &[String]| of.iter().rev().cloned().collect::<Vec<String>>();
            others.push(whole(&turned(&names), &turned(&texts)));
            others.push(whole(&turned(&names), &texts));
            // As a record with a name, and without its brackets.
            others.push(format!("(Layers {}", &whole(&names, &texts)[1..]));
            others.push(texts.join(" "));
            others
        }
        Some(Value::Pair(parts)) => {
            let whole = |texts: &[String]| format!("(pair {})", texts.join(" "));
            let [a, b] = parts.each_ref().map(one);
            let mut others = with_another_part(&parts[..], whole);
            others.push(whole(&[b.clone(), a.clone()]));
            others.push(whole(std::slice::from_ref(&a)));
            // As a list, as a vector, and as an entry of a map.
            others.push(in_a_row(vec![a.clone(), b.clone()]));
            others.push(format!("({a} {b})"));
            others.push(format!("{{{a} {b}}}"));
            others
        }
        Some(Value::Map(entries)) => {
            let whole = |texts: &[String]| format!("{{{}}}", texts.join(" "));
            let parts = entries.iter().flat_map(|(k, v)| [k.clone(), v.clone()]);
            let parts: Vec<Value> = parts.collect();
            let texts: Vec<String> = parts.iter().map(one).collect();
            let mut others = with_another_part(&parts, whole);
            // The entries stand in the order in which their keys came first (DATA-14).
            let turned: Vec<String> = texts.chunks(2).rev().flatten().cloned().collect();
            others.push(whole(&turned));
            others.push(whole(&texts[2.min(texts.len())..]));
            others.push(whole(
                &[&texts[..], &["0".to_string(), "0".to_string()]].concat(),
            ));
            others.push(in_a_row(texts.clone()));
            others.push(texts.join(" ") + ".");
            others
        }
        Some(Value::Curve(vertices)) => with_other_vertices(vertices, "curve", "mesh"),
        Some(Value::Score { clips, free, reach }) => {
            let of = |free: i32, reach: Option<i64>| Value::Score {
                clips: clips.clone(),
                free,
                reach,
            };
            let ends = [
                of(free + 1, *reach),
                of(*free, reach.map_or(Some(0), |reach| Some(reach + 1))),
                of(*free, reach.xor(Some(0))),
            ];
            let mut wrong: Vec<String> = ends.iter().map(one).collect();
            let row = in_a_row(clips.iter().map(one).collect());
            let end = one(&of(*free, *reach)).split_off("score".len() + row.len());
            let list = others(&Some(Value::List(clips.clone())));
            wrong.extend(list.iter().map(|list| format!("score{list}{end}")));
            wrong.extend([row.clone() + &end, format!("score{row}"), row]);
            wrong
        }
        Some(Value::Mesh(vertices)) => with_other_vertices(vertices, "mesh", "curve"),
        Some(Value::Anim(keys)) => with_other_vertices(keys, "anim", "curve"),
        Some(Value::Case { name, payload }) => {
            let whole = |name: &str, texts: &[String]| {
                let payload: String = texts.iter().map(|v| format!(" {v}")).collect();
                format!("({name}{payload})")
            };
            let texts: Vec<String> = payload.iter().map(one).collect();
            let mut others = with_another_part(payload, |texts| whole(name, texts));
            others.push(whole(&format!("{name}x"), &texts));
            others.push(whole(name, &[&texts[..], &["0".to_string()]].concat()));
            others.extend((!texts.is_empty()).then(|| whole(name, &texts[1..])));
            // Without its brackets it is a name.
            others.push(name.clone());
            others
        }
        Some(Value::Pool { places, on_the_gpu }) => {
            let texts: Vec<String> = places.iter().map(place).collect();
            let [here, there] = match on_the_gpu {
                true => ["gpu", ""],
                false => ["", "gpu"],
            };
            let there = there.to_string() + &in_places(texts.clone());
            let in_places = |texts: Vec<String>| here.to_string() + &in_places(texts);
            let mut wrong = another_row(&texts, in_places);
            // On the other side; as a list; with a place empty that is not, or the other way round; and
            // with another value in it.
            wrong.push(there);
            wrong.push(in_a_row(texts.clone()));
            for (k, place) in places.iter().enumerate() {
                let other = if place.is_some() { "_" } else { "0" };
                wrong.push(in_places(with(&texts, k, other)));
                if place.is_some() {
                    wrong.extend(others(place).iter().map(|o| in_places(with(&texts, k, o))));
                }
            }
            wrong
        }
        Some(Value::Unit) => vec![
            "None".to_string(),
            String::new(),
            "(())".to_string(),
            json("()"),
        ],
        Some(Value::ShowTime(units)) => vec![
            format!("(ShowTime {})", units + 1),
            format!("(ShowTime {})", units - 1),
            format!("(ShowTime {units}.0)"),
            format!("(Duration {units})"),
            units.to_string(),
        ],
        Some(Value::Duration(units)) => vec![
            format!("(Duration {})", units + 1),
            format!("(Duration {})", -units),
            format!("(Duration {units}.0)"),
            format!("(ShowTime {units})"),
            units.to_string(),
        ],
        Some(Value::Civil(of, count)) => {
            let next = [1, -1].map(|step| shown(&Some(Value::Civil(*of, count + step))));
            let same = shown(value);
            let others = [json(&same), format!("{same}0"), count.to_string()];
            next.into_iter().chain(others).collect()
        }
        Some(Value::Id(_)) => vec!["Id2".to_string(), "()".to_string(), json("Id")],
        Some(Value::List(values) | Value::Events(Events { values, .. })) => {
            let texts: Vec<String> = values.iter().map(one).collect();
            let mut others = another_row(&texts, in_a_row);
            others.extend(with_another_part(values, |texts| in_a_row(texts.to_vec())));
            others
        }
        Some(Value::Audio(voices)) => {
            let texts: Vec<String> = voices.iter().map(voice).collect();
            let mut others = another_row(&texts, sounds);
            for (k, of) in voices.iter().enumerate() {
                let later = Voice {
                    time: of.time + SECOND,
                    ..of.clone()
                };
                let louder = Voice {
                    factor: of.factor.next_up(),
                    ..of.clone()
                };
                let other = Voice {
                    name: of.name.clone() + "0",
                    ..of.clone()
                };
                let mut wrong = vec![later, louder, other];
                // At one more place, at one fewer, and with one of them elsewhere.
                let mut put = |places: Vec<f32>| {
                    wrong.push(Voice {
                        places,
                        ..of.clone()
                    });
                };
                put([&of.places[..], &[0.0]].concat());
                for k in 0..of.places.len() {
                    let mut places = of.places.clone();
                    places[k] = places[k].next_up();
                    put(places.clone());
                    places.remove(k);
                    put(places);
                }
                others.extend(wrong.iter().map(|of| sounds(with(&texts, k, &voice(of)))));
            }
            others
        }
        Some(Value::Layout(text)) => {
            let larger = Layout {
                size: text.size.next_up(),
                ..text.clone()
            };
            let mut others = vec![lettering(&larger), json(&lettering(text))];
            for (k, of) in text.signs.iter().enumerate() {
                let moved = |across: f32, up: f32| Sign {
                    across: [across, of.across[1]],
                    up: [up, of.up[1]],
                    ..of.clone()
                };
                let other = Sign {
                    text: of.text.clone() + "0",
                    ..of.clone()
                };
                let [x, y] = [of.across[0], of.up[0]];
                for sign in [moved(x.next_up(), y), moved(x, y.next_up()), other] {
                    let mut text = text.clone();
                    text.signs[k] = sign;
                    others.push(lettering(&text));
                }
                let mut fewer = text.clone();
                fewer.signs.remove(k);
                others.push(lettering(&fewer));
            }
            others
        }
        Some(Value::ToWrite { name, content }) => {
            let (name, whole) = (json(name), one(content));
            let mut others = vec![
                to_write(content, &json("other"), &whole),
                to_write(&Value::Unit, &name, &whole).replacen("Text", "Texts", 1),
                name.clone(),
            ];
            others.extend(with_another_part(&[(**content).clone()], |of| {
                to_write(content, &name, &of[0])
            }));
            others
        }
        Some(Value::OscMessage { address, arguments }) => {
            let texts: Vec<String> = arguments.iter().map(one).collect();
            let mut others = another_row(&texts, |texts| message(address, texts));
            others.extend(with_another_part(arguments, |texts| {
                message(address, texts.to_vec())
            }));
            others.push(message(&(address.clone() + "/a"), texts));
            others.push(json(address));
            others
        }
        Some(of @ Value::Medium(_)) => unreachable!("no text here gives {of:?}"),
    };
    others.retain(|other| *other != shown(value));
    others
}

/// What a run of the comparison gives: its exit code and what it printed.
struct Ran {
    code: Option<i32>,
    said: String,
}

impl Ran {
    fn last(&self) -> &str {
        self.said.lines().last().unwrap_or("")
    }

    fn passed(&self) {
        assert_eq!(
            (self.code, self.last()),
            (Some(0), "Result: ok"),
            "{}",
            self.said
        );
    }

    fn failed(&self) {
        assert_eq!(
            (self.code, self.last()),
            (Some(1), "Result: FAIL"),
            "{}",
            self.said
        );
    }

    fn says(&self, what: &str) {
        assert!(
            self.said.lines().any(|l| l.trim() == what),
            "{what:?} is missing in:\n{}",
            self.said
        );
    }
}

/// A file of this test alone: the tests run beside one another, and two may choose the same name.
fn file(name: &str, text: &str) -> PathBuf {
    let test = std::thread::current();
    let test = test.name().expect("a test runs in a thread with its name");
    let path = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("{test}-{name}"));
    std::fs::write(&path, text).unwrap();
    path
}

fn program(args: &[&str]) -> Ran {
    let out = Command::new(env!("CARGO_BIN_EXE_conformance"))
        .args(args)
        .output()
        .unwrap();
    Ran {
        code: out.status.code(),
        said: String::from_utf8(out.stdout).unwrap(),
    }
}

/// Runs the comparison on these lines with this list of reasons, in files with this name.
fn compared(name: &str, lines: &str, stops: &str, more: &[&str]) -> Ran {
    compared_with(name, lines, stops, "", more)
}

/// The same, with this list of reasons to stop with a device.
fn compared_with(name: &str, lines: &str, stops: &str, device: &str, more: &[&str]) -> Ran {
    let verdicts = file(&format!("{name}.jsonl"), lines);
    let stops = file(&format!("{name}.stops"), stops);
    let crashes = file(&format!("{name}.crashes"), "");
    let device = file(&format!("{name}.device"), device);
    let mut args = vec![
        verdicts.to_str().unwrap(),
        "--stops",
        stops.to_str().unwrap(),
        "--crashes",
        crashes.to_str().unwrap(),
        "--device",
        device.to_str().unwrap(),
    ];
    args.extend(more);
    program(&args)
}

#[test]
fn the_same_answer_passes_and_every_other_fails() {
    let (text, found) = an_error();
    let same = line(text, &error(&found));
    let ran = compared("same", &same.repeat(3), "", &[]);
    ran.passed();
    ran.says("programs: 3");
    ran.says("small: the model gives error 3");
    ran.says("the engine: says what the model says 3, stops 0, gives nothing else where the model is not determined 0");

    // Where the model is not determined, an error it reports too is allowed (ADR-0054 sentence 4).
    let undetermined = error(&found).replacen("\"error\"", "\"open\", \"box\"", 1);
    let ran = compared("allowed", &line(text, &undetermined).repeat(2), "", &[]);
    ran.passed();
    ran.says("the engine: says what the model says 0, stops 0, gives nothing else where the model is not determined 2");

    let mut later = found.clone();
    later[0].1 += 1;
    let mut twice = found.clone();
    twice.push(found[0].clone());
    let mut coded = found.clone();
    coded[0].0.push('X');
    for (name, verdict) in [
        ("line", error(&later)),
        ("twice", error(&twice)),
        ("code", error(&coded)),
        ("none", error(&[])),
        ("values", "[\"values\", [], [\"1\"]]".to_string()),
        ("open", "[\"open\", \"box\", []]".to_string()),
        ("crash", "[\"crash\", \"boom\"]".to_string()),
    ] {
        let ran = compared(name, &(same.clone() + &line(text, &verdict)), "", &[]);
        ran.failed();
        ran.says("programs: 2");
        ran.says("deviations: 1");
        if name == "none" {
            // It says what differs, so that one can look for it.
            let found: Vec<String> = found
                .iter()
                .map(|(code, line)| format!("{code} in line {line}"))
                .collect();
            ran.says(&format!(
                "small {text:?}: the model finds nothing, the engine {}",
                found.join(", ")
            ));
        }
    }
}

#[test]
fn the_same_values_pass_and_every_other_fails() {
    let (mut same, mut count) = (String::new(), 0);
    let (mut warned, mut changed) = (false, false);
    for text in VALUES {
        let (found, values_given) = given(text);
        let texts: Vec<String> = values_given.iter().map(shown).collect();
        for effects in [None, Some("[[], [], [], []]")] {
            same += &line(text, &values(&found, &texts, effects));
            count += 1;
        }
        let mut more = found.clone();
        more.push(("W-X".to_string(), 1));
        let mut wrong = vec![
            values(&found, &texts[1..], None),
            values(&found, &[&texts[..], &texts[..1]].concat(), None),
            values(&found, &texts, Some("[[], [], [\"e\"], []]")),
            values(&found, &texts, Some("[[], [], []]")),
            values(&found, &texts, Some("[[], [], [], [], [\"e\"]]")),
            values(&more, &texts, None),
            error(&found),
            error(&[("E-X".to_string(), 1)]),
            "[\"open\", \"box\", []]".to_string(),
        ];
        if !found.is_empty() {
            warned = true;
            wrong.push(values(&found[1..], &texts, None));
        }
        if values_given.windows(2).any(|w| w[0] != w[1]) {
            changed = true;
            let mut turned = texts.clone();
            turned.reverse();
            wrong.push(values(&found, &turned, None));
        }
        for tick in 0..texts.len() {
            for other in others(&values_given[tick]) {
                let mut texts = texts.clone();
                texts[tick] = other;
                wrong.push(values(&found, &texts, None));
            }
        }
        for verdict in wrong {
            let ran = compared("wrong", &line(text, &verdict), "", &[]);
            assert!(
                ran.code == Some(1) && ran.said.lines().any(|l| l == "deviations: 1"),
                "the comparison lets {verdict} through at {text:?}:\n{}",
                ran.said
            );
        }
    }
    assert!(warned, "the engine warns at one of the texts");
    assert!(
        changed,
        "a value changes from tick to tick at one of the texts"
    );
    let ran = compared("right", &same, "", &[]);
    ran.passed();
    ran.says(&format!("the engine: says what the model says {count}, stops 0, gives nothing else where the model is not determined 0"));
}

/// What the engine lists as unfinished in a program, in the words of the model (`model.py`, HOLE-02).
fn lacking(text: &str) -> Vec<String> {
    let found = unfinished(&Program::new(text)).unwrap();
    let said = found.iter().map(|Unfinished { line, what }| match what {
        Lacking::Expression(Expected::Type(of)) => format!("\"{line}: _, erwartet: {of}\""),
        Lacking::Branches { form, cases } => {
            format!("\"{line}: einem {form} fehlt {}\"", cases.join(", "))
        }
        other => panic!("another text belongs here: {other}"),
    });
    said.collect()
}

#[test]
fn the_same_list_of_what_is_unfinished_passes_and_every_other_fails() {
    let text = "(defenum Light (On) (Off) (Dim))\n(if _ 1 2)\n(not _)\n(match (On) ((On) 1))";
    let list = lacking(text);
    assert_eq!(list.len(), 3, "another text belongs here: {list:?}");
    let line = |shown: &[String]| {
        let verdict = values(&[], shown, None);
        format!(
            "[\"unfinished\", {}, null, 0, null, {verdict}]\n",
            json(text)
        )
    };
    let ran = compared("unfinished", &line(&list), "", &[]);
    ran.passed();
    ran.says("unfinished: the model gives values 1");
    let changed = |k: usize, of: &str, other: &str| {
        let mut list = list.clone();
        assert!(list[k].contains(of), "another text belongs here: {list:?}");
        list[k] = list[k].replacen(of, other, 1);
        list
    };
    let hole = |of: &String| of.contains("erwartet");
    let (hole, form) = (
        list.iter().position(hole),
        list.iter().position(|of| !hole(of)),
    );
    let (hole, form) = (hole.unwrap(), form.unwrap());
    for (name, other) in [
        ("another-line", changed(hole, "\"", "\"1")),
        ("another-type", changed(hole, "erwartet: ", "erwartet: Int")),
        ("another-case", changed(form, "fehlt ", "fehlt (On), ")),
        ("one-less", list[1..].to_vec()),
        ("one-more", [&list[..1], &list].concat()),
        ("nothing", Vec::new()),
    ] {
        let ran = compared(name, &(line(&list) + &line(&other)), "", &[]);
        ran.failed();
        ran.says("deviations: 1");
    }
}

#[test]
fn the_report_counts_the_programs_that_a_device_computes() {
    let mut lines = String::new();
    for text in [
        "(generate (vox 2 1 1) (fn [p] p.uvw.x))",
        "(for-each [x (pool Float :capacity 2 :init (fn [i] 1.0))] (* x 0.5))",
        "7",
    ] {
        let (found, given) = given(text);
        let texts: Vec<String> = given.iter().map(shown).collect();
        lines += &line(text, &values(&found, &texts, None)).repeat(2);
    }
    let ran = compared("device", &lines, "", &[]);
    ran.passed();
    ran.says("with a device: 4 programs with a kernel say the same");
}

/// Where a list is the value so far of a loop, the engine makes no kernel (`../../README.md`), so it stops only with a
/// device, though it says what the model says.
#[test]
fn a_stop_that_only_a_device_has_needs_its_line_in_the_list() {
    let text = "(generate (vox 2 1 1) (fn [p] (count (iterate (range 2) 2 (fn [x i] (range 3))))))";
    let (found, given) = given(text);
    let texts: Vec<String> = given.iter().map(shown).collect();
    let same = line(text, &values(&found, &texts, None));

    let ran = compared("unlisted-device", &same, "", &[]);
    ran.failed();
    ran.says("the engine: says what the model says 1, stops 0, gives nothing else where the model is not determined 0");
    ran.says("deviations: 1");

    let ran = compared_with(
        "listed-device",
        &same,
        "",
        "GPU body without a kernel #7\n",
        &[],
    );
    ran.passed();
    ran.says("stops for GPU body without a kernel #7: 1");

    // It is the engine beside itself, so what the model says to the program does not matter.
    let open = line(text, "[\"open\", \"box\", []]");
    let crash = line(text, "[\"crash\", \"KeyError in f: x\"]").replacen("small", "kept", 1);
    for (name, line) in [("open-device", open), ("crash-device", crash)] {
        let ran = compared(name, &line, "", &[]);
        ran.failed();
        assert!(ran.said.contains("with a device the engine says"), "{name}");
    }
}

#[test]
fn a_stop_needs_its_line_in_the_list_only_where_the_model_is_determined() {
    let (text, reason) = a_stop();
    let determined = line(text, "[\"error\", [[\"E-X\", 1]]]");
    let open = line(text, "[\"open\", \"box\", []]");

    let ran = compared("listed", &determined, &format!("{reason} #7\n"), &[]);
    ran.passed();
    ran.says(&format!("{reason} #7: 1 / 0"));

    let ran = compared("unlisted", &determined.repeat(2), "", &[]);
    ran.failed();
    ran.says("deviations: 1");
    ran.says(&format!("{reason} (not in the list): 2 / 0"));
    assert!(
        ran.said.contains(&format!(
            "the engine stops for {reason:?}, which the list does not name, at 2 programs"
        )),
        "{}",
        ran.said
    );

    let ran = compared("undetermined", &open.repeat(2), "", &[]);
    ran.passed();
    ran.says(&format!("{reason} (not in the list): 0 / 2"));
    ran.says("the engine: says what the model says 0, stops 2, gives nothing else where the model is not determined 0");

    let both = determined + &open;
    compared("both", &both, &format!("{reason} #7\n"), &[]).passed();
    let ran = compared("unused", &both, &format!("{reason} #7\nnever #8\n"), &[]);
    ran.failed();
    ran.says("never #8: 0 / 0  the engine stops here nowhere: strike the line");
}

#[test]
fn it_counts_every_deviation_and_shows_the_first_twenty() {
    let (text, _) = an_error();
    let wrong = line(text, &error(&[]));
    for (count, more) in [
        (20, None),
        (21, Some("and 1 more")),
        (23, Some("and 3 more")),
    ] {
        let ran = compared(&format!("many{count}"), &wrong.repeat(count), "", &[]);
        ran.failed();
        ran.says(&format!("deviations: {count}"));
        let shown = ran
            .said
            .lines()
            .filter(|l| l.starts_with("  small \""))
            .count();
        assert_eq!(shown, 20, "{}", ran.said);
        match more {
            Some(more) => ran.says(more),
            None => assert!(!ran.said.contains(" more"), "{}", ran.said),
        }
    }
}

#[test]
fn a_report_says_the_same_and_fails_at_nothing() {
    let (text, found) = an_error();
    let wrong = line(text, &error(&[]));
    let failed = compared("strict", &wrong, "", &[]);
    failed.failed();
    let report = compared("report", &wrong, "", &["--report"]);
    assert_eq!((report.code, &report.said), (Some(0), &failed.said));
    compared("fine", &line(text, &error(&found)), "", &["--report"]).passed();
}

#[test]
fn what_it_cannot_read_is_no_pass() {
    let (text, found) = an_error();
    let same = line(text, &error(&found));
    for (name, lines, stops) in [
        ("empty", "", ""),
        ("broken", "[1", ""),
        ("later", &*(same.clone() + "[]\n"), ""),
        ("stops", &same, "no issue\n"),
    ] {
        let ran = compared(name, lines, stops, &[]);
        assert_ne!(ran.code, Some(0), "{name}: {}", ran.said);
        assert_ne!(ran.last(), "Result: ok", "{name}: {}", ran.said);
    }

    let ran = compared("nothing", "", "", &[]);
    ran.failed();
    ran.says("no program was compared");
    let ran = compared("something", &same, "", &[]);
    assert!(!ran.said.contains("no program"), "{}", ran.said);
    // A verdict is read by its kind, not by its shape alone.
    for verdict in [
        "[\"maybe\", []]",
        "[\"maybe\", [], [\"1\"]]",
        "[\"maybe\", [], [\"1\"], [[]]]",
        "[\"maybe\", \"box\", []]",
        "[\"maybe\", \"boom\"]",
    ] {
        let ran = compared("kind", &line(text, verdict), "", &[]);
        assert_eq!((ran.code, ran.said.as_str()), (Some(2), ""), "{verdict}");
    }

    let verdicts = file("usage.jsonl", &same);
    let verdicts = verdicts.to_str().unwrap();
    let stops = file("usage.stops", "");
    let stops = stops.to_str().unwrap();
    for args in [
        &[][..],
        &["--stops", stops],
        &[verdicts, verdicts],
        &[verdicts, "--other"],
        &["--other"],
        &["no such file", "--stops", stops],
        &[verdicts, "--stops", "no such file"],
        &[verdicts, "--stops", stops, "--stops"],
    ] {
        let ran = program(args);
        assert_eq!(
            (ran.code, ran.said.as_str()),
            (Some(2), ""),
            "{args:?}: {}",
            ran.said
        );
    }
}

/// Without `--stops` it takes the list that stands beside it, `stops.txt`.
#[test]
fn it_takes_its_own_list_of_reasons() {
    let (text, found) = an_error();
    let verdicts = file("own.jsonl", &line(text, &error(&found)));
    let own = concat!(env!("CARGO_MANIFEST_DIR"), "/stops.txt");
    let verdicts = verdicts.to_str().unwrap();
    let (alone, named) = (program(&[verdicts]), program(&[verdicts, "--stops", own]));
    alone.says("programs: 1");
    assert_eq!((alone.code, &alone.said), (named.code, &named.said));
}
