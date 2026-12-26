---
type: rule
id: FINITE-07
title: "Ein schlechter Texel"
status: decided
decisions:
  - "[[ADR-0162]]"
implementation: "kein eigener Code: Ein Texel ist ein Teil des Rasters (`opened` in [[FINITE-06]])"
---
# FINITE-07 Ein schlechter Texel

> Ein Raster mit einem schlechten Texel behält genau diesen Texel.

Satz N31 zu P5 ([[ADR-0162]]), wörtlich aus `ne-abschluss.md` 6.5 Punkt 3. Der linke Texel wird in Tick 3 Unendlich, der rechte zählt weiter:

```fuga clean value=2x1[1.0;1.0],2x1[2.0;2.0],2x1[2.0;3.0],2x1[3.0;4.0],2x1[4.0;5.0] size=2x1
(let [t (+ (prev t 0) 1)
      r (+ (prev r (generate (rel 1.0) (fn [p] 0.0)))
           (generate (rel 1.0) (fn [p] (if (if (= t 3) (< p.uv.x 0.5) false) (/ 1.0 0.0) 1.0))))]
  r)
```

Eine Farbe behält der Texel als Ganzes, auch die Kanäle, die gut wären ([[FINITE-06]]):

```pycon
>>> text = '''(let [t (+ (prev t 0) 1)
...       f (float t)
...       r (generate (rel 1.0) (fn [p] (rgb f (if (= t 2) (/ 0.0 0.0) f) f)))
...       d (prev r (generate (rel 1.0) (fn [p] (rgb 0.0 0.0 0.0))))]
...   r)'''
>>> [bild.texels[0].channels for bild, effects in run_ticks(read(text), 3, (1, 1))]
[(1.0, 1.0, 1.0, 1.0), (1.0, 1.0, 1.0, 1.0), (3.0, 3.0, 3.0, 1.0)]
```
