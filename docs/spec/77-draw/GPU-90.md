---
type: rule
id: GPU-90
title: "Was beim Zeichnen auf der GPU kippen darf"
status: proposed
decisions:
  - "[[ADR-0181]]"
implementation: "Das Modell rechnet auf jedem Ort die Bedeutung ([[GPU-16]]); was eine GPU davon abweichen darf, rechnet es nicht."
---
# GPU-90 Was beim Zeichnen auf der GPU kippen darf

> Ob eine Form einen Probepunkt deckt, ob sie dort näher ist und welcher Punkt der Mittellinie eines Strichs zu einem Texel gehört, darf auf der GPU nur dann anders ausgehen als in der Bedeutung, wenn die Abweichung, die [[AN-03]] jedem Schritt dieser Rechnung zulässt, es kippen kann.

Satz 3 ([[ADR-0181]]); für einen Vergleich im GPU-Körper sagt es [[GPU-74]]. Wie dort ([[GPU-76]]) zählt die Abweichung jedes Schritts und nicht, was ein Treiber umordnet: Ein umgeordneter Schritt kann beliebig weit daneben liegen. Ein Texel, an dem so ein Probepunkt liegt, ist dann der Mittelwert der Probepunkte, wie die GPU sie hat ([[DRAW-42]]). Auf der Diagonalen des Dreiecks aus [[DRAW-21]] liegen genau vier Probepunkte je Texel, und es deckt sie nicht ([[DRAW-41]]). Eine GPU darf jeden davon anders sehen, also in den zwei Texeln auf der Diagonalen 0.375 bis 0.625 geben; 1.0 und 0.0 daneben gibt jede:

```pycon
>>> weiss = ':fragment (fn [f i] (rgb 1.0 1.0 1.0))'
>>> picture(f'(draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) {weiss})', 2, 2)
'2x2[1.0;0.375|0.375;0.0]'
```

Endet eine Form in der Mitte zwischen zwei Reihen von Probepunkten, bringt keine Abweichung, die [[AN-03]] zulässt, einen davon auf die andere Seite. Das Rechteck aus [[DRAW-40]] gibt auf jeder GPU 0.5 im zweiten Texel:

```pycon
>>> picture('''(draw (mesh [(vec2 -2.5 1.0) (vec2 -0.5 1.0) (vec2 -2.5 -1.0) (vec2 -0.5 1.0) (vec2 -0.5 -1.0) (vec2 -2.5 -1.0)])
...   :fragment (fn [f i] (rgb 1.0 1.0 1.0)))''', 4, 2)
'4x2[1.0;0.5;0.0;0.0|1.0;0.5;0.0;0.0]'
```

Von zwei Formen in derselben Ebene ist keine näher, und in der Bedeutung bleibt die frühere ([[DRAW-47]]). Rechnet eine GPU die Tiefe der zweiten an einem Probepunkt um eine Stelle kleiner, darf sie dort die zweite zeigen; das Modell gibt überall Blau. Liegt die zweite 0.5 weiter hinten, zeigt jede GPU Blau, und 0.5 weiter vorn zeigt jede Rot:

```pycon
>>> eben = '''(defrecord Ecke (pos Vec3) (color Color))
... (let [blau (rgb 0.0 0.0 1.0) rot (rgb 1.0 0.0 0.0)]
...   (draw (mesh [(Ecke :pos (vec3 -4.0 -4.0 0.0) :color blau) (Ecke :pos (vec3 8.0 -4.0 0.0) :color blau) (Ecke :pos (vec3 -4.0 8.0 0.0) :color blau)
...                (Ecke :pos (vec3 4.0 4.0 {z}) :color rot) (Ecke :pos (vec3 -8.0 4.0 {z}) :color rot) (Ecke :pos (vec3 4.0 -8.0 {z}) :color rot)])
...     :depth true))'''
>>> picture(eben.format(z='0.0'), 1, 1)
'(:depth 1x1[8.0] :color 1x1[(0.0 0.0 1.0 1.0)])'
>>> picture(eben.format(z='-0.5'), 1, 1), picture(eben.format(z='0.5'), 1, 1)
('(:depth 1x1[8.0] :color 1x1[(0.0 0.0 1.0 1.0)])', '(:depth 1x1[7.5] :color 1x1[(1.0 0.0 0.0 1.0)])')
```

Ändert sich die Farbe entlang eines Strichs, kommt die eines Texels von einem Punkt der Mittellinie ([[DRAW-65]], [[DRAW-66]]). Dieser Strich läuft links rot hinunter und rechts blau wieder hinauf. Die Mitte des einzigen Texels liegt gleich weit von beiden Seiten; in der Bedeutung zählt die frühere, und eine GPU darf hier Blau geben. Bei zwei Texeln liegt jeder klar auf einer Seite, und jede GPU gibt Rot und Blau:

```pycon
>>> haken = '''(defrecord Ecke (pos Vec2) (color Color))
... (defrecord Spur (curve (Curve Ecke)) (width Float))
... (let [rot (rgb 1.0 0.0 0.0) blau (rgb 0.0 0.0 1.0)
...       a (Ecke :pos (vec2 -1.0 9.0) :color rot) b (Ecke :pos (vec2 -1.0 -9.0) :color rot)
...       c (Ecke :pos (vec2 1.0 -9.0) :color blau) d (Ecke :pos (vec2 1.0 9.0) :color blau)]
...   (draw-strokes [(Spur :width 3.0 :curve (curve [a a b b b c c c d d]))]))'''
>>> picture(haken, 1, 1, None), picture(haken, 2, 1, None)
('1x1[(1.0 0.0 0.0 1.0)]', '2x1[(1.0 0.0 0.0 1.0);(0.0 0.0 1.0 1.0)]')
```
