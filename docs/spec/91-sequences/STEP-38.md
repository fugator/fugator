---
type: rule
id: STEP-38
title: "Der Wert eines together"
status: decided
decisions:
  - "[[ADR-0134]]"
implementation: "`type_step` in [[91-sequences]]"
---
# STEP-38 Der Wert eines together

> Ein `together` gibt seinem Ablauf den Wert `()`, und ebenso gibt ihn jeder Warteschritt in ihm.

Aus dem Bau des Pakets ([[ADR-0134]], Nachtrag 2), zu P9 und zur Gegenposition von Karte 1. Von zwei Teilen, die zugleich laufen, sagt keiner, welcher Wert gilt; für zwei Werte zugleich schreibt man zwei Abläufe.

```fuga finding=E-TYP-09@2
(sequence
  (together (stay 1 :for 0.05) (wait 0.05))
  (wait 1.0))
```

```fuga finding=E-TYP-09@1
(sequence (together (wait 0.05) (wait 0.1)) (stay 1))
```

```fuga clean value=[1|3],[1|3],[2|3],[2|4]
(list
  (sequence (stay 1 :for 0.0333) (stay 2))
  (sequence (stay 3 :for 0.05) (stay 4)))
```

Mit einer Wirkung in `k` steht ein `stay` dort richtig:

```fuga clean effects=1->p;2->p,1->p;2->p,2->p,-
(sequence
  (together
    (stay (send 1 -> p) :for 0.0333)
    (stay (send 2 -> p) :for 0.05)))
```
