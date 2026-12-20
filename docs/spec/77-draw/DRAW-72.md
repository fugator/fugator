---
type: rule
id: DRAW-72
title: "Die Tiefe einer Röhre"
status: decided
decisions:
  - "[[ADR-0094]]"
---
# DRAW-72 Die Tiefe einer Röhre

> Die Tiefe einer Röhre in einem Probepunkt ist die kleinste Tiefe eines Punkts der Röhre auf seinem Strahl zwischen `near` und `far`.

Satz N58 aus dem Nachtrag vom 19.12.2026, 13:41 UTC ([[ADR-0094]], P11). Gerechnet je geradem Stück der zerlegten Kurve: Liegt der Punkt bei `near` schon in der Röhre, ist es `near`; sonst die kleinste Lösung von drei quadratischen Gleichungen in t, die beiden Kugeln an den Enden und die Seite dazwischen, die nur zählt, wo ihr Fußpunkt im Stück liegt; ändert sich die Breite schneller als die Lage, gibt es keine Seite. Das Beispiel des Nachtrags: Der Strahl durch die Mitte des Texels (4, 3) des Strichs aus [[DRAW-66]] trifft die Röhre in der Tiefe etwa 7.514, der doppelten von 3.7570 unter K7 A, weil unter B alles doppelt so groß ist und doppelt so weit weg. Das Feld `depth` hat je Texel die kleinste Tiefe seiner Probepunkte ([[DRAW-49]]), etwas weniger:

```pycon
>>> k = Curve(tuple(Vector(p) for p in ((-3.0, 0.0), (-3.0, 0.0), (3.0, 0.0), (3.0, 0.0))))
>>> punkte = stroke_points(k, 1.0, Color((1.0, 1.0, 1.0, 1.0)))
>>> stuecke = [(p[0], q[0], p[1], q[1]) for p, q in zip(punkte, punkte[1:])]
>>> stroke_depth(stuecke, CANVAS, ray(CANVAS, *middle_of(4, 3, (8, 8)), 1.0))
7.513984203338623
>>> bild = run_ticks(read('''(defrecord Spur (curve (Curve Vec2)) (width Float) (color Color))
... (draw-strokes [(Spur :curve (curve [(vec2 -3.0 0.0) (vec2 -3.0 0.0) (vec2 3.0 0.0) (vec2 3.0 0.0)]) :width 1.0 :color (rgb 1.0 1.0 1.0))] :depth true)'''), 1, (8, 8))[0][0]
>>> show_value(bild.fields[0][1].texels[3 * 8 + 4])
'7.50085973739624'
```

Ein Probepunkt, dessen Strahl bei `near` schon in der Röhre beginnt, hat die Tiefe `near`:

```pycon
>>> piece_depth(((0.0, 0.0, 8.0), (0.0, 0.0, 8.0), 1.0, 1.0), CANVAS, (0.0, 0.0, -1.0)) == CANVAS.near
True
```

Deckung und Tiefe rechnen auf verschiedenen Wegen, und beide runden. Wo die Deckung einen Probepunkt hat, die Tiefe aber keinen Punkt findet, sagt kein Satz, was gilt (Kasten `tube-depth`):

> [!missing] tube-depth
> Welche Tiefe ein Strich in einem Probepunkt hat, den die Rechnung von [[DRAW-53]] deckt, wo die Rechnung der Tiefe in binary32 keinen Punkt der Röhre auf dem Strahl findet. Das Modell hält dort an.

`stroke_depth` hält an, wo kein gerades Stück eine Tiefe hat; hier ein Stück der Breite 0, das den Strahl nicht trifft:

```pycon
>>> stroke_depth([((1.0, 0.0, 0.0), (2.0, 0.0, 0.0), 0.0, 0.0)], CANVAS, (0.0, 0.0, -1.0))
Traceback (most recent call last):
    ...
NotModelled: tube-depth: ein Strich deckt einen Probepunkt, die Rechnung der Tiefe findet keinen Punkt
```

Läuft der Strahl parallel zu einem geraden Stück, ist P = AC − B² gleich 0 und die Gleichung für die Seite linear; ist auch Q gleich 0, hat sie keine Lösung:

```pycon
>>> roots(0.0, 2.0, -4.0), roots(0.0, 0.0, 1.0)
([1.0], [])
```

## Modell

```python
def roots(P, Q, R):
    """The t with P·t² + 2Q·t + R = 0."""
    if P == 0.0:
        return [] if Q == 0.0 else [f_div(-R, f_mul(2.0, Q))]
    disc = f_sub(f_mul(Q, Q), f_mul(P, R))
    if disc < 0.0:
        return []
    w = f_root(disc)
    return [f_div(f_sub(-Q, w), P), f_div(f_add(-Q, w), P)]


def piece_depth(piece, view, e):
    """The least depth of a point of the tube of a straight piece on the ray between near and far; None where there is none."""
    a, b, wa, wb = piece
    A, B, C, D, E, F = coefficients(piece, view.eye, e)
    at_near = ([clamp_to(f_div(-f_add(f_mul(B, view.near), D), A), 0.0, 1.0)] if A > 0.0 else [0.0, 1.0])
    if any(tube_gap(piece, view.eye, e, s, view.near) <= 0.0 for s in at_near):
        return view.near
    found = []
    for c, w in ((a, wa), (b, wb)):
        d, h = v_sub(c, view.eye), f_mul(w, 0.5)
        found += roots(C, -v_dot(d, e), f_sub(v_dot(d, d), f_mul(h, h)))
    if A > 0.0:
        for t in roots(f_sub(f_mul(A, C), f_mul(B, B)), f_sub(f_mul(A, E), f_mul(B, D)), f_sub(f_mul(A, F), f_mul(D, D))):
            if 0.0 <= f_div(-f_add(f_mul(B, t), D), A) <= 1.0:
                found.append(t)
    found = [t for t in found if view.near <= t <= view.far]
    return min(found) if found else None


def stroke_depth(pieces, view, e):
    """The depth of a stroke that covers the probe: the least of its pieces."""
    depths = [d for d in (piece_depth(piece, view, e) for piece in pieces) if d is not None]
    if not depths:
        not_modelled('tube-depth', 'ein Strich deckt einen Probepunkt, die Rechnung der Tiefe findet keinen Punkt')
    return min(depths)
```
