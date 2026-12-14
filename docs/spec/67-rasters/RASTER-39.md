---
type: rule
id: RASTER-39
title: "Auf oberster Ebene ein Wert der CPU"
status: decided
source: "E8"
decisions:
  - "[[ADR-0058]]"
implementation: ""lifted_condition in [[GPU-30]] und [[RASTER-41]]; readback in [[GPU-49]].""
---
# RASTER-39 Auf oberster Ebene ein Wert der CPU

> Oberste Ebene: CPU-Wert (GPU-Wert nur über `readback`).

Der Satz aus E8, wörtlich ([[ADR-0058]], Z1.54). Ein Wert auf der GPU als Bedingung auf oberster Ebene ist `E-LIFT-01`:

```fuga finding=E-LIFT-01@2 size=2x2
(let [a (generate (rel 1.0) (fn [p] (+ (* 2.0 p.uv.x) (- (* 4.0 p.uv.y) 0.5))))]
  (if (< 0.5 (mean a :else 0.0)) 1 2))
```

Über `readback` geht es, einen Tick später ([[GPU-55]]):

```fuga clean value=2,1 size=2x2
(let [a (generate (rel 1.0) (fn [p] (+ (* 2.0 p.uv.x) (- (* 4.0 p.uv.y) 0.5))))]
  (if (< 0.5 (readback (mean a :else 0.0) 0.0)) 1 2))
```
