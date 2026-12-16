---
type: rule
id: EVERY-19
title: "Auch eine Wertänderung im Körper"
status: decided
decisions:
  - "[[ADR-0074]]"
source: "N6"
implementation: "`changed` ([[69-swap]]) vergleicht den Text des Körpers mit seinen Literalen"
---
# EVERY-19 Auch eine Wertänderung im Körper

> Dasselbe gilt für eine Wertänderung im Körper.

Aus N6, Satz 4 ([[ADR-0074]], Satz N56). F5, `(+ x 0)` zu `(+ x 1)`: Der Körper läuft in Tick 3:

```fuga clean value=10,10,31,31,51,51
(let [t (+ (prev t 0) 1)
      x (* 10 t)
      h (every-when (= t 5) (+ x 0))]
  h)
;; === swap 2
(let [t (+ (prev t 0) 1)
      x (* 10 t)
      h (every-when (= t 5) (+ x 1))]
  h)
```
