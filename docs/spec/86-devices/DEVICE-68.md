---
type: rule
id: DEVICE-68
title: "Eine Maske ist grau"
status: decided
decisions:
  - "[[ADR-0124]]"
---
# DEVICE-68 Eine Maske ist grau

> Ein Raster aus `Float` zeigt ein Bild-Ausgang als Grau, `v` wie `(rgb v v v)`.

Satz N68 zu W7 ([[ADR-0124]]). So sieht man ein Rauschen oder eine Maske, ohne sie umzurechnen.

```pycon
>>> on_screen(0.5), on_screen(Color((1.0, 0.5, 0.25, 1.0)))
((0.5, 0.5, 0.5), (1.0, 0.5, 0.25))
```

## Modell

```python
def on_screen(texel):
    """The light an output for a picture shows for a texel: red, green and blue, linear; black where nothing was given,
    where the texel is transparent, for a Color holds its channels multiplied with a (RASTER-53), and where a number is
    not finite."""
    channels_ = (0.0,) if texel is None else texel.channels if isinstance(texel, Color) else (texel,) * 3
    return channels_[:3] if texel is not None and all(math.isfinite(c) for c in channels_) else (0.0, 0.0, 0.0)
```
