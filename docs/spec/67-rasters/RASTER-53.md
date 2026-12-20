---
type: rule
id: RASTER-53
title: "Color ist linear und vormultipliziert"
status: decided
source: "E12"
decisions:
  - "[[ADR-0058]]"
implementation: "`rgba` in [[73-library]]: Es multipliziert `r`, `g` und `b` mit `a`."
---
# RASTER-53 Color ist linear und vormultipliziert

> `Color` ist linear und vormultipliziert; `(rgba r g b a)` multipliziert selbst.

Der Satz aus E12, wörtlich ([[ADR-0058]], Z1.58). `(rgba 1.0 0.0 0.0 0.5)` ist die Farbe (0.5, 0.0, 0.0, 0.5):

```fuga clean value=0.5
(let [c (rgba 1.0 0.0 0.0 0.5)]
  c.r)
```
