//! The effects among the nodes that come with Fugator (`package/nodes/fx-*.fuga`), over pictures that a show gives them: with
//! places that cover half, and with some that are brighter than white. What they give is not stated here (AGENTS.md rule 30),
//! only what their comments promise of one picture beside another.

use std::path::{Path, PathBuf};

use fugator::files::{Root, gathered};
use fugator::picture::Picture;
use fugator::project::File;
use fugator::{Outcome, Program, Recording, run};

/// A picture that covers nothing at its left edge and all at its right one, darker above and brighter than white below; and
/// one that covers all.
const PICTURES: &str = "(let [half (generate (pixels 8 6) (fn [p]
         (* p.uv.x (rgb (* 3.0 p.uv.y) (* 1.5 p.uv.y) (- 1.0 p.uv.y)))))
      full (generate (pixels 8 6) (fn [p] (rgb (* 2.0 p.uv.x) p.uv.y 0.3)))
      light (generate (pixels 8 6) (fn [p] (rgb 3.0 2.0 1.5)))
      black (generate (pixels 8 6) (fn [p] (rgb 0.0 0.0 0.0)))
      white (generate (pixels 8 6) (fn [p] (rgb 1.0 1.0 1.0)))]\n  ";

/// The reds, the greens, the blues and the opacities of the picture that this gives in the last of so many ticks.
fn picture(call: &str, ticks: usize) -> Vec<Vec<f32>> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("package/nodes");
    let modules = std::fs::read_dir(folder).unwrap();
    let mut modules: Vec<PathBuf> = modules.map(|of| of.unwrap().path()).collect();
    modules.sort();
    let names = modules.iter().filter_map(|of| of.file_stem()?.to_str());
    let fx: Vec<&str> = names.filter(|of| of.starts_with("fx-")).collect();
    let text = format!(
        "(use {})\n{PICTURES}{call})",
        fx.join(" ").replace('-', ".")
    );
    let file = File {
        name: "show".to_string(),
        text,
    };
    let project = gathered(Root::Text(file), &modules, None, None).unwrap();
    let outcome = run(&Program::new(project.text()), &Recording::ticks(ticks));
    let Outcome::Values { ticks, findings } = &outcome else {
        panic!("{call}: {outcome:?}");
    };
    assert!(
        !findings.iter().any(fugator::Finding::is_error),
        "{call}: {findings:?}"
    );
    let value = ticks.last().unwrap().value.as_ref().unwrap();
    Picture::of(value).unwrap().light().to_vec()
}

/// Two pictures look the same: a raster of colours holds sixteen bits for each channel, and an effect may round.
fn assert_same(call: &str, one: &[Vec<f32>], other: &[Vec<f32>]) {
    for (a, b) in one.concat().iter().zip(&other.concat()) {
        assert!(
            (a - b).abs() <= 0.004 * b.abs().max(1.0),
            "{call}: {a} beside {b}"
        );
    }
}

/// With a knob where the comment says that nothing happens, a picture stays as it is, also where it covers only half and where
/// it is brighter than white.
#[test]
fn a_knob_at_rest_changes_nothing() {
    let before = picture("half", 1);
    for call in [
        "(blur half 0.0)",
        "(smear half 0.0)",
        "(rays half 0.0)",
        "(glow half 0.0)",
        "(add-light half full 0.0)",
        "(add-light half (* 0.0 full) 1.0)",
        "(screen half full 0.0)",
        "(screen half (* 0.0 full) 1.0)",
        "(multiply half full 0.0)",
        "(multiply half white 1.0)",
        "(difference half full 0.0)",
        "(difference half black 1.0)",
        "(overlay half full 0.0)",
        "(overlay half (generate (pixels 8 6) (fn [p] (rgb 0.18 0.18 0.18))) 1.0)",
        "(key-dark half 0.0)",
        "(key-bright half 9.0)",
        "(grade half)",
        "(two-tone half (rgb 1.0 0.0 0.0) (rgb 0.0 1.0 0.0) 0.0)",
        "(negative half 0.0)",
        "(sharpen half 0.0)",
        "(grain half 0.0)",
        "(split-colors half 0.0)",
        "(scanlines half 0.0)",
        "(vignette half 0.0)",
        "(glitch half 0.0)",
        "(move half)",
        "(ripple half 0.0)",
        "(swirl half 0.0)",
        "(melt half 0.0)",
        "(stencil half white)",
        "(fade-over half full 0.0)",
        "(fade-over full half 1.0)",
        "(wipe half full 0.0)",
        "(wipe full half 1.0)",
        "(iris half full 0.0)",
        "(iris full half 1.0)",
        "(dissolve half full 0.0)",
        "(dissolve full half 1.0)",
        "(push half full 0.0)",
        "(push full half 1.0)",
    ] {
        assert_same(call, &picture(call, 2), &before);
    }
}

