---
type: rule
id: RASTER-41
title: "Ein Raster als Bedingung von when, every-when und reset-when"
status: decided
diagnostic: E-LIFT-01
decisions:
  - "[[ADR-0058]]"
implementation: ""lifted_condition in [[GPU-30]] prüft die Bedingung von if, when, every-when und reset-when.""
---
# RASTER-41 Ein Raster als Bedingung von when, every-when und reset-when

> Ein Raster als Bedingung von `when`, `every-when` oder `reset-when` ist `E-LIFT-01`, auch ein Raster mit null Dimensionen.

Satz N33 zu P14 ([[ADR-0058]]), wie `if` und `match` in 9.2:

```fuga finding=E-LIFT-01@2 size=2x2
(let [a (generate (rel 1.0) (fn [p] (+ (* 2.0 p.uv.x) (- (* 4.0 p.uv.y) 0.5))))]
  (every-when (< 0.5 (mean a :else 0.0)) 1))
```

```fuga finding=E-LIFT-01@2 size=2x2
(let [a (generate (rel 1.0) (fn [p] (+ (* 2.0 p.uv.x) (- (* 4.0 p.uv.y) 0.5))))]
  (reset-when (< 2.5 a) (prev a a)))
```

```fuga finding=E-LIFT-01@2 size=2x2
(let [a (generate (rel 1.0) (fn [p] (+ (* 2.0 p.uv.x) (- (* 4.0 p.uv.y) 0.5))))]
  (when (< 0.5 (sum a)) (nothing)))
```

Über `readback` geht es ([[GPU-49]]):

```fuga clean value=1,1 size=2x2
(let [a (generate (rel 1.0) (fn [p] (+ (* 2.0 p.uv.x) (- (* 4.0 p.uv.y) 0.5))))]
  (every-when (< 0.5 (readback (mean a :else 0.0) 0.0)) 1))
```
