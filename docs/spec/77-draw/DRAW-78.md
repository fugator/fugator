---
type: rule
id: DRAW-78
title: "Teilen am größten Abstand"
status: decided
decisions:
  - "[[ADR-0094]]"
---
# DRAW-78 Teilen am größten Abstand

> Ist ein Eckpunkt des Abschnitts weiter als `e` von B(u) entfernt, teilt der erste mit dem größten Abstand den Abschnitt, und beide Teile werden so gefittet, der vordere zuerst.

Satz N64 aus dem Nachtrag vom 19.12.2026, 13:41 UTC ([[ADR-0094]]). Die Welle aus [[DRAW-76]] mit der Toleranz 0.05: drei Stücke mit den Ankern (0, 0), (1, 1), (3, −1) und (4, 0). In welchen Schritten das Modell in `Float` rechnet, sagt [[ADR-0094]], P22 Nr. 11. Jeder Teilungspunkt ist ein Anker, den sich zwei Stücke teilen:

```pycon
>>> k = run_ticks(read('(fit-curve [(vec2 0.0 0.0) (vec2 1.0 1.0) (vec2 2.0 0.0) (vec2 3.0 -1.0) (vec2 4.0 0.0)] :tolerance 0.05)'), 1, ())[0][0]
>>> [show_value(v) for v in k.vertices[::3]]
['(0.0 0.0)', '(1.0 1.0)', '(3.0 -1.0)', '(4.0 0.0)']
```

Jeder Eckpunkt liegt danach höchstens `e` vom Stück entfernt, an seinem u; die Endpunkte eines Abschnitts liegen auf dem Stück, denn B(0) und B(1) sind die Anker.

## Modell

```python
def farthest(piece, places, us):
    """(distance, index) of the first vertex between the ends with the greatest distance from B(u); None without one."""
    best = None
    for k in range(1, len(places) - 1):
        gap = v_sub(weighted(weights(us[k]), [Vector(c) for c in piece]).components, places[k])
        dist = f_root(v_dot(gap, gap))
        if best is None or dist > best[0]:
            best = (dist, k)
    return best
```
