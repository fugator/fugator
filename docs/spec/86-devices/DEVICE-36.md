---
type: rule
id: DEVICE-36
title: "Eine Kamera mit anderer Größe"
status: decided
decisions:
  - "[[ADR-0124]]"
---
# DEVICE-36 Eine Kamera mit anderer Größe

> Liefert eine Kamera eine andere Größe, füllt der Host `image` mit ihrem Bild, ohne es zu verzerren, und schneidet ab, was übersteht.

Satz N36 zu P8 ([[ADR-0124]]). Wie `:cover` am Ausgang ([[RASTER-27]]): Eine Kamera mit 640 × 480 füllt 1920 × 1080 mit 1920 × 1440, oben und unten fehlen je 180.

```pycon
>>> fitted((640, 480), (1920, 1080), ':cover')
(0.0, -180.0, 1920.0, 1440.0)
>>> fitted((2560, 720), (1920, 1080), ':cover')
(-960.0, 0.0, 3840.0, 1080.0)
```

## Modell

```python
def fitted(size, target, how):
    """Where a picture of this size lies on a target: (left, top, width, height) in its pixels."""
    (w, h), (tw, th) = size, target
    if how == ':stretch':
        return 0.0, 0.0, float(tw), float(th)
    by_width = (tw * h > th * w) == (how == ':cover')     # the picture is as wide as the target, else as high
    width, height = (tw, tw * h / w) if by_width else (th * w / h, th)
    return (tw - width) / 2, (th - height) / 2, float(width), float(height)
```
