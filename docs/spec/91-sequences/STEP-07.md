---
type: rule
id: STEP-07
title: "In demselben Tick weiter"
status: decided
decisions:
  - "[[ADR-0134]]"
implementation: "`through` in [[91-sequences]]"
---
# STEP-07 In demselben Tick weiter

> Endet ein Warteschritt, kommt der Ablauf in demselben Tick an allem an, was bis zum nächsten Warteschritt folgt, und dieser beginnt.

S7 des Pakets ([[ADR-0134]], P3).

```fuga clean effects=-,-,-,1->p;2->p,-,-,3->p,-
(sequence
  (wait 0.05) (send 1 -> p) (send 2 -> p)
  (wait 0.05) (send 3 -> p))
```

Dass der nächste Warteschritt in diesem Tick beginnt, sieht man an seinem Körper, der sofort rechnet:

```fuga clean effects=1->p,1->p,2->p,2->p,-
(sequence (stay (send 1 -> p) :for 0.03) (stay (send 2 -> p) :for 0.03))
```
