//! Drawings where a device computes the rasters around them, and where it draws some of them itself (ADR-0184): the
//! picture is the one that comes out without a device. What that is, is not stated here (AGENTS.md rule 30).

#[path = "drawings_on_a_device/corners.rs"]
mod corners;
#[path = "shared/device.rs"]
mod device;
#[path = "shared/drawings.rs"]
mod drawings;
#[path = "shared/figure.rs"]
mod figure;
#[path = "shared/scenes.rs"]
mod scenes;
#[path = "shared/trusts.rs"]
mod trusts;

use std::any::Any;
use std::sync::Arc;

use device::StepByStep;
use fugator::drawing::Drawing;
use fugator::kernel::{
    Beyond, Blocks, Computed, Device, Given, Kernel, Kind, Outside, Refusal, There,
};
use fugator::{Outcome, Program, Recording, Size, Texels, Value, run, run_in_blocks, run_on};
use scenes::Dice;

/// Without that the test below would say nothing.
#[test]
fn what_the_programs_draw_covers_something() {
    for shape in [
        "(draw drei)",
        "(draw-strokes striche)",
        "(text \"ab\" :size 0.5)",
    ] {
        let text = drawings::behind_the_scene(&format!("] {shape}"));
        let program = Program {
            text: &text,
            size: Size::Of(16, 9),
        };
        let Outcome::Values { ticks, .. } = run(&program, &Recording::ticks(3)) else {
            panic!("no values for {shape}");
        };
        for tick in ticks {
            let Some(Value::Raster {
                texels: Texels::Vector(parts),
                ..
            }) = tick.value
            else {
                panic!("no picture for {shape}");
            };
            let is_lit =
                |of: &Texels| matches!(of, Texels::Float(of) if of.iter().any(|&of| of > 0.0));
            assert!(parts.iter().any(is_lit), "{shape}");
        }
    }
}

/// DRAW-23, DRAW-26, DRAW-50, DRAW-91, LETTER-39, LETTER-43, GPU-09: what is drawn into and what a slot reads come from the device,
/// and a kernel reads what was drawn.
#[test]
fn a_drawing_beside_a_kernel_is_that_without_one() {
    for text in drawings::programs() {
        let program = Program {
            text: &text,
            size: Size::Of(16, 9),
        };
        let recording = Recording::ticks(3);
        let mut device = StepByStep::default();
        let with = run_on(&program, &recording, &mut device);
        let without = run(&program, &recording);
        assert!(
            matches!(without, Outcome::Values { .. }),
            "{text}: {without:?}"
        );
        // By what is shown, so that 0.0 and -0.0 are two.
        assert_eq!(format!("{with:?}"), format!("{without:?}"), "{text}");
        assert!(!device.kernels.is_empty(), "{text}");
    }
}

/// A device that draws what the CPU would draw, and keeps what it was asked for.
#[derive(Default)]
struct Draws {
    kernels: StepByStep,
    asked: Vec<Asked>,
    /// Whether it leaves to the CPU what that draws fast, as while it still compiles a shader.
    is_not_ready: bool,
    not_yet: usize,
    /// After so many drawings that it has left to the CPU it is ready.
    ready_after: Option<usize>,
}

/// What a drawing asks a device for.
#[derive(Debug, PartialEq)]
struct Asked {
    sides: [u32; 2],
    /// Whether rasters say what each texel holds before.
    has_rasters: bool,
    /// How many tiles there are to compute; none where the CPU says that a device cannot draw it.
    tiles: Option<usize>,
    /// How many of them keep the last picture.
    stay: usize,
}

impl Device for Draws {
    fn texels(
        &mut self,
        kernel: &Kernel,
        sides: &[u32],
        outside: Outside<'_>,
    ) -> Result<Given, Refusal> {
        self.kernels.texels(kernel, sides, outside)
    }

    fn draw(&mut self, drawing: &Drawing<'_>) -> Result<Vec<Computed>, Refusal> {
        let sides = drawing.sides;
        let fields = drawing.fields.iter();
        let kinds = fields.flat_map(|field| vec![field.kind(); field.parts()]);
        let depths = drawing.has_depths().then_some(Kind::Float);
        let kinds: Vec<Kind> = kinds.chain(depths).collect();
        let texels = (sides[0] * sides[1]) as usize;
        let before = drawing.before.iter();
        let before: Vec<_> = before.map(|of| (of.kind(), of.len())).collect();
        let due: Vec<_> = kinds.iter().map(|&kind| (kind, texels)).collect();
        assert!(before.chunks(due.len()).all(|before| before == due));
        if self.is_not_ready && drawing.is_light() {
            self.not_yet += 1;
            self.is_not_ready = self.ready_after != Some(self.not_yet);
            return Err(Refusal::NotYet);
        }
        let sheet = drawing.sheet();
        let tiles = sheet.as_ref().map(|sheet| sheet.tiles);
        let stay = sheet.map_or(0, |sheet| sheet.stay);
        // Behind what each texel holds before lies the last picture, where tiles keep it.
        let last = if stay > 0 { due.len() } else { 0 };
        self.asked.push(Asked {
            sides,
            has_rasters: before.len() > last,
            tiles,
            stay,
        });
        if tiles.is_none() {
            return Err(Refusal::TooLarge);
        }
        let parts = drawing.on_the_cpu().map_err(Refusal::Lost)?;
        assert_eq!(parts.iter().map(kind).collect::<Vec<_>>(), kinds);
        Ok(parts.into_iter().map(Computed::Here).collect())
    }
}

