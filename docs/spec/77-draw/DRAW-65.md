---
type: rule
id: DRAW-65
title: "Die Farbe in f"
status: decided
decisions:
  - "[[ADR-0094]]"
---
# DRAW-65 Die Farbe in `f`

> In `:fragment` von `draw-strokes` trägt `f` die Farbe des Strichs als `.color`.

Satz N46a ([[ADR-0094]], P16). Ändert sich die Farbe entlang der Kurve ([[DRAW-14]]), ist es die Farbe an dem Punkt der Mittellinie, den `f` nimmt ([[DRAW-66]], [[DRAW-68]]), zwischen den Punkten der zerlegten Kurve linear; das nennt [[ADR-0094]] als Verfeinerung. Mit `:fragment (fn [f s] f.color)` zeichnet ein Strich wie ohne `:fragment` ([[DRAW-69]]):

```pycon
>>> strich = '''(defrecord Spur (curve (Curve Vec2)) (width Float) (color Color))
... (draw-strokes [(Spur :curve (curve [(vec2 -3.5 -0.5) (vec2 -3.5 -0.5) (vec2 3.5 -0.5) (vec2 3.5 -0.5)]) :width 1.0 :color (rgb 1.0 0.5 0.0))]{})'''
>>> picture(strich.format(' :fragment (fn [f s] f.color)'), 8, 2, None) == picture(strich.format(''), 8, 2, None)
True
```

`f` hat die Felder `color`, `u` und `normal` und sonst keine. Sein Typ hat keinen Namen, den ein Programm schreibt; die Meldungen nennen ihn `StrokePoint`:

```fuga finding=E-TYP-11@2 size=2x2
(defrecord Spur (curve (Curve Vec2)) (width Float) (color Color))
(draw-strokes (list Spur) :fragment (fn [f s] (rgb f.x 0.0 0.0)))
```

```fuga clean size=2x2
(defrecord Spur (curve (Curve Vec2)) (width Float) (color Color))
(draw-strokes (list Spur) :fragment (fn [f s] (rgb f.u f.normal.y 0.0)))
```

Ein eigener Record darf so heißen; für ein Programm, das ihn nicht sieht, ist er ein Name wie jeder andere ([[MOD-13]]):

```fuga clean size=2x2
(defrecord StrokePoint (color Int))
(defrecord Spur (curve (Curve Vec2)) (width Float) (color Color))
(draw-strokes (list Spur) :fragment (fn [f s] f.color))
```

```fuga finding=E-NAME-07@2
(use m :as m)
(let [p (StrokePoint :color 1)] p.color)
;; ---
(module m)
(defrecord StrokePoint (color Int))
```

## Modell

```python
STROKE_POINT = Con('StrokePoint{}')      # no name a program writes; written_name shows it as StrokePoint
NEVER_WRITTEN.append(STROKE_POINT)
STROKE_POINT_FIELDS = {'color': COLOR, 'u': FLOAT, 'normal': VEC3}
FIELD_TYPES.append(lambda whole, name, node, t: STROKE_POINT_FIELDS.get(name) if whole == STROKE_POINT else None)


def stroke_value(points, pieces, total, s, view, canvas, options, run, node):
    """The value of a stroke in a texel: :fragment for f at the ray through its middle, without :fragment the colour
    of f (DRAW-69)."""
    def value(col, row):
        x, y = middle_of(col, row, canvas.size)
        e = ray(view, x, y, canvas.aspect)
        k, q, h = centre_point(pieces, view, e)
        p, r = points[k], points[k + 1]
        color = point_between(p, r, q)[2]
        if ':fragment' not in options:
            return color
        u = share(point_between(p, r, q)[3], total)
        f = Record(STROKE_POINT.name, (('color', color), ('u', u), ('normal', Vector(unit_or_zero(v_sub(h, on_line(p[0], r[0], q)))))))
        return slot_value(options, ':fragment', [f, s], run, node)
    return value
```
