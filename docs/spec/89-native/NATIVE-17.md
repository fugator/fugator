---
type: rule
id: NATIVE-17
title: "Kein Verlust"
status: decided
implementation: "kein eigener Code: Der Swap legt die ganze Zelle in den neuen Lauf, und dessen nächster Tick kürzt sie ([[NATIVE-15]])"
decisions:
  - "[[ADR-0131]]"
---
# NATIVE-17 Kein Verlust

> Was `delay` dabei nicht mehr hält, ist kein Verlust.

Satz N17 zu P6 ([[ADR-0131]]). „Dabei“ ist der Swap aus [[NATIVE-16]]. E17 Regel 9 verlangt eine Bestätigung für das, was verliert, etwa einen kleineren Pool ([[SWAP-29]]); hier braucht es keine, denn was wegfällt, könnte das neue Programm nie mehr lesen. Der Swap gilt ohne `confirm`:

```fuga clean value=1,1,1,1,1,1,1,8,9,10
(let [t (+ (prev t 0) 1)
      d (delay t 0.1)]
  d)
;; === swap 7
(let [t (+ (prev t 0) 1)
      d (delay t 0.0)]
  d)
```

Fällt das ganze `delay` weg, ist sein Zustand verloren wie der jeder Zelle, und ohne `confirm` lehnt der Swap ab ([[SWAP-12]]):

```fuga clean value=1,1,1,1,2,3
(let [t (+ (prev t 0) 1)
      d (delay t 0.05)]
  d)
;; === swap 3
(let [t (+ (prev t 0) 1)
      d (+ t 0)]
  d)
```
