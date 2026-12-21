---
type: rule
id: DRAW-10
title: "Die leere Kurve"
status: decided
decisions:
  - "[[ADR-0094]]"
implementation: "kein eigener Code: Eine leere Kurve hat kein Stück ([[DRAW-08]]), und ein Strich ohne Stück deckt nichts."
---
# DRAW-10 Die leere Kurve

> Eine leere Kurve zeichnet nichts.

Satz N53a ([[ADR-0094]], Nachtrag vom 19.12.2026, 13:41 UTC). Ohne Warnung: Ein Strich, der mit `(curve)` beginnt wie im Drehbuch von [[SRC-05]], warnt nicht in jedem Tick.

```pycon
>>> picture('''(defrecord Spur (curve (Curve Vec2)) (width Float) (color Color))
... (draw-strokes [(Spur :curve (curve (list Vec2)) :width 1.0 :color (rgb 1.0 1.0 1.0))])''', 2, 2)
'2x2[0.0;0.0|0.0;0.0]'
```
