---
type: rule
id: DRAW-48
title: "Mit :depth true ein Record aus Rastern"
status: decided
decisions:
  - "[[ADR-0094]]"
implementation: "`finished` in [[DRAW-42]]."
---
# DRAW-48 Mit `:depth true` ein Record aus Rastern

> Mit `:depth true` ergibt `draw` einen Record aus Rastern mit dem Feld `depth` und den Feldern des Werts von `:fragment`, bei einer `Color` dem Feld `color`.

Satz N35a ([[ADR-0094]], P11). Der Record hat keinen eigenen Typ; er zeigt sich mit seinen Feldern, `depth` zuerst ([[77-draw]]):

```pycon
>>> picture('(draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :depth true :fragment (fn [f i] (rgb 1.0 1.0 1.0)))', 2, 2)
'(:depth 2x2[8.0;8.0|8.0;1000.0] :color 2x2[(1.0 1.0 1.0 1.0);(0.375 0.375 0.375 0.375)|(0.375 0.375 0.375 0.375);(0.0 0.0 0.0 0.0)])'
```

Seine Felder liest man wie die eines Records:

```fuga clean size=2x2 value=2x2[8.0;8.0|8.0;1000.0]
(let [b (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :depth true :fragment (fn [f i] (rgb 1.0 1.0 1.0)))]
  b.depth)
```
