---
type: rule
id: NATIVE-16
title: "Ein Swap, der die Zeit ändert"
status: decided
implementation: "kein eigener Code: Der Swap findet die Zelle ([[SWAP-18]], [[SWAP-19]]), und `step_delay` ([[NATIVE-06]]) rechnet mit dem, was in ihr steht"
decisions:
  - "[[ADR-0131]]"
---
# NATIVE-16 Ein Swap, der die Zeit ändert

> Ändert ein Swap m oder ohne `:max` t, rechnet `delay` mit den Werten weiter, die es hält.

Satz N16 zu P6 ([[ADR-0131]]). Neu beginnen wäre einfacher, aber dann verlöre jede Änderung an der Zahl das ganze Echo. Von drei Ticks auf sechs steht der Wert drei Ticks lang, bis genug da ist ([[NATIVE-15]]); von sechs auf drei springt er vor:

```fuga clean value=1,1,1,1,1,1,1,2,6,7,8,9
(let [t (+ (prev t 0) 1)
      d (delay t 0.1)]
  d)
;; === swap 8
(let [t (+ (prev t 0) 1)
      d (delay t 0.05)]
  d)
```

Dasselbe, wenn `:max` dazukommt oder geht:

```fuga clean value=1,1,1,1,2,3,4,5,6,7
(let [t (+ (prev t 0) 1)
      d (delay t 0.05)]
  d)
;; === swap 6
(let [t (+ (prev t 0) 1)
      d (delay t 0.05 :max 0.2)]
  d)
```
