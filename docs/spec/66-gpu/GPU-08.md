---
type: rule
id: GPU-08
title: "Der Compiler wählt nicht nach Kosten"
status: decided
source: "W7 Regel 1"
decisions:
  - "[[ADR-0058]]"
implementation: "shown in [[66-gpu]] sieht nur Formen und Typen, keine Größe."
---
# GPU-08 Der Compiler wählt nicht nach Kosten

> Der Compiler wählt nicht nach Kosten.

Der Satz aus W7 Regel 1, wörtlich ([[ADR-0058]], Z1.2). `k` ist ein Raster mit einem Texel; es liegt auf der GPU wie jedes andere, und das `if` über seinen Mittelwert ist `E-LIFT-01`:

```fuga finding=E-LIFT-01@2 size=1920x1080
(let [k (generate (rel 0.0001) (fn [p] 1.0))]
  (if (< 0.5 (mean k :else 0.0)) 1 2))
```
