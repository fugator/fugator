---
type: rule
id: DRAW-15
title: "Ein Bezier-Stück als 16 gerade Stücke"
status: decided
decisions:
  - "[[ADR-0094]]"
---
# DRAW-15 Ein Bezier-Stück als 16 gerade Stücke

> Für Deckung, Länge, `:grow`, `:offset` und `.u` ist ein Bezier-Stück die Folge der 16 geraden Stücke zwischen seinen Punkten bei t = 0, 1/16, 2/16, …, 1.

Satz N56 ([[ADR-0094]], P17). Den kleinsten Abstand eines Strahls von einem kubischen Stück gibt keine Formel; 16 gerade Stücke weichen bei einem Stück, das ein Zehntel der Bildhöhe spannt, um weniger als einen Pixel ab. Zwei Stücke geben 33 Punkte: Das zweite beginnt, wo das erste endet.

```pycon
>>> k = [Vector((float(x), 0.0)) for x in range(7)]
>>> punkte = straight(k)
>>> len(punkte), show_value(punkte[16]), show_value(punkte[17])
(33, '(3.0 0.0)', '(3.1875 0.0)')
```

Ein gerades Stück mit den Griffen auf den Ankern: Die 16 Stücke liegen auf der Geraden, aber nicht gleich lang, denn t läuft am Anfang und am Ende langsamer. Gezählt wird die Länge, nicht t ([[DRAW-60]]):

```pycon
>>> gerade = straight([Vector((0.0, 0.0)), Vector((0.0, 0.0)), Vector((16.0, 0.0)), Vector((16.0, 0.0))])
>>> [show_value(p) for p in gerade[:3]], show_value(gerade[8])
(['(0.0 0.0)', '(0.1796875 0.0)', '(0.6875 0.0)'], '(8.0 0.0)')
```

## Modell

```python
def straight(vertices):
    """The points of a curve at t = 0, 1/16, …, 1 of each piece, one after the other; a piece begins where the one
    before ends, and that point stands once."""
    points = []
    for k, piece in enumerate(bezier_pieces(vertices)):
        points += [point_on(piece, j / 16) for j in range(0 if k == 0 else 1, 17)]
    return points
```
