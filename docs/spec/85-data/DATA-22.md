---
type: rule
id: DATA-22
title: "NaN beim Sortieren"
status: decided
decisions:
  - "[[ADR-0112]]"
implementation: "kein Schlüssel im Modell ist NaN (Kasten `non-finite` in [[20-expressions]]); `sorted_by` in [[DATA-20]] ordnet die übrigen"
---
# DATA-22 NaN beim Sortieren

> Für `sort-by` steht NaN hinter jeder anderen `Float`, auch in einem Teil des Schlüssels.

Satz N40 zu P10 ([[ADR-0112]]): `<` ist mit NaN immer falsch ([[NUM-18]]); ohne den Satz hinge die Reihenfolge davon ab, wie sortiert wird. Auch `(- NaN)` ist NaN, also steht in 31 eine Zone mit kaputter Summe am Ende und nie an der Spitze. NaN bildet das Modell nicht und hält vorher an (Kasten `non-finite` in [[20-expressions]]):

```fuga clean open=non-finite
(let [null (- 1.0 1.0)] (sort-by [1.0 (/ null null) 0.5] (fn [x] x)))
```

```fuga clean value=[0.5|1.0]
(sort-by [1.0 0.5] (fn [x] x))
```
