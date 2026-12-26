---
type: rule
id: LETTER-37
title: "Der Rand eines Zeichens"
status: decided
decisions:
  - "[[ADR-0161]]"
implementation: "`inside_polygon` in [[DRAW-41]]"
---
# LETTER-37 Der Rand eines Zeichens

> Liegt der Punkt genau auf dem Umriss, zählt er wie bei einem Dreieck nur an dessen oberen und linken Kanten.

Satz N37 zu Karte K1 ([[ADR-0161]]). Alle vier Kanten des Quadrats laufen durch Probepunkte; es deckt dieselben wie zwei Dreiecke derselben Größe:

```pycon
>>> picture('(text "a" :size 1.75)', 4, 2)
'4x2[0.0;1.0;0.75;0.0|0.0;0.75;0.5625;0.0]'
>>> picture('''(draw (mesh [(vec2 -0.875 0.875) (vec2 0.875 0.875) (vec2 0.875 -0.875) (vec2 -0.875 0.875) (vec2 0.875 -0.875) (vec2 -0.875 -0.875)])
...   :fragment (fn [f i] (rgb 1.0 1.0 1.0)))''', 4, 2)
'4x2[0.0;1.0;0.75;0.0|0.0;0.75;0.5625;0.0]'
```
