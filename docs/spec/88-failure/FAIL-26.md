---
type: rule
id: FAIL-26
title: "Nur `catch` und `try` fangen"
status: decided
decisions:
  - "[[ADR-0125]]"
implementation: "nur `eval_catch` ruft `tried` ([[FAIL-21]]); wer sonst einen fehlenden Wert bemerkt, reicht ihn weiter"
---
# FAIL-26 Nur `catch` und `try` fangen

> Nur `catch` und `try` fangen.

Satz S8f, wörtlich aus Regel 7 in `ne-abschluss.md` 5.2b. `or-else` ersetzt ein `(None)`, aber keinen Fehler; ebenso jedes `:else` an einem Aggregat ([[COLL-51]]), an einer Quelle oder an einem Feld:

```fuga clean value=_
(or-else (if (< 1 2) (raise "x") (Some 1)) 0)
```

```fuga clean value=_
(first! (sort-by [2 1] (fn [x] (at! [0 0] x))))
```

Was in einem `try` schon geschah, nimmt es nicht zurück ([[FAIL-04]]):

```fuga clean value=() effects=1->p
(try (do (send 1 -> p) (raise "x")) :else (nothing))
```
