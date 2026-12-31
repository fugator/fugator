---
type: rule
id: MODEL-17
title: "Die Ruhelage"
status: decided
decisions:
  - "[[ADR-0200]]"
---
# MODEL-17 Die Ruhelage

> `rest` ist die Lage des Gelenks in seinem `parent`, ohne `parent` im Raum des Modells, so wie die Datei es ohne Bewegung hinstellt, mit einem `rot`, dessen `w` nicht unter 0 liegt.

Satz N17 ([[ADR-0200]]). Eine Drehung hat zwei Schreibweisen, q und −q; für die Ruhelage gilt die mit dem `w`, das nicht unter 0 liegt. Damit kommt dieselbe Datei auf jedem Rechner gleich an:

```pycon
>>> upright((-0.5, 0.5, 0.0, 0.0)), upright((0.5, 0.5, 0.0, 0.0)), upright((0.0, 0.0, 1.0, 0.0))
((0.5, -0.5, -0.0, -0.0), (0.5, 0.5, 0.0, 0.0), (0.0, 0.0, 1.0, 0.0))
```

## Modell

```python
def upright(q):
    return tuple(-x for x in q) if q[0] < 0.0 else q
```
