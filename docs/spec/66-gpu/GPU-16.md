---
type: rule
id: GPU-16
title: "Eine Rechnung auf der GPU bedeutet dieselbe auf der CPU"
status: decided
decisions:
  - "[[ADR-0058]]"
implementation: "Das Modell rechnet jede Rechnung auf der CPU, Texel für Texel und Element für Element; was die GPU davon abweichen darf, sagt [[AN-03]]."
---
# GPU-16 Eine Rechnung auf der GPU bedeutet dieselbe auf der CPU

> Eine Rechnung auf der GPU bedeutet dieselbe Rechnung auf der CPU, Texel für Texel und Element für Element.

Satz N1 zu F1, Karte 1 „A: Wert der CPU-Referenz“ ([[ADR-0058]]). Er gilt für `generate`, Lifting, Pools und seit [[ADR-0094]] für die GPU-Slots von `draw` und die Deckung (F3). Bei 2 × 1:

```fuga clean value=2x1[0.30000001192092896;0.3499999940395355] size=2x1
(generate (rel 1.0) (fn [p] (* 0.1 (+ p.uv.x 2.75))))
```

Derselbe Ausdruck in `:fragment` von `draw` auf einem Quadrat, das das ganze Bild deckt, bei 2 × 2: `f.x` ist in der Mitte jedes Texels −0.5 und 0.5, und das Raster aus `Color` hält den Kanal in 16 Bit ([[RASTER-50]]):

```pycon
>>> [c.channels[0] for c in run_ticks(read('(draw (mesh [(vec2 -1.0 -1.0) (vec2 1.0 -1.0) (vec2 -1.0 1.0) (vec2 1.0 -1.0) (vec2 1.0 1.0) (vec2 -1.0 1.0)]) :fragment (fn [f i] (rgb (* 0.1 (+ f.x 2.75)) 0.0 0.0)))'), 1, (2, 2))[0][0].texels]
[0.2249755859375, 0.324951171875, 0.2249755859375, 0.324951171875]
```
