---
type: rule
id: RASTER-52
title: "In weniger Bits zur nächsten Zahl"
status: decided
decisions:
  - "[[ADR-0058]]"
implementation: "Formate mit weniger Bits als binary32 kennt das Modell nicht (ein Raster aus Color, :format)."
---
# RASTER-52 In weniger Bits zur nächsten Zahl

> Wird eine Zahl in ein Format mit weniger Bits gebracht, ist sie die nächste Zahl dieses Formats, bei Gleichstand die mit gerader letzter Stelle.

Satz N11 zu P2 ([[ADR-0058]]). 0.1 ist in 16 Bit 0.0999755859375; eine Zahl ab 65520 wird in 16 Bit unendlich. Formate mit 16 Bit hat nur ein Raster aus `Color` und `:format`, und beide kennt das Modell nicht (Kasten `raster-signatures` in [[67-rasters]]):

```fuga clean open=raster-signatures size=2x1
(generate (rel 1.0) (fn [p] (rgb 0.1 0.1 0.1)))
```
