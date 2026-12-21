---
type: rule
id: DRAW-66
title: ".u"
status: decided
decisions:
  - "[[ADR-0094]]"
---
# DRAW-66 `.u`

> `.u` ist der Anteil der Länge des Strichs an dem Punkt der Mittellinie, der dem ersten Punkt der Röhre auf dem Strahl durch die Mitte des Texels am nächsten liegt.

Satz N46b im Wortlaut des Nachtrags vom 19.12.2026, 13:41 UTC ([[ADR-0094]], P16). Die Länge ist die aus [[DRAW-60]], der Anteil der an der ganzen Kurve, auch wo `:grow` sie schneidet. Das Beispiel des Dokuments: der Strich von (−3, 0) bis (3, 0) mit der Breite 1.0 auf 8 × 8, sechs Einheiten lang. Der Strahl durch die Mitte des Texels (4, 3) trifft die Röhre oberhalb der Mittellinie, auf der Seite zur Kamera, bei x ≈ 0.1174; der Punkt der Mittellinie, der diesem Treffer am nächsten liegt, hat `.u` etwa (3 + 0.1174)/6 ≈ 0.5196. Der Punkt, dem der Strahl selbst am nächsten kommt, hätte 0.5208. In welchen Schritten das Modell in `Float` rechnet, sagt [[ADR-0094]], P22 Nr. 10. Das Beispiel rechnet mit den Teilen des Modells, ohne den Umweg über ein Raster aus `Color` in 16 Bit:

```pycon
>>> k = Curve(tuple(Vector(p) for p in ((-3.0, 0.0), (-3.0, 0.0), (3.0, 0.0), (3.0, 0.0))))
>>> punkte = stroke_points(k, 1.0, Color((1.0, 1.0, 1.0, 1.0)))
>>> stuecke = [(p[0], q[0], p[1], q[1]) for p, q in zip(punkte, punkte[1:])]
>>> n, q, h = centre_point(stuecke, CANVAS, ray(CANVAS, *middle_of(4, 3, (8, 8)), 1.0))
>>> h, f_div(point_between(punkte[n], punkte[n + 1], q)[3], punkte[-1][3])
((0.11740600317716599, 0.11740600317716599, 0.48601579666137695), 0.5195676684379578)
```

## Modell

```python
def centre_point(pieces, view, e):
    """(k, q, h): the point of the centre line that f takes, at q along the straight piece k, and the point h of the
    ray towards which f.normal points: the first point of the tube on the ray, or where the ray misses the tube, its
    point nearest to the centre line (DRAW-68)."""
    depths = [d for d in (piece_depth(piece, view, e) for piece in pieces) if d is not None]
    if not depths:
        return nearest_to_ray(pieces, view, e)
    h = v_add(view.eye, v_mul(e, min(depths)))
    best = None
    for k, (a, b, wa, wb) in enumerate(pieces):
        u = v_sub(b, a)
        q = 0.0 if v_dot(u, u) == 0.0 else clamp_to(f_div(v_dot(v_sub(h, a), u), v_dot(u, u)), 0.0, 1.0)
        gap = v_sub(on_line(a, b, q), h)
        if best is None or v_dot(gap, gap) < best[0]:
            best = (v_dot(gap, gap), k, q)
    return best[1], best[2], h
```
