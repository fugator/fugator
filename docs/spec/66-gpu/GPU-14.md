---
type: rule
id: GPU-14
title: "Passes, Größen und Formate liegen auf der CPU"
status: decided
source: "E10, Grundsatz"
decisions:
  - "[[ADR-0058]]"
implementation: "size_on_the_gpu in [[RASTER-28]] und count_on_the_gpu in [[GPU-27]]."
---
# GPU-14 Passes, Größen und Formate liegen auf der CPU

> Zahl und Reihenfolge der Passes, Größen und Formate liegen auf der CPU.

Der Satz aus E10, wörtlich ([[ADR-0058]], Z1.42):

```fuga finding=E-GPU-02@2 size=2x2
(let [a (generate (rel 1.0) (fn [p] (+ (* 2.0 p.uv.x) (- (* 4.0 p.uv.y) 0.5))))]
  (generate (rel (mean a :else 0.0)) (fn [p] 1.0)))
```
