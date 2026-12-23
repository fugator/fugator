---
type: rule
id: RASTER-66
title: "Eine Seite von pixels unter 1 zählt wie 1"
status: decided
decisions:
  - "[[ADR-0104]]"
implementation: "`eval_vox` in [[RASTER-20]], das auch `pixels` rechnet ([[RASTER-65]])."
---
# RASTER-66 Eine Seite von `pixels` unter 1 zählt wie 1

> In `(pixels x y)` zählt eine Seite unter 1 wie 1.

Satz S18 aus F7 ([[ADR-0104]], Karte 3; beantwortet [[NR-79]]), wie [[RASTER-20]] für `vox`: Jedes Raster hat mindestens einen Texel.

```fuga clean value=1x2[1.0|1.0]
(generate (pixels 0 2) (fn [p] 1.0))
```

```fuga clean value=3x1
(pixels 3 -5)
```
