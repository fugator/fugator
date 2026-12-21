---
type: rule
id: CAM-07
title: "Die Tiefe"
status: decided
decisions:
  - "[[ADR-0094]]"
---
# CAM-07 Die Tiefe

> Die Tiefe eines Punkts ist v·f.

Satz N6 ([[ADR-0094]], P11). Die Tiefe ist ein Abstand entlang der Blickrichtung in Einheiten der Welt. Unter der Kamera ohne Angabe ([[CAM-08]]) hat ein Punkt bei z die Tiefe 8 − z, in binary32 gerechnet; 7.995 ist dort 7.994999885559082:

```pycon
>>> depth_of(CANVAS, (0.0, 0.0, 0.0)), depth_of(CANVAS, (1.0, 1.0, -2.0)), depth_of(CANVAS, (0.0, 0.0, single(7.995)))
(8.0, 10.0, 0.005000114440917969)
```

Was vor `near` oder hinter `far` liegt, zeichnet nichts ([[DRAW-41]], [[DRAW-53]]). Ein Dreieck, so groß, dass es bei z = −992 das ganze Ziel deckt: bei z = 7.995 ganz vor `near`, bei z = −993 mit der Tiefe 1001 über `far`; bei z = −992 ist die Tiefe genau `far`, nicht darüber, und es deckt:

```pycon
>>> tri = '(draw (mesh [(vec3 -500.0 -500.0 {z}) (vec3 1000.0 -500.0 {z}) (vec3 -500.0 1000.0 {z})]) :fragment (fn [f i] (rgb 1.0 1.0 1.0)))'
>>> picture(tri.format(z=7.995), 2, 2), picture(tri.format(z=-993.0), 2, 2), picture(tri.format(z=-992.0), 2, 2)
('2x2[0.0;0.0|0.0;0.0]', '2x2[0.0;0.0|0.0;0.0]', '2x2[1.0;1.0|1.0;1.0]')
```

## Modell

```python
def depth_of(view, q):
    return v_dot(v_sub(q, view.eye), view.f)
```
