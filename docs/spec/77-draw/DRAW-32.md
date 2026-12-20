---
type: rule
id: DRAW-32
title: "Die Slots von draw"
status: decided
decisions:
  - "[[ADR-0094]]"
---
# DRAW-32 Die Slots von `draw`

> `draw` hat die Slots `:vertex (fn [v i] …)` je Eckpunkt und `:fragment (fn [f i] …)` je Pixel.

Satz N23, aus N16 von [[ADR-0092]] ([[ADR-0094]], P6). `:vertex` gibt für einen Eckpunkt und die Instanz einen Eckpunkt desselben Typs ([[DRAW-33]]); `:fragment` gibt für `f`, einen Eckpunkt mit gemischten Feldern, und die Instanz den Wert eines Pixels ([[DRAW-35]], [[DRAW-37]]). Was nicht passt, ist ein Fehler der Typen:

```fuga finding=E-TYP-09@1 size=2x2
(draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :vertex (fn [v i] 1.0) :fragment (fn [f i] (rgb 1.0 1.0 1.0)))
```

```fuga finding=E-TYP-09@1 size=2x2
(draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :fragment (fn [f] (rgb 1.0 1.0 1.0)))
```

```fuga clean size=2x2
(let [b (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :vertex (fn [v i] (* v 0.5)) :fragment (fn [f i] (rgb f.x f.y 0.0)))]
  (size-of b))
```

## Modell

```python
SLOTS['draw'] = {':vertex': 'vertex', ':fragment': 'pixel'}


def type_slots(typed, vertex, instance, value, node, t):
    """:vertex gives a vertex for a vertex and the instance; :fragment gives the value of a pixel for f, a vertex, and
    the instance; without :fragment the value is f.color (DRAW-39)."""
    if ':vertex' in typed:
        t.expect(fn_type([vertex, instance], vertex), typed[':vertex'], node.line, ':vertex von draw')
    if ':fragment' in typed:
        t.expect(fn_type([vertex, instance], value), typed[':fragment'], node.line, ':fragment von draw')
    else:
        t.expect(value, field_type_of(vertex, 'color', node, t), node.line, 'f.color, der Wert ohne :fragment')
```
