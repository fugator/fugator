---
type: rule
id: GPU-15
title: "Was pro Element ist, darf auf der GPU liegen"
status: decided
source: "E10, Grundsatz"
decisions:
  - "[[ADR-0058]]"
implementation: "Über einen Pool auf der GPU liefern count, filter und for-each Werte auf der GPU ([[GPU-03]], [[RASTER-33]])."
---
# GPU-15 Was pro Element ist, darf auf der GPU liegen

> Die Zahl der Elemente in einem Pass und alles pro Pixel oder Element darf auf der GPU liegen.

Der Satz aus E10, wörtlich ([[ADR-0058]], Z1.43). Über einen GPU-Pool sind beide erlaubt; die Zahl liegt auf der GPU:

```fuga clean value=gpu[1]
(let [ps (pool Float :capacity 2 :init (fn [i] (if (< i 1) 0.25 0.75)))]
  (count (filter ps (fn [x] (< 0.5 x)))))
```

```fuga clean value=gpu<_|1.5>
(let [ps (pool Float :capacity 2 :init (fn [i] (if (< i 1) 0.25 0.75)))]
  (for-each [x (filter ps (fn [x] (< 0.5 x)))] (* x 2.0)))
```
