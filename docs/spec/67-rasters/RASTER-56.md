---
type: rule
id: RASTER-56
title: ":else auch über einem Raster"
status: decided
decisions:
  - "[[ADR-0058]]"
implementation: "aggregate_without_else in [[COLL-49]] mit shows_raster in [[66-gpu]]."
---
# RASTER-56 :else auch über einem Raster

> `mean`, `min-of` und `max-of` brauchen auch über einem Raster `:else` (`E-SAMMLUNG-01`).

Folgerung Z4 ([[ADR-0058]]), aus [[COLL-48]] und [[COLL-49]], die keine Ausnahme für Raster machen; [[COLL-48]] ist mit [[ADR-0080]] weggefallen, [[COLL-49]] trägt, was es sagte. Das `:else` gilt über einem Raster nie, weil es mindestens einen Texel hat ([[RASTER-20]]):

```fuga finding=E-SAMMLUNG-01@2 size=2x2
(let [a (generate (rel 1.0) (fn [p] (+ (* 2.0 p.uv.x) (- (* 4.0 p.uv.y) 0.5))))]
  (mean a))
```

```fuga clean value=gpu[2.5] size=2x2
(let [a (generate (rel 1.0) (fn [p] (+ (* 2.0 p.uv.x) (- (* 4.0 p.uv.y) 0.5))))]
  (mean a :else 0.0))
```
