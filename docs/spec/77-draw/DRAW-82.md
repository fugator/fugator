---
type: rule
id: DRAW-82
title: "Eine Richtung ohne Länge"
status: decided
decisions:
  - "[[ADR-0094]]"
---
# DRAW-82 Eine Richtung ohne Länge

> Hat die Richtung einer Normalen der Kurve, von `.normal` oder einer Tangente von `fit-curve` die Länge 0, ist sie (0, 0, 0).

Satz N68 aus dem Nachtrag vom 20.12.2026, 22:41 UTC ([[ADR-0094]], P19). [[DRAW-62]], [[DRAW-67]], [[DRAW-68]] und [[DRAW-79]] bringen eine Richtung auf die Länge 1; wo sie, in `Float` gerechnet, die Länge 0 hat, gibt es keine Seite und kein Ziel, in das sie zeigen könnte. Ein Punkt rückt dann mit `:offset` nicht ([[DRAW-61]]), und ein Griff von `fit-curve` liegt auf seinem Anker ([[DRAW-77]]). Anders als `normalize`, das an einem Nullvektor NaN gibt ([[LIB-39]]), gibt die Regel eine Zahl: (0, 0, 0) ist in jeder Komponente +0, wie die Zahl `0.0`.

Ein Tippen mit dem Stift ist ein Strich aus einem Punkt, `(curve [p p p p])`: Mit `:offset` bleibt er, wo er ist, und zeichnet wie ohne ([[DRAW-52]]):

```pycon
>>> tipp = '''(defrecord Spur (curve (Curve Vec2)) (width Float) (color Color))
... (let [p (vec2 0.0 0.0)] (draw-strokes [(Spur :curve (curve [p p p p]) :width 1.0 :color (rgb 1.0 1.0 1.0))]{}))'''
>>> picture(tipp.format(' :offset (fn [s p u] 0.5)'), 4, 4) == picture(tipp.format(''), 4, 4)
True
```

Im ersten Bild eines Strichs, der mit `:grow` wächst, ist der Anteil 0 und der Strich ein Punkt an seinem Anfang ([[DRAW-60]]); mit `:offset` bleibt auch er, wo er ist:

```pycon
>>> strich = '''(defrecord Spur (curve (Curve Vec2)) (width Float) (color Color))
... (draw-strokes [(Spur :curve (curve [(vec2 -3.5 -0.5) (vec2 -3.5 -0.5) (vec2 3.5 -0.5) (vec2 3.5 -0.5)]) :width 1.0 :color (rgb 1.0 1.0 1.0))]{})'''
>>> picture(strich.format(' :grow (fn [s] 0.0) :offset (fn [s p u] 0.5)'), 8, 2)
'8x2[0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0|0.8125;0.0;0.0;0.0;0.0;0.0;0.0;0.0]'
```

Ein Punkt, der bei `near` in der Röhre liegt und genau auf der Mittellinie, hat keine Richtung zur Röhre: ein Tippen bei z = 8 − 0.01 auf einem Ziel aus einem Texel, dessen Strahl durch die Mitte genau diesen Punkt bei `near` erreicht. `.normal` ist (0, 0, 0), und `.u` ist 0 ([[DRAW-83]]):

```pycon
>>> picture('''(defrecord Spur (curve (Curve Vec3)) (width Float) (color Color))
... (let [p (vec3 0.0 0.0 (- 8.0 0.01))]
...   (draw-strokes [(Spur :curve (curve [p p p p]) :width 1.0 :color (rgb 1.0 1.0 1.0))]
...     :fragment (fn [f s] (rgb (+ 0.5 f.normal.z) (+ 0.25 f.u) 0.0))))''', 1, 1, None)
'1x1[(0.5 0.25 0.0 1.0)]'
```

Bei `fit-curve` liegen hier der vorige und der nächste Eckpunkt des Teilungspunkts (1, 1) an derselben Stelle (1, 0); die Tangenten dort haben die Länge 0, und die Griffe an (1, 1) liegen auf dem Anker:

```pycon
>>> k = run_ticks(read('(fit-curve [(vec2 0.0 0.0) (vec2 1.0 0.0) (vec2 1.0 1.0) (vec2 1.0 0.0) (vec2 2.0 0.0)] :tolerance 0.01)'), 1, ())[0][0]
>>> [show_value(v) for v in k.vertices if show_value(v) == '(1.0 1.0)']
['(1.0 1.0)', '(1.0 1.0)', '(1.0 1.0)']
```

## Modell

```python
def unit_or_zero(a):
    """a with length 1; (0, 0, 0) where its length is 0 (DRAW-82)."""
    return tuple(0.0 for _ in a) if f_root(v_dot(a, a)) == 0.0 else v_unit(a)
```
