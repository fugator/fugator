---
type: rule
id: RASTER-08
title: "Ein Raster von Records ist ein Record aus Rastern"
status: decided
decisions:
  - "[[ADR-0058]]"
implementation: "`field_of_raster` in [[RASTER-81]] und `per_field` in [[67-rasters]]."
---
# RASTER-08 Ein Raster von Records ist ein Record aus Rastern

> Ein Raster von Records ist ein Record aus Rastern: Ein Feld daraus ist ein Raster, und jede Rechnung, jede Randregel und jedes Format gilt Feld für Feld.

Folgerung Z6 ([[ADR-0058]]), aus E9 Regel 2, 3 und 15. Im Dokument ergibt bei 2 × 1 `t.hell` das Raster `[0.5 0.5]`, und `t` links außerhalb mit `:edge :zero` gelesen einen `Punkt` mit `pos` (0, 0) und `hell` 0.0. So rechnet es:

```fuga clean value=2x1[0.5;0.5] size=2x1
(defrecord Punkt (pos Vec2) (hell Float))
(let [t (generate (rel 1.0) (fn [p] (Punkt :pos p.uv :hell 0.5)))]
  t.hell)
```

```fuga clean value=gpu[0.0] size=2x1
(defrecord Punkt (pos Vec2) (hell Float))
(let [t (generate (rel 1.0) (fn [p] (Punkt :pos p.uv :hell 0.5)))
      links (texel t (ivec2 -1 0) :edge :zero)]
  (+ links.hell links.pos.x))
```

„Jede Rechnung“ meint die Rechnungen, die der Record hat (Folgerung Z9 in [[ADR-0111]]): `+` hat er nicht, und dann hat es auch das Raster nicht:

```fuga finding=E-TYP-09@3 size=2x1
(defrecord Punkt (pos Vec2) (hell Float))
(let [t (generate (rel 1.0) (fn [p] (Punkt :pos p.uv :hell 0.5)))]
  (+ t t))
```

Ebenso mit Feldern aus Zahlen:

```fuga clean value=2x1[0.5;0.5] size=2x1
(defrecord Punkt (x Float) (hell Float))
(let [t (generate (rel 1.0) (fn [p] (Punkt :x p.uv.x :hell 0.5)))]
  t.hell)
```
