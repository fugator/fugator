---
type: rule
id: STATES-11
title: "Ein Wechsel"
status: decided
decisions:
  - "[[ADR-0145]]"
implementation: "`Tick.goes_on` in [[94-states]]"
---
# STATES-11 Ein Wechsel

> Trifft eine Zeile zu, gilt in demselben Tick ihr Ziel; in einem Tick wechselt der Zustand höchstens einmal.

S9 des Pakets ([[ADR-0145]], P2). Aus `(B)` ginge es in Tick 3 schon weiter; dort kommt er in Tick 4 an:

```fuga clean value=1,1,1,2,3
(defenum Z (A) (B) (C))
(let [n (+ (prev n -1) 1)]
  (match (states (A) ((A) (to (B) :when (>= n 3))) ((B) (to (C) :when (>= n 3))))
    ((A) 1) ((B) 2) ((C) 3)))
```
