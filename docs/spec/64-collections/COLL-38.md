---
type: rule
id: COLL-38
title: "fold über einen Pool geht nur auf der CPU"
status: decided
source: "kern 5.3 Nr. 4 (E11)"
decisions:
  - "[[ADR-0052]]"
implementation: "`eval_fold` in [[COLL-34]]; über einen Pool auf der GPU meldet [[GPU-34]] `E-GPU-09`"
---
# COLL-38 `fold` über einen Pool geht nur auf der CPU

> `fold` über einen Pool geht nur auf der CPU.

Der dritte Satz von kern 5.3 Nr. 4, wörtlich ([[ADR-0052]], Z15). Über einen Pool mit `:domain :cpu` läuft `fold` über die belegten Plätze in ihrer Ordnung:

```fuga clean value=7
(fold 0 (append (pool Int :capacity 4 :domain :cpu) [3 4]) (fn [a x] (+ a x)))
```

Über einen Pool auf der GPU ist es `E-GPU-09` (Zeile 9 von kern 9.2, [[GPU-34]]):

```fuga finding=E-GPU-09@1
(fold 0 (pool Int :capacity 4) (fn [a x] (+ a x)))
```
