---
type: rule
id: DRAW-68
title: "Wenn der Strahl die Röhre nicht trifft"
status: decided
decisions:
  - "[[ADR-0094]]"
---
# DRAW-68 Wenn der Strahl die Röhre nicht trifft

> Trifft der Strahl die Röhre nicht, nimmt `f` den Punkt der Mittellinie, der dem Strahl am nächsten kommt, und die Richtung von dort zum nächsten Punkt des Strahls.

Satz N46d im Wortlaut des Nachtrags vom 19.12.2026, 13:41 UTC ([[ADR-0094]], P16). Das Beispiel des Nachtrags: derselbe Strich mit der Breite 0.6, Texel (4, 2). In welchen Schritten das Modell in `Float` rechnet, sagt [[ADR-0094]], P22 Nr. 10. Er deckt ein Viertel der Probepunkte, aber nicht die Mitte; `.u` ist etwa 0.5208, `.normal` etwa (0, 0.9989, 0.0468), fast nach oben:

```pycon
>>> k = Curve(tuple(Vector(p) for p in ((-3.0, 0.0), (-3.0, 0.0), (3.0, 0.0), (3.0, 0.0))))
>>> punkte = stroke_points(k, 0.6, Color((1.0, 1.0, 1.0, 1.0)))
>>> stuecke = [(p[0], q[0], p[1], q[1]) for p, q in zip(punkte, punkte[1:])]
>>> e = ray(CANVAS, *middle_of(4, 2, (8, 8)), 1.0)
>>> any(meets(s, CANVAS, e) for s in stuecke)
False
>>> n, q, h = centre_point(stuecke, CANVAS, e)
>>> f_div(point_between(punkte[n], punkte[n + 1], q)[3], punkte[-1][3]), unit_or_zero(v_sub(h, on_line(punkte[n][0], punkte[n + 1][0], q)))
(0.5207876563072205, (0.0, 0.9989031553268433, 0.04682463780045509))
>>> picture('''(defrecord Spur (curve (Curve Vec2)) (width Float) (color Color))
... (draw-strokes [(Spur :curve (curve [(vec2 -3.0 0.0) (vec2 -3.0 0.0) (vec2 3.0 0.0) (vec2 3.0 0.0)]) :width 0.6 :color (rgb 1.0 1.0 1.0))])''', 8, 8).split('|')[2]
'0.25;0.25;0.25;0.25;0.25;0.25;0.25;0.25'
```

## Modell

Der Punkt der Mittellinie, der dem Strahl am nächsten kommt, ist der kleinste Abstand des Strahls von einer Röhre der Breite 0 ([[DRAW-53]]).

```python
def nearest_to_ray(pieces, view, e):
    best = None
    for k, (a, b, wa, wb) in enumerate(pieces):
        gap, q, t = least((a, b, 0.0, 0.0), view, e)
        if best is None or gap < best[0]:
            best = (gap, k, q, t)
    return best[1], best[2], v_add(view.eye, v_mul(e, best[3]))
```
