---
type: rule
id: RASTER-13
title: "Die erste Zeile liegt oben"
status: decided
decisions:
  - "[[ADR-0058]]"
implementation: "kein eigener Code: Das Modell gibt das Raster mit seiner ersten Zeile zuerst aus; wo der Bildschirm oben hat, sieht es nicht"
---
# RASTER-13 Die erste Zeile liegt oben

> Die Zeile eines Rasters mit `p.px.y` gleich 0 liegt an einem Ausgang oben.

Satz N35 zu F5, Karte 5 ([[ADR-0058]]). Ein Bild, dessen erste Zeile hell ist, mit `output` auf einen Bildschirm: Die helle Zeile ist oben. Das gilt auch für `draw`, wenn es später kommt (Karte 6). Im Modell steht die erste Zeile zuerst:

```fuga clean value=() effects=1x2[1.0|0.0]->main size=1x2
(output main (generate (rel 1.0) (fn [p] (if (< p.px.y 1) 1.0 0.0))))
```

`draw` ist seit [[ADR-0094]] da: Die Kamera ohne Angabe bildet die Hälfte der Welt mit y über 0 auf die erste Zeile ab ([[CAM-08]]), an einem Ausgang also nach oben. Ein Rechteck der Welt von y = 0 bis 1:

```pycon
>>> show_value(run_ticks(read('(draw (mesh [(vec2 -1.0 0.0) (vec2 1.0 0.0) (vec2 -1.0 1.0) (vec2 1.0 0.0) (vec2 1.0 1.0) (vec2 -1.0 1.0)]) :fragment (fn [f i] (rgb 1.0 1.0 1.0)))'), 1, (1, 2))[0][0])
'1x2[(1.0 1.0 1.0 1.0)|(0.0 0.0 0.0 0.0)]'
```
