---
type: rule
id: FAIL-09
title: "Fehlt der Startwert"
status: decided
decisions:
  - "[[ADR-0125]]"
implementation: "`eval_prev` in [[PREV-02]]"
---
# FAIL-09 Fehlt der Startwert

> Fehlt beim ersten Mal der Startwert eines `prev`, hat es in diesem Tick keinen Wert.

Satz S5i, Regel 10 in `ne-abschluss.md` 5.2b. Im nächsten Tick, in dem es ihn gibt, beginnt die Zelle mit ihm:

```fuga finding=W-HINWEIS-30@2 value=_,5,5,5,5
(let [t (+ (prev t 0) 1)
      w (prev w (if (= t 1) (raise "x") 5))]
  w)
```
