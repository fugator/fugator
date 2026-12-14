---
type: rule
id: RASTER-29
title: "Lifting ist Kurzschreibweise"
status: decided
source: "E9 Regel 7"
decisions:
  - "[[ADR-0058]]"
implementation: ""over_texels in [[67-rasters]] rechnet wie generate über die gemeinsame Größe, mit dem Texel jedes Rasters an derselben Stelle.""
---
# RASTER-29 Lifting ist Kurzschreibweise

> Lifting ist Kurzschreibweise, definiert über `texel`.

Der Satz aus E9 Regel 7, wörtlich ([[ADR-0058]], Z1.26). `(+ a 1.0)` und das `generate`, das es abkürzt, ergeben dasselbe (Z2, [[RASTER-30]]):

```fuga clean value=2x2[2.0;3.0|4.0;5.0] size=2x2
(let [a (generate (rel 1.0) (fn [p] (+ (* 2.0 p.uv.x) (- (* 4.0 p.uv.y) 0.5))))]
  (+ a 1.0))
```

```fuga clean value=2x2[2.0;3.0|4.0;5.0] size=2x2
(let [a (generate (rel 1.0) (fn [p] (+ (* 2.0 p.uv.x) (- (* 4.0 p.uv.y) 0.5))))]
  (generate (size-of a) (fn [p] (+ (texel a p.px) 1.0))))
```