fn kind(texels: &Texels) -> Kind {
    match texels {
        Texels::Int(_) => Kind::Int,
        Texels::Float(_) => Kind::Float,
        Texels::Bool(_) => Kind::Bool,
        _ => panic!("a part is a number or a Bool"),
    }
}

/// Runs it with a device that draws and without one, and gives what that was asked for.
fn asked(text: &str, size: Size, ticks: usize) -> Vec<Asked> {
    let program = Program { text, size };
    let recording = Recording::ticks(ticks);
    let mut device = Draws::default();
    let with = run_on(&program, &recording, &mut device);
    let without = run(&program, &recording);
    assert!(
        matches!(without, Outcome::Values { .. }),
        "{text}: {without:?}"
    );
    // By what is shown, so that 0.0 and -0.0 are two.
    assert_eq!(format!("{with:?}"), format!("{without:?}"), "{text}");
    device.asked
}

/// DRAW-22, DRAW-34, DRAW-39, DRAW-43, DRAW-44, DRAW-47, DRAW-65, DRAW-69, DRAW-91, LETTER-31, LETTER-43: a device gets every
/// drawing of triangles, strokes or texts, with the values of the shapes or of a slot, onto one field or several, with depths
/// and without.
#[test]
fn a_device_draws_triangles_strokes_and_texts() {
    let scenes = (1..=160).map(|seed| Dice::new(seed).scene());
    let scenes = scenes.chain((1..=40).map(|seed| Dice::new(seed).colors()));
    let others = [
        Dice::closed_net,
        Dice::floor,
        Dice::level,
        Dice::groups,
        Dice::rims,
        Dice::deep,
        Dice::tiny,
    ];
    let others = others
        .into_iter()
        .flat_map(|of| (1..=5).map(move |seed| of(&mut Dice::new(seed))));
    let texts = (1..=80).map(|seed| Dice::new(seed).texts());
    for (text, sides) in scenes.chain(others).chain(texts) {
        let [width, height] = sides;
        let tiles = (width.div_ceil(8) * height.div_ceil(8)) as usize;
        let due = |has_rasters| Asked {
            sides,
            has_rasters,
            tiles: Some(tiles),
            stay: 0,
        };
        let mut due = match text.split_once(":into (") {
            None => vec![due(false)],
            Some((_, of)) if of.starts_with("generate") => vec![due(true)],
            // Onto another drawing with depths.
            Some(_) => vec![due(false), due(true)],
        };
        if text.contains("(hud ") {
            due.push(Asked {
                has_rasters: true,
                ..due[0]
            });
        }
        assert_eq!(asked(&text, Size::Of(width, height), 1), due, "{text}");
    }
}

/// INCR-06: where only some of many strokes change, a device draws the tiles around these and keeps all others of the last
/// picture; where most of them do, or what they are drawn into, it draws all.
#[test]
fn a_device_draws_only_what_changes() {
    let defined = "(defrecord S (id Int) (curve (Curve Vec2)) (width Float) (color Color))
        (defop at [(k Int) (t Float)] -> S
          (let [x (- (* 0.2 (float k)) 1.5) y (+ -0.7 (* 0.02 t))]
            (S :id k :curve (curve [(vec2 x y) (vec2 (+ x 0.1) y) (vec2 x (+ y 0.1)) (vec2 (+ x 0.1) (+ y 0.1))]) :width 0.05 :color (rgba 1.0 0.5 0.2 0.7))))";
    let names = "n (+ (prev n 0) 1) t (float n)
        ground (fill (rel 1.0) (rgb 0.1 0.2 0.3)) image (generate (rel 1.0) (fn [p] (rgb p.uv.x p.uv.y 0.5)))
        some (for-each [k (range 16)] (at k (if (< k 2) t 0.0)))
        most (for-each [k (range 16)] (at k (if (< k 9) t 0.0)))";
    for (body, keeps) in [
        ("(draw-strokes some)", true),
        ("(draw-strokes some :blend :max :into ground)", true),
        ("(draw-strokes some :into image)", true),
        ("(draw-strokes (take most (+ 11 n)))", false),
        (
            "(draw-strokes some :into (fill (rel 1.0) (rgb 0.0 (* 0.1 t) 0.0)))",
            false,
        ),
        // Of a picture with depths all is drawn.
        ("(draw-strokes some :depth true)", false),
    ] {
        let text = format!("{defined}\n(let [{names}] {body})");
        let asked = asked(&text, Size::Of(160, 90), 4);
        assert_eq!(asked.len(), 4, "{body}");
        let has_rasters = body.contains(":into");
        for (tick, asked) in asked.iter().enumerate() {
            assert_eq!(asked.has_rasters, has_rasters, "{body}");
            assert_eq!(asked.tiles, Some(20 * 12), "{body}");
            let is_of_a_few = asked.stay > 200;
            assert_eq!(is_of_a_few, keeps && tick > 0, "{body}: {asked:?}");
            assert!(is_of_a_few || asked.stay == 0, "{body}: {asked:?}");
        }
    }
}

