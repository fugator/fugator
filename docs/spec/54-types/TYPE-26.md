---
type: rule
id: TYPE-26
title: "Falsch ist der Ausdruck, nicht die Form"
status: decided
decisions:
  - "[[ADR-0109]]"
implementation: "`expect` in [[54-types]]"
---
# TYPE-26 Falsch ist der Ausdruck, nicht die Form

> Passt ein Ausdruck nicht zu dem Typ, den seine Stelle erwartet, ist er falsch und nicht die Form, in der er steht.

Satz S4b zu P4 ([[ADR-0109]]); mit [[FIND-07]] steht der Befund in der Zeile, in der der Ausdruck beginnt. Bei einem Operator der Bibliothek:

```fuga finding=E-TYP-09@2
(+ 1
   true)
```

Bei einem eigenen Operator ebenso:

```fuga finding=E-TYP-09@3
(defop f [(x Int) (y Int)] -> Int (+ x y))
(f 1
   true)
```

Bei einer Form, die einen Record braucht, ebenso ([[REC-11]]):

```fuga finding=E-TYP-09@2
(with
  1
  :x 2)
```

Ebenso bei jeder Operation über Sammlungen ([[64-collections]]), auch hinter einer Angabe:

```fuga finding=E-TYP-09@2,E-TYP-09@4
(range
  true
  :max
  0.5)
```

```fuga finding=E-TYP-07@2,E-TYP-09@3
(bounded
  1
  true)
```

```fuga finding=E-TYP-07@2
(filter
  1
  (fn [x] true))
```

```fuga finding=E-TYP-09@3
(filter
  [1]
  (fn [x] 1))
```

```fuga finding=E-TYP-07@3
(fold
  0
  1
  (fn [a x] a))
```

```fuga finding=E-TYP-09@4
(fold
  0
  [1]
  (fn [a x] true))
```

```fuga finding=E-TYP-09@3,E-TYP-09@4,E-TYP-09@6
(iterate
  1
  true
  (fn [x i] true)
  :max
  0.5)
```

```fuga finding=E-TYP-09@3,E-TYP-09@4,E-TYP-09@6
(iterate-until
  1
  (fn [x i] true)
  (fn [x] 2)
  :max
  0.5)
```

```fuga finding=E-TYP-07@2
(count
  1)
```

```fuga finding=E-TYP-09@2
(any
  [1])
```

```fuga finding=E-TYP-09@2
(sum
  [true])
```

```fuga finding=E-TYP-07@2,E-TYP-07@3
(append
  1
  2)
```

```fuga finding=E-TYP-09@3
(append
  [1]
  [true])
```

```fuga finding=E-TYP-09@3
(pool Int
  :capacity
  1.5)
```

```fuga finding=E-TYP-09@3
(pool Int
  :capacity 3 :init
  (fn [i] true))
```

```fuga finding=E-TYP-07@2
(for-each [x
    1]
  x)
```

```fuga finding=E-TYP-02@3,W-HINWEIS-01@1
(for-each [x [1 2]
    :key
    [1]]
  x)
```

Bei Records, Enums und Zweigen ([[56-records]], [[58-match]], [[63-transitions]]):

```fuga finding=E-TYP-09@3
(defrecord P (x Int))
(let [p (P :x
           true)]
  p.x)
```

```fuga finding=E-TYP-09@4
(defrecord P (x Int))
(with (P :x 1)
  :x
  true)
```

```fuga finding=E-TYP-09@3
(defenum F (A (x Int)) (B))
(match (A
         true)
  ((A v) v)
  ((B) 2))
```

```fuga finding=E-TYP-09@6
(defenum F (A) (B))
(match
  (A)
  ((A) 1)
  ((B)
    true))
```

```fuga finding=E-TYP-09@4,E-TYP-09@7
(defenum F (A) (B))
(xfade (A)
  :time
    true
  ((A) 1.0)
  ((B)
    true))
```

```fuga finding=E-TYP-09@3
(defenum F (A) (B))
(xfade
  1.0
  ((A) 1.0)
  ((B) 2.0))
```

```fuga finding=E-TYP-09@2
(xfade
  1.0
  (_ 1.0))
```

```fuga finding=E-TYP-09@2,E-TYP-09@3
(when
  1
  2)
```

Bei der Bibliothek ([[73-library]]) und beim Zeichnen ([[76-camera]], [[77-draw]]):

```fuga finding=E-TYP-09@2
(-
  true)
```

```fuga finding=E-TYP-09@2
(abs
  true)
```

```fuga finding=E-TYP-09@2
(float
  1.0)
```

```fuga finding=E-TYP-09@2
(sqrt
  true)
```

```fuga finding=E-TYP-09@2
(floor-int
  true)
```

```fuga finding=E-TYP-09@2,E-TYP-09@3
(mod
  true
  true)
```

```fuga finding=E-TYP-09@4
(clamp
  1.0
  2.0
  true)
```

```fuga finding=E-TYP-09@4
(mix
  1.0
  2.0
  true)
```

```fuga finding=E-TYP-09@2,E-TYP-09@3
(vec2
  true
  true)
```

```fuga finding=E-TYP-09@5
(rgba
  1.0
  1.0
  1.0
  true)
```

