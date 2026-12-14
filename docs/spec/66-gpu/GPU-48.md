---
type: rule
id: GPU-48
title: "Eine feste Obergrenze im GPU-Körper"
status: decided
source: "NE 6.6, Punkt 7"
decisions:
  - "[[ADR-0058]]"
implementation: "bounded_loops in [[GPU-43]]; was über die Grenze geht, schneidet bounded ab ([[COLL-12]])."
---
# GPU-48 Eine feste Obergrenze im GPU-Körper

> Eine Schleife in einem GPU-Körper braucht eine feste Obergrenze; hängt ihre Länge an Daten, wird sie darauf begrenzt (an NC, NM).

Der Satz aus NE 6.6, wörtlich ([[ADR-0058]], Z1.65). Die Beispiele stehen unter [[GPU-43]]:

```fuga finding=E-SCHLEIFE-02@2 size=2x1
(let [n 3]
  (generate (rel 1.0) (fn [p] (fold 0.0 (range n) (fn [a i] (+ a 1.0))))))
```