/// What a device keeps of a picture.
#[derive(Debug)]
struct Kept(Texels);

impl There for Kept {
    fn kind(&self) -> Kind {
        kind(&self.0)
    }

    fn len(&self) -> usize {
        match &self.0 {
            Texels::Int(texels) => texels.len(),
            Texels::Float(texels) => texels.len(),
            Texels::Bool(texels) => texels.len(),
            _ => unreachable!("a part is a number or a Bool"),
        }
    }

    fn read(&self) -> Result<Texels, String> {
        Ok(self.0.clone())
    }

    fn beyond(&self) -> Beyond {
        Beyond::of(&self.0)
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// A device that keeps what it draws, and that refuses some drawings, by their number and whether they are only a part.
struct Refuses {
    kernels: StepByStep,
    refuses: fn(usize, bool) -> Option<Refusal>,
    drawings: usize,
    /// Of those that it draws whether each is a part, and whether each needs the places of the strokes.
    drawn: Vec<(bool, bool)>,
}

impl Device for Refuses {
    fn texels(
        &mut self,
        kernel: &Kernel,
        sides: &[u32],
        outside: Outside<'_>,
    ) -> Result<Given, Refusal> {
        self.kernels.texels(kernel, sides, outside)
    }

    fn draw(&mut self, drawing: &Drawing<'_>) -> Result<Vec<Computed>, Refusal> {
        self.drawings += 1;
        let is_a_part = drawing.sheet().is_some_and(|sheet| sheet.stay > 0);
        if let Some(refusal) = (self.refuses)(self.drawings, is_a_part) {
            return Err(refusal);
        }
        self.drawn.push((is_a_part, drawing.needs_the_place()));
        let parts = drawing.on_the_cpu().map_err(Refusal::Lost)?;
        let there = |of| Computed::There(Arc::new(Kept(of)));
        Ok(parts.into_iter().map(there).collect())
    }
}

/// Runs it with such a device, which gives what comes out without one, and says which drawings that has drawn.
fn drawn_but_for(
    refuses: fn(usize, bool) -> Option<Refusal>,
    (text, size): (&str, Size),
    recording: &Recording,
) -> Vec<(bool, bool)> {
    let program = Program { text, size };
    let mut device = Refuses {
        kernels: StepByStep::default(),
        refuses,
        drawings: 0,
        drawn: Vec::new(),
    };
    let with = run_on(&program, recording, &mut device);
    let without = run_in_blocks(&program, recording, Blocks::NONE);
    assert!(matches!(without, Outcome::Values { .. }), "{without:?}");
    assert_eq!(format!("{with:?}"), format!("{without:?}"), "{text}");
    device.drawn
}

/// ADR-0184 sentence 5, GPU-09: what a device cannot draw as a part it draws as a whole, and else the CPU draws it as a whole; in each
/// tick the picture is the same.
#[test]
fn a_device_that_refuses_a_part_draws_the_whole() {
    let size = Size::Of(160, 90);
    let ticks = Recording::ticks(5);
    let of = |points: &str, many: &str, more: &str| {
        format!(
            "(defrecord P (pos Vec2) (width Float) (color Color))
             (defrecord S (id Int) (curve (Curve P)) (color Color))
             (defop at [(k Int) (t Float)] -> S
               (let [x (- (* 0.2 (float k)) 1.5) y (+ -0.7 (* 0.02 t)) c (rgb 1.0 0.5 0.25) d {points}]
                 (S :id k :color c :curve (curve [(P :pos (vec2 x y) :width 0.05 :color c) (P :pos (vec2 (+ x 0.1) y) :width 0.05 :color c)
                   (P :pos (vec2 x (+ y 0.1)) :width 0.05 :color c) (P :pos (vec2 (+ x 0.1) (+ y 0.1)) :width 0.05 :color d)]))))
             (let [n (+ (prev n 0) 1) image (generate (rel 1.0) (fn [p] (rgb p.uv.x p.uv.y 0.5)))]
               (draw-strokes (take (for-each [k (range 16)] (at k (if (< k 2) (float n) 0.0))) {many}) {more}))"
        )
    };
    for more in ["", ":into image"] {
        // Only one that stands has more than one colour: the device takes one shader for the whole and for each part.
        let text = of("(if (= k 9) (rgb 0.0 0.0 1.0) c)", "16", more);
        let whole_and_parts = [false, true, true, true, true].map(|is_a_part| (is_a_part, true));
        let drawn = drawn_but_for(|_, _| None, (&text, size), &ticks);
        assert_eq!(drawn, whole_and_parts, "{more}");
        let text = of("c", "16", more);
        // It has no room for the last picture beside this one.
        let no_room = |_, is_a_part: bool| is_a_part.then_some(Refusal::TooLarge);
        let drawn = drawn_but_for(no_room, (&text, size), &ticks);
        assert_eq!(drawn, [(false, false); 5], "{more}");
        // What the CPU has drawn in its place, after both the part and the whole, it draws as a whole the next time.
        for now_and_then in [
            |drawing, _| [2, 3].contains(&drawing).then_some(Refusal::TooLarge),
            |drawing, _| [2, 3].contains(&drawing).then_some(Refusal::NotYet),
        ] {
            let drawn = drawn_but_for(now_and_then, (&text, size), &ticks);
            let drawn: Vec<bool> = drawn.into_iter().map(|(is_a_part, _)| is_a_part).collect();
            assert_eq!(drawn, [false, false, true, true], "{more}");
        }
        // Where all come and go it is never only a part.
        let text = of("c", "(if (= (mod n 2) 0) 0 16)", more);
        let drawn = drawn_but_for(|_, _| None, (&text, size), &ticks);
        assert!(drawn.iter().all(|&(is_a_part, _)| !is_a_part), "{more}");
    }
    let not_yet = |drawing, _| (drawing % 5 > 2).then_some(Refusal::NotYet);
    let too_large = |drawing, _| (drawing % 5 > 2).then_some(Refusal::TooLarge);
    for seed in 5..=20 {
        let (text, [width, height]) = Dice::new(seed).moving(false);
        let program = (&text[..], Size::Of(width, height));
        for refuses in [not_yet, too_large] {
            drawn_but_for(refuses, program, &ticks);
        }
    }
}

/// A device that gives an empty picture in the first tick, then is not ready, and is gone once it is asked for a whole. It says
/// of all but the first drawing whether it is a part and whether the CPU would draw it fast.
#[derive(Default)]
struct Waits(Vec<(bool, bool)>);

impl Device for Waits {
    fn texels(&mut self, _: &Kernel, _: &[u32], _: Outside<'_>) -> Result<Given, Refusal> {
        Err(Refusal::Lost(String::new()))
    }

    fn draw(&mut self, drawing: &Drawing<'_>) -> Result<Vec<Computed>, Refusal> {
        let is_a_part = drawing.sheet().is_some_and(|sheet| sheet.stay > 0);
        self.0.push((is_a_part, drawing.is_light()));
        if self.0.len() == 1 {
            let texels = drawing.sides.iter().product::<u32>() as usize;
            let empty = || Computed::There(Arc::new(Kept(Texels::Float(vec![0.0; texels]))));
            return Ok((0..4).map(|_| empty()).collect());
        }
        Err(if is_a_part {
            Refusal::NotYet
        } else {
            Refusal::Lost(String::new())
        })
    }
}

/// GPU-09: a part for which the device is not ready does not count as one that the CPU draws in its place, as it draws the whole.
#[test]
fn what_a_part_would_take_the_cpu_does_not_count_for_the_whole() {
    // As a whole it is more than half of what the CPU may draw in a tick, and so is the part.
    let text = "(defrecord S (id Int) (curve (Curve Vec3)) (width Float) (color Color))
        (let [n (+ (prev n 0) 1)]
          (draw-strokes (for-each [k (range 3)]
            (S :id k :width 0.3 :color (rgb 1.0 0.5 0.25)
               :curve (curve (for-each [i (range 31)]
                 (vec3 (+ (* 0.1 (float i)) -1.5) (if (= k 0) (* 0.01 (float n)) 0.1) 0.0)))))))";
    let size = Size::Of(1920, 1080);
    let (program, mut device) = (Program { text, size }, Waits::default());
    run_on(&program, &Recording::ticks(2), &mut device);
    assert_eq!(device.0, [(false, true), (true, true), (false, true)]);
}

/// INCR-06: also where only a part of a picture is drawn, by the CPU or by a device, it is the one that is drawn as a whole.
#[test]
fn a_picture_of_which_a_part_is_drawn_is_the_whole_one() {
    let mut parts = 0;
    for seed in 5..=40 {
        let (text, [width, height]) = Dice::new(seed).moving(false);
        let size = Size::Of(width, height);
        // The device beside the CPU, and both beside one that computes everything anew.
        let asked = asked(&text, size, 4);
        parts += asked.iter().filter(|asked| asked.stay > 0).count();
        let (program, recording) = (Program { text: &text, size }, Recording::ticks(4));
        let anew = run_in_blocks(&program, &recording, Blocks::NONE);
        let on_the_cpu = run(&program, &recording);
        assert_eq!(
            format!("{on_the_cpu:?}"),
            format!("{anew:?}"),
            "{seed}: {text}"
        );
    }
    assert!(parts > 30, "{parts}");
}

/// ADR-0184: a drawing that changes in each tick a device draws in each, whatever the shapes and the target come from.
#[test]
fn a_device_draws_in_each_tick() {
    for gives in [
        "] (draw drei)",
        "] (draw drei :into grund)",
        "] (draw-strokes striche :blend :max)",
        "] (draw drei :fragment (fn [f i] (* f.color zeit)))",
        "] (draw drei :depth true)",
        "] (draw drei :fragment (fn [f i] (Lage :color f.color :tiefe zeit :wo f.pos)))",
        "] (draw-strokes striche :fragment (fn [f s] s.color) :into grund)",
        // Into one field of a record; the others stay as they are.
        "] (draw drei :into lagen)",
        // Where the shapes are, the CPU computes.
        "] (draw drei :instances orte :vertex (fn [v o] (with v :pos (+ v.pos o))) :into grund)",
        "] (draw-strokes striche :width (fn [s] zeit) :offset (fn [s p u] (* 0.1 u)))",
        "spur (draw-strokes striche :into (* (prev spur grund) 0.75))] spur",
        "] (text (str zeit) :size 0.5 :into grund)",
        "] (draw-text [\"ab\" \"c\"] :text (fn [s] (layout s :size zeit)) :into grund)",
        "] (hud grund (str zeit))",
    ] {
        let text = drawings::behind_the_scene(gives);
        let asked = asked(&text, Size::Of(16, 9), 2);
        let drawn = asked.iter().filter(|asked| asked.tiles.is_some());
        assert_eq!(drawn.count(), 2, "{gives}");
    }
}

/// How often a device draws strokes in so many ticks: with these options, where `n` counts the ticks from 1.
fn strokes_are_drawn(options: &str, ticks: usize) -> usize {
    let text = format!(
        "(defrecord Punkt (pos Vec2) (width Float) (color Color))
         (defrecord Strich (id Int) (nr Int) (curve (Curve Punkt)) (color Color))
         (let [n (+ (prev n 0) 1) t (float n)
               p (fn [x y] (Punkt :pos (vec2 x y) :width 0.3 :color (rgba 0.9 0.8 0.4 0.75)))
               a (curve [(p -1.5 -0.5) (p -0.5 0.9) (p 0.5 0.9) (p 1.5 -0.5)])
               b (curve [(p 0.0 -0.9) (p 0.2 0.2) (p 0.2 0.4) (p 0.0 0.9)])
               beide [(Strich :id 1 :nr 1 :curve a :color (rgb 0.9 0.2 0.1)) (Strich :id 2 :nr 2 :curve b :color (rgb 0.1 0.9 0.5))]
               grund (fill (rel 1.0) (rgb 0.2 0.1 0.0))
               blick (fn [z fov near far] (camera :eye (vec3 0.0 0.0 z) :target (vec3 0.0 0.0 0.0) :up (vec3 0.0 1.0 0.0)
                                         :fov fov :near near :far far))]
           (draw-strokes {options}))"
    );
    asked(&text, Size::Of(16, 9), ticks).len()
}

/// INCR-06: where all that the picture of some strokes hangs on is what it was in the last tick, it is that picture, though the
/// drawing reads something that changes.
#[test]
fn strokes_that_come_out_as_before_are_not_drawn_again() {
    for options in [
        "beide :grow (fn [s] (min t 1.0))",
        "beide :offset (fn [s p u] (* 0.0 t))",
        "beide :width (fn [s] (+ 1.0 (* 0.0 t)))",
        "beide :color (fn [s] (if (< t 0.0) (rgb 0.0 0.0 0.0) s.color))",
        "beide :order (fn [s] (* t (float s.nr)))",
        "beide :id (fn [s] (+ s.id n))",
        "beide :grow (fn [s] (min t 1.0)) :into grund",
        "beide :grow (fn [s] (min t 1.0)) :depth true",
        "beide :grow (fn [s] (min t 1.0)) :camera (blick (+ 5.0 (* 0.0 t)) 50.0 0.1 100.0)",
        // A point behind the last whole piece draws nothing.
        "[(Strich :id 1 :nr 1 :curve (curve (for-each [k (range (+ 4 (mod n 2)))] (p (float (- k 2)) 0.0))) :color (rgb 0.9 0.2 0.1))]",
        // Those without a point draw nothing, in each tick the same.
        "(filter beide (fn [s] (< (* t (float s.nr)) 0.0))) :grow (fn [s] (min t 1.0))",
        // Onto a picture that is the last one itself.
        "beide :grow (fn [s] (min t 1.0)) :into (draw-strokes beide :grow (fn [s] (min t 0.5)))",
    ] {
        let pictures = 1 + options.matches("(draw-strokes").count();
        assert_eq!(strokes_are_drawn(options, 4), pictures, "{options}");
    }
}

/// INCR-06: each of these changes something that the picture hangs on, and be it by one bit, so it is drawn anew.
#[test]
fn strokes_are_drawn_again_when_anything_of_them_changes() {
    for options in [
        "beide :grow (fn [s] (* t 0.125))",
        "beide :offset (fn [s p u] (* t 0.01))",
        "beide :width (fn [s] (* t 0.1))",
        "beide :color (fn [s] (fade s.color (/ 1.0 t)))",
        "beide :color (fn [s] (rgb 0.5 (if (= (mod n 2) 0) 0.5 0.50000006) 0.5))",
        // The order, and which of them are one stroke.
        "beide :order (fn [s] (if (= (mod n 2) 0) s.nr (- 0 s.nr)))",
        "beide :id (fn [s] (if (= (mod n 2) 0) s.nr 1))",
        // Other strokes, and as many.
        "(if (= (mod n 2) 0) beide (reverse beide))",
        "(take beide (mod n 3))",
        // The last one goes on straight, and has all points that it had.
        "(let [gerade (for-each [k (range (+ 4 (* 3 (mod n 2))))] (p (* 0.5 (float (- k 3))) 0.0))]
           [(Strich :id 1 :nr 1 :curve (curve gerade) :color (rgb 0.9 0.2 0.1))])",
        // The same curves, now in one stroke, now in two: one without a point stands for the other.
        "(let [c (rgba 0.9 0.2 0.1 0.5) leer (curve (take [(p 0.0 0.0)] 0)) odd (= (mod n 2) 1)]
           [(Strich :id 1 :nr 1 :curve a :color c) (Strich :id 1 :nr 2 :curve (if odd b leer) :color c)
            (Strich :id 2 :nr 3 :curve (if odd leer b) :color c)])",
        // What lies around them.
        "beide :size (pixels (+ 8 n) 8)",
        "beide :camera (blick (+ 5.0 t) 50.0 0.1 100.0)",
        "beide :camera (blick 5.0 (+ 50.0 t) 0.1 100.0)",
        "beide :camera (blick 5.0 50.0 (* 0.1 t) 100.0)",
        "beide :blend (if (= (mod n 2) 0) :add :max)",
        "beide :camera (blick 5.0 50.0 0.1 (+ 50.0 t))",
        "beide :depth true :camera (blick 5.0 50.0 0.1 (+ 50.0 t))",
        "beide :into (fill (rel 1.0) (rgb 0.0 (* t 0.1) 0.0))",
        "beide :into (generate (rel 1.0) (fn [p] (rgb p.uv.x (* t 0.1) 0.0)))",
        // More may stand in a function for each texel than is compared.
        "beide :fragment (fn [f s] (* f.color t))",
    ] {
        assert_eq!(strokes_are_drawn(options, 4), 4, "{options}");
    }
    // Only the last picture is kept.
    let back = "beide :grow (fn [s] (if (= n 3) 0.5 1.0))";
    assert_eq!(strokes_are_drawn(back, 4), 3);
}

