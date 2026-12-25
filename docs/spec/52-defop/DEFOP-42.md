---
type: rule
id: DEFOP-42
title: "Parameter mit und ohne Keyword gemischt"
status: proposed
decisions:
  - "[[ADR-0150]]"
implementation: "`defop_parts` in [[52-defop]] liest die Parameter, `call_parts` in [[20-expressions]] den Aufruf"
---
# DEFOP-42 Parameter mit und ohne Keyword gemischt

> Ein Parameter ohne Keyword darf auch hinter einem mit Keyword stehen; der Aufruf nennt trotzdem erst alle Argumente ohne Keyword.

Satz K13 ([[ADR-0150]]), zu Issue #434 (Punkt 14) und #465 (Punkt 8). Im Vektor der Parameter ist die Reihenfolge frei, im Aufruf nicht. `y` steht hinter `:k` und ist trotzdem das zweite Argument:

```fuga clean value=123
(defop f [(x Int) :k (k Int :default 5) (y Int)] -> Int (+ (* 100 x) (+ (* 10 y) k)))
(f 1 2 :k 3)
```

```fuga clean value=125
(defop f [(x Int) :k (k Int :default 5) (y Int)] -> Int (+ (* 100 x) (+ (* 10 y) k)))
(f 1 2)
```

Was hinter dem ersten Keyword ohne Keyword steht, ist ein Argument zu viel ([[DEFOP-34]]):

```fuga finding=E-AUFRUF-01@2
(defop f [(x Int) :k (k Int :default 5) (y Int)] -> Int (+ (* 100 x) (+ (* 10 y) k)))
(f 1 :k 3 2)
```

```fuga finding=E-AUFRUF-01@2
(defop f [(x Int) :k (k Int :default 5) (y Int)] -> Int (+ (* 100 x) (+ (* 10 y) k)))
(f :k 3 1 2)
```
