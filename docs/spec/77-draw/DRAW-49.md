---
type: rule
id: DRAW-49
title: "Das Feld depth"
status: decided
decisions:
  - "[[ADR-0094]]"
implementation: "`finished` in [[DRAW-42]]."
---
# DRAW-49 Das Feld depth

> Das Feld `depth` hat je Texel die kleinste Tiefe seiner Probepunkte.

Satz N35b ([[ADR-0094]], P11). Die Tiefe ist ein Abstand in Einheiten der Welt, kein Wert zwischen 0 und 1 wie im Tiefenpuffer einer GPU; ein Texel ohne Form hat `far`. Das Dreieck aus [[DRAW-35]], schräg, mit der Ecke (2, 2) bei z = −8: Die Tiefe wächst zu dieser Ecke hin, und jedes Texel hat die kleinste seiner Probepunkte:

```pycon
>>> picture('''(draw (mesh [(vec3 -1.0 1.0 0.0) (vec3 2.0 2.0 -8.0) (vec3 -1.0 -1.0 0.0)]) :depth true
...   :fragment (fn [f i] (rgb 1.0 1.0 1.0)))''', 2, 2)
'(:depth 2x2[8.258064270019531;11.1304349899292|8.258064270019531;1000.0] :color 2x2[(1.0 1.0 1.0 1.0);(0.375 0.375 0.375 0.375)|(0.375 0.375 0.375 0.375);(0.0 0.0 0.0 0.0)])'
```

Auch wenn alle Felder des Ziels nur einen Probepunkt haben ([[DRAW-44]]), kommt die Tiefe aus den 16 ([[DRAW-40]]):

```pycon
>>> picture('''(defrecord Marke (nr Int))
... (draw (mesh [(vec2 -9.0 -9.0) (vec2 9.0 -9.0) (vec2 0.0 9.0)]) :depth true :blend :replace :fragment (fn [f i] (Marke :nr 4)))''', 2, 2)
'(:depth 2x2[8.0;8.0|8.0;8.0] :nr 2x2[4;4|4;4])'
```
