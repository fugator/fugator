---
type: rule
id: EACH-28
title: "Gleiche Schlüssel: eigener Zustand nach dem Rang"
status: decided
decisions:
  - "[[ADR-0052]]"
---
# EACH-28 Gleiche Schlüssel: eigener Zustand nach dem Rang

> Haben mehrere Elemente denselben Schlüssel, hat jedes einen eigenen Zustand nach seinem Rang unter den Gleichen: das erste den des Schlüssels, das zweite den des zweiten Elements mit diesem Schlüssel, und so fort.

Satz N3 zu F2, Antwort A ([[ADR-0052]]): „eigener Zustand nach Rang“. Drei Elemente mit dem Schlüssel 5 haben drei Zähler. In Tick 3 sind es nur zwei; der Zustand des dritten endet, und in Tick 4 beginnt er neu:

```fuga clean value=[1|1|1],[2|2|2],[3|3],[4|4|1]
(let [t (+ (prev t -1) 1)]
  (for-each [x (if (= t 2) [5 5] [5 5 5]) :key x]
    (let [n (+ (prev n 0) 1)] n)))
```

Es zählt der Rang, nicht welches Element es war: Fällt das erste von zweien weg, bekommt das übrige den Zustand des ersten.

```fuga clean value=[1|1],[2],[3]
(let [t (+ (prev t -1) 1)]
  (for-each [x (if (< t 1) [5 5] [5]) :key x]
    (let [n (+ (prev n 0) 1)] n)))
```

## Modell

```python
def ranked(keys):
    """The rank of each element among the elements with its key: 0 for the first, 1 for the second, and so on."""
    return [keys[:i].count(k) for i, k in enumerate(keys)]
```
