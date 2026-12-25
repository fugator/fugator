---
type: rule
id: FAIL-11
title: "Ein Reset im selben Tick"
status: decided
decisions:
  - "[[ADR-0125]]"
implementation: "`kept_in` in [[20-expressions]] behält nur, was der Tick noch hat, und ein Reset hat es vorher verworfen ([[RESET-02]])"
---
# FAIL-11 Ein Reset im selben Tick

> Fehlt einer Zelle in einem Tick, in dem ein `reset-when` um sie auslöst, der neue Wert, ist sie danach leer.

Satz W1 ([[ADR-0125]]). [[FAIL-07]] sagt „behält den alten“, [[RESET-02]] sagt „beginnt neu“; der Reset gewinnt. In Tick 3 wird zurückgesetzt, und zugleich scheitert der neue Wert. In Tick 4 beginnt `n` wieder bei 10:

```fuga finding=W-HINWEIS-30@4 value=11,12,_,11,12,13
(let [t (+ (prev t 0) 1)]
  (reset-when (= t 3)
    (let [n (+ (prev n 10)
               (if (= t 3) (raise "x") 1))]
      n)))
```
