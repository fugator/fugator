---
type: rule
id: FAIL-24
title: "`catch` ist kein eigener Ort"
status: decided
decisions:
  - "[[ADR-0125]]"
implementation: "der Zweig von `y` entsteht aus dem `match` ([[FAIL-22]]); `eval_catch` in [[FAIL-21]] ändert den Ort nicht"
---
# FAIL-24 `catch` ist kein eigener Ort

> `catch` ist kein Kontext für `(entered?)` und kein Segment der Stelle; `y` ist ein Zweig.

Satz S8d zu P8 ([[ADR-0125]]). In dem `try` gilt der Eintritt des Zweigs, in dem es steht. Scheitern kann darin nichts, und das sagt der Hinweis ([[FAIL-38]]):

```fuga finding=W-HINWEIS-31@2 value=0,100,3,4,5
(let [t (+ (prev t 0) 1)]
  (if (< 1 t) (try (if (entered?) 100 t) :else 0) 0))
```

Für `y` beginnt der Eintritt, wenn der Wert zum ersten Mal fehlt:

```fuga clean value=1,2,100,4,5
(let [t (+ (prev t 0) 1)]
  (try (if (< t 3) t (raise "x")) :else (if (entered?) 100 t)))
```

Weil `catch` an der Stelle nichts ändert, behält eine Zelle ihren Wert, wenn man beim Tauschen ein `try` um sie schreibt ([[69-swap]]):

```fuga finding=W-HINWEIS-31@3 value=1,2,3,4
(let [n (+ (prev n 0) 1)] n)
;; === swap 3
(try (let [n (+ (prev n 0) 1)] n) :else 0)
```
