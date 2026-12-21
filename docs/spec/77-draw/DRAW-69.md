---
type: rule
id: DRAW-69
title: "Ohne :fragment flach in der Farbe des Strichs"
status: decided
decisions:
  - "[[ADR-0094]]"
implementation: "`stroke_value` in [[DRAW-65]] gibt ohne `:fragment` die Farbe des Strichs an dem Punkt aus [[DRAW-66]]."
---
# DRAW-69 Ohne `:fragment` flach in der Farbe des Strichs

> Ohne `:fragment` hat eine Röhre in jedem Probepunkt, den sie deckt, die Farbe ihres Strichs.

Satz N47 im Wortlaut des Nachtrags vom 19.12.2026, 13:41 UTC ([[ADR-0094]], Karte K8, „A: Flach in seiner Farbe“). Das Beispiel der Karte: ein waagrechter weißer Strich von (−3, 0) bis (3, 0) mit der Breite 1.0 auf 8 × 8 deckt die Zeilen 2 bis 5 ganz, und in Spalte 4 ist er dort überall gleich hell, 1.0, ohne dunkle Ränder:

```pycon
>>> bild = run_ticks(read('''(defrecord Spur (curve (Curve Vec2)) (width Float) (color Color))
... (draw-strokes [(Spur :curve (curve [(vec2 -3.0 0.0) (vec2 -3.0 0.0) (vec2 3.0 0.0) (vec2 3.0 0.0)]) :width 1.0 :color (rgb 1.0 1.0 1.0))])'''), 1, (8, 8))[0][0]
>>> [show_value(bild.texels[row * 8 + 4]) for row in range(1, 7)]
['(0.0 0.0 0.0 0.0)', '(1.0 1.0 1.0 1.0)', '(1.0 1.0 1.0 1.0)', '(1.0 1.0 1.0 1.0)', '(1.0 1.0 1.0 1.0)', '(0.0 0.0 0.0 0.0)']
```

Ändert sich die Farbe entlang der Kurve, ist es die aus [[DRAW-65]], einmal je Texel gerechnet.
