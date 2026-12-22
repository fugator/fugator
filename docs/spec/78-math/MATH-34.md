---
type: rule
id: MATH-34
title: "Der Wert einer Ecke"
status: decided
decisions:
  - "[[ADR-0107]]"
---
# MATH-34 Der Wert einer Ecke

> Der Wert einer Ecke E ist die Summe von g·d über die Komponenten, mit d = f − (E − `(floor p)`), von x an addiert, jede Summe gerundet.

Satz N29 zu Karte 2 und P10 ([[ADR-0107]]), mit der Antwort A der Karte 2. d ist der Abstand von `p` zur Ecke; g·d wechselt nur das Vorzeichen und ist genau, gerundet wird die Summe. In der Mitte der Zelle (0, 0) zeigt die Ecke (1, 1) zur Mitte, und ihr Wert ist 1:

```pycon
>>> corner_value([1.0, 1.0], [0.0, 0.0], [0.5, 0.5], 0)
1.0
>>> corner_value([0.0, 0.0], [0.0, 0.0], [0.5, 0.5], 0)
0.0
```

An einem Gitterpunkt ist d der Ecke `p` selbst null, und ihr Wert 0 ([[MATH-32]]).

## Modell

```python
def corner_value(e, lows, f, seed):
    g = direction(e, seed)
    d = [f_minus(fc, f_minus(ec, low)) for fc, ec, low in zip(f, e, lows)]
    total = f_times(g[0], d[0])
    for gc, dc in zip(g[1:], d[1:]):
        total = f_plus(total, f_times(gc, dc))
    return total
```
