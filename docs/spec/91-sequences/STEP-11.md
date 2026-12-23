---
type: rule
id: STEP-11
title: "Die Dauer gilt sofort"
status: decided
decisions:
  - "[[ADR-0134]]"
implementation: "`wait_on` in [[STEP-09]]"
---
# STEP-11 Die Dauer gilt sofort

> Die Zeit eines Warteschritts wird in jedem Tick gerechnet und gilt sofort.

S11 des Pakets ([[ADR-0134]], P5). In Tick 3 fällt die Zeit auf 0, und das Warten ist vorbei:

```fuga clean effects=-,-,-,1->p,-
(let [n (+ (prev n -1) 1)]
  (sequence (wait (if (< n 3) 1.0 0.0)) (send 1 -> p)))
```

Wird sie länger, wartet er länger, gezählt ab seinem Beginn:

```fuga clean effects=-,-,-,-,1->p,-
(let [n (+ (prev n -1) 1)]
  (sequence (wait (if (< n 1) 0.05 0.0666)) (send 1 -> p)))
```
