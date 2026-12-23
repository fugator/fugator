---
type: rule
id: DRAW-61
title: ":offset"
status: decided
decisions:
  - "[[ADR-0094]]"
---
# DRAW-61 `:offset`

> `:offset` gibt `d`, und jeder Punkt der zerlegten Kurve rückt um `d` entlang der Normalen der Kurve an ihm; `p` ist seine Lage, `u` sein Anteil an der Länge, und ohne `:offset` ist `d` 0.

Satz N43, aus N34 von [[ADR-0092]] ([[ADR-0094]], P8). `u` ist der Anteil an der Länge der ganzen Kurve, auch wo `:grow` sie schneidet. In welchen Schritten das Modell in `Float` rechnet, sagt [[ADR-0094]], P22 Nr. 9. Der Strich aus [[DRAW-53]] mit `:offset (fn [s p u] 0.5)` rückt nach oben auf y = 0, die Grenze der beiden Zeilen; beide Zeilen decken je die Hälfte:

```pycon
>>> strich = '''(defrecord Spur (curve (Curve Vec2)) (width Float) (color Color))
... (draw-strokes [(Spur :curve (curve [(vec2 -3.5 -0.5) (vec2 -3.5 -0.5) (vec2 3.5 -0.5) (vec2 3.5 -0.5)]) :width 1.0 :color (rgb 1.0 1.0 1.0))]{})'''
>>> picture(strich.format(' :offset (fn [s p u] 0.5)'), 8, 2)
'8x2[0.5;0.5;0.5;0.5;0.5;0.5;0.5;0.5|0.5;0.5;0.5;0.5;0.5;0.5;0.5;0.5]'
```

Mit `u` wächst der Versatz zum Ende hin; mit `p` hängt er von der Lage ab, hier wie mit `u`:

```pycon
>>> strich = '''(defrecord Spur (curve (Curve Vec2)) (width Float) (color Color))
... (draw-strokes [(Spur :curve (curve [(vec2 -3.5 -0.5) (vec2 -3.5 -0.5) (vec2 3.5 -0.5) (vec2 3.5 -0.5)]) :width 1.0 :color (rgb 1.0 1.0 1.0))]{})'''
>>> picture(strich.format(' :offset (fn [s p u] (* 1.0 u))'), 8, 2)
'8x2[0.0;0.1875;0.25;0.5;0.5625;0.75;0.875;0.9375|0.9375;0.875;0.75;0.5625;0.5;0.25;0.1875;0.0]'
>>> picture(strich.format(' :offset (fn [s p u] (/ (+ p.x 3.5) 7.0))'), 8, 2) == picture(strich.format(' :offset (fn [s p u] u)'), 8, 2)
True
```

`p` ist die Lage in der Ebene z = 0, ein `Vec2`: Es gleicht `(vec2 p.x p.y)`, und der Strich rückt wie mit 0.5:

```pycon
>>> strich = '''(defrecord Spur (curve (Curve Vec2)) (width Float) (color Color))
... (draw-strokes [(Spur :curve (curve [(vec2 -3.5 -0.5) (vec2 -3.5 -0.5) (vec2 3.5 -0.5) (vec2 3.5 -0.5)]) :width 1.0 :color (rgb 1.0 1.0 1.0))]{})'''
>>> picture(strich.format(' :offset (fn [s p u] (if (= p (vec2 p.x p.y)) 0.5 0.0))'), 8, 2) == picture(strich.format(' :offset (fn [s p u] 0.5)'), 8, 2)
True
```

Hat das Element eine Pose, ist `p` die Lage in der Ebene seines Bilds, bevor die Pose den Punkt in die Welt legt ([[POSE-24]], [[ADR-0105]]).

## Modell

Hat die Kurve die Länge 0, ist der Anteil 0 ([[DRAW-83]]); hat die Normale an einem Punkt die Länge 0, rückt er nicht ([[DRAW-82]]).

```python
def offset_points(points, total, s, options, run, node):
    """Each point moved by d along the normal of the curve at it (DRAW-62); d from :offset for the element, the place
    of the point and its share of the length of the whole curve."""
    if ':offset' not in options:
        return points
    out = []
    for k, (p, w, c, length) in enumerate(points):
        d = slot_value(options, ':offset', [s, Vector(p[:2]), share(length, total)], run, node)
        out.append((v_add(p, v_mul(normal_at(points, k), d)), w, c, length))
    return out
```
