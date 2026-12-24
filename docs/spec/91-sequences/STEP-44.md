---
type: rule
id: STEP-44
title: "Ein repeat um den laufenden Schritt"
status: decided
decisions:
  - "[[ADR-0134]]"
implementation: "`go_repeat` in [[STEP-24]], `lost_together` in [[STEP-43]]"
---
# STEP-44 Ein repeat um den laufenden Schritt

> Ein `repeat :times n`, das ein Swap neu um den laufenden Schritt legt, rechnet `n` im ersten Tick nach dem Swap und zählt die laufende Runde als erste.

Aus dem Bau des Pakets ([[ADR-0134]], Nachtrag 2), zu S24 und S35: Die Zahl der Runden ist wie ein Name, den die alte Fassung nicht hatte.

```fuga clean effects=1->p,-,-,1->p,-,-,2->p,-
(sequence (send 1 -> p) (wait 0.05) (send 2 -> p))
;; === swap 1
(sequence (repeat :times 2 (send 1 -> p) (wait 0.05)) (send 2 -> p))
```

Auch mit einer Zahl kleiner als 1 geht er die laufende Runde zu Ende:

```fuga clean effects=1->p,-,-,2->p,-
(sequence (send 1 -> p) (wait 0.05) (send 2 -> p))
;; === swap 1
(sequence (repeat :times 0 (send 1 -> p) (wait 0.05)) (send 2 -> p))
```

Hatte die alte Fassung das `repeat :times` schon, bleiben die Runden, die noch kommen, auch wenn sich die Zahl ändert ([[SWAP-02]]); wer es ohne `:times` schreibt, verliert ihre Zahl ([[SWAP-12]]):

```fuga clean effects=1->p,1->p,2->p,-
(sequence (repeat :times 2 (send 1 -> p) (wait 0.0)) (send 2 -> p))
;; === swap 1
(sequence (repeat :times 5 (send 1 -> p) (wait 0.0)) (send 2 -> p))
```

```fuga clean effects=1->p,1->p,2->p,-
(sequence (repeat :times 2 (send 1 -> p) (wait 0.0)) (send 2 -> p))
;; === swap 1
(sequence (repeat (send 1 -> p) (wait 0.0)))
```

```fuga clean effects=1->p,1->p,1->p,1->p
(sequence (repeat :times 2 (send 1 -> p) (wait 0.0)) (send 2 -> p))
;; === swap 1 confirm
(sequence (repeat (send 1 -> p) (wait 0.0)))
```
