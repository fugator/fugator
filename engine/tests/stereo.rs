//! Relations of samples for two loudspeakers and of sounds between them (`97-stereo`; AGENTS.md rule 30). What such a
//! program gives is not stated here; the comparison with the model judges that.

use fugator::{Outcome, Program, Recording, Value, Voice, run};

const TICKS: usize = 5;

/// What the ticks give.
fn values(text: &str) -> Vec<Value> {
    match run(&Program::new(text), &Recording::of_block(text, TICKS)) {
        Outcome::Values { ticks, .. } => {
            ticks.into_iter().map(|tick| tick.value.unwrap()).collect()
        }
        other => panic!("{other:?}: {text}"),
    }
}

/// The bits of the numbers of a value.
fn bits(of: &Value) -> Vec<u32> {
    match of {
        Value::Float(x) => vec![x.to_bits()],
        Value::Vector(parts) | Value::Stereo(parts) | Value::List(parts) => {
            parts.iter().flat_map(bits).collect()
        }
        other => panic!("{other:?}"),
    }
}

/// What an island on the sample clock gives, which computes this from numbers that change.
fn in_samples(of: &str) -> Vec<Vec<u32>> {
    let text = format!(
        "(defisland klang :tick 6000 :block 32 :out [(x Stereo :init (stereo 0.0 0.0))]
           (let [n (+ (prev n 0) 1) f (/ (float n) 700.0) x (stereo f -0.25) y (stereo 0.75 (- f 0.5))]
             (send {of} -> x)))
         (port klang x)"
    );
    let given: Vec<_> = values(&text).iter().map(bits).collect();
    assert!(given.windows(2).any(|two| two[0] != two[1]), "{of}");
    given
}

/// STEREO-56 to STEREO-59: it computes as the vector of its two sides does.
#[test]
fn a_sample_computes_like_a_vector() {
    for of in [
        "(+ x y)",
        "(- x y)",
        "(* x y)",
        "(/ x y)",
        "(- x)",
        "(* 0.3 x)",
        "(/ y 0.3)",
        "(+ x y x)",
        "(min x y)",
        "(max x 0.5)",
        "(clamp x -0.1 y)",
        "(abs y)",
        "(floor x)",
        "(sqrt x)",
        "(mix x y 0.3)",
        "(lerp x y f)",
        "(if (= x y) x y)",
        "(finite (/ x 0.0) y)",
    ] {
        let with = |head: &str| {
            let text = format!(
                "(let [n (+ (prev n 0) 1) f (/ (float n) 7.0) x ({head} f -0.25) y ({head} 0.75 (- f 0.5))] {of})"
            );
            values(&text)
        };
        let (samples, vectors) = (with("stereo"), with("vec2"));
        assert!(
            samples.iter().all(|of| matches!(of, Value::Stereo(_))),
            "{of}"
        );
        for (sample, vector) in samples.iter().zip(&vectors) {
            assert_eq!(bits(sample), bits(vector), "{of}");
        }
    }
}

/// STEREO-48, STEREO-49, STEREO-51, STEREO-53, STEREO-60: relations between what `pan` gives for samples.
#[test]
fn a_sample_lies_where_pan_puts_it() {
    for (one, other) in [
        // In the middle two channels stay as they are.
        ("(pan x 0.0)", "x"),
        ("(pan (pan f y.right) 0.0)", "(pan f y.right)"),
        // At an end all of it is there.
        ("(pan f 1.0)", "(stereo 0.0 f)"),
        ("(pan f -1.0)", "(stereo f 0.0)"),
        ("(pan y 1.0)", "(stereo 0.0 (+ y.left y.right))"),
        ("(pan f 3.0)", "(pan f 1.0)"),
        ("(pan y (/ -1.0 0.0))", "(pan y -1.0)"),
        // A single channel is a number that is a factor of both sides.
        ("(pan f 0.3)", "(* f (pan 1.0 0.3))"),
        // A sound is silent there.
        ("(+ x (pan (silence) f))", "(+ x (stereo 0.0 0.0))"),
    ] {
        assert_eq!(in_samples(one), in_samples(other), "{one} {other}");
    }
}

fn voices(of: &str) -> Vec<Vec<Voice>> {
    let text = format!(
        "(use media :as m)
         (Sound a :file \"a.wav\")
         (Sound b :file \"b.wav\")
         (defop mitte [(x Audio)] -> Audio (pan x 0.0))
         (let [n (+ (prev n 0) 1) p (- (/ (float n) 4.0) 0.5) x (audio a) y (audio b)] {of})\n\
         ;; @ 0 a (Sound :duration 1.5)\n\
         ;; @ 0 b (Sound :duration 2.5)"
    );
    let of_each = values(&text).into_iter().map(|value| match value {
        Value::Audio(voices) => voices,
        other => panic!("{other:?}"),
    });
    of_each.collect()
}

/// STEREO-47, STEREO-51, STEREO-52, STEREO-61: `pan` puts every voice at a place, behind those where it is, and does
/// nothing else with it.
#[test]
fn a_sound_lies_where_pan_puts_it() {
    for (one, other) in [
        ("(pan (+ x y) p)", "(+ (pan x p) (pan y p))"),
        ("(* 0.5 (pan x p))", "(pan (* 0.5 x) p)"),
        ("(pan (silence) p)", "(silence)"),
        ("(pan x 7.0)", "(pan x 1.0)"),
        ("(m/pan x p)", "(pan x p)"),
        ("(mitte (pan x p))", "(pan (pan x p) 0.0)"),
    ] {
        let given = voices(one);
        assert_eq!(given, voices(other), "{one} {other}");
        assert_eq!(given.iter().all(Vec::is_empty), other == "(silence)");
    }
    for (with, without) in voices("(pan (pan x p) -0.5)")
        .into_iter()
        .zip(voices("(pan x p)"))
    {
        assert!(with.len() == 1 && without.len() == 1);
        let (Some((last, places)), [place]) = (with[0].places.split_last(), &without[0].places[..])
        else {
            panic!("{with:?} {without:?}");
        };
        assert_eq!((*last, places), (-0.5, &[*place][..]));
    }
}
