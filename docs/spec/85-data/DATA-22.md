---
type: rule
id: DATA-22
title: "NaN beim Sortieren"
status: decided
decisions:
  - "[[ADR-0112]]"
---
# DATA-22 NaN beim Sortieren

> Für `sort-by` steht NaN hinter jeder anderen `Float`, auch in einem Teil des Schlüssels.

Satz N40 zu P10 ([[ADR-0112]]): `<` ist mit NaN immer falsch ([[NUM-18]]); ohne den Satz hinge die Reihenfolge davon ab, wie sortiert wird. Auch `(- NaN)` ist NaN, also steht in 31 eine Zone mit kaputter Summe am Ende und nie an der Spitze.

```fuga clean value=[0.5|1.0|NaN]
(let [null (- 1.0 1.0)] (sort-by [1.0 (/ null null) 0.5] (fn [x] x)))
```

Auch hinter Unendlich:

```fuga clean value=[-inf|1.0|inf|NaN|NaN]
(let [null 0.0 nan (/ null null) u (/ 1.0 null)] (sort-by [nan u 1.0 nan (- u)] (fn [x] x)))
```

In einem Teil des Schlüssels ebenso; zwei NaN sind dort gleich weit hinten, und der nächste Teil entscheidet:

```fuga clean value=[3|2|1]
(let [nan (/ 0.0 0.0)]
  (sort-by [1 2 3] (fn [i] (pair (if (< i 3) nan 7.0) (- i)))))
```

```fuga clean value=[2|1]
(defrecord Rang (punkte Float) (nr Int))
(derive Ord Rang)
(sort-by [1 2] (fn [i] (Rang :punkte (if (= i 1) (/ 0.0 0.0) 5.0) :nr i)))
```

```fuga clean value=[0.5|1.0]
(sort-by [1.0 0.5] (fn [x] x))
```

## Modell

```python
def before(a, b):
    """The order of sort-by: < (IFACE-23), with NaN behind every other Float."""
    parts = parts_in_order(a, b)
    if parts is not None:
        return first_differing(*parts, before)
    return is_less(a, b) or is_nan(b) and not is_nan(a)
```
