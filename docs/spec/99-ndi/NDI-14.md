---
type: rule
id: NDI-14
title: "Die Farbe neben der Durchsichtigkeit"
status: decided
decisions:
  - "[[ADR-0204]]"
---
# NDI-14 Die Farbe neben der Durchsichtigkeit

> Ein `NdiOut` schickt die Farbe eines Punkts so, wie sie ohne ihre Durchsichtigkeit ist.

Satz N14 zu F2 und P7 ([[ADR-0204]]). Eine `Color` trägt ihre Farbe mit der Deckung malgenommen ([[RASTER-53]]), NDI erwartet sie daneben. Halb durchsichtiges Rot geht darum als volles Rot mit halber Deckung hinaus; sonst hätte eine weiche Schrift beim Empfänger dunkle Ränder:

```pycon
>>> beside(Color((0.5, 0.0, 0.0, 0.5))), beside(Color((0.25, 0.5, 1.0, 1.0))), beside(0.5)
((1.0, 0.0, 0.0), (0.25, 0.5, 1.0), (0.5, 0.5, 0.5))
```

Ganz durchsichtiges Licht, das nur dazukommt, gibt es über NDI damit nicht:

```pycon
>>> beside(Color((0.5, 0.0, 0.0, 0.0)))
(0.0, 0.0, 0.0)
```

## Modell

```python
def beside(texel):
    """The light of a point that goes out over NDI, without its coverage: red, green and blue, linear."""
    covers = coverage(texel)
    return tuple(c / covers for c in on_screen(texel)) if covers > 0.0 else (0.0, 0.0, 0.0)
```
