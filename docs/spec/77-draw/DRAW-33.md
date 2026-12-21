---
type: rule
id: DRAW-33
title: ":vertex"
status: decided
decisions:
  - "[[ADR-0094]]"
---
# DRAW-33 `:vertex`

> `:vertex` gibt den Eckpunkt mit seiner Lage in der Welt, die dann die Kamera abbildet; ohne `:vertex` bleibt er, wie er ist.

Satz N24, aus N17 von [[ADR-0092]] ([[ADR-0094]], P6). Ohne `:vertex` ist es wie mit `:vertex (fn [v i] v)`; mit `(* v 0.5)` liegt das Dreieck halb so groß um den Ursprung, in der Mitte des Bildes:

```pycon
>>> m = '(mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)])'
>>> weiss = ':fragment (fn [f i] (rgb 1.0 1.0 1.0))'
>>> picture(f'(draw {m} {weiss})', 2, 2) == picture(f'(draw {m} :vertex (fn [v i] v) {weiss})', 2, 2)
True
>>> picture(f'(draw {m} :vertex (fn [v i] (* v 0.5)) {weiss})', 4, 4)
'4x4[0.0;0.0;0.0;0.0|0.0;1.0;0.375;0.0|0.0;0.375;0.0;0.0|0.0;0.0;0.0;0.0]'
```

## Modell

```python
def placed_vertex(vertex, i, options, run, node):
    return slot_value(options, ':vertex', [vertex, i], run, node) if ':vertex' in options else vertex
```
