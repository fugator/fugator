---
type: rule
id: POSE-19
title: "Die Stelle des Treffers"
status: decided
decisions:
  - "[[ADR-0105]]"
---
# POSE-19 Die Stelle des Treffers

> `h.pos` sind x und y von `(place (invert e) q)`.

Satz N17 ([[ADR-0105]], F5). Die Stelle in den Einheiten des Bilds: Mit der Größe 2 ist derselbe Punkt am Display halb so weit draußen, und er rückt doppelt so weit, wenn die Ebene doppelt so weit weg steht:

```pycon
>>> [first_value(f'(match (project (vec2 0.5 0.25) {e}) ((Some h) h.pos) (_ (vec2 0.0 0.0)))') for e in ('(pose :scale 2.0)', '(pose :pos (vec3 0.0 0.0 -8.0))', '(pose :pos (vec3 0.0 0.0 -8.0) :scale 2.0)')]
['(0.25 0.125)', '(1.0 0.5)', '(0.5 0.25)']
```

## Modell

```python
def hit_pos(e, q):
    return Vector(at_pose(inverted(e), q)[:2])
```