/// GPU-90: what the CPU has drawn in the place of a device that is not ready yet does not stay in the place of its picture.
#[test]
fn strokes_come_from_the_device_once_it_is_ready() {
    let text = "(defrecord Strich (curve (Curve Vec2)) (width Float) (color Color))
        (let [n (+ (prev n 0) 1)]
          (draw-strokes [(Strich :curve (curve [(vec2 -1.5 0.0) (vec2 -0.5 0.5) (vec2 0.5 0.5) (vec2 1.5 0.0)]) :width 0.3 :color (rgb 0.9 0.5 0.1))]
            :grow (fn [s] (min (float n) 1.0))))";
    let program = Program {
        text,
        size: Size::Of(16, 9),
    };
    let mut device = Draws {
        is_not_ready: true,
        ready_after: Some(3),
        ..Draws::default()
    };
    let with = run_on(&program, &Recording::ticks(6), &mut device);
    assert!(matches!(with, Outcome::Values { .. }), "{with:?}");
    assert_eq!((device.not_yet, device.asked.len()), (3, 1));
}

/// INCR-06: strokes that change now and then are drawn as often as that, and those that have moved for long stand soon
/// after they have come to rest. What no tick asks for goes with that tick.
#[test]
fn strokes_that_change_now_and_then() {
    let twice_each = "beide :grow (fn [s] (* 0.05 (float (- n (mod n 2)))))";
    assert_eq!(strokes_are_drawn(twice_each, 12), 7);
    let come_to_rest = strokes_are_drawn("beide :grow (fn [s] (min (* t 0.1) 1.0))", 30);
    assert!((10..20).contains(&come_to_rest), "{come_to_rest}");
    let text = "(defrecord Strich (curve (Curve Vec2)) (width Float) (color Color))
        (let [n (+ (prev n 0) 1)]
          (if (= (mod n 2) 0) (fill (rel 1.0) (rgb 0.0 0.0 0.0))
            (draw-strokes [(Strich :curve (curve [(vec2 -1.5 0.0) (vec2 1.5 0.0)]) :width 0.3 :color (rgb 0.9 0.5 0.1))]
              :grow (fn [s] (min (float n) 1.0)))))";
    assert_eq!(asked(text, Size::Of(16, 9), 6).len(), 3);
}

