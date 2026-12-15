---
type: rule
id: MOD-04
title: "Gleichnamige Typen zweier Module sind zwei Typen"
status: decided
decisions:
  - "[[ADR-0073]]"
implementation: "`in_program` in [[70-modules]]: Zwei Typen oder Interfaces desselben Namens in zwei Modulen tragen verschiedene Nummern"
---
# MOD-04 Gleichnamige Typen zweier Module sind zwei Typen

> Zwei Records, Enums oder Interfaces desselben Namens in zwei Modulen sind zwei verschiedene Typen oder Interfaces.

N4 zu F1, Karte 1 ([[ADR-0073]]).

`a` und `b` haben je einen Record `P`, mit verschiedenen Feldern; jedes Modul meint seinen:

```fuga clean value=1.5
(module haupt)
(use a b)
(+ (fa) (fb))
;; ---
(module a)
(defrecord P (x Float))
(defop fa [] -> Float (let [p (P :x 0.5)] p.x))
;; ---
(module b)
(defrecord P (x Float) (y Float))
(defop fb [] -> Float (let [p (P :x 0.25 :y 1.0)] p.y))
```
