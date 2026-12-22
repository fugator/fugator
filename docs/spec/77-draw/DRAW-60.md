---
type: rule
id: DRAW-60
title: ":grow"
status: decided
decisions:
  - "[[ADR-0094]]"
---
# DRAW-60 `:grow`

> `:grow` gibt den Anteil `g` der Länge, den der Strich von seinem Anfang an zeigt, mit einem Endpunkt dazwischen; `g` unter 0 zählt als 0, über 1 als 1, und ohne `:grow` ist `g` 1.

Satz N42, aus N33 von [[ADR-0092]] ([[ADR-0094]], P8). Die Länge ist die der zerlegten Kurve in der Welt, die Summe ihrer geraden Stücke ([[DRAW-15]]), und mit einer Pose die in der Ebene des Bilds, vor dem Legen ([[POSE-24]]); der Endpunkt liegt auf dem geraden Stück, in dem der Anteil endet, und Breite und Farbe gehen dort linear zwischen dessen Enden, wie [[ADR-0094]] verfeinert. In welchen Schritten das Modell in `Float` rechnet, sagt [[ADR-0094]], P22 Nr. 7 und 8, Nr. 8 im Wortlaut des Nachtrags vom 20.12.2026, 23:28 UTC: Jeder Punkt, dessen Länge höchstens der Anteil mal der ganzen Länge ist, bleibt; ein Endpunkt kommt nur dazu, wo der Anteil im Innern eines geraden Stücks endet, und beim Anteil 0 als Kopie des ersten Punkts. Der Strich aus [[DRAW-53]] mit `:grow (fn [s] 0.5)` endet bei x = 0, mit rundem Ende; über 1 ist es der ganze Strich, unter 0 ein runder Punkt am Anfang:

```pycon
>>> strich = '''(defrecord Spur (curve (Curve Vec2)) (width Float) (color Color))
... (draw-strokes [(Spur :curve (curve [(vec2 -3.5 -0.5) (vec2 -3.5 -0.5) (vec2 3.5 -0.5) (vec2 3.5 -0.5)]) :width 1.0 :color (rgb 1.0 1.0 1.0))]{})'''
>>> [picture(strich.format(g), 8, 2) for g in (' :grow (fn [s] 0.5)', ' :grow (fn [s] 2.0)', ' :grow (fn [s] -1.0)')]
['8x2[0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0|0.9375;1.0;1.0;1.0;0.375;0.0;0.0;0.0]', '8x2[0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0|0.9375;1.0;1.0;1.0;1.0;1.0;1.0;0.9375]', '8x2[0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0|0.8125;0.0;0.0;0.0;0.0;0.0;0.0;0.0]']
>>> picture(strich.format(' :grow (fn [s] 2.0)'), 8, 2) == picture(strich.format(''), 8, 2)
True
```

## Modell

Ein Punkt der zerlegten Kurve ist (Lage, Breite, Farbe, Länge vom Anfang); seine Länge behält er beim Schneiden und Schieben.

```python
def stroke_points(curve, width, color):
    """The points of the cut-up curve (DRAW-15) with their width and colour (DRAW-14) and their length from the start."""
    points, length = [], 0.0
    for v in straight(list(curve.vertices)):
        p = position(v)
        if points:
            length = f_add(length, f_root(v_dot(v_sub(p, points[-1][0]), v_sub(p, points[-1][0]))))
        points.append((p, width_at(width, v), color_at(color, v), length))
    return points


def grown(points, g):
    """From the start to the share g of the length, with an end point between two points; where the share ends at a
    point, that point is the end; with g = 0 the end is the start, a piece of length 0."""
    g = 0.0 if g < 0.0 else 1.0 if g > 1.0 else g
    c = f_mul(g, points[-1][3])
    out = [points[0]]
    for p, q in zip(points, points[1:]):
        if q[3] <= c:
            out.append(q)
        else:
            if c > p[3] or len(out) == 1:
                out.append(point_between(p, q, f_div(f_sub(c, p[3]), f_sub(q[3], p[3]))))
            break
    return out


def point_between(p, q, s):
    """The point at s on the straight piece from p to q: place, width, colour and length linear between them."""
    color = None if p[2] is None else Color(tuple(f_add(a, f_mul(f_sub(b, a), s)) for a, b in zip(p[2].channels, q[2].channels)))
    return (on_line(p[0], q[0], s), f_add(p[1], f_mul(f_sub(q[1], p[1]), s)), color, f_add(p[3], f_mul(f_sub(q[3], p[3]), s)))
```
