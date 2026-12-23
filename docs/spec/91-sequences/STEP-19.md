---
type: rule
id: STEP-19
title: "Am Ende steht er still"
status: decided
decisions:
  - "[[ADR-0134]]"
implementation: "`eval_sequence` in [[91-sequences]]"
---
# STEP-19 Am Ende steht er still

> Nach seinem letzten Schritt tut ein Ablauf nichts mehr, bis sein Zustand neu beginnt.

S19 des Pakets ([[ADR-0134]], Karte 2).

```fuga clean effects=-,-,-,1->p,-,-,-,-
(sequence (wait 0.05) (send 1 -> p))
```

Neu beginnt er mit seinem Zustand, etwa durch ein `reset-when`, auch wenn er schon fertig war:

```fuga clean effects=-,-,1->p,-,-,-,1->p,-
(let [n (+ (prev n -1) 1)]
  (reset-when (= n 4)
    (sequence (wait 0.03) (send 1 -> p))))
```
