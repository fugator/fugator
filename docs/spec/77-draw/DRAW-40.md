---
type: rule
id: DRAW-40
title: "16 Probepunkte"
status: decided
decisions:
  - "[[ADR-0094]]"
---
# DRAW-40 16 Probepunkte

> Ein Texel hat 16 Probepunkte, in vier Reihen zu vier, jeder in der Mitte seines Sechzehntels.

Satz N27 ([[ADR-0094]], Karte K2, „A: Ja, 16 Probepunkte“). Im Raum des Ziels, x nach rechts und y nach unten, Reihe für Reihe; danach die Mitte des Texels, die ein Feld aus `Int`, `Bool` oder einem Enum braucht ([[DRAW-44]]):

```pycon
>>> probe_points(0, 0, (1, 1))[:5], probe_points(0, 0, (1, 1))[MIDDLE]
([(0.125, 0.125), (0.375, 0.125), (0.625, 0.125), (0.875, 0.125), (0.125, 0.375)], (0.5, 0.5))
>>> probe_points(1, 0, (2, 2))[0]
(0.5625, 0.0625)
```

Eine Kante durch die Mitte eines Texels deckt 8 der 16: Auf 4 × 2 Texeln ist ein Texel eine Einheit breit, und das Rechteck von x = −2.5 bis −0.5 endet in der Mitte des zweiten Texels:

```pycon
>>> picture('''(draw (mesh [(vec2 -2.5 1.0) (vec2 -0.5 1.0) (vec2 -2.5 -1.0) (vec2 -0.5 1.0) (vec2 -0.5 -1.0) (vec2 -2.5 -1.0)])
...   :fragment (fn [f i] (rgb 1.0 1.0 1.0)))''', 4, 2)
'4x2[1.0;0.5;0.0;0.0|1.0;0.5;0.0;0.0]'
```

## Modell

```python
def probe_points(col, row, size):
    """The 16 probes of the texel at (col, row) in the space of the target, row by row, then its middle."""
    B, H = size
    return ([(f_div(col + (a + 0.5) / 4, float(B)), f_div(row + (b + 0.5) / 4, float(H))) for b in range(4) for a in range(4)]
            + [middle_of(col, row, size)])


def middle_of(col, row, size):
    return f_div(col + 0.5, float(size[0])), f_div(row + 0.5, float(size[1]))
```
