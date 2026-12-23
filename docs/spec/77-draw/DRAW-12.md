---
type: rule
id: DRAW-12
title: "Felder entlang eines Stücks"
status: decided
decisions:
  - "[[ADR-0094]]"
---
# DRAW-12 Felder entlang eines Stücks

> Felder des Eckpunkts aus `Float`, Vektoren und `Color` gehen entlang eines Stücks nach der Formel von N52.

Satz N54a ([[ADR-0094]], F16); N52 ist [[DRAW-09]]. Vektoren sind hier `Vec2` und `Vec3`, aus `Float`. Weil die vier Gewichte nie negativ sind und zusammen 1 ergeben, bleibt eine Breite zwischen den Breiten ihrer Eckpunkte. Das gerade Stück mit den Breiten 1.0, 1.0, 3.0 und 3.0 hat bei t = 1/2 die Lage (0, 0) und die Breite 1/8·1 + 3/8·1 + 3/8·3 + 1/8·3 = 2:

```pycon
>>> stueck = [Record('Breit', (('pos', Vector((x, 0.0))), ('width', w))) for x, w in ((-3.5, 1.0), (-3.5, 1.0), (3.5, 3.0), (3.5, 3.0))]
>>> show_value(point_on(stueck, 0.5))
'(Breit :pos (0.0 0.0) :width 2.0)'
```

## Modell

```python
def point_on(piece, t):
    """The point of a piece at t: its Float, vector and Color fields by the formula of DRAW-09, the others from the
    anchor at its start (DRAW-13)."""
    ws = weights(t)
    start = piece[0]
    if isinstance(start, Record):
        return Record(start.name, tuple((name, weighted(ws, [dict(v.fields)[name] for v in piece]) if along(value) else value)
                                        for name, value in start.fields))
    return weighted(ws, list(piece))


def along(value):
    """A Float, a vector of Floats or a Color."""
    return isinstance(value, (float, Color)) or isinstance(value, Vector) and all(isinstance(c, float) for c in value.components)
```
