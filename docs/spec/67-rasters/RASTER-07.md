---
type: rule
id: RASTER-07
title: "Records als Texel"
status: decided
source: "E9 Regel 2"
decisions:
  - "[[ADR-0058]]"
implementation: ""Records kennt das Modell nicht (Kasten records in [[56-records]]).""
---
# RASTER-07 Records als Texel

> Records als Texel bedeuten "Record aus Rastern"; der Compiler verteilt Felder auf Kanäle und Texturen, `explain` zeigt es.

Der Satz aus E9 Regel 2, wörtlich ([[ADR-0058]], Z1.20). Was das Raster eines Records bedeutet, sagt [[RASTER-08]]; wie der Compiler die Felder verteilt, zeigt `explain`. Records kennt das Modell noch nicht; es hält schon an `defrecord` (Kasten `records` in [[56-records]]):

```fuga clean open=library size=2x1
(defrecord Punkt (pos Vec2) (hell Float))
(let [t (generate (rel 1.0) (fn [p] (Punkt :pos p.uv :hell 0.5)))]
  t.hell)
```
