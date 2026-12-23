---
type: rule
id: POSE-04
title: "Eine Achse der Länge 0"
status: decided
decisions:
  - "[[ADR-0105]]"
---
# POSE-04 Eine Achse der Länge 0

> Hat die Achse die Länge 0, ist `(turn achse w)` die `Quat` (1, 0, 0, 0).

Satz N4 ([[ADR-0105]], P4). Die Drehung um nichts, wie eine Richtung der Länge 0 bei [[DRAW-82]] (0, 0, 0) ist; hier braucht `turn` weder `sin` noch `cos`, und das Modell hält nicht an. Die Länge ist die von `length` ([[LIB-37]]), in binary32 gerechnet: Eine Achse, deren Quadrat zu 0 rundet, hat die Länge 0.

```pycon
>>> first_value('(turn (vec3 0.0 0.0 0.0) 1.0)')
'(Quat :w 1.0 :x 0.0 :y 0.0 :z 0.0)'
>>> first_value('(turn (vec3 0.000000000000000000000000000001 0.0 0.0) 1.0)')
'(Quat :w 1.0 :x 0.0 :y 0.0 :z 0.0)'
```

```fuga clean value=1.0
(let [q (turn (vec3 0.0 0.0 0.0) 2.0)] q.w)
```

Eine kurze Achse ist eine Achse:

```fuga clean open=NR-77
(turn (vec3 0.0 0.0 0.001) 1.0)
```

## Modell

```python
def turn_about_nothing(axis):
    """The turn about an axis of length 0, (1, 0, 0, 0); None for any other axis."""
    return quat_value((1.0, 0.0, 0.0, 0.0)) if length(axis) == 0.0 else None
```
