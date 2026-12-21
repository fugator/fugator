---
type: rule
id: DRAW-11
title: "Eckpunkte ohne volles Stück"
status: decided
decisions:
  - "[[ADR-0094]]"
implementation: "Die Eckpunkte nach dem letzten vollen Stück gehören zu keinem ([[DRAW-08]]); die Warnung zeigt das Modell nicht (Kasten `warnings` in [[20-expressions]])."
---
# DRAW-11 Eckpunkte ohne volles Stück

> Ein, zwei oder drei Eckpunkte, und ein oder zwei nach dem letzten vollen Stück, zeichnen nichts und geben eine Warnung zur Laufzeit.

Satz N53b ([[ADR-0094]], Nachtrag vom 19.12.2026, 13:41 UTC). Zwei Eckpunkte zeichnen nichts:

```pycon
>>> spur = '(defrecord Spur (curve (Curve Vec2)) (width Float) (color Color))\n'
>>> picture(spur + '(draw-strokes [(Spur :curve (curve [(vec2 -1.0 0.0) (vec2 1.0 0.0)]) :width 1.0 :color (rgb 1.0 1.0 1.0))])', 2, 2)
'2x2[0.0;0.0|0.0;0.0]'
```

Ein fünfter Eckpunkt nach dem Stück von [[DRAW-08]] zeichnet nichts, das Stück bleibt:

```pycon
>>> spur = '(defrecord Spur (curve (Curve Vec2)) (width Float) (color Color))\n'
>>> gerade = '(vec2 -3.5 -0.5) (vec2 -3.5 -0.5) (vec2 3.5 -0.5) (vec2 3.5 -0.5)'
>>> strich = spur + '(draw-strokes [(Spur :curve (curve [{}]) :width 1.0 :color (rgb 1.0 1.0 1.0))])'
>>> picture(strich.format(gerade + ' (vec2 4.0 1.0)'), 8, 2) == picture(strich.format(gerade), 8, 2)
True
```
