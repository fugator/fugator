---
type: rule
id: DRAW-20
title: "Übrige Eckpunkte eines Mesh"
status: decided
decisions:
  - "[[ADR-0094]]"
implementation: "Die übrigen Eckpunkte gehören zu keinem Dreieck ([[DRAW-19]]); die Warnung zeigt das Modell nicht (Kasten `warnings` in [[20-expressions]])."
---
# DRAW-20 Übrige Eckpunkte eines Mesh

> Ein oder zwei übrige Eckpunkte am Ende zeichnen nichts und geben eine Warnung zur Laufzeit.

Satz N13b ([[ADR-0094]], P1). Vier Eckpunkte sind ein Dreieck; der vierte zeichnet nichts:

```pycon
>>> drei = picture('(draw (mesh [(vec2 0.0 0.0) (vec2 1.0 0.0) (vec2 0.0 1.0)]) :fragment (fn [f i] (rgb 1.0 1.0 1.0)))', 2, 2)
>>> vier = picture('(draw (mesh [(vec2 0.0 0.0) (vec2 1.0 0.0) (vec2 0.0 1.0) (vec2 1.0 1.0)]) :fragment (fn [f i] (rgb 1.0 1.0 1.0)))', 2, 2)
>>> drei == vier, vier
(True, '2x2[0.0;0.375|0.0;0.0]')
```
