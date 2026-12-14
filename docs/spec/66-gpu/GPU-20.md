---
type: rule
id: GPU-20
title: "Eine Baustelle gilt für den ganzen Kernel"
status: decided
source: "NE 6.1a, F2"
decisions:
  - "[[ADR-0058]]"
implementation: "Löcher kennt das Modell nicht (Kasten holes in [[20-expressions]])."
---
# GPU-20 Eine Baustelle gilt für den ganzen Kernel

> Im GPU-Körper gilt eine Baustelle für den ganzen Aufruf des Kernels, weil dort nichts einzeln scheitern kann (5.2b, Folge 3).

Der Satz aus NE 6.1a, wörtlich ([[ADR-0058]], Z1.64). Das ganze Raster hat in diesem Tick keinen Wert, nicht nur die linke Hälfte; das Modell hält an `_`:

```fuga clean open=holes size=2x1
(generate (rel 1.0) (fn [p] (if (< p.uv.x 0.5) _ 1.0)))
```
