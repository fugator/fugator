---
type: rule
id: FAIL-01
title: "Ein Wert oder keiner"
status: decided
decisions:
  - "[[ADR-0125]]"
implementation: "`NoValue`, `tried` und `failed` in [[20-expressions]]; der Tick gibt `None`, wo `main` keinen Wert hat"
---
# FAIL-01 Ein Wert oder keiner

> Ein Ausdruck hat in einem Tick einen Wert oder keinen.

Satz S5a, Regel 1 in `ne-abschluss.md` 5.2b. Ein dritter Zustand kommt nicht vor: kein Fehlerwert, der weiterwandert, und kein Programm, das anhält. In den Beispielen steht `_` für einen Tick ohne Wert ([[ADR-0126]]):

```fuga clean value=1,2,_,4,5
(let [t (+ (prev t 0) 1)]
  (if (= t 3) (raise "x") t))
```

Im nächsten Tick wird neu gerechnet, und gelingt es, ist der Wert wieder da.
