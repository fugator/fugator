---
type: rule
id: GPU-90
title: "Ein Probepunkt an einer Kante auf der GPU"
status: proposed
decisions:
  - "[[ADR-0184]]"
implementation: "Das Modell rechnet auf jedem Ort die Bedeutung ([[GPU-16]]); was eine GPU davon abweichen darf, rechnet es nicht."
---
# GPU-90 Ein Probepunkt an einer Kante auf der GPU

> Ob eine Form einen Probepunkt deckt, darf auf der GPU nur dann anders ausgehen als in der Bedeutung, wenn er im Bild so nahe an ihrem Rand liegt, dass die Abweichung, die [[AN-03]] den Schritten dieser Rechnung zulässt, ihn auf die andere Seite bringen kann.

Satz 3 ([[ADR-0184]]); für einen Vergleich im GPU-Körper sagt es [[GPU-74]]. Auf der Diagonalen des Dreiecks aus [[DRAW-21]] liegen genau vier Probepunkte je Texel, und es deckt sie nicht ([[DRAW-41]]). Eine GPU darf jeden davon anders sehen, also in den zwei Texeln auf der Diagonalen 0.375 bis 0.625 geben; 1.0 und 0.0 daneben gibt jede:

```pycon
>>> weiss = ':fragment (fn [f i] (rgb 1.0 1.0 1.0))'
>>> picture(f'(draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) {weiss})', 2, 2)
'2x2[1.0;0.375|0.375;0.0]'
```

Die rechte Kante des Rechtecks aus [[DRAW-40]] läuft in der Mitte zwischen zwei Spalten von Probepunkten, von jeder ein Achtel eines Texels entfernt. So weit bringt hier keine Abweichung, die [[AN-03]] zulässt, einen Punkt, und im zweiten Texel steht auf jeder GPU 0.5; dass an seiner Diagonalen nichts fehlt, sagt [[GPU-94]]:

```pycon
>>> picture('''(draw (mesh [(vec2 -2.5 1.0) (vec2 -0.5 1.0) (vec2 -2.5 -1.0) (vec2 -0.5 1.0) (vec2 -0.5 -1.0) (vec2 -2.5 -1.0)])
...   :fragment (fn [f i] (rgb 1.0 1.0 1.0)))''', 4, 2)
'4x2[1.0;0.5;0.0;0.0|1.0;0.5;0.0;0.0]'
```

Der Rand einer Form ist der Rand der Fläche, die sie in der Bedeutung deckt, auch dort, wo `near` oder `far` sie abschneidet. Ein Dreieck, das parallel zum Bild liegt, hat überall dieselbe Tiefe. Hier liegt es bei der Tiefe 10.1 knapp hinter `far` und deckt nichts, hat also auch keinen Rand; keine GPU darf es zeigen, auch wenn sie seine Tiefe um eine Stelle kleiner rechnet:

```pycon
>>> picture('''(draw (mesh [(vec3 -4.0 -4.0 -2.1) (vec3 8.0 -4.0 -2.1) (vec3 -4.0 8.0 -2.1)]) :fragment (fn [f i] (rgb 1.0 1.0 1.0))
...   :camera (camera :eye (vec3 0.0 0.0 8.0) :target (vec3 0.0 0.0 0.0) :up (vec3 0.0 1.0 0.0) :fov 14.25 :far 10.0999995))''', 2, 2)
'2x2[0.0;0.0|0.0;0.0]'
```

Für die Tiefe an einem Probepunkt ([[DRAW-47]]) und für den Punkt der Mittellinie, der zu einem Texel gehört ([[DRAW-66]]), sagt der Satz nichts; dort gilt [[GPU-16]].
