---
type: rule
id: DRAW-63
title: "Erst wachsen, dann schieben"
status: decided
decisions:
  - "[[ADR-0094]]"
---
# DRAW-63 Erst wachsen, dann schieben

> `:grow` schneidet, bevor `:offset` schiebt.

Satz N44b ([[ADR-0094]], P8). Der Strich aus [[DRAW-53]] mit `:grow (fn [s] 0.5)` und `:offset (fn [s p u] 0.5)`: bis x = 0 gezeichnet und nach oben gerückt. Der Endpunkt, den `:grow` setzt, rückt mit:

```pycon
>>> picture('''(defrecord Spur (curve (Curve Vec2)) (width Float) (color Color))
... (draw-strokes [(Spur :curve (curve [(vec2 -3.5 -0.5) (vec2 -3.5 -0.5) (vec2 3.5 -0.5) (vec2 3.5 -0.5)]) :width 1.0 :color (rgb 1.0 1.0 1.0))]
...   :grow (fn [s] 0.5) :offset (fn [s p u] 0.5))''', 8, 2)
'8x2[0.5;0.5;0.5;0.5;0.1875;0.0;0.0;0.0|0.5;0.5;0.5;0.5;0.1875;0.0;0.0;0.0]'
```

## Modell

```python
def stroke_part(s, view, canvas, options, run, node):
    """One stroke: its curve cut up, grown, shifted and, where a later chapter says so, placed (PLACING); its tube
    covers what the rays meet (DRAW-53), lies at the depth of DRAW-72 and has the value of DRAW-65 to DRAW-69. A curve
    without a full piece covers nothing (DRAW-10, DRAW-11)."""
    curve, width, color = (stroke_field(s, name, options, run, node) for name in ('curve', 'width', 'color'))
    points = stroke_points(curve, width, color)
    if not points or not finite_stroke(points):
        return Part(lambda x, y, e: False, None, None)
    total = points[-1][3]
    g = slot_value(options, ':grow', [s], run, node) if ':grow' in options else 1.0
    points = offset_points(grown(points, g), total, s, options, run, node)
    for placing in PLACING:
        points = placing(points, s, options, run, node)
    pieces = [(p[0], q[0], p[1], q[1]) for p, q in zip(points, points[1:])] if finite_stroke(points) else []
    return Part(lambda x, y, e: any(meets(piece, view, e) for piece in pieces),
                lambda e: stroke_depth(pieces, view, e),
                stroke_value(points, pieces, total, s, view, canvas, options, run, node))


def finite_stroke(points):
    """Are the place and the width of every point finite (FINITE-21)?"""
    return all_finite([(*p[0], p[1]) for p in points])
```
