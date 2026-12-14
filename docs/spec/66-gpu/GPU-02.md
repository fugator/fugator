---
type: rule
id: GPU-02
title: "Was auf der GPU liegt"
status: decided
source: "W7 Regel 1"
decisions:
  - "[[ADR-0058]]"
implementation: "Raster in [[66-gpu]] und on_the_gpu in [[GPU-03]]."
---
# GPU-02 Was auf der GPU liegt

> GPU-Werte sind Raster (`Texture`, `Volume`, `GpuValue`) und Pools ohne `:domain :cpu`.

Der Satz aus W7 Regel 1, wörtlich ([[ADR-0058]], Z1.3). `(mean a :else 0.0)` ist ein `GpuValue`:

```fuga clean value=gpu[2.5] size=2x2
(let [a (generate (rel 1.0) (fn [p] (+ (* 2.0 p.uv.x) (- (* 4.0 p.uv.y) 0.5))))]
  (mean a :else 0.0))
```

`fold` über einen Pool ohne `:domain :cpu` ist `E-GPU-09` ([[GPU-34]]); mit `:domain :cpu` ergibt es 0.0:

```fuga finding=E-GPU-09@1
(fold 0.0 (pool Float :capacity 8) (fn [s x] (+ s x)))
```

```fuga clean value=0.0
(fold 0.0 (pool Float :capacity 8 :domain :cpu) (fn [s x] (+ s x)))
```
