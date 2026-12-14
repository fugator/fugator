---
type: rule
id: RASTER-19
title: "Halbieren rundet ab"
status: decided
source: "E9 Regel 4"
decisions:
  - "[[ADR-0058]]"
implementation: ""eval_rel in [[RASTER-18]].""
---
# RASTER-19 Halbieren rundet ab

> Halbieren rundet ab, mindestens eins.

Der Satz aus E9 Regel 4, wörtlich ([[ADR-0058]], Z1.22). Wie genau, sagt [[RASTER-18]]. Bei 3 × 1 ist die Hälfte 1 × 1, bei 1 × 1 ebenfalls:

```fuga clean value=1x1 size=3x1
(rel 0.5)
```

```fuga clean value=1x1 size=1x1
(rel 0.5)
```
