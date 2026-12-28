---
type: rule
id: GPU-93
title: "Eine gemeinsame Kante auf der GPU"
status: proposed
decisions:
  - "[[ADR-0181]]"
implementation: "Das Modell rechnet auf jedem Ort die Bedeutung ([[GPU-16]]); was eine GPU davon abweichen darf, rechnet es nicht."
---
# GPU-93 Eine gemeinsame Kante auf der GPU

> Haben zwei Dreiecke auf der GPU zwei Ecken gemeinsam und liegen sie, von der Kamera abgebildet, auf den beiden Seiten der Kante dazwischen, so liegt auch auf der GPU jeder Probepunkt auf genau einer dieser Seiten.

Satz 6 ([[ADR-0181]]). In der Bedeutung folgt es aus [[DRAW-41]]: Ein Punkt genau auf der Kante gehört dem Dreieck, für das sie oben oder links liegt. Nach [[GPU-90]] allein dürfte eine GPU ihn beiden Dreiecken geben oder keinem, und durch ein geschlossenes Mesh schiene in einzelnen Texeln der Hintergrund. Beide Dreiecke müssen die Kante darum mit denselben Schritten rechnen. Das Quadrat aus zwei Dreiecken deckt auf jeder GPU jeden Probepunkt, auch die auf seiner Diagonalen:

```pycon
>>> weiss = ':fragment (fn [f i] (rgb 1.0 1.0 1.0))'
>>> picture(f'(draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0) (vec2 1.0 1.0) (vec2 1.0 -1.0) (vec2 -1.0 -1.0)]) {weiss})', 2, 2)
'2x2[1.0;1.0|1.0;1.0]'
```

Keinen Punkt decken beide: Mit `:blend :add` und einem Viertel Rot steht überall 0.25. Deckten beide die vier Punkte auf der Diagonalen, stünde dort 0.3125:

```pycon
>>> viertel = ':blend :add :fragment (fn [f i] (rgb 0.25 0.0 0.0))'
>>> picture(f'(draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0) (vec2 1.0 1.0) (vec2 1.0 -1.0) (vec2 -1.0 -1.0)]) {viertel})', 2, 2, 'r')
'2x2[0.25;0.25|0.25;0.25]'
```

Liegen beide im Bild auf derselben Seite der Kante, überdecken sie sich, und der Satz sagt dazu nichts. So ist es auch am Umriss eines Körpers, wo ein Dreieck nach vorn und eines nach hinten zeigt:

```pycon
>>> viertel = ':blend :add :fragment (fn [f i] (rgb 0.25 0.0 0.0))'
>>> picture(f'(draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0) (vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) {viertel})', 2, 2, 'r')
'2x2[0.5;0.1875|0.1875;0.0]'
```

Gemeinsam sind zwei Ecken, wenn die GPU für beide Dreiecke dieselben Zahlen hat. Zwei Ecken, die nur in der Bedeutung zusammenfallen, weil zwei verschiedene Rechnungen dort dieselbe Zahl geben, dürfen auf der GPU um eine letzte Stelle auseinander liegen ([[AN-03]]), und dazwischen kann ein Probepunkt frei bleiben.
