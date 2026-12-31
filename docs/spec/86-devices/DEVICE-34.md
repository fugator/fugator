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

Satz N34 zu P8 ([[ADR-0124]]).

```fuga clean value=() size=2x1
(Camera kamera :size [1 1])
(output main (port kamera image))
```
```pycon
>>> [[(str(v), target) for target, v, line in effects] for value, effects in run_session('(Camera k :size [1 1])\n(output main (port k image))', 1)]
[[('1x1[(0.0 0.0 0.0 0.0)]', 'main')]]
```

Ein Drehbuch schreibt ein Bild als Ausdruck:

```pycon
>>> rot = '(Camera k :size [1 1])\n(output main (port k image))\n;; @ 1 k image (generate (pixels 1 1) (fn [p] (rgb 1.0 0.0 0.0)))'
>>> [str(v) for value, effects in run_session(rot, 2) for target, v, line in effects]
['1x1[(0.0 0.0 0.0 0.0)]', '1x1[(1.0 0.0 0.0 1.0)]']
```

Fällt die Kamera weg, zeigt das Programm hier ein anderes Bild:

```pycon
>>> ohne = '''(Camera k :size [1 1])
... (let [weiss (generate (pixels 1 1) (fn [p] (rgb 1.0 1.0 1.0)))]
...   (output main (if (ok? k) (port k image) weiss)))
... ;; @ 1 k :gone'''
>>> [str(v) for value, effects in run_session(ohne, 2) for target, v, line in effects]
['1x1[(0.0 0.0 0.0 0.0)]', '1x1[(1.0 1.0 1.0 1.0)]']
```

Eine Zeile mit etwas anderem als einem Raster aus `Color` kennt das Modell nicht:

```fuga clean open=signatures ticks=2 size=2x1
(Camera kamera :size [1 1])
(output main (port kamera image))
;; @ 1 kamera image 0.5
```
```fuga clean open=signatures ticks=2 size=2x1
(Camera kamera :size [1 1])
(output main (port kamera image))
;; @ 1 kamera image (generate (pixels 1 1) (fn [p] 0.5))
```

Auch ein Volumen aus `Color` ist kein Bild:

```fuga clean open=signatures ticks=2 size=2x1
(Camera kamera :size [1 1])
(output main (port kamera image))
;; @ 1 kamera image (fill (vox 1 1 1) (rgb 1.0 0.0 0.0))
```

Ein Bild ist kein Wert für eine Lampe:

```fuga finding=E-LIFT-01@2
(Camera kamera)
(if (port kamera image) 1.0 2.0)
```

## Modell

```python
HOLDS[IMAGE] = lambda value, args, holds: isinstance(value, Raster) and len(value.size) == 2 and isinstance(value.texels[0], Color)
```
