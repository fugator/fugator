---
type: rule
id: DRAW-52
title: "Ein Strich ist eine Röhre"
status: decided
decisions:
  - "[[ADR-0094]]"
---
# DRAW-52 Ein Strich ist eine Röhre

> Ein Strich ist eine Röhre: die Punkte der Welt, deren Abstand von einem Punkt seiner Kurve höchstens die halbe Breite des Strichs an diesem Punkt ist.

Satz N36a, aus N27 von [[ADR-0092]] ([[ADR-0094]], Karte K1 von [[ADR-0092]], „3D-Welt mit Kamera“, P18). Die Röhre ist die Vereinigung der Kugeln um die Punkte der Kurve, jede mit der halben Breite dort als Halbmesser. Für die Rechnung ist die Kurve die Folge ihrer geraden Stücke ([[DRAW-15]]), und auf einem geraden Stück von a nach b mit den Breiten w_a und w_b ändert sich die Breite linear (P18). In welchen Schritten das Modell in `Float` rechnet, sagt [[ADR-0094]], P22 Nr. 4. Ein Punkt q liegt in der Kugel um den Punkt bei s, wenn |a + s·(b − a) − q|² − ((w_a + s·(w_b − w_a))/2)² höchstens 0 ist:

```pycon
>>> stueck = ((0.0, 0.0, 0.0), (2.0, 0.0, 0.0), 1.0, 1.0)
>>> [tube_gap(stueck, (1.0, y, 0.0), (0.0, 0.0, 1.0), 0.5, 0.0) for y in (0.0, 0.5, 0.75)]
[-0.25, 0.0, 0.3125]
```

Ein Punkt eines Strichs erscheint deshalb rund, und ein Strich ist an seinen Enden rund. Ein Strich aus einem einzigen Punkt, `(curve [p p p p])`, mit der Breite 1.0 auf 4 × 4: ein Kreis mit dem Halbmesser eines Texels um die Mitte.

```pycon
>>> picture('''(defrecord Spur (curve (Curve Vec2)) (width Float) (color Color))
... (let [p (vec2 0.0 0.0)] (draw-strokes [(Spur :curve (curve [p p p p]) :width 1.0 :color (rgb 1.0 1.0 1.0))]))''', 4, 4)
'4x4[0.0;0.0;0.0;0.0|0.0;0.8125;0.8125;0.0|0.0;0.8125;0.8125;0.0|0.0;0.0;0.0;0.0]'
```

## Modell

`tube_gap` ist die Größe aus P9 für einen Punkt eye + t·e des Strahls: höchstens 0, wo er in der Kugel um den Punkt bei s des geraden Stücks liegt. Als Funktion von s und t ist sie A·s² + 2B·s·t + C·t² + 2D·s + 2E·t + F mit den Zahlen von `coefficients`.

```python
def on_line(a, b, s):
    """The point a + s·(b − a)."""
    return v_add(a, v_mul(v_sub(b, a), s))


def tube_gap(piece, eye, e, s, t):
    """|a + s·(b − a) − eye − t·e|² − ((w_a + s·(w_b − w_a))/2)² for the straight piece (a, b, w_a, w_b) (P9, P18)."""
    a, b, wa, wb = piece
    p = v_sub(v_sub(on_line(a, b, s), eye), v_mul(e, t))
    h = f_mul(f_add(wa, f_mul(f_sub(wb, wa), s)), 0.5)
    return f_sub(v_dot(p, p), f_mul(h, h))


def coefficients(piece, eye, e):
    """A to F of the gap as a function of s and t: with d = a − eye, u = b − a, h = w_a/2 and dh = (w_b − w_a)/2,
    A = u·u − dh², B = −u·e, C = e·e, D = d·u − h·dh, E = −d·e, F = d·d − h²."""
    a, b, wa, wb = piece
    d, u = v_sub(a, eye), v_sub(b, a)
    h, dh = f_mul(wa, 0.5), f_mul(f_sub(wb, wa), 0.5)
    return (f_sub(v_dot(u, u), f_mul(dh, dh)), -v_dot(u, e), v_dot(e, e), f_sub(v_dot(d, u), f_mul(h, dh)),
            -v_dot(d, e), f_sub(v_dot(d, d), f_mul(h, h)))
```
