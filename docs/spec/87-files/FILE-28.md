---
type: rule
id: FILE-28
title: "Ganz, mit durchsichtigen Rändern"
status: decided
decisions:
  - "[[ADR-0133]]"
---
# FILE-28 Ganz, mit durchsichtigen Rändern

> Hat die Datei eine andere Größe, passt der Host ihr Bild ganz ein, mit durchsichtigen Rändern.

Satz N28 zu F8 ([[ADR-0133]]). Zu Karte 8. Ein Film von 1920 × 1080 liegt in 1920 × 1200 mit 60 Zeilen Abstand oben und unten:

```pycon
>>> fitted((1920, 1080), (1920, 1200), ':contain')
(0.0, 60.0, 1920.0, 1080.0)
```

Ein Bild von 2 × 1 Pixeln in einem Raster von 4 × 4: die erste und die letzte Zeile sind durchsichtig. Ein Texel gehört zum Bild, wenn seine Mitte darin liegt.

```pycon
>>> [row for row in zip(*[iter(texel.channels[3] for texel in on_the_target(7, (2, 1), (4, 4), ':contain').texels)] * 4)]
[(0.0, 0.0, 0.0, 0.0), (1.0, 1.0, 1.0, 1.0), (1.0, 1.0, 1.0, 1.0), (0.0, 0.0, 0.0, 0.0)]
>>> [texel.channels[3] for texel in on_the_target(7, (1, 2), (4, 1), ':contain').texels]
[0.0, 0.0, 0.0, 0.0]
>>> [texel.channels[3] for texel in on_the_target(7, (1, 1), (5, 1), ':contain').texels]
[0.0, 0.0, 1.0, 0.0, 0.0]
```

Ebenso im Programm:

```pycon
>>> pictures('''(Image logo :file "logo.png")
... (texture logo)
... ;; @ 0 logo (Image :size 1 1)''', 1, (3, 1))
[[None, 1.0, None]]
```

## Modell

```python
def on_the_target(number, size, target, how):
    """The picture of this number, of one grey, on a raster of the size target: a texel is of the picture where its
    centre lies in it, and transparent elsewhere."""
    left, top, width, height = fitted(size, target, how)
    grey = Color((float(number),) * 3 + (1.0,))
    return Raster(target, tuple(grey if left <= x + 0.5 < left + width and top <= y + 0.5 < top + height else Color((0.0,) * 4)
                                for y in range(target[1]) for x in range(target[0])))
```
