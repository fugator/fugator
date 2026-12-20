---
type: rule
id: DRAW-08
title: "Anker und Griffe"
status: decided
decisions:
  - "[[ADR-0094]]"
---
# DRAW-08 Anker und Griffe

> Die Eckpunkte einer Kurve wechseln als Anker und Griffe, A G G A G G A …, und je zwei Anker mit den zwei Griffen zwischen ihnen sind ein kubisches Bezier-Stück.

Satz N51 ([[ADR-0094]], F15). Eine Kurve aus n Stücken hat 3n + 1 Eckpunkte; sieben Eckpunkte sind zwei Stücke, die sich den vierten teilen:

```pycon
>>> bezier_pieces(['a', 'b', 'c', 'd', 'e', 'f', 'g'])
[('a', 'b', 'c', 'd'), ('d', 'e', 'f', 'g')]
```

Ein gerades Stück hat die Griffe auf den Ankern, `(curve [a a b b])`. Ein Strich aus ihm ist eine gerade Röhre von `a` bis `b` ([[DRAW-52]]); mit der Breite 1.0 auf 8 × 2 deckt der Strich von (−3.5, −0.5) bis (3.5, −0.5) die untere Zeile, an den runden Enden nicht ganz:

```pycon
>>> picture('''(defrecord Spur (curve (Curve Vec2)) (width Float) (color Color))
... (draw-strokes [(Spur :curve (curve [(vec2 -3.5 -0.5) (vec2 -3.5 -0.5) (vec2 3.5 -0.5) (vec2 3.5 -0.5)]) :width 1.0 :color (rgb 1.0 1.0 1.0))])''', 8, 2)
'8x2[0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0|0.9375;1.0;1.0;1.0;1.0;1.0;1.0;0.9375]'
```

## Modell

```python
def bezier_pieces(vertices):
    """The Bezier pieces of a curve: each two anchors with the two handles between them; what is left after the last
    full piece belongs to none (DRAW-11)."""
    return [tuple(vertices[i:i + 4]) for i in range(0, len(vertices) - 3, 3)]
```
