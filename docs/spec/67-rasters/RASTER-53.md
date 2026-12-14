---
type: rule
id: RASTER-53
title: "Color ist linear und vormultipliziert"
status: decided
source: "E12"
decisions:
  - "[[ADR-0058]]"
implementation: ""rgba kennt das Modell nicht.""
---
# RASTER-53 Color ist linear und vormultipliziert

> `Color` ist linear und vormultipliziert; `(rgba r g b a)` multipliziert selbst.

Der Satz aus E12, wörtlich ([[ADR-0058]], Z1.58). `(rgba 1.0 0.0 0.0 0.5)` ist die Farbe (0.5, 0.0, 0.0, 0.5). Das Modell hält an `rgba`:

```fuga clean open=library
(rgba 1.0 0.0 0.0 0.5)
```
