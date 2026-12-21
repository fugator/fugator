---
type: rule
id: RASTER-52
title: "In weniger Bits zur nächsten Zahl"
status: decided
decisions:
  - "[[ADR-0058]]"
implementation: "`half` in [[76-camera]] rundet auf binary16, zur nächsten Zahl und bei Gleichstand zur geraden; andere Formate mit weniger Bits als binary32 (:format) kennt das Modell nicht."
---
# RASTER-52 In weniger Bits zur nächsten Zahl

> Wird eine Zahl in ein Format mit weniger Bits gebracht, ist sie die nächste Zahl dieses Formats, bei Gleichstand die mit gerader letzter Stelle.

Satz N11 zu P2 ([[ADR-0058]]). 0.1 ist in 16 Bit 0.0999755859375; eine Zahl ab 65520 wird in 16 Bit unendlich. Formate mit 16 Bit hat nur ein Raster aus `Color` und `:format`. Ein Raster aus `Color` von `generate` und `:format` kennt das Modell nicht (Kasten `raster-signatures` in [[67-rasters]]):

```fuga clean open=raster-signatures size=2x1
(generate (rel 1.0) (fn [p] (rgb 0.1 0.1 0.1)))
```

Ein Raster aus `Color` von `draw` hält es in 16 Bit ([[ADR-0094]], [[DRAW-42]]): Rot 0.1 auf einem Quadrat, das das ganze Bild deckt, ist dort 0.0999755859375:

```pycon
>>> run_ticks(read('(draw (mesh [(vec2 -1.0 -1.0) (vec2 1.0 -1.0) (vec2 -1.0 1.0) (vec2 1.0 -1.0) (vec2 1.0 1.0) (vec2 -1.0 1.0)]) :fragment (fn [f i] (rgb 0.1 0.0 0.0)))'), 1, (1, 1))[0][0].texels[0].channels[0]
0.0999755859375
```
