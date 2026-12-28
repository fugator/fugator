---
type: rule
id: GPU-90
title: "Ein Probepunkt an einer Kante auf der GPU"
status: proposed
decisions:
  - "[[ADR-0181]]"
implementation: "Das Modell rechnet auf jedem Ort die Bedeutung ([[GPU-16]]); was eine GPU davon abweichen darf, rechnet es nicht."
---
# GPU-90 Ein Probepunkt an einer Kante auf der GPU

> Ob eine Form einen Probepunkt deckt, darf auf der GPU nur dann anders ausgehen als in der Bedeutung, wenn die Abweichung, die [[AN-03]] den Schritten dieser Rechnung zulässt, es kippen kann.

Satz 3 ([[ADR-0181]]); für einen Vergleich im GPU-Körper sagt es [[GPU-74]]. Auf der Diagonalen des Dreiecks aus [[DRAW-21]] liegen genau vier Probepunkte je Texel, und es deckt sie nicht ([[DRAW-41]]). Eine GPU darf jeden davon anders sehen, also in den zwei Texeln auf der Diagonalen 0.375 bis 0.625 geben; 1.0 und 0.0 daneben gibt jede:

```pycon
>>> weiss = ':fragment (fn [f i] (rgb 1.0 1.0 1.0))'
>>> picture(f'(draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) {weiss})', 2, 2)
'2x2[1.0;0.375|0.375;0.0]'
```

Die rechte Kante des Rechtecks aus [[DRAW-40]] läuft in der Mitte zwischen zwei Spalten von Probepunkten, von jeder ein Achtel eines Texels entfernt. So weit bringt hier keine Abweichung, die [[AN-03]] zulässt, einen Punkt, und im zweiten Texel steht auf jeder GPU 0.5; dass an seiner Diagonalen nichts fehlt, sagt [[GPU-93]]:

```pycon
>>> picture('''(draw (mesh [(vec2 -2.5 1.0) (vec2 -0.5 1.0) (vec2 -2.5 -1.0) (vec2 -0.5 1.0) (vec2 -0.5 -1.0) (vec2 -2.5 -1.0)])
...   :fragment (fn [f i] (rgb 1.0 1.0 1.0)))''', 4, 2)
'4x2[1.0;0.5;0.0;0.0|1.0;0.5;0.0;0.0]'
```

Für die Tiefe an einem Probepunkt ([[DRAW-47]]) und für den Punkt der Mittellinie, der zu einem Texel gehört ([[DRAW-66]]), sagt der Satz nichts; dort gilt [[GPU-16]].
