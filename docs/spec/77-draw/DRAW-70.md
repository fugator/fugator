---
type: rule
id: DRAW-70
title: "Die Breite ist der Durchmesser"
status: decided
decisions:
  - "[[ADR-0094]]"
implementation: "`tube_gap` in [[DRAW-52]] nimmt die Hälfte der Breite als Radius."
---
# DRAW-70 Die Breite ist der Durchmesser

> Die Breite eines Strichs ist der Durchmesser seiner Röhre in Einheiten der Welt.

Satz N48 ([[ADR-0094]], P12). Das Beispiel der Karte K2, „A: Ja, 16 Probepunkte“: ein Strich von (−1, 1) nach (1, −1) mit der Breite 0.5 auf 4 × 4, wo ein Texel 0.5 breit ist. Er ist ein Texel breit, und an seinem Rand decken die Probepunkte die Texel zu Teilen:

```pycon
>>> picture('''(defrecord Spur (curve (Curve Vec2)) (width Float) (color Color))
... (draw-strokes [(Spur :curve (curve [(vec2 -1.0 1.0) (vec2 -1.0 1.0) (vec2 1.0 -1.0) (vec2 1.0 -1.0)]) :width 0.5 :color (rgb 1.0 1.0 1.0))])''', 4, 4)
'4x4[0.875;0.1875;0.0;0.0|0.1875;0.875;0.1875;0.0|0.0;0.1875;0.875;0.1875|0.0;0.0;0.1875;0.875]'
```
