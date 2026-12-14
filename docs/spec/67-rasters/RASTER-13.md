---
type: rule
id: RASTER-13
title: "Die erste Zeile liegt oben"
status: decided
decisions:
  - "[[ADR-0058]]"
implementation: ""Ausgänge kennt das Modell nicht (Kasten outputs in [[62-effects]]).""
---
# RASTER-13 Die erste Zeile liegt oben

> Die Zeile eines Rasters mit `p.px.y` gleich 0 liegt an einem Ausgang oben.

Satz N35 zu F5, Karte 5 ([[ADR-0058]]). Ein Bild, dessen erste Zeile hell ist, mit `output` auf einen Bildschirm: Die helle Zeile ist oben. Das gilt auch für `draw`, wenn es später kommt (Karte 6). Das Modell hält an `output`:

```fuga clean open=outputs size=1x2
(output main (generate (rel 1.0) (fn [p] (if (< p.px.y 1) 1.0 0.0))))
```
