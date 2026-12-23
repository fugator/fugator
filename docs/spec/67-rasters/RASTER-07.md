---
type: rule
id: RASTER-07
title: "Records als Texel"
status: decided
source: "E9 Regel 2"
decisions:
  - "[[ADR-0058]]"
implementation: "Im Modell ist es ein Raster, dessen Texel Records sind; `field_of_raster` in [[RASTER-81]] gibt das Raster eines Felds."
---
# RASTER-07 Records als Texel

> Records als Texel bedeuten "Record aus Rastern"; der Compiler verteilt Felder auf Kanäle und Texturen, `explain` zeigt es.

Der Satz aus E9 Regel 2, wörtlich ([[ADR-0058]], Z1.20). Was das Raster eines Records bedeutet, sagt [[RASTER-08]]; wie der Compiler die Felder verteilt, zeigt `explain`. Ein Feld daraus ist ein Raster:

```fuga clean value=2x1[0.5;0.5] size=2x1
(defrecord Punkt (pos Vec2) (hell Float))
(let [t (generate (rel 1.0) (fn [p] (Punkt :pos p.uv :hell 0.5)))]
  t.hell)
```
