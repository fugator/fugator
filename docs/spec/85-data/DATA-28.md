---
type: rule
id: DATA-28
title: "`at` an einer leeren Liste"
status: decided
decisions:
  - "[[ADR-0112]]"
implementation: "`eval_at` in [[DATA-26]]"
---
# DATA-28 `at` an einer leeren Liste

> An einer leeren Liste gibt `at` auch mit einer Randregel `(None)`.

Satz N43 zu W2 ([[ADR-0112]]): Eine leere Liste hat keinen Wert, auch nicht im Kreis.

```fuga clean value=true
(is-none (at (list Int) 0 :edge :wrap))
```

```fuga clean value=true
(is-none (at (list Int) 0 :edge :clamp))
```
