---
type: rule
id: GPU-91
title: "Eine gemeinsame Kante auf der GPU"
status: proposed
decisions:
  - "[[ADR-0181]]"
implementation: "Das Modell rechnet auf jedem Ort die Bedeutung ([[GPU-16]]); was eine GPU davon abweichen darf, rechnet es nicht."
---
# GPU-91 Eine gemeinsame Kante auf der GPU

> Haben zwei Dreiecke eine Kante gemeinsam und liegen auf ihren beiden Seiten, bleibt auch auf der GPU an dieser Kante keine Lücke, und keinen Probepunkt dort decken beide.

Satz 4 ([[ADR-0181]]). In der Bedeutung folgt es aus [[DRAW-41]]: Ein Punkt genau auf der Kante gehört dem Dreieck, für das sie oben oder links liegt. Nach [[GPU-90]] allein dürfte eine GPU ihn beiden Dreiecken geben oder keinem, und durch ein geschlossenes Mesh schiene in einzelnen Texeln der Hintergrund. Beide Dreiecke müssen die Kante darum mit denselben Schritten rechnen. Das Quadrat aus zwei Dreiecken deckt auf jeder GPU jeden Probepunkt, auch die auf seiner Diagonalen:

```pycon
>>> weiss = ':fragment (fn [f i] (rgb 1.0 1.0 1.0))'
>>> picture(f'(draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0) (vec2 1.0 1.0) (vec2 1.0 -1.0) (vec2 -1.0 -1.0)]) {weiss})', 2, 2)
'2x2[1.0;1.0|1.0;1.0]'
```

Keinen Punkt decken beide: Mit `:blend :add` und einem Viertel Rot steht nirgends 0.5:

```pycon
>>> viertel = ':blend :add :fragment (fn [f i] (rgb 0.25 0.0 0.0))'
>>> picture(f'(draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0) (vec2 1.0 1.0) (vec2 1.0 -1.0) (vec2 -1.0 -1.0)]) {viertel})', 2, 2, 'r')
'2x2[0.25;0.25|0.25;0.25]'
```

Liegen beide auf derselben Seite der Kante, überdecken sie sich, und der Satz sagt dazu nichts:

```pycon
>>> viertel = ':blend :add :fragment (fn [f i] (rgb 0.25 0.0 0.0))'
>>> picture(f'(draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0) (vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) {viertel})', 2, 2, 'r')
'2x2[0.5;0.1875|0.1875;0.0]'
```
