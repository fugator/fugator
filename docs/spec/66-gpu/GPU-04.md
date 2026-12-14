---
type: rule
id: GPU-04
title: ":domain :gpu darf dastehen"
status: decided
source: "W7 Regel 3"
decisions:
  - "[[ADR-0058]]"
implementation: "on_the_gpu in [[GPU-03]]."
---
# GPU-04 :domain :gpu darf dastehen

> `:domain :gpu` darf weiter dastehen.

Der Satz aus W7 Regel 3, wörtlich ([[ADR-0058]], Z1.9). `(count (pool Float :capacity 8 :domain :gpu))` ergibt 0, ein Raster mit null Dimensionen, wie ohne `:domain`:

```fuga clean value=gpu[0]
(count (pool Float :capacity 8 :domain :gpu))
```

```fuga clean value=gpu[0]
(count (pool Float :capacity 8))
```
