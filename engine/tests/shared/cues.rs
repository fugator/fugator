//! Programs whose picture hangs on a Control that a cue moves from one case of an enum to another (`99-cues`), for the
//! tests of the ways in which the CPU and a device compute a raster (`tests/blocks.rs` and `gpu/tests/rasters.rs`).
//! What they give is not stated here (AGENTS.md rule 30).

/// How many ticks of `main` the blends in them need.
pub const TICKS: usize = 12;

/// The `xfade` stands in a delegate, or its branches are rasters; what one gives hangs on the payload of the case, and
/// the tick in which a way begins has still what was there before (CUE-28).
pub const PROGRAMS: &[&str] = &[
    "(defenum E (A) (B Float) (C Float Vec2)) (Control e :default (B 0.5))
     (Cues M (Cue 1 :set {e (A)} :fade 0.05) (Cue 2 :set {e (C 0.25 (vec2 2.0 3.0))} :fade 0.05) (Cue 3 :set {e (C 0.75 (vec2 1.0 0.5))}))
     (generate (vox 3 2 1) (fn [p] (xfade (control e) ((A) p.uvw.x) ((B x) (* x p.uvw.y)) ((C x v) (+ (* x v.y) p.uvw.x)))))
;; @ 1 (Go M)
;; @ 8 (Go M)
;; @ 18 (Go M)",
    "(defenum E (A) (B Float) (C)) (Control e :default (A))
     (Cues M (Cue 1 :set {e (B 0.5)} :fade 0.1) (Cue 2 :set {e (C)} :fade 0.03))
     (xfade (control e) ((A) (generate (vox 3 2 1) (fn [p] p.uvw.x))) (_ (generate (vox 3 2 1) (fn [p] (* 2.0 p.uvw.y)))))
;; @ 2 (Go M)
;; @ 7 (Go M)",
    "(defenum E (A) (B Float) (C)) (Control e :default (A))
     (Cues M (Cue 1 :set {e (B 0.5)} :fade 0.05))
     (generate (vox 3 2 1) (fn [p] (+ (xfade (control e) ((A) p.uvw.x) (_ 0.25)) (match (control e) ((B x) x) (_ p.uvw.y)))))
;; @ 1 (Go M)
;; @ 4 (Panic)
;; @ 9 e (C)
;; @ 11 (Go M)",
];
