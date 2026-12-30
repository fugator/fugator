---
type: rule
id: MODEL-22
title: "Wie viele Haltungen"
status: decided
decisions:
  - "[[ADR-0200]]"
---
# MODEL-22 Wie viele Haltungen

> Die Zahl der Haltungen ist die Länge der Bewegung durch `step`, zur nächsten ganzen Zahl gerundet, plus 1.

Satz N22 ([[ADR-0200]]). Gerundet wird, weil die Zeiten in der Datei schon gerundet sind: Eine Bewegung von 17/60 s soll ihre letzte Haltung nicht verlieren, nur weil 17/60 in der Datei ein wenig kleiner ist. Bei 3,6 Schritten sind es fünf, bei einem einzigen Schlüssel eine; genau in der Mitte wird aufgerundet:

```pycon
>>> [number_of_poses(s) for s in (0.05, 0.06, 0.0, 17 / 60 - 1e-7, 0.025, 18.0)]
[4, 5, 1, 18, 3, 1081]
```

## Modell

```python
def number_of_poses(length):
    return math.floor(length * 60 + 0.5) + 1
```