/// Nothing covers more than all, no light is less than none, and no channel is something else than a number, also where the
/// pictures are brighter than white.
#[test]
fn a_picture_stays_a_picture() {
    let one = [
        "blur # 0.5",
        "smear # 0.5",
        "rays # 0.8",
        "glow # 4.0",
        "key-color # (rgb 0.0 1.0 0.0) 0.4",
        "key-dark # 0.5",
        "key-bright # 0.5",
        "grade # :bright 3.0 :contrast 3.0",
        "two-tone # (rgb 1.0 0.0 0.0) (rgb 0.0 1.0 0.0) 1.0",
        "posterize # 3",
        "negative # 1.0",
        "sharpen # 3.0",
        "outlines # 3.0",
        "grain # 1.0",
        "split-colors # 1.0",
        "scanlines # 1.0",
        "vignette # 1.0",
        "glitch # 1.0",
        "trails # 5.0",
        "tunnel # 5.0",
        "circle-mask # 0.5",
        "soft-edges # 0.5",
    ];
    let one =
        one.map(|of| ["half", "light", "black"].map(|on| format!("({})", of.replace('#', on))));
    let two = ["add-light", "screen", "multiply", "difference", "overlay"].map(|of| {
        let pairs = ["light light", "half light", "light half", "full full"];
        pairs.map(|on| format!("({of} {on} 1.0)"))
    });
    for call in one.iter().flatten().chain(two.iter().flatten()) {
        let channels = picture(call, 3);
        let least = channels.concat().iter().copied().fold(0.0, f32::min);
        assert!(channels.concat().iter().all(|of| of.is_finite()), "{call}");
        assert!(least >= 0.0, "{call}: {least}");
        assert!(
            channels[3].iter().all(|of| *of <= 1.001),
            "{call}: {:?}",
            channels[3]
        );
    }
}

/// What changes the colour alone gives the same colour where a picture covers half as where it covers all.
#[test]
fn a_colour_does_not_hang_on_how_much_it_covers() {
    let colour = "(rgb 0.6 0.3 0.1)";
    let flat = |of: &str| format!("(generate (pixels 4 4) (fn [p] {of}))");
    let (all, some) = (flat(colour), flat(&format!("(* 0.25 {colour})")));
    for effect in [
        "grade # :bright 1.5 :contrast 1.4 :saturation 0.5",
        "two-tone # (rgb 0.1 0.0 0.2) (rgb 1.0 0.8 0.0) 0.7",
        "posterize # 4",
        "negative # 0.8",
        "key-color # (rgb 0.0 0.8 0.1) 0.6",
        "key-dark # 0.5 :soft 0.3",
        "key-bright # 0.2 :soft 0.3",
        "multiply # full 1.0",
        "difference # full 1.0",
        "overlay # full 1.0",
    ] {
        let of = |on: &str| picture(&format!("({})", effect.replace('#', on)), 1);
        let a_quarter: Vec<Vec<f32>> = of(&all)
            .iter()
            .map(|of| of.iter().map(|x| x / 4.0).collect())
            .collect();
        assert_same(effect, &of(&some), &a_quarter);
    }
}

/// What is black goes away, however little is taken away and however soft.
#[test]
fn black_goes_away() {
    for amount in ["0.02", "0.05", "0.1", "0.5"] {
        for call in [
            format!("(key-dark black {amount})"),
            format!("(key-dark black {amount} :soft 1.0)"),
        ] {
            assert!(
                picture(&call, 1).concat().iter().all(|of| *of == 0.0),
                "{call}"
            );
        }
    }
}

/// Over a brighter place a lit picture never gives less than over a darker one, also where its light is brighter than white.
#[test]
fn light_keeps_the_order() {
    let step = "(generate (pixels 8 1) (fn [p] (let [x (* 0.3 p.uv.x)] (rgb x x x))))";
    for blend in ["add-light", "screen", "multiply", "overlay"] {
        let channels = picture(&format!("({blend} {step} light 1.0)"), 1);
        assert!(channels[0].is_sorted(), "{blend}: {:?}", channels[0]);
    }
}

/// A long trail fades, too, although a colour has only sixteen bits and one tick of it is very little.
#[test]
fn a_long_trail_fades() {
    let flash = "(let [on (if (prev gone false) 0.0 1.0) gone true]
      (trails (generate (pixels 2 2) (fn [p] (* on (rgb 1.0 1.0 1.0)))) 400.0))";
    let light = |ticks: usize| picture(flash, ticks)[0][0];
    let (early, late) = (light(60), light(240));
    assert!(late < early && early < light(1), "{early} {late}");
    assert!(late > 0.0);
}
