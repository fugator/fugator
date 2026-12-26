---
type: rule
id: FINITE-21
title: "Ein Strich mit einem Eckpunkt, der nicht endlich ist"
status: decided
decisions:
  - "[[ADR-0162]]"
implementation: "`finite_stroke` in [[DRAW-63]]"
---
# FINITE-21 Ein Strich mit einem Eckpunkt, der nicht endlich ist

> Ein Strich, von dem die Lage oder die Breite eines Eckpunkts nicht endlich ist, deckt nichts.

Satz N46 zu P9 ([[ADR-0162]]).

```pycon
>>> strich = '''(defrecord Spur (curve (Curve Vec2)) (width Float) (color Color))
... (draw-strokes [(Spur :curve (curve [(vec2 -3.5 -0.5) (vec2 -3.5 -0.5) (vec2 3.5 -0.5) (vec2 {} -0.5)]) :width {} :color (rgb 1.0 1.0 1.0))] {})'''
>>> leer = picture(strich.format('3.5', '0.0', ''), 8, 2)
>>> [picture(strich.format(*was), 8, 2) == leer for was in (('3.5', '1.0', ''), ('(/ 1.0 0.0)', '1.0', ''), ('3.5', '(/ 0.0 0.0)', ''))]
[False, True, True]
```

Auch, wo `:grow` den Eckpunkt abschneidet, der kaputt ist, und wo erst `:offset` einen dahin schiebt:

```pycon
>>> strich = '''(defrecord Punkt (pos Vec2) (width Float))
... (defrecord Spur (curve (Curve Punkt)) (color Color))
... (draw-strokes [(Spur :curve (curve [(Punkt :pos (vec2 -3.5 -0.5) :width 1.0) (Punkt :pos (vec2 -3.5 -0.5) :width 1.0)
...                                     (Punkt :pos (vec2 3.5 -0.5) :width 1.0) (Punkt :pos (vec2 3.5 -0.5) :width {})]) :color (rgb 1.0 1.0 1.0))] {})'''
>>> def leer(*was):
...     return set(run_ticks(read(strich.format(*was)), 1, (8, 2))[0][0].texels) == {Color((0.0, 0.0, 0.0, 0.0))}
>>> leer('1.0', ':grow (fn [s] 0.25)'), leer('(/ 1.0 0.0)', ':grow (fn [s] 0.25)')
(False, True)
>>> leer('1.0', ':offset (fn [s p u] 0.0)'), leer('1.0', ':offset (fn [s p u] (/ 0.0 0.0))')
(False, True)
```
