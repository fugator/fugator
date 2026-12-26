---
type: rule
id: NUM-23
title: "Nichts scheitert an NaN und Unendlich"
status: decided
decisions:
  - "[[ADR-0162]]"
implementation: "kein eigener Code: Keine Rechnung gibt bei NaN oder Unendlich auf ([[NUM-22]])"
---
# NUM-23 Nichts scheitert an NaN und Unendlich

> Nichts scheitert an NaN und Unendlich.

Satz N18 zu P1 ([[ADR-0162]]); `ne-abschluss.md` 6.5 Punkt 1 sagt „Nichts scheitert an ihnen.“ Ein Wert, der NaN ist, ist ein Wert: `catch` gibt `Ok` und nicht `Err` ([[FAIL-02]]), und der Prüfer sagt, dass hier nichts scheitern kann:

```fuga finding=W-HINWEIS-31@2 value=[1|1]
(for-each [x [0.0 1.0]]
  (match (catch (/ x 0.0)) ((Ok v) 1) ((Err f) 2)))
```

Wer einen Ersatz will, nimmt `finite` ([[FINITE-03]]).