/// INCR-19: each element has its own picture.
#[test]
fn each_element_keeps_the_picture_of_its_strokes() {
    let of = |list: &str, key: &str, ticks| {
        let text = format!(
            "(defrecord Strich (curve (Curve Vec2)) (width Float) (color Color))
             (let [n (+ (prev n 0) 1) t (float n)]
               (for-each [k {list} {key}]
                 (draw-strokes [(Strich :curve (curve [(vec2 -1.5 0.0) (vec2 0.0 (* 0.3 (float k))) (vec2 0.5 0.2) (vec2 1.5 0.0)])
                                        :width 0.3 :color (rgb 0.9 0.5 0.1))]
                   :grow (fn [s] (min t 1.0)))))"
        );
        asked(&text, Size::Of(16, 9), ticks).len()
    };
    for key in ["", ":key k"] {
        assert_eq!(of("[1 2 3]", key, 4), 3, "{key}");
        assert_eq!(of("(if (< n 3) [1 2 3] [1 2 3 4])", key, 4), 4, "{key}");
        assert_eq!(of("[n]", key, 4), 4, "{key}");
    }
    let turned = "(if (= (mod n 2) 0) [1 2 3] [3 1 2])";
    assert_eq!(of(turned, ":key k", 4), 3);
    // Without a key it is the place in the list that makes it the same element.
    assert_eq!(of(turned, "", 4), 12);
}

