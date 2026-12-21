---
type: rule
id: DRAW-34
title: ":fragment je Texel"
status: decided
decisions:
  - "[[ADR-0094]]"
---
# DRAW-34 `:fragment` je Texel

> `:fragment` rechnet einmal je Texel, für den Strahl durch dessen Mitte.

Satz N25a ([[ADR-0094]], P5). Ein Quadrat aus zwei Dreiecken über das ganze Ziel von 2 × 1 Texeln, Rot nach der Lage in x: Jedes Texel hat in allen 16 Probepunkten den Wert aus seiner Mitte, x = −1 und x = 1, also Rot 0.25 und 0.75, nicht den Mittelwert über das Texel:

```pycon
>>> picture('''(draw (mesh [(vec2 -2.0 1.0) (vec2 2.0 1.0) (vec2 -2.0 -1.0) (vec2 2.0 1.0) (vec2 2.0 -1.0) (vec2 -2.0 -1.0)])
...   :blend :replace :fragment (fn [f i] (rgb (* 0.25 (+ f.x 2.0)) 0.0 0.0)))''', 2, 1, 'r')
'2x1[0.25;0.75]'
```

## Modell

```python
def triangle_value(vertices, corners, normal, i, view, canvas, options, run, node):
    """The value of a triangle in a texel: :fragment for f at the ray through its middle (DRAW-35), without :fragment
    f.color (DRAW-39)."""
    def value(col, row):
        x, y = middle_of(col, row, canvas.size)
        f = mixed_vertex(vertices, corners, normal, view, ray(view, x, y, canvas.aspect))
        return slot_value(options, ':fragment', [f, i], run, node) if ':fragment' in options else dict(f.fields)['color']
    return value
```
