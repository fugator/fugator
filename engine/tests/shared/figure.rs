//! A program that draws a mesh of many corners which bends by bones, for the tests that compute a program in more than one way.

/// A net of so many triangles for each of these instances, which bends in each tick by some bones, or stands where nothing says
/// how it moves. Each of its corners hangs on two bones.
pub fn figure(triangles: usize, instances: &str, options: &str) -> String {
    format!(
        "(defrecord Bone (across Vec2) (down Vec2) (at Vec2))
         (defrecord Corner (pos Vec2) (uv Vec2) (a Int) (b Int) (much Float))
         (defop placed [(b Bone) (p Vec2)] -> Vec2 (+ (* p.x b.across) (* p.y b.down) b.at))
         (let [n (+ (prev n 0) 1) t (* 0.1 (float n))
               still (Bone :across (vec2 1.0 0.0) :down (vec2 0.0 1.0) :at (vec2 0.0 0.0))
               bones (bounded (for-each [k (range 5)]
                       (let [a (sin (+ t (float k)))]
                         (Bone :across (vec2 1.0 (* 0.2 a)) :down (vec2 (* -0.2 a) 1.0) :at (vec2 0.0 (* 0.1 a))))) 8)
               net (mesh (for-each [k (range {})]
                     (let [of (/ k 3) c (mod k 3) x (+ (* 0.01 (float (mod of 100))) (if (= c 1) 0.01 0.0))
                           y (+ (* 0.05 (float (/ of 100))) (if (= c 2) 0.05 0.0))]
                       (Corner :pos (vec2 (- (* 2.0 x) 1.0) (- (* 2.0 y) 0.8)) :uv (vec2 x y)
                               :a (int (floor (* 4.0 x))) :b (+ 1 (int (floor (* 4.0 x)))) :much (- (* 4.0 x) (floor (* 4.0 x)))))))]
           (draw net {instances} {options} :fragment (fn [f i] (rgb f.uv.x f.uv.y t))))",
        3 * triangles
    )
}

/// Moves each corner with its two bones.
pub const MOVES: &str =
    ":vertex (fn [c i] (let [a (or-else (at bones c.a) still) b (or-else (at bones c.b) still)]
    (with c :pos (+ (* c.much (placed b c.pos)) (* (- 1.0 c.much) (placed a c.pos))))))";
