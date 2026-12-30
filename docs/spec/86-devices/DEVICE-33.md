---
type: rule
id: DEVICE-33
title: "Wo ein Finger ist"
status: decided
decisions:
  - "[[ADR-0124]]"
---
# DEVICE-33 Wo ein Finger ist

> Die Lage eines `TouchPoint` steht in der Welt, die die Kamera ohne Angabe zeigt.

Satz N33 zu P6 ([[ADR-0124]]). Die Mitte ist (0, 0), y geht nach oben, die Höhe reicht von −1 bis 1 ([[CAM-08]]). So liegt, was man an `t.pos` zeichnet, unter dem Finger. `:output` nennt die Fläche ([[PLUG-08]]), ohne Angabe ist es jede, die zu sehen ist ([[PLUG-07]]).

```pycon
>>> [str(in_world(x, y, 1920, 1080)) for x, y in ((960, 540), (960, 0), (0, 1080), (1500, 270))]
['(0.0 0.0)', '(0.0 1.0)', '(-1.7777777910232544 -1.0)', '(1.0 0.5)']
```

## Modell

```python
def in_world(x, y, width, height):
    """Where a place on an output lies, in pixels from its upper left corner, in the world the camera without options
    shows: its k is 1/4 at a distance of 8, half the height of the picture is 1 (CAM-08)."""
    return Vector((single((2 * x - width) / height), single((height - 2 * y) / height)))
```
