---
type: rule
id: RASTER-25
title: "Größen müssen gleich sein"
status: decided
source: "E9 Regel 9"
decisions:
  - "[[ADR-0058]]"
implementation: ""sizes_differ in [[RASTER-22]] und common_size in [[RASTER-24]].""
---
# RASTER-25 Größen müssen gleich sein

> Größen müssen gleich sein; kein verstecktes Umrechnen.

Der Satz aus E9 Regel 9, wörtlich ([[ADR-0058]], Z1.30). Keine Rechnung bringt zwei Raster von selbst auf eine Größe; das tut nur ein Ausgang ([[RASTER-27]]):

```fuga finding=E-GROESSE-01@3 size=4x2
(let [a (generate (rel 1.0) (fn [p] 1.0))
      b (generate (rel 0.5) (fn [p] 1.0))]
  (+ a b))
```
