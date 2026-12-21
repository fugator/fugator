---
type: rule
id: RASTER-53
title: "Color ist linear und vormultipliziert"
status: decided
source: "E12"
decisions:
  - "[[ADR-0058]]"
implementation: "`rgba` in [[73-library]]: Es multipliziert `r`, `g` und `b` mit `a`."
---
# RASTER-53 Color ist linear und vormultipliziert

> `Color` ist linear und vormultipliziert; `(rgba r g b a)` multipliziert selbst.

Der Satz aus E12, wörtlich ([[ADR-0058]], Z1.58). `(rgba 1.0 0.0 0.0 0.5)` ist die Farbe (0.5, 0.0, 0.0, 0.5):

```fuga clean value=0.5
(let [c (rgba 1.0 0.0 0.0 0.5)]
  c.r)
```

Mit `draw` ([[ADR-0094]]): Dieselbe Farbe auf einem Quadrat, das das ganze Bild deckt, gibt jedem Texel (0.5, 0, 0, 0.5); über Blau gemischt mit `:over` ([[DRAW-43]]) ist es (0.5, 0, 0.5, 1), denn Blau scheint zur Hälfte durch, und Rot ist schon mit 0.5 multipliziert:

```pycon
>>> quadrat = '(mesh [(vec2 -1.0 -1.0) (vec2 1.0 -1.0) (vec2 -1.0 1.0) (vec2 1.0 -1.0) (vec2 1.0 1.0) (vec2 -1.0 1.0)])'
>>> show_value(run_ticks(read(f'(draw {quadrat} :fragment (fn [f i] (rgba 1.0 0.0 0.0 0.5)))'), 1, (1, 1))[0][0])
'1x1[(0.5 0.0 0.0 0.5)]'
>>> show_value(run_ticks(read(f'(let [z (draw {quadrat} :fragment (fn [f i] (rgb 0.0 0.0 1.0)))] (draw {quadrat} :into z :fragment (fn [f i] (rgba 1.0 0.0 0.0 0.5))))'), 1, (1, 1))[0][0])
'1x1[(0.5 0.0 0.5 1.0)]'
```
