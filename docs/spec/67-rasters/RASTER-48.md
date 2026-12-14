---
type: rule
id: RASTER-48
title: "Int, Bool und Enums lesen texel oder :filter :nearest"
status: decided
source: "E9 Regel 14"
decisions:
  - "[[ADR-0058]]"
implementation: ""eval_texel in [[67-rasters]] und nearest_place in [[RASTER-61]]; ohne :filter :nearest ist es E-GPU-14 ([[GPU-40]]).""
---
# RASTER-48 Int, Bool und Enums lesen texel oder :filter :nearest

> Int, Bool, Enum: `texel` oder `:filter :nearest`.

Der Satz aus E9 Regel 14, wörtlich ([[ADR-0058]], Z1.39). Ein Raster von `Int`, mit `:filter :nearest` und mit `texel` gelesen:

```fuga clean value=gpu[1] size=2x1
(let [b (generate (rel 1.0) (fn [p] p.px.x))]
  (sample b (vec2 0.75 0.5) :filter :nearest))
```

```fuga clean value=2x1[0;1] size=2x1
(let [b (generate (rel 1.0) (fn [p] p.px.x))]
  (generate (rel 1.0) (fn [p] (texel b p.px))))
```

Mit dem Filter ist es die Zeile `E-GPU-14` von 9.2 ([[GPU-40]]):

```fuga finding=E-GPU-14@2 size=2x1
(let [b (generate (rel 1.0) (fn [p] p.px.x))]
  (sample b (vec2 0.75 0.5)))
```
