---
type: rule
id: COLL-32
title: "fold und iterate-until sind im Modell die Grundoperatoren"
status: decided
decisions:
  - "[[ADR-0052]]"
implementation: "`eval_fold` in [[COLL-34]] und `eval_iterate_until` in [[COLL-40]]"
---
# COLL-32 `fold` und `iterate-until` sind im Modell die Grundoperatoren

> `fold` und `iterate-until` sind die Grundoperatoren.

Der erste Satz von Z12 ([[ADR-0052]]). Im Modell rechnen die beiden selbst; `filter` und `iterate` sind über `fold` geschrieben ([[COLL-33]]):

```fuga clean value=6
(fold 1 [2 3] (fn [a x] (* a x)))
```

```fuga clean value=6
(iterate-until 0 (fn [x i] (+ x i)) (fn [x] (< 5 x)) :max 10)
```
