---
type: rule
id: DRAW-37
title: "Ein Raster aus Color"
status: decided
decisions:
  - "[[ADR-0094]]"
implementation: "Welche Felder ein neues Ziel hat, nimmt der Lauf aus den Typen (`targets` in [[DRAW-38]]); `finished` in [[DRAW-42]] gibt das Raster."
---
# DRAW-37 Ein Raster aus Color

> Gibt `:fragment` eine `Color`, ist das Ziel ein Raster aus `Color`.

Satz N26a, aus N19 von [[ADR-0092]] ([[ADR-0094]], P5). Seine Kanäle hält es in 16 Bit ([[RASTER-50]]); das Mittel der Probepunkte kommt am Ende des `draw` dorthin ([[DRAW-42]]):

```pycon
>>> picture('(draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :fragment (fn [f i] (rgb 1.0 0.1 0.0)))', 2, 2, None)
'2x2[(1.0 0.0999755859375 0.0 1.0);(0.375 0.037506103515625 0.0 0.375)|(0.375 0.037506103515625 0.0 0.375);(0.0 0.0 0.0 0.0)]'
```

Ein Texel-Operator rechnet mit diesen Texeln, hier halb so hell; auch das Ergebnis liegt in 16 Bit ([[RASTER-51]]):

```fuga clean value=2x2[0.04998779296875;0.0187530517578125|0.0187530517578125;0.0] size=2x2
(let [b (* (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :fragment (fn [f i] (rgb 1.0 0.1 0.0))) 0.5)]
  b.g)
```
