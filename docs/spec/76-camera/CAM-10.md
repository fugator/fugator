---
type: rule
id: CAM-10
title: "RASTER-12 meint bei draw das Ziel"
status: decided
decisions:
  - "[[ADR-0094]]"
implementation: "kein eigener Code: Die Probepunkte liegen im Raum des Ziels ([[DRAW-40]]), die Eckpunkte in der Welt ([[CAM-02]]), und die Kamera bildet die Welt dorthin ab ([[CAM-06]])."
---
# CAM-10 [[RASTER-12]] meint bei `draw` das Ziel

> Bei `draw` meint [[RASTER-12]] den Raum des Ziels, in dem Texel und Probepunkte liegen; die Lagen der Eckpunkte liegen in der Welt.

Satz N9, der Konflikt F14 ([[ADR-0094]]): Der Wortlaut von [[RASTER-12]] bleibt. Auf einem Ziel mit 4 × 1 Texeln geht der Raum des Ziels in x von 0 bis 1, wie bei `generate`:

```fuga clean value=4x1[0.125;0.375;0.625;0.875] size=4x1
(generate (rel 1.0) (fn [p] p.uv.x))
```

Die Welt dagegen geht dort unter der Kamera ohne Angabe ([[CAM-08]]) in x von −4 bis 4. Ein Rechteck aus zwei Dreiecken von x = 0 bis x = 2 liegt im dritten Texel:

```pycon
>>> picture('''(let [m (mesh [(vec2 0.0 -1.0) (vec2 2.0 -1.0) (vec2 2.0 1.0) (vec2 0.0 -1.0) (vec2 2.0 1.0) (vec2 0.0 1.0)])]
...   (draw m :fragment (fn [f i] (rgb 1.0 1.0 1.0))))''', 4, 1)
'4x1[0.0;0.0;1.0;0.0]'
```