/// A device that leaves to the CPU what that would draw fast, and is gone at anything else. It keeps what it said.
#[derive(Default)]
struct Weighs(Vec<bool>);

impl Device for Weighs {
    fn texels(&mut self, _: &Kernel, _: &[u32], _: Outside<'_>) -> Result<Given, Refusal> {
        Err(Refusal::Lost(String::new()))
    }

    fn draw(&mut self, drawing: &Drawing<'_>) -> Result<Vec<Computed>, Refusal> {
        self.0.push(drawing.is_light());
        Err(match self.0.last() {
            Some(true) => Refusal::NotYet,
            _ => Refusal::Lost(String::new()),
        })
    }
}

/// GPU-09: what the CPU makes in the place of a device that is not ready counts apart, so a tick that has made nearly all it
/// may goes on as with one that is ready. What would take the CPU too long it does not draw.
#[test]
fn no_limit_stops_what_the_cpu_draws_for_a_device() {
    let scene = |begins: &str, value: &str| {
        format!(
            "(defrecord V (pos Vec2) (color Color))
             (let [{begins}]
              (draw (mesh [(V :pos (vec2 -9.0 -9.0) :color (rgb 0.5 0.5 0.5)) (V :pos (vec2 9.0 -9.0) :color (rgb 0.5 0.5 0.5))
                           (V :pos (vec2 0.0 99.0) :color (rgb 0.5 0.5 0.5))]) :fragment (fn [f i] {value})))"
        )
    };
    let drawn = |text: &str, size, is_not_ready| {
        let mut device = Draws {
            is_not_ready,
            ..Draws::default()
        };
        let outcome = run_on(&Program { text, size }, &Recording::ticks(1), &mut device);
        (outcome, device.asked.len(), device.not_yet)
    };
    // As many elements as a tick may have, but for those that the target holds and some more.
    let nearly_all = scene(
        "many (count (range 16629000))",
        "(* f.color (/ (float many) 16629000.0))",
    );
    let size = Size::Of(64, 36);
    let (with, asked, _) = drawn(&nearly_all, size, false);
    assert!(
        matches!(with, Outcome::Values { .. }) && asked == 1,
        "{with:?}"
    );
    assert_eq!(drawn(&nearly_all, size, true), (with, 0, 1));
    let alone = run(
        &Program {
            text: &nearly_all,
            size,
        },
        &Recording::ticks(1),
    );
    assert!(matches!(alone, Outcome::Stop { .. }), "{alone:?}");
    // What comes after the drawing counts again, also after the text of a `hud`.
    for before in [
        "(text \"ab\")",
        "(hud (generate (rel 1.0) (fn [p] (rgb 0.0 0.0 0.0))) \"ab\")",
    ] {
        let too_many = "(float (count (range (+ 20000000 n))))";
        let too_many = format!(
            "(draw-text [1] :text (fn [n] (layout \"a\" :size (/ {too_many} 200000000.0))) :into {before})"
        );
        let (with, ..) = drawn(&too_many, size, false);
        assert!(matches!(with, Outcome::Stop { .. }), "{with:?}");
        assert_eq!(drawn(&too_many, size, true), (with, 0, 1), "{before}");
    }
}

