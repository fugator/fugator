---
type: rule
id: STEP-32
title: "Die Folge der Wirkungen"
status: decided
decisions:
  - "[[ADR-0134]]"
implementation: "`through` und `go_repeat` in [[91-sequences]] und [[STEP-24]] rechnen in dieser Reihenfolge, `wait_on` in [[STEP-09]] ordnet, was in einem Warteschritt geschieht"
---
# STEP-32 Die Folge der Wirkungen

> Die Wirkungen eines Ablaufs in einem Tick folgen der Reihenfolge, in der er an ihnen ankommt, und stehen zusammen an der Stelle des `sequence`.

S32 des Pakets ([[ADR-0134]], R3); er ergänzt [[EFFECT-14]]. In Tick 3 kommt der Ablauf erst am Ende seiner Runde an, dann an ihrem Anfang. Nach dem Text stünde 1 vor 0, und die Lampe bliebe aus:

```fuga clean effects=1->p,-,-,0->p;1->p,-,-,0->p;1->p
(sequence
  (repeat (send 1 -> p) (wait 0.05) (send 0 -> p)))
```

In einem Warteschritt kommt er an allem zugleich an, und es gilt die Stelle im Text ([[EFFECT-14]]), obwohl `c` vor der Zeit zählt ([[STEP-13]]):

```fuga clean effects=2->p;3->p;1->p,2->p;3->p;1->p,3->p;1->p,-
(sequence
  (stay (send 2 -> p)
    :for (do (send 3 -> p) 0.03)
    :until (do (send 1 -> p) false)))
```

Vor und hinter ihm gilt die Stelle im Text:

```fuga clean effects=5->p;1->p;6->p,5->p;2->p;3->p;6->p,5->p;6->p
(do
  (send 5 -> p)
  (sequence (send 1 -> p) (wait 0.0) (send 2 -> p) (send 3 -> p))
  (send 6 -> p))
```
