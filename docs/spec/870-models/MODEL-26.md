---
type: rule
id: MODEL-26
title: "Drehungen auf dem kürzeren Weg"
status: decided
decisions:
  - "[[ADR-0200]]"
---
# MODEL-26 Drehungen auf dem kürzeren Weg

> Die Drehung in der ersten Haltung hat mit der in `rest`, und die in jeder weiteren mit der davor, über alle vier Zahlen ein Skalarprodukt, das nicht unter 0 liegt.

Satz N26 ([[ADR-0200]]). Die Datei dreht ein Gelenk von (1, 0, 0, 0) nach (−0.92, 0, 0, −0.38), das sind 45° um z, nur mit umgekehrtem Vorzeichen geschrieben. Wer die Zahlen mischte, wie sie dastehen, drehte die Hand 315° in die andere Richtung:

```pycon
>>> same_way((1.0, 0.0, 0.0, 0.0), [(-0.92, 0.0, 0.0, -0.38), (-0.7, 0.0, 0.0, -0.7), (0.0, 0.0, 0.0, -1.0)])
[(0.92, -0.0, -0.0, 0.38), (0.7, -0.0, -0.0, 0.7), (-0.0, -0.0, -0.0, 1.0)]
```

## Modell

```python
def same_way(rest, rotations):
    """The rotations of a joint in the poses of a motion, as they arrive."""
    out = [rest]
    for q in rotations:
        out.append(tuple(-x for x in q) if sum(a * b for a, b in zip(out[-1], q)) < 0.0 else q)
    return out[1:]
```
