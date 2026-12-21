---
type: rule
id: DRAW-28
title: "Instanzen aus einem Raster"
status: decided
decisions:
  - "[[ADR-0094]]"
implementation: "`instances_of` in [[DRAW-26]] gibt ein Raster Texel für Texel; ihren Typ sieht der Prüfer nicht (Kasten `raster-signatures` in [[67-rasters]])."
---
# DRAW-28 Instanzen aus einem Raster

> Über die Texel eines Rasters ist `i` der Wert des Texels.

Satz N20a, aus N13 von [[ADR-0092]] ([[ADR-0094]], P2). Ein Raster mit den Texeln 0.25 und 0.75: Mit `:blend :add` mischen beide Instanzen ihr Rot ins selbe Dreieck, zusammen 1.0 oben links.

```pycon
>>> picture('''(draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)])
...   :instances (generate (vox 2 1 1) (fn [p] (if (= p.px.x 0) 0.25 0.75))) :blend :add
...   :fragment (fn [f i] (rgb i 0.0 0.0)))''', 2, 2, 'r')
'2x2[1.0;0.375|0.375;0.0]'
```
