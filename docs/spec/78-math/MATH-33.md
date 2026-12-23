---
type: rule
id: MATH-33
title: "Die Richtung einer Ecke"
status: decided
decisions:
  - "[[ADR-0107]]"
---
# MATH-33 Die Richtung einer Ecke

> Zu einer Ecke E gibt h = `(hash seed E.x E.y)`, bei `noise3` mit `E.z` dahinter, die Richtung g, deren Komponente −1 ist, wenn ihr Bit von h gesetzt ist, und sonst 1: Bit 31 für x, Bit 30 für y, Bit 29 für z.

Satz N28 zu Karte 2 und P10, P11 ([[ADR-0107]]), mit der Antwort A der Karte 2. `hash` rechnet nach [[RAND-06]]; eine Ecke geht mit den 32 Bit ihrer Komponenten hinein, −0.0 wie 0.0. Jede Ecke bekommt so eine von vier Richtungen (±1, ±1), bei `noise3` von acht. Zur Ecke (1, 1) mit dem Seed 0 sind Bit 31 und Bit 30 gesetzt:

```pycon
>>> h = hash_of([0, 1.0, 1.0], None)
>>> h >> 31 & 1, h >> 30 & 1, direction([1.0, 1.0], 0)
(1, 1, [-1.0, -1.0])
```

```fuga clean value=true
(< (hash 0 1.0 1.0) 0)
```

Mit einem anderen Seed hat dieselbe Ecke eine andere Richtung ([[MATH-31]]):

```pycon
>>> direction([1.0, 1.0], 1)
[-1.0, 1.0]
```

## Modell

```python
def direction(e, seed):
    h = hash_of([seed] + e, None)
    return [-1.0 if h >> (31 - axis) & 1 else 1.0 for axis in range(len(e))]
```
