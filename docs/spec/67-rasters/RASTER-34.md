---
type: rule
id: RASTER-34
title: "Kein Lifting für if und match"
status: decided
source: "E9 Regel 8"
decisions:
  - "[[ADR-0058]]"
implementation: "lifted_condition in [[GPU-30]]."
---
# RASTER-34 Kein Lifting für if und match

> Kein Lifting für `if` und `match`; pro Pixel wählt `select`.

Der Satz aus E9 Regel 8, wörtlich ([[ADR-0058]], Z1.29). `if` über ein Raster ist die Zeile `E-LIFT-01` von 9.2 ([[GPU-30]]); pro Texel wählt `select` ([[RASTER-35]]). Ob das Raster `a` neben `0.0` in den Zweigen des `if` dazu ein Fehler ist ([[TYPE-04]]), sagen die Typen der Raster, die der Prüfer nicht kennt, und dort hält er an (Kasten `raster-signatures` in [[67-rasters]]):

```fuga finding=E-LIFT-01@2 open=raster-signatures size=2x2
(let [a (generate (rel 1.0) (fn [p] (+ (* 2.0 p.uv.x) (- (* 4.0 p.uv.y) 0.5))))]
  (if (< 2.5 a) a 0.0))
```

Mit `select` rechnet es jeden Texel für sich:

```fuga clean value=2x2[0.0;0.0|3.0;4.0] size=2x2
(let [a (generate (rel 1.0) (fn [p] (+ (* 2.0 p.uv.x) (- (* 4.0 p.uv.y) 0.5))))]
  (select (< 2.5 a) a 0.0))
```

Über ein Raster ist auch `match` `E-LIFT-01` ([[GPU-30]]):

```fuga finding=E-LIFT-01@2 size=2x2
(let [a (generate (rel 1.0) (fn [p] (+ (* 2.0 p.uv.x) (- (* 4.0 p.uv.y) 0.5))))]
  (match a (x x)))
```