/// LETTER-38: what a text covers the CPU goes through for a device, too: signs that lie over each other, and what lies between
/// signs that are far apart. Where that is too much, no device draws the text; the CPU does, or stops as without one.
#[test]
fn too_much_of_a_text_the_cpu_draws_with_a_device_too() {
    let over_each_other = format!("(text \"{}\" :size 2.0 :line 0.0)", "a\\n".repeat(60000));
    // Between the two signs of each text lies nearly the whole picture, but no row of texels has both.
    let far_apart =
        "(let [far (layout \"a\\na\" :size 0.01 :line 260.0) tilted (pose :rot (turn (vec3 0.0 0.0 1.0) 0.785))]
          (draw-text (range 5000) :text far :pose tilted))"
            .to_string();
    for (text, stops) in [(over_each_other, true), (far_apart, false)] {
        let program = Program {
            text: &text,
            size: Size::Of(1920, 1080),
        };
        let mut device = Draws::default();
        let with = run_on(&program, &Recording::ticks(1), &mut device);
        assert_eq!(matches!(with, Outcome::Stop { .. }), stops);
        assert!(run(&program, &Recording::ticks(1)) == with, "another one");
        let [asked] = &device.asked[..] else {
            panic!("{:?}", device.asked);
        };
        assert_eq!(asked.tiles, None);
    }
}

