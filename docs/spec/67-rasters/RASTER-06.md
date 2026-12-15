---
type: rule
id: RASTER-06
title: "Der Speicher ändert keinen Wert"
status: decided
decisions:
  - "[[ADR-0058]]"
implementation: "Ein Raster ist im Modell nur seine Größe und seine Texel ([[66-gpu]]); Kanäle, Texturen, Kacheln und Puffer kennt es nicht."
---
# RASTER-06 Der Speicher ändert keinen Wert

> Wie ein Raster im Speicher liegt (Kanäle, Texturen, Kacheln, Puffer), ändert keinen Wert; `explain` zeigt es.

Folgerung Z13 ([[ADR-0058]]), aus E9 Regel 2, E10 und kern 6.5. Dasselbe Raster in einer Textur mit vier Kanälen oder in zweien hat dieselben Werte; im Modell gibt es nur die Werte. Den Typ `Vec2` kennt das Modell nicht; es hält schon an `defrecord` (Kasten `library` in [[20-expressions]]), und ein Raster aus Records kennt es nicht (Kasten `raster-signatures` in [[67-rasters]]):

```fuga clean open=library size=2x1
(defrecord Punkt (pos Vec2) (hell Float))
(generate (rel 1.0) (fn [p] (Punkt :pos p.uv :hell 0.5)))
```

Ein Raster von Zahlen hat in jeder Anordnung dieselben Texel:

```fuga clean value=2x2[1.0;2.0|3.0;4.0] size=2x2
(generate (rel 1.0) (fn [p] (+ (* 2.0 p.uv.x) (- (* 4.0 p.uv.y) 0.5))))
```
