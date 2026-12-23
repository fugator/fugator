---
type: rule
id: STEP-08
title: "Mindestens ein Tick"
status: decided
decisions:
  - "[[ADR-0134]]"
implementation: "`wait_on` in [[STEP-09]]"
---
# STEP-08 Mindestens ein Tick

> Ein Warteschritt dauert mindestens einen Tick.

S8 des Pakets ([[ADR-0134]], P4). `(wait 0.0)` heißt „einen Tick warten“, eine negative Zeit auch:

```fuga clean effects=-,1->p,2->p,-
(sequence (wait 0.0) (send 1 -> p) (wait -1.0) (send 2 -> p))
```

Ein einziger Druck geht deshalb nicht durch zwei Warteschritte hintereinander:

```fuga clean effects=-,1->p,-,-,2->p,-
(let [n (+ (prev n -1) 1)]
  (sequence
    (wait-for (or (= n 1) (= n 4))) (send 1 -> p)
    (wait-for (or (= n 1) (= n 4))) (send 2 -> p)))
```
