---
type: rule
id: FAIL-10
title: "Fehlt ein Schlüssel"
status: decided
decisions:
  - "[[ADR-0125]]"
implementation: "`eval_for_each` in [[48-for-each]]"
---
# FAIL-10 Fehlt ein Schlüssel

> Fehlt einem `for-each` der Schlüssel eines Elements, gilt dasselbe wie ohne Sammlung: Kein Element läuft, und alle bleiben bestehen.

Satz S5j zu P5 ([[ADR-0125]]); was ohne Sammlung gilt, sagt [[EACH-36]]. Ohne den Schlüssel weiß niemand, welches Element es ist:

```fuga finding=W-HINWEIS-30@2 value=[1|1],[2|2],_,[3|3],[4|4]
(let [t (+ (prev t 0) 1)]
  (for-each [x [1 2] :key (if (= t 3) (raise "x") x)]
    (let [n (+ (prev n 0) 1)] n)))
```
