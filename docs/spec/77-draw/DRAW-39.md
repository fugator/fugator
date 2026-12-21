---
type: rule
id: DRAW-39
title: "Ohne :fragment"
status: decided
decisions:
  - "[[ADR-0094]]"
implementation: "`type_slots` in [[DRAW-32]] und `triangle_value` in [[DRAW-34]]."
---
# DRAW-39 Ohne `:fragment`

> Ohne `:fragment` ist sein Wert `f.color`.

Satz N26c, aus N19 von [[ADR-0092]] ([[ADR-0094]], P5). Eckpunkte mit einem Feld `color`: Ohne `:fragment` hat jedes Pixel die Farbe, die `f` dort hat, gemischt wie jedes Feld aus `Color`:

```pycon
>>> picture('''(defrecord Ecke (pos Vec2) (color Color))
... (draw (mesh [(Ecke :pos (vec2 -1.0 1.0) :color (rgb 1.0 0.0 0.0)) (Ecke :pos (vec2 1.0 1.0) :color (rgb 0.0 1.0 0.0))
...              (Ecke :pos (vec2 -1.0 -1.0) :color (rgb 0.0 0.0 1.0))]))''', 2, 2, None)
'2x2[(0.5 0.25 0.25 1.0);(0.0 0.28125 0.09375 0.375)|(0.0 0.09375 0.28125 0.375);(0.0 0.0 0.0 0.0)]'
```

Ein Eckpunkt ohne Feld `color`, etwa ein `Vec2`, braucht `:fragment`:

```fuga finding=E-TYP-11@1 size=2x2
(draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]))
```
