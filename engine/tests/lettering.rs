//! Relations between the answers to programs that set and draw text (AGENTS.md rule 30). What such a program gives is
//! not stated here; the comparison with the model judges that.

use fugator::lettering::Layout;
use fugator::{Outcome, Program, Recording, Size, Texels, Value, run};

/// What the programs below draw: texts that move and change, one over the other, some of them seen through.
const SCENE: &str = "
(defrecord Zeile (text Layout) (at Vec2) (color Color) (rang Int))
(defrecord Wort (wort String) (at Vec3))
(defop zeile [(s String) (x Float) (y Float) (a Float) (rang Int)] -> Zeile
  (Zeile :text (layout s :size 0.5) :at (vec2 x y) :color (rgba 0.9 0.4 y a) :rang rang))
(let [n (+ (prev n 0) 1)
      zeit (/ (float n) 8.0)
      satz \"ein Satz, der\\n sich 12\\tmal\"
      zeilen [(zeile \"unten\" -0.5 zeit 0.5 2) (zeile \"oben\" zeit 0.0 0.75 1) (zeile \"da\" 0.5 -0.5 1.0 2)]
      worte [(Wort :wort \"eins\" :at (vec3 zeit 0.0 0.0)) (Wort :wort \"zwei\" :at (vec3 0.0 0.5 zeit))]
      grund (generate (rel 1.0) (fn [p] (rgba p.uv.x p.uv.y zeit 0.5)))]
";

fn values_of(text: &str) -> Vec<Value> {
    let program = Program {
        text,
        size: Size::Of(32, 18),
    };
    match run(&program, &Recording::ticks(3)) {
        Outcome::Values { ticks, .. } => ticks.into_iter().filter_map(|tick| tick.value).collect(),
        other => panic!("no values for {text}: {other:?}"),
    }
}

fn values(expression: &str) -> Vec<Value> {
    values_of(&format!("{SCENE}  {expression})"))
}

fn layouts(expression: &str) -> Vec<Layout> {
    let ticks = values(expression).into_iter().map(|value| match value {
        Value::Layout(text) => text,
        other => panic!("no text that is set for {expression}: {other:?}"),
    });
    ticks.collect()
}

/// The numbers of what a program gives as their bits: a `Float` shown takes both zeros for different ones, and no two
/// others for the same.
fn bits(expression: &str) -> Vec<String> {
    let of = |value: &Value| format!("{value:?}");
    values(expression).iter().map(of).collect()
}

/// How many texels of the raster of each tick are not as in the other one.
fn differing(one: &str, other: &str) -> Vec<usize> {
    let texels = |value: &Value| match value {
        Value::Raster { texels, .. } => shown(texels),
        other => panic!("no raster: {other:?}"),
    };
    let ticks = values(one).into_iter().zip(values(other));
    let count = |(one, other): (Value, Value)| {
        let (one, other) = (texels(&one), texels(&other));
        assert_eq!(one.len(), other.len());
        one.iter().zip(&other).filter(|(a, b)| a != b).count()
    };
    ticks.map(count).collect()
}

fn shown(texels: &Texels) -> Vec<String> {
    texels.values().map(|texel| format!("{texel:?}")).collect()
}

fn all_the_same(pairs: &[(&str, &str)]) {
    for (one, other) in pairs {
        assert_eq!(bits(one), bits(other), "{one} beside {other}");
    }
}

#[test]
fn a_text_without_an_option_is_set_as_the_rules_say() {
    all_the_same(&[
        // LETTER-09, LETTER-17, LETTER-18, LETTER-23.
        ("(layout satz)", "(layout satz :size 0.1)"),
        ("(layout satz)", "(layout satz :align :center)"),
        ("(layout satz)", "(layout satz :anchor :middle)"),
        ("(layout satz)", "(layout satz :digits :fixed)"),
        // LETTER-12: nothing is wider.
        ("(layout satz)", "(layout satz :width 1000.0)"),
        // LETTER-64.
        ("(layout satz :line -3.0)", "(layout satz :line 0.0)"),
        // LETTER-11.
        ("(layout \"a\\tb\")", "(layout \"a b\")"),
        ("(layout \"a\\rb\\r\")", "(layout \"ab\")"),
        // LETTER-15.
        ("(layout \"ab  \")", "(layout \"ab\")"),
    ]);
}

/// LETTER-27, LETTER-29: how large a text is does not hang on where its zero point lies, and one that draws nothing takes
/// no room.
#[test]
fn the_extent_is_that_of_the_whole() {
    let extent = |options: &str| bits(&format!("(extent (layout satz {options}))"));
    let first = extent("");
    for options in [
        ":align :left",
        ":align :right :anchor :top",
        ":anchor :bottom",
    ] {
        assert_eq!(first, extent(options), "{options}");
    }
    assert_eq!(extent(":size 0.0"), extent(":size -2.0 :line 3.0"));
    assert_ne!(first, extent(":size 0.2"));
    assert_eq!(
        bits("(layout satz :size -1.0)"),
        bits("(layout \"\" :size -1.0)")
    );
}

/// LETTER-17, LETTER-18: all signs move together, to the side by `:align` where there is one line, and up by `:anchor`.
#[test]
fn a_text_moves_as_a_whole() {
    let side = |options: &str| {
        let text = format!("(layout \"eine Zeile\" :size 0.5 {options})");
        layouts(&text).remove(0)
    };
    let (left, right) = (side(":align :left"), side(":align :right"));
    let (top, bottom) = (side(":anchor :top"), side(":anchor :bottom"));
    let [width, height] = left.extent;
    for (left, right) in left.signs.iter().zip(&right.signs) {
        assert_eq!(left.text, right.text);
        assert_eq!(left.across.map(|x| x - width), right.across);
        assert_eq!(left.up, right.up);
    }
    for (top, bottom) in top.signs.iter().zip(&bottom.signs) {
        assert_eq!(top.across, bottom.across);
        assert_eq!(top.up.map(|y| y + height), bottom.up);
    }
}

/// LETTER-12, LETTER-13: no line is wider than `:width` but one of a single sign, and no sign is lost.
#[test]
fn a_line_ends_where_it_is_too_wide() {
    let seen = |text: &Layout| -> String { text.signs.iter().map(|of| &*of.text).collect() };
    let whole = layouts("(layout satz :align :left)").remove(0);
    for width in ["0.02", "0.1", "0.25", "0.33", "0.6"] {
        let narrow = layouts(&format!("(layout satz :align :left :width {width})")).remove(0);
        assert_eq!(seen(&whole), seen(&narrow));
        assert!(narrow.extent[1] > whole.extent[1], "{width}");
        let most: f32 = width.parse().expect("a number");
        let is_alone = |of: &&fugator::lettering::Sign| of.across[0] == 0.0;
        let mut beyond = narrow.signs.iter().filter(|of| of.across[1] > most);
        assert!(beyond.all(|of| is_alone(&of)), "{width}");
    }
}

#[test]
fn a_text_is_drawn_as_the_rules_say() {
    all_the_same(&[
        // LETTER-41.
        (
            "(text satz :size 0.5 :align :left :at (vec2 zeit 0.0) :color (rgb 1.0 zeit 0.0) :into grund :blend :add)",
            "(draw-text (layout satz :size 0.5 :align :left) :at (vec2 zeit 0.0) :color (rgb 1.0 zeit 0.0) :into grund :blend :add)",
        ),
        // LETTER-42.
        (
            "(text satz :size 0.5 :into grund :color (rgba 0.5 zeit 0.25 1.0) :opacity 0.5)",
            "(text satz :size 0.5 :into grund :color (* 0.5 (rgba 0.5 zeit 0.25 1.0)))",
        ),
        (
            "(text satz :size 0.5)",
            "(text satz :size 0.5 :opacity 1.0)",
        ),
        // LETTER-31.
        (
            "(text satz :size 0.5)",
            "(text satz :size 0.5 :at (vec3 0.0 0.0 0.0) :color (rgb 1.0 1.0 1.0))",
        ),
        // LETTER-32.
        (
            "(draw-text (layout satz :size 0.5) :into grund)",
            "(draw-text [satz] :text (fn [s] (layout s :size 0.5)) :into grund)",
        ),
        // LETTER-31: a slot stands for the field.
        (
            "(draw-text zeilen :into grund)",
            "(draw-text zeilen :into grund :at (fn [z] z.at) :color (fn [z] z.color) :text (fn [z] z.text))",
        ),
        // LETTER-33: a value holds for each element.
        (
            "(draw-text worte :text (layout \"da\" :size 0.5) :color (rgb zeit 1.0 0.0))",
            "(draw-text worte :text (fn [w] (layout \"da\" :size 0.5)) :color (fn [w] (rgb zeit 1.0 0.0)))",
        ),
        // LETTER-30, DRAW-27: of equal numbers the first is drawn first.
        (
            "(draw-text zeilen :order (fn [z] z.rang))",
            "(draw-text [(at! zeilen 1) (at! zeilen 0) (at! zeilen 2)])",
        ),
        // LETTER-35: a pose that moves nothing.
        (
            "(draw-text zeilen)",
            "(draw-text zeilen :pose (pose :pos (vec3 0.0 0.0 0.0) :rot (turn (vec3 0.0 0.0 1.0) 0.0)))",
        ),
        // LETTER-35: one that only moves does what `:at` does.
        (
            "(text satz :size 0.5 :at (vec2 0.25 -0.5))",
            "(text satz :size 0.5 :pose (pose :pos (vec3 0.25 -0.5 0.0) :rot (turn (vec3 0.0 0.0 1.0) 0.0)))",
        ),
        // DRAW-10, LETTER-26, LETTER-28.
        ("grund", "(draw-text (list Zeile) :into grund)"),
        ("grund", "(text \"\" :into grund)"),
        ("grund", "(text satz :size -0.5 :into grund)"),
        // LETTER-34, LETTER-36: seen from the side it has no area.
        (
            "grund",
            "(text satz :size 0.5 :into grund :camera (camera :eye (vec3 3.0 0.0 0.0) :target (vec3 0.0 0.0 0.0) :up (vec3 0.0 1.0 0.0) :fov 60.0 :near 0.1 :far 9.0))",
        ),
    ]);
}

/// LETTER-38: where the boxes of two signs lie over each other, the colour of one text mixes once.
#[test]
fn a_text_mixes_once() {
    let once = "(text \"oo\\nxx\" :size 0.8 :line 0.0 :into grund :color (rgba 0.25 0.0 0.25 0.5))";
    let first = "(text \"oo\" :size 0.8 :into grund :color (rgba 0.25 0.0 0.25 0.5))";
    let twice = "(draw-text [\"oo\" \"xx\"] :text (fn [s] (layout s :size 0.8)) :into grund :color (rgba 0.25 0.0 0.25 0.5))";
    assert_eq!(bits(once), bits(first));
    assert!(differing(once, twice).iter().all(|&count| count > 0));
}

/// LETTER-43, LETTER-44: with a text without a sign there is only the field behind it, 0.02 larger on each side.
#[test]
fn a_hud_has_a_field_behind_its_text() {
    let hud = "(hud grund \"\")";
    let field = "
      (let [s (layout \"\" :size 0.05 :align :left :anchor :top)
            e (extent s)
            ort (vec2 (- 0.05 (/ 32.0 18.0)) (- 1.0 0.05))
            ecke (fn [x y] (+ ort (vec2 x y)))
            links (- 0.02)
            rechts (+ e.x 0.02)
            unten (- (+ e.y 0.02))
            feld (mesh [(Ecke :pos (ecke links unten)) (Ecke :pos (ecke rechts unten)) (Ecke :pos (ecke rechts 0.02))
                        (Ecke :pos (ecke links unten)) (Ecke :pos (ecke rechts 0.02)) (Ecke :pos (ecke links 0.02))])]
        (draw feld :into grund :fragment (fn [f i] (rgba 0.0 0.0 0.0 0.5))))";
    let with_a_corner = |expression: &str| {
        let text = format!("(defrecord Ecke (pos Vec2)){SCENE}  {expression})");
        let values = values_of(&text);
        let of = |value: &Value| format!("{value:?}");
        values.iter().map(of).collect::<Vec<_>>()
    };
    assert_eq!(with_a_corner(hud), with_a_corner(field));
    assert!(differing(hud, "grund").iter().all(|&count| count > 0));
    let with_a_text = differing("(hud grund satz)", hud);
    assert!(with_a_text.iter().all(|&count| count > 0));
}

/// LETTER-45: without a text the picture stays as it is, and the program goes on.
#[test]
fn a_hud_without_a_text_is_its_picture() {
    let lacks = "(hud grund (first! (filter [satz] (fn [s] (= n 2)))))";
    let [lacks, with, without] = [lacks, "(hud grund satz)", "grund"].map(bits);
    assert_eq!(lacks[1], with[1]);
    for tick in [0, 2] {
        assert_eq!(lacks[tick], without[tick]);
    }
}

/// LETTER-22, LETTER-65: a keyword that comes only while the program runs fails there, and what stands beside it does
/// not.
#[test]
fn another_keyword_fails_in_its_tick() {
    for option in ["align", "anchor", "digits"] {
        let known = match option {
            "align" => ":left",
            "anchor" => ":top",
            _ => ":natural",
        };
        let program = format!(
            "{SCENE}  (try (layout satz :{option} (first! (filter [:{option} {known}] (fn [k] (= (= k {known}) (= n 2)))))) :else (layout \"x\")))"
        );
        let shown = |value: &Value| format!("{value:?}");
        let ticks: Vec<String> = values_of(&program).iter().map(shown).collect();
        assert_eq!(
            ticks[1],
            bits(&format!("(layout satz :{option} {known})"))[1]
        );
        assert_eq!(ticks[0], bits("(layout \"x\")")[0]);
    }
}

/// The same text gives the same bits a second time (ZS-10).
#[test]
fn it_draws_the_same_twice() {
    for expression in [
        "(draw-text zeilen :into grund)",
        "(hud grund satz)",
        "(draw-text worte :text (fn [w] (layout w.wort :size 0.7)) :pose (pose :pos (vec3 0.1 0.0 0.0) :rot (turn (vec3 0.3 1.0 0.0) zeit)))",
    ] {
        assert_eq!(bits(expression), bits(expression));
    }
}
