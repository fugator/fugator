---
type: rule
id: STEP-02
title: "Die Namen der Schritte"
status: decided
decisions:
  - "[[ADR-0134]]"
implementation: "die Scanner in [[91-sequences]]; einen Namen, den das Programm bindet, liest [[20-expressions]] als Aufruf"
---
# STEP-02 Die Namen der Schritte

> `wait`, `wait-for` und `stay` sind Warteschritte; sie, `repeat` und `together` haben ihre Bedeutung nur, wo das Programm ihren Namen nicht selbst bindet oder definiert.

S2 des Pakets ([[ADR-0134]], R2). Wer einen eigenen Operator `wait` hat, behält ihn, wie bei jedem Kopf, der keine Kernform ist ([[LET-11]], [[DEFOP-26]]):

```fuga clean value=3,3
(defop wait [(x Int)] -> Int x)
(wait 3)
```

```fuga clean effects=2->p,-
(let [wait (fn [x] (+ x 1))]
  (sequence (send (wait 1) -> p)))
```

Mit einem eigenen Operator `wait`, der selbst einen Ablauf enthält, wartet auch dieser; er ist ein Schritt, der dauert ([[STEP-27]]):

```fuga clean effects=1->p,-,-,2->p,-
(defop wait [(t Float)] -> Unit
  (sequence (stay (nothing) :for t)))
(sequence (send 1 -> p) (wait 0.05) (send 2 -> p))
```
