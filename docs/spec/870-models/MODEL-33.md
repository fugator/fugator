---
type: rule
id: MODEL-33
title: "In Metern"
status: decided
decisions:
  - "[[ADR-0200]]"
---
# MODEL-33 In Metern

> Eins im Raum des Modells ist ein Meter der Datei.

Satz N33 ([[ADR-0200]]). Karte K1. Eine FBX-Datei sagt, wie viele Zentimeter eins bei ihr ist, meist 1; in glTF ist es immer ein Meter, also 100. Ein Mensch von 1,80 m ist aus beiden 1.8 hoch:

```pycon
>>> in_metres(180.0, 1.0), in_metres(1.8, 100.0), in_metres(1.0, 2.54)
(1.8, 1.8, 0.0254)
```

## Modell

```python
def in_metres(x, centimetres):
    """A length of the file in the space of the model; centimetres: how many of them one is in the file."""
    return round(x * centimetres / 100, 6)
```
