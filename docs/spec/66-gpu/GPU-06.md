---
type: rule
id: GPU-06
title: "Alles andere liegt auf der CPU"
status: decided
source: "W7 Regel 1"
decisions:
  - "[[ADR-0058]]"
implementation: "gpu_bodies in [[66-gpu]]: was in keinem GPU-Körper steht, liegt auf der CPU."
---
# GPU-06 Alles andere liegt auf der CPU

> Alles andere liegt auf der CPU.

Der Satz aus W7 Regel 1, wörtlich ([[ADR-0058]], Z1.5). Der Körper eines `for-each` über eine Liste und der Delegate eines `fold` darin liegen auf der CPU, und die Schleife braucht kein `:max`:

```fuga clean value=[1|4]
(for-each [n [1 2]]
  (fold 0 (range n) (fn [s i] (+ s n))))
```
