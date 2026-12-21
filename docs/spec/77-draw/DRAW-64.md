---
type: rule
id: DRAW-64
title: ":offset an einer Kurve aus Vec3"
status: decided
diagnostic: E-ZEICHNEN-06
decisions:
  - "[[ADR-0094]]"
---
# DRAW-64 `:offset` an einer Kurve aus `Vec3`

> `:offset` an einer Kurve mit Eckpunkten aus `Vec3` ist `E-ZEICHNEN-06`.

Satz N45 ([[ADR-0094]], P8). Eine Kurve im Raum hat keine Ebene, in der ihre Normale eindeutig wäre. Auch mit Eckpunkten, deren Feld `pos` ein `Vec3` ist:

```fuga finding=E-ZEICHNEN-06@2 size=2x2
(defrecord Spur3 (curve (Curve Vec3)) (width Float) (color Color))
(draw-strokes [(Spur3 :curve (curve (list Vec3)) :width 1.0 :color (rgb 1.0 1.0 1.0))] :offset (fn [s p u] 0.1))
```

```fuga finding=E-ZEICHNEN-06@3 size=2x2
(defrecord Punkt (pos Vec3))
(defrecord Spur3 (curve (Curve Punkt)) (width Float) (color Color))
(draw-strokes [(Spur3 :curve (curve (list Punkt)) :width 1.0 :color (rgb 1.0 1.0 1.0))] :offset (fn [s p u] 0.1))
```

```fuga clean size=2x2
(defrecord Spur (curve (Curve Vec2)) (width Float) (color Color))
(draw-strokes [(Spur :curve (curve (list Vec2)) :width 1.0 :color (rgb 1.0 1.0 1.0))] :offset (fn [s p u] 0.1))
```

## Modell

```python
@rule('DRAW-64')
def offset_in_space(facts):
    t = typing(facts)
    for node, element, vertex in facts.notes.get('strokes', []):
        if ':offset' in call_parts(node)[1] and place_type(vertex, t) == VEC3:
            yield Finding('E-ZEICHNEN-06', node.line, ':offset an einer Kurve aus Vec3: ihre Normale liegt in keiner Ebene')


def place_type(vertex, t):
    """The type of the place of a vertex: itself, or its field pos."""
    whole = seen(vertex, t)
    return seen(t.facts.notes['fields'][whole.name].get('pos', ANY), t) if is_record(whole, t) else whole
```
