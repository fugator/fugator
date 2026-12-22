---
type: rule
id: CAM-02
title: "Eine Lage Vec2 liegt bei z = 0"
status: decided
decisions:
  - "[[ADR-0094]]"
implementation: "`position` in [[77-draw]] macht aus einer Lage `Vec2` (x, y) den Punkt (x, y, 0)."
---
# CAM-02 Eine Lage `Vec2` liegt bei z = 0

> Eine Lage `Vec2` (x, y) beim Zeichnen ist der Punkt (x, y, 0) der Welt.

Satz N2 ([[ADR-0094]], F10). Ein Strich aus `Vec3` mit z = 0 zeichnet dasselbe wie derselbe Strich aus `Vec2`:

```pycon
>>> spur = '(defrecord Spur (curve (Curve {v})) (width Float) (color Color))\n'
>>> a = picture(spur.format(v='Vec2') + '(draw-strokes [(Spur :curve (curve [(vec2 -3.5 -0.5) (vec2 -3.5 -0.5) (vec2 3.5 -0.5) (vec2 3.5 -0.5)]) :width 1.0 :color (rgb 1.0 1.0 1.0))])', 8, 2)
>>> b = picture(spur.format(v='Vec3') + '(draw-strokes [(Spur :curve (curve [(vec3 -3.5 -0.5 0.0) (vec3 -3.5 -0.5 0.0) (vec3 3.5 -0.5 0.0) (vec3 3.5 -0.5 0.0)]) :width 1.0 :color (rgb 1.0 1.0 1.0))])', 8, 2)
>>> a == b, a
(True, '8x2[0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0|0.9375;1.0;1.0;1.0;1.0;1.0;1.0;0.9375]')
```

Hat ein Element von `draw-strokes` eine Pose, ist (x, y, 0) ein Punkt der Ebene seines Bilds, und erst die Pose legt ihn in die Welt ([[POSE-24]], [[ADR-0105]]).

## Modell

`position` in [[77-draw]] macht aus einem Eckpunkt aus `Vec2` den Punkt (x, y, 0).
