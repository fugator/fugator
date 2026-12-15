---
type: rule
id: GPU-61
title: "Ein Aggregat über einen GPU-Pool nimmt die belegten Plätze in Platzordnung"
status: decided
decisions:
  - "[[ADR-0058]]"
implementation: "over_raster in [[RASTER-33]] und over_collection in [[COLL-46]]: über einen Pool auf der GPU rechnet das Aggregat wie über eine Liste und gibt einen Wert auf der GPU."
---
# GPU-61 Ein Aggregat über einen GPU-Pool nimmt die belegten Plätze in Platzordnung

> Ein Aggregat über einen GPU-Pool nimmt die belegten Plätze in Platzordnung und rechnet über sie wie über eine Liste.

Folgerung Z5 ([[ADR-0058]]). Ein Pool auf der GPU mit vier Plätzen, belegt 0 (1.0) und 2 (2.5):

```fuga clean value=gpu[3.5]
(let [ps (filter (pool Float :capacity 4 :init (fn [i] (if (= i 0) 1.0 (if (= i 2) 2.5 0.0))))
                 (fn [x] (< 0.5 x)))]
  (sum (for-each [x ps] x)))
```

Derselbe Pool auf der CPU gibt denselben Wert, ohne auf der GPU zu liegen:

```fuga clean value=3.5
(let [ps (filter (pool Float :capacity 4 :domain :cpu :init (fn [i] (if (= i 0) 1.0 (if (= i 2) 2.5 0.0))))
                 (fn [x] (< 0.5 x)))]
  (sum (for-each [x ps] x)))
```
