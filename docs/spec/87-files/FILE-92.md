---
type: rule
id: FILE-92
title: "Welche Farben in der Bilddatei stehen"
status: decided
decisions:
  - "[[ADR-0133]]"
---
# FILE-92 Welche Farben in der Bilddatei stehen

> Geschrieben werden die Farben, die ein Bild-Ausgang zeigen würde; Durchsichtiges bleibt durchsichtig.

Satz N92 zu P17 ([[ADR-0133]]). Zu W7. In der Datei steht eine Zahl von 0 bis 255 je Kanal, in sRGB wie beim Lesen ([[FILE-38]]); ein Raster aus `Float` ist Grau ([[DEVICE-68]]), was größer als 1 ist, wird 1, und was nicht endlich ist, Schwarz ([[DEVICE-97]]):

```pycon
>>> in_a_picture_file(Color((0.5, 0.5, 0.5, 1.0)))
(188, 188, 188, 255)
>>> [in_a_picture_file(x) for x in (0.5, 0.001, 2.0, -1.0, math.inf, Color((1.0, 0.0, 0.25, 1.0)))]
[(188, 188, 188, 255), (3, 3, 3, 255), (255, 255, 255, 255), (0, 0, 0, 255), (0, 0, 0, 255), (255, 0, 137, 255)]
```

Ein Bild-Ausgang zeigt Durchsichtiges vor Schwarz ([[DEVICE-68]]). In der Datei steht die Farbe selbst, nicht mit ihrer Deckkraft multipliziert, wie es PNG verlangt, und ihre Deckkraft daneben:

```pycon
>>> in_a_picture_file(Color((0.25, 0.25, 0.25, 0.5))), in_a_picture_file(Color((0.0, 0.0, 0.0, 0.0)))
((188, 188, 188, 128), (0, 0, 0, 0))
```

Was so geschrieben ist, liest `Image` mit denselben Zahlen zurück:

```pycon
>>> [v for v in range(256) if in_a_picture_file(linear(v)) != (v, v, v, 255)]
[]
```

## Modell

```python
def in_a_picture_file(texel):
    """The four channels of a texel in a file, 0 to 255: red, green and blue in sRGB, not multiplied with the alpha beside them."""
    alpha = min(max(texel.channels[3], 0.0), 1.0) if isinstance(texel, Color) and all(map(math.isfinite, texel.channels)) else 1.0
    return *(in_srgb(c / alpha if alpha else 0.0) for c in on_screen(texel)), nearest_int(255 * alpha)


def in_srgb(c):
    c = min(max(c, 0.0), 1.0)
    return nearest_int(255 * (12.92 * c if c <= 0.0031308 else 1.055 * c ** (1 / 2.4) - 0.055))
```
