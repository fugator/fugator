---
type: rule
id: FINITE-14
title: "Der neutrale Wert"
status: decided
decisions:
  - "[[ADR-0162]]"
---
# FINITE-14 Der neutrale Wert

> Hat der Startwert dort nichts Endliches oder gibt es keinen Startwert, ist der Teil der neutrale Wert seines Typs.

Satz N5 zu W2 ([[ADR-0162]]). Der neutrale Wert ist der aus [[RASTER-44]], also 0 bei Zahlen, Vektoren und Farben. Platz 1 gibt es im Startwert nicht:

```fuga clean value=[9.0],[1.0],[2.0|0.0],[2.0|0.0]
(let [t (+ (prev t 0) 1)
      xs (if (= t 1) [1.0] [2.0 (/ 0.0 0.0)])]
  (prev xs [9.0]))
```

Der Startwert hat dort nichts Endliches:

```fuga clean value=[5.0|0.0],[2.0|0.0]
(let [xs [2.0 (/ 0.0 0.0)]]
  (prev xs [5.0 (/ 1.0 0.0)]))
```

Ein `every-when` hat keinen Startwert:

```fuga clean value=[1.0|NaN],[1.0|0.0]
(let [t (+ (prev t 0) 1)]
  (every-when (= t 1) [1.0 (/ 0.0 0.0)]))
```

```fuga clean value=[0.0|0.0],[0.0|0.0]
(let [v (vec2 (/ 0.0 0.0) 1.0)
      d (prev v (vec2 3.0 (/ 1.0 0.0)))]
  [d.x d.y])
```

## Modell

```python
def neutral_rest(held):
    """What a cell holds, with the neutral value for each part that was never finite."""
    return part_by_part(held, None, lambda part, _: part.neutral if isinstance(part, Unheld) else part)


GUARD['from'] = neutral_rest
```
