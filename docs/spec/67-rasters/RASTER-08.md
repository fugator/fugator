---
type: rule
id: RASTER-08
title: "Ein Raster von Records ist ein Record aus Rastern"
status: decided
decisions:
  - "[[ADR-0058]]"
implementation: "Ein Raster aus Records kennt das Modell nicht (Kasten `raster-signatures` in [[67-rasters]])."
---
# RASTER-08 Ein Raster von Records ist ein Record aus Rastern

> Ein Raster von Records ist ein Record aus Rastern: Ein Feld daraus ist ein Raster, und jede Rechnung, jede Randregel und jedes Format gilt Feld für Feld.

Folgerung Z6 ([[ADR-0058]]), aus E9 Regel 2, 3 und 15. Im Dokument ergibt bei 2 × 1 `t.hell` das Raster `[0.5 0.5]`, und `t` links außerhalb mit `:edge :zero` gelesen einen `Punkt` mit `pos` (0, 0) und `hell` 0.0. Den Typ `Vec2` kennt das Modell nicht; es hält schon an `defrecord` (Kasten `library` in [[20-expressions]]):

```fuga clean open=library size=2x1
(defrecord Punkt (pos Vec2) (hell Float))
(let [t (generate (rel 1.0) (fn [p] (Punkt :pos p.uv :hell 0.5)))]
  t.hell)
```

Mit Feldern aus Zahlen hält es an `generate`: Ein Raster aus Records kennt es nicht (Kasten `raster-signatures` in [[67-rasters]]):

```fuga clean open=raster-signatures size=2x1
(defrecord Punkt (x Float) (hell Float))
(let [t (generate (rel 1.0) (fn [p] (Punkt :x p.uv.x :hell 0.5)))]
  t.hell)
```