```fuga finding=E-TYP-09@3
(+
  (vec2 1.0 1.0)
  true)
```

```fuga finding=E-TYP-09@2
(+
  true
  (vec2 1.0 1.0))
```

```fuga finding=E-TYP-09@2
(length
  1.0)
```

```fuga finding=E-TYP-09@3
(distance
  (vec2 1.0 1.0)
  1.0)
```

```fuga finding=E-TYP-09@2
(dot
  1.0
  (vec2 1.0 1.0))
```

```fuga finding=E-TYP-09@2,E-TYP-09@3
(or
  1
  2)
```

```fuga finding=E-TYP-09@2
(or-else
  1
  2)
```

```fuga finding=E-TYP-09@3
(or-else
  (Some 1)
  true)
```

```fuga finding=E-TYP-09@3
(hash
  1
  [1.0])
```

```fuga finding=E-TYP-09@2,E-TYP-09@3
(over
  1.0
  1.0)
```

```fuga finding=E-TYP-09@2,E-TYP-09@6
(camera
  :eye 1.0
  :target (vec3 0.0 0.0 0.0)
  :up (vec3 0.0 1.0 0.0)
  :fov
  true)
```

```fuga finding=E-TYP-07@2
(curve
  1)
```

```fuga finding=E-TYP-07@2
(mesh
  1)
```

```fuga finding=E-TYP-07@2,E-TYP-09@4
(fit-curve
  1
  :tolerance
  true)
```

Beginnt das Argument in der Zeile des Aufrufs, steht der Befund dort:

```fuga finding=E-TYP-09@1
(+ 1 true
   2)
```

Ebenso bei den Namen aus [[78-math]], [[79-poses]] und [[81-animation]] und bei `draw-strokes` aus [[77-draw]], auch hinter einem Schlüsselwort:

```fuga finding=E-TYP-09@2
(paper-grain
  (rgb 1 1 1)
  0.5)
```

```fuga finding=E-TYP-09@2
(let [f (fn [bild] (paper-grain bild
                     (count [1])))]
  1)
```

```fuga finding=E-TYP-09@2
(let [f (fn [bild] (paper-grain bild 0.5 :scale
                     (count [1])))]
  1)
```

```fuga finding=E-TYP-09@2
(limit-length (vec2 1.0 2.0)
  (count [1]))
```

```fuga finding=E-TYP-09@2
(fbm
  (count [1]))
```

```fuga finding=E-TYP-09@2
(fbm (vec2 1.0 2.0) :seed
  (fbm (vec2 1.0 2.0)))
```

```fuga finding=E-TYP-09@2
(noise2
  (count [1]))
```

```fuga finding=E-TYP-09@2
(noise2 (vec2 1.0 2.0) :seed
  true)
```

```fuga finding=E-TYP-09@2,E-TYP-09@3
(gradient-map 0.5
  (count [1])
  true)
```

```fuga finding=E-TYP-09@2
(place
  (count [1])
  (vec2 1.0 2.0))
```

```fuga finding=E-TYP-09@2,E-TYP-09@4
(pose :rot
  true
  :pos
  1.0)
```

```fuga finding=E-TYP-09@2,E-TYP-09@3
(project
  true
  1.0)
```

```fuga finding=E-TYP-09@2
(project (vec2 1.0 2.0) (pose) :camera
  true)
```

```fuga finding=E-TYP-07@2
(anim
  (count [1]))
```

```fuga finding=E-TYP-09@2,E-TYP-09@3
(anim-at
  (count [1])
  true)
```

```fuga finding=E-TYP-09@2
(let [f (fn [a] (anim-at a
                  true))]
  1)
```

```fuga finding=E-TYP-07@2,E-TYP-09@4
(fit-anim
  (count [1])
  :tolerance
  true)
```

```fuga finding=E-TYP-09@2
(rotate (vec2 1.0 2.0)
  true)
```

```fuga finding=E-TYP-09@2,E-TYP-09@3
(smoothstep 1.0
  true
  (count [1]))
```

```fuga finding=E-TYP-09@2,E-TYP-09@3
(fade
  1.0
  true)
```

```fuga finding=E-TYP-09@2
(cross
  true
  (vec3 1.0 2.0 3.0))
```

```fuga finding=E-TYP-09@3 size=2x2
(defrecord S (curve (Curve Vec2)) (width Float) (color Color) (pose Float))
(draw-strokes
  (list S))
```

```fuga finding=E-TYP-09@3 size=2x2
(defrecord S (curve (Curve Vec2)) (width Float) (color Color))
(draw-strokes (list S) :pose
  (fn [s] 1.0))
```

```fuga finding=E-TYP-06@2
(fbm
  (list 1.0))
```

Ebenso an einem Port ([[PORT-17]]):

```fuga finding=E-TYP-09@3
(defisland a :tick 60 :out [(n Int :init 0)]
  (send
    0.5 -> n))
(port a n)
```

Bei benannten Parametern ebenso, je Paar am Wert:

```fuga finding=E-TYP-09@3
(defop f [(x Int) :a (a Int :default 0) :b (b Int :default 0)] -> Int x)
(f 1 :a 1
  :b true)
```
