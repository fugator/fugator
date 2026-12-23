---
type: rule
id: DEVICE-34
title: "Was Camera liefert"
status: decided
decisions:
  - "[[ADR-0124]]"
---
# DEVICE-34 Was Camera liefert

> Ein Gerät der Art `Camera` hat einen Ausgang `image` vom Typ `(Texture Color)`.

Satz N34 zu P8 ([[ADR-0124]]). Die Bilder einer Kamera schreibt ein Drehbuch noch nicht: Ein Raster aus `Color` rechnet `generate` im Modell nicht (Kasten `raster-signatures` in [[67-rasters]]).

```fuga clean value=() size=2x1
(Camera kamera :size [1 1])
(output main (port kamera image))
```
```pycon
>>> [[(str(v), target) for target, v, line in effects] for value, effects in run_session('(Camera k :size [1 1])\n(output main (port k image))', 1)]
[[('1x1[(0.0 0.0 0.0 0.0)]', 'main')]]
```

Eine Zeile des Drehbuchs mit etwas anderem als einem Bild kennt das Modell nicht:

```fuga clean open=signatures ticks=2 size=2x1
(Camera kamera :size [1 1])
(output main (port kamera image))
;; @ 1 kamera image 0.5
```

Ein Bild ist kein Wert für eine Lampe:

```fuga finding=E-LIFT-01@2
(Camera kamera)
(if (port kamera image) 1.0 2.0)
```

## Modell

```python
HOLDS[IMAGE] = lambda value, args, holds: isinstance(value, Raster)
```
