---
type: rule
id: NATIVE-15
title: "Wie weit es zurückreicht"
status: decided
implementation: "`step_delay` in [[NATIVE-06]]"
decisions:
  - "[[ADR-0131]]"
---
# NATIVE-15 Wie weit es zurückreicht

> `delay` hält die Werte bis zu der Aktivierung, deren Alter m am nächsten ist, ohne `:max` t.

Satz N15 zu P6 ([[ADR-0131]]); m ist die Zahl hinter `:max`. Ältere Werte könnte `delay` nie mehr geben. Man sieht es, wenn ein Swap die Zeit länger macht: Nach acht Ticks mit 0.05 hält es die Werte 5 bis 8, und länger zurück geht es erst, wenn neue dazugekommen sind ([[NATIVE-16]]):

```fuga clean value=1,1,1,1,2,3,4,5,5,5,5,6,7,8,9
(let [t (+ (prev t 0) 1)
      d (delay t 0.05)]
  d)
;; === swap 8
(let [t (+ (prev t 0) 1)
      d (delay t 0.1)]
  d)
```

Mit `:max 0.1` hält es dagegen schon vorher so viel, wie es nachher braucht:

```fuga clean value=1,1,1,1,2,3,4,5,3,4,5,6
(let [t (+ (prev t 0) 1)
      d (delay t 0.05 :max 0.1)]
  d)
;; === swap 8
(let [t (+ (prev t 0) 1)
      d (delay t 0.1 :max 0.1)]
  d)
```
