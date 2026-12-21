---
type: rule
id: RASTER-51
title: "Jedes Raster hält seine Texel im Format seines Typs"
status: decided
decisions:
  - "[[ADR-0058]]"
implementation: "float_result in [[NUM-11]] rundet jeden Texel vom Typ Float auf binary32, auch zwischen zwei Rechnungen; final_texel in [[DRAW-42]] rundet jeden Kanal eines Rasters aus Color, das `draw` gibt, auf binary16, auch eines, das `draw` danach mit `:into` weiter bemalt."
---
# RASTER-51 Jedes Raster hält seine Texel im Format seines Typs

> Jedes Raster hält seine Texel im Format seines Texel-Typs, auch eines, das nur zwischen zwei Rechnungen steht.

Satz N10 zu P2 ([[ADR-0058]]). Im Dokument ergibt `(* c 3.0)` mit `c` aus `(rgb 0.1 0.1 0.1)` je Kanal 0.2998046875, weil `c` in 16 Bit liegt. Ein Raster aus Farben kennt das Modell nicht (Kasten `raster-signatures` in [[67-rasters]]):

```fuga clean open=raster-signatures size=2x1
(let [c (generate (rel 1.0) (fn [p] (rgb 0.1 0.1 0.1)))]
  (* c 3.0))
```

Bei `Float` ist jeder Zwischenwert binary32, auch einer, den die Engine verschmilzt: 0.1 · 3 ist in binary32 0.30000001192…:

```fuga clean value=2x1[0.30000001192092896;0.30000001192092896] size=2x1
(let [c (generate (rel 1.0) (fn [p] 0.1))]
  (* c 3.0))
```
