---
type: rule
id: STEP-16
title: "Der Wert eines stay"
status: decided
decisions:
  - "[[ADR-0134]]"
implementation: "`wait_on` in [[STEP-09]]"
---
# STEP-16 Der Wert eines stay

> `k` rechnet in jedem Tick vom Beginn des `stay` bis vor den, in dem es endet, und ist dort der Wert des Ablaufs.

S16 des Pakets ([[ADR-0134]], Karte 1). Was in einem `stay` steht, ist lebendig wie überall:

```fuga clean value=0,1,2,9,9
(let [n (+ (prev n -1) 1)]
  (sequence (stay n :for 0.05) (stay 9)))
```

Eine Wirkung in `k` geschieht deshalb in jedem dieser Ticks ([[EFFECT-09]], Z9):

```fuga clean effects=1->p,1->p,1->p,-
(sequence (stay (send 1 -> p) :for 0.05))
```
