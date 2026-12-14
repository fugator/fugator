---
type: rule
id: RASTER-26
title: "Lifting verlangt gleiche Dimension"
status: decided
source: "E9 Regel 13"
decisions:
  - "[[ADR-0058]]"
implementation: ""sizes_differ in [[RASTER-22]] und over_texels in [[67-rasters]].""
---
# RASTER-26 Lifting verlangt gleiche Dimension

> Lifting verlangt gleiche Dimension; null Dimensionen passen zu allem.

Der Satz aus E9 Regel 13, wörtlich ([[ADR-0058]], Z1.37). Eine Textur und ein Volumen in einem Texel-Operator sind `E-GROESSE-01` (Karte 10):

```fuga finding=E-GROESSE-01@3 size=2x2
(let [a (generate (rel 1.0) (fn [p] (+ (* 2.0 p.uv.x) (- (* 4.0 p.uv.y) 0.5))))
      v (generate (vox 2 2 2) (fn [p] 1.0))]
  (+ a v))
```

Ein Wert auf der GPU passt zu jedem Raster ([[RASTER-33]]):

```fuga clean value=2x2[3.5;4.5|5.5;6.5] size=2x2
(let [a (generate (rel 1.0) (fn [p] (+ (* 2.0 p.uv.x) (- (* 4.0 p.uv.y) 0.5))))]
  (+ a (mean a :else 0.0)))
```
