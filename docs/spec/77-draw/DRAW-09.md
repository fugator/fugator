---
type: rule
id: DRAW-09
title: "Die Punkte eines Bezier-Stücks"
status: decided
decisions:
  - "[[ADR-0094]]"
---
# DRAW-09 Die Punkte eines Bezier-Stücks

> Ein Stück aus den Ankern a und d und den Griffen b und c geht durch die Punkte (1 − t)³·a + 3(1 − t)²t·b + 3(1 − t)t²·c + t³·d für t von 0 bis 1.

Satz N52 ([[ADR-0094]], F15). Das Modell rechnet die vier Summanden in ihrer Folge, jede Potenz als Produkt von links (P9). Der Bogen mit den Ankern (−1, −1) und (1, −1) und den Griffen (−1, 1) und (1, 1) hat bei t = 1/2 seinen höchsten Punkt (0, 0.5): 1/8·(−1) + 3/8·(−1) + 3/8·1 + 1/8·1 = 0 in x und 1/8·(−1) + 3/8·1 + 3/8·1 + 1/8·(−1) = 0.5 in y. Die Griffe erreicht er nicht:

```pycon
>>> bogen = [Vector((-1.0, -1.0)), Vector((-1.0, 1.0)), Vector((1.0, 1.0)), Vector((1.0, -1.0))]
>>> [show_value(point_on(bogen, t)) for t in (0.0, 0.25, 0.5, 1.0)]
['(-1.0 -1.0)', '(-0.6875 0.125)', '(0.0 0.5)', '(1.0 -1.0)']
```

Als Strich mit Breite 0.25 auf 8 × 8: Er beginnt unten links, steigt bis knapp unter die Mitte des oberen Rands und endet unten rechts:

```pycon
>>> picture('''(defrecord Spur (curve (Curve Vec2)) (width Float) (color Color))
... (draw-strokes [(Spur :curve (curve [(vec2 -1.0 -1.0) (vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 1.0 -1.0)]) :width 0.25 :color (rgb 1.0 1.0 1.0))])''', 8, 8)
'8x8[0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0|0.0;0.0;0.125;0.5;0.5;0.125;0.0;0.0|0.0;0.4375;0.9375;0.5625;0.5625;0.9375;0.4375;0.0|0.3125;0.8125;0.0625;0.0;0.0;0.0625;0.8125;0.3125|0.875;0.25;0.0;0.0;0.0;0.0;0.25;0.875|0.875;0.0;0.0;0.0;0.0;0.0;0.0;0.875|0.625;0.0;0.0;0.0;0.0;0.0;0.0;0.625|0.5;0.0;0.0;0.0;0.0;0.0;0.0;0.5]'
```

## Modell

```python
def weights(t):
    """(1 − t)³, 3(1 − t)²t, 3(1 − t)t² and t³, each power a product from the left (P9)."""
    m = f_sub(1.0, t)
    return (f_mul(f_mul(m, m), m), f_mul(f_mul(3.0, f_mul(m, m)), t), f_mul(f_mul(3.0, m), f_mul(t, t)), f_mul(f_mul(t, t), t))


def weighted(ws, values):
    """The sum of w·value over the four, in their order; for a vector or a colour component by component."""
    if isinstance(values[0], (Vector, Color)):
        return like(values[0], [weighted(ws, [components(v)[k] for v in values]) for k in range(len(components(values[0])))])
    s = f_mul(ws[0], values[0])
    for w, v in zip(ws[1:], values[1:]):
        s = f_add(s, f_mul(w, v))
    return s
```
