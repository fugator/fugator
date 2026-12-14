---
type: rule
id: GPU-09
title: "Nichts wandert von selbst auf die CPU"
status: decided
source: "W7 Regel 2"
decisions:
  - "[[ADR-0058]]"
implementation: "lifted_condition in [[GPU-30]]; readback in [[GPU-49]]."
---
# GPU-09 Nichts wandert von selbst auf die CPU

> Der Compiler verlegt nie etwas auf die CPU, weil es auf der GPU nicht geht, und fügt nie von selbst einen `readback` ein.

Der Satz aus W7 Regel 2, wörtlich ([[ADR-0058]], Z1.6). `(if (< 0.5 (mean a :else 0.0)) x y)` ist `E-LIFT-01`; mit `readback` als Bedingung geht es, einen Tick später ([[RASTER-39]]):

```fuga finding=E-LIFT-01@4 size=2x2
(let [a (generate (rel 1.0) (fn [p] (+ (* 2.0 p.uv.x) (- (* 4.0 p.uv.y) 0.5))))
      x 1
      y 2]
  (if (< 0.5 (mean a :else 0.0)) x y))
```

```fuga clean value=2,1 size=2x2
(let [a (generate (rel 1.0) (fn [p] (+ (* 2.0 p.uv.x) (- (* 4.0 p.uv.y) 0.5))))
      x 1
      y 2]
  (if (< 0.5 (readback (mean a :else 0.0) 0.0)) x y))
```