/// GPU-09: what would take the CPU too long it does not draw in the place of a device, also not a part of it.
#[test]
fn only_what_is_light_the_cpu_draws_for_a_device() {
    let weighed = |text: &str, size| {
        let mut device = Weighs::default();
        run_on(&Program { text, size }, &Recording::ticks(1), &mut device);
        device.0
    };
    let begins = "(defrecord V (pos Vec2) (color Color)) (defrecord S (curve (Curve Vec3)) (width Float) (color Color))
                  (let [one (V :pos (vec2 -9.0 -9.0) :color (rgb 0.5 0.5 0.5)) two (V :pos (vec2 9.0 -9.0) :color (rgb 0.5 0.5 0.5))
                        three (V :pos (vec2 0.0 99.0) :color (rgb 0.5 0.5 0.5))
                        way (curve (for-each [n (range 61)] (vec3 (sin (float n)) (cos (* 2.0 (float n))) 0.0)))]";
    let large = Size::Of(1920, 1080);
    let loops = "(fold 0.0 (range 200) (fn [sum n] (sin (+ sum f.pos.x))))";
    for (drawing, is_light) in [
        ("(draw (mesh [one two three]))".to_string(), true),
        (
            "(draw (mesh [one two three]) :fragment (fn [f i] f.color))".to_string(),
            true,
        ),
        (
            format!("(draw (mesh [one two three]) :fragment (fn [f i] (* f.color {loops})))"),
            false,
        ),
        (
            "(draw-strokes [(S :curve way :width 0.02 :color (rgb 1.0 1.0 1.0))])".to_string(),
            true,
        ),
        (
            "(draw-strokes [(S :curve way :width 1.0 :color (rgb 1.0 1.0 1.0))] :depth true)"
                .to_string(),
            false,
        ),
        ("(text \"wo ist es\\nhier\" :size 0.2)".to_string(), true),
        // Each of these signs covers the whole picture.
        (
            format!("(text \"{}\" :size 9.0 :line 0.0)", "a\\n".repeat(200)),
            false,
        ),
    ] {
        assert_eq!(
            weighed(&format!("{begins} {drawing})"), large),
            [is_light],
            "{drawing}"
        );
    }
    // It takes long to look at so large a picture and at so many signs, although they cover next to nothing.
    let tiny = format!("(text \"{}\" :size 0.0001)", "a".repeat(20000));
    assert_eq!(weighed(&tiny, Size::Of(16384, 2000)), [false]);
    // Each of these for itself is light, but not all of them: the engine counts the steps of the branch that no texel takes.
    let branch = "(fold 0.0 (range 4000) (fn [sum n] (sin (+ sum f.pos.x))))";
    let draw = |onto: &str| {
        format!(
            "(draw (mesh [one two three]) {onto} :fragment (fn [f i] (if (> f.pos.x 1000.0) (* f.color {branch}) f.color)))"
        )
    };
    let many = (0..20).fold(draw(""), |onto, _| draw(&format!(":into {onto}")));
    let said = weighed(&format!("{begins} {many})"), Size::Of(64, 36));
    let (last, others) = said.split_last().expect("it asks");
    assert!(
        !last && others.len() > 1 && others.iter().all(|is_light| *is_light),
        "{said:?}"
    );
}

/// GPU-09, ADR-0184: a picture that the CPU has to draw is right also where one hears that only once others have been computed
/// from it, and what a cell held of it before.
#[test]
fn no_wrong_picture_stays() {
    let mut again = 0;
    for text in drawings::programs() {
        let program = Program {
            text: &text,
            size: Size::Of(16, 9),
        };
        let recording = Recording::ticks(6);
        let without = run(&program, &recording);
        for one_of in [1, 2, 3] {
            let mut device = trusts::Trusts::new(false, Some(one_of));
            let with = run_on(&program, &recording, &mut device);
            assert_eq!(format!("{with:?}"), format!("{without:?}"), "{text}");
            again += device.again;
        }
    }
    assert!(again > 100, "{again} ticks have begun again");
}
