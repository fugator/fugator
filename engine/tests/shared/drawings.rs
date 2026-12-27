//! Programs that draw into and out of rasters that a device computes, for the tests that compute a program in more than
//! one way.

/// What the programs below draw, into what and out of what.
const SCENE: &str = "
(defrecord V (pos Vec2) (color Color))
(defrecord Strich (curve (Curve Vec2)) (width Float) (color Color))
(defrecord Lage (color Color) (tiefe Float) (wo Vec2))
(let [zeit (+ (prev zeit 0.0) 0.125)
      drei (mesh [(V :pos (vec2 -1.5 -0.8) :color (rgba 0.9 0.3 0.1 0.5)) (V :pos (vec2 1.2 zeit) :color (rgb 0.1 0.8 0.2))
                  (V :pos (vec2 0.1 0.9) :color (rgb zeit 0.4 0.9))])
      striche [(Strich :curve (curve [(vec2 -1.5 zeit) (vec2 -0.5 1.0) (vec2 0.5 1.0) (vec2 1.5 -0.5)]) :width 0.4
                       :color (rgba 0.2 0.7 0.4 0.75))]
      grund (generate (rel 1.0) (fn [p] (rgba p.uv.x p.uv.y zeit 0.5)))
      wert (generate (rel 0.5) (fn [p] (* p.uv.x zeit)))
      orte (generate (rel 0.25) (fn [p] (vec2 (- p.uv.x zeit) p.uv.y)))
      lagen (generate (rel 1.0) (fn [p] (Lage :color (rgb zeit p.uv.x 0.5) :tiefe p.uv.y :wo p.uv)))
";

/// Each with what the program gives behind it.
const DRAWINGS: &[&str] = &[
    // What is drawn into comes from the device.
    "] (draw drei :into grund)",
    "] (draw-strokes striche :into grund :blend :add)",
    "] (text \"ab\" :size 0.5 :color (rgba 1.0 zeit 0.0 0.5) :into grund)",
    "] (draw-text [\"ab\" \"c\"] :text (fn [s] (layout s :size zeit)) :into grund)",
    "] (hud grund (str zeit))",
    "] (hud (draw drei :into (* grund 0.5)) \"a\")",
    // Each texel of a raster that lies there is an instance.
    "] (draw drei :instances orte :vertex (fn [v o] (with v :pos (+ v.pos o))) :into grund)",
    // A slot reads a raster that lies there.
    "] (draw drei :fragment (fn [f i] (sample grund (vec2 f.pos.x zeit))))",
    "] (draw-strokes striche :fragment (fn [f s] (* s.color (texel wert (ivec2 1 1)))) :into grund)",
    // A kernel reads the drawing.
    "bild (draw drei)] (generate (rel 1.0) (fn [p] (* (sample bild p.uv) zeit)))",
    "bild (draw-strokes striche :into grund)] (+ bild (* bild 0.5))",
    "bild (text \"ab\" :size 0.8)] (generate (rel 0.5) (fn [p] (let [c (sample bild p.uv)] c.a)))",
    "bild (draw drei :depth true)] (generate (rel 1.0) (fn [p] (* (texel bild.depth p.px) zeit)))",
    // Each in the picture of the tick before.
    "spur (draw-strokes striche :into (* (prev spur grund) 0.75))] spur",
    "bild (draw drei :into (generate (rel 1.0) (fn [p] (let [b (prev bild grund)] (* (sample b p.uv) 0.5)))))] bild",
    // One field is drawn into, and the others stay where they are.
    "bild (draw drei :into lagen)] bild",
    "bild (draw drei :into lagen)] (generate (rel 1.0) (fn [p] (let [o (texel bild p.px)] (* o.tiefe zeit))))",
];

/// Each program, with rasters whose texels a device can compute.
pub fn programs() -> impl Iterator<Item = String> {
    DRAWINGS.iter().map(|of| behind_the_scene(of))
}

/// The program that gives this out of what is drawn.
pub fn behind_the_scene(gives: &str) -> String {
    format!("{SCENE}      {gives})")
}
