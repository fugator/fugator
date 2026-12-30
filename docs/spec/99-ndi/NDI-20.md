---
type: rule
id: NDI-20
title: "Die Farben über NDI"
status: decided
decisions:
  - "[[ADR-0204]]"
---
# NDI-20 Die Farben über NDI

> Die Farben über NDI rechnet der Host mit der Kurve und den Grundfarben von sRGB um.

Satz N20 zu P7 ([[ADR-0204]]), hinein wie bei einer Kamera ([[PLUG-05]]) und hinaus zurück. Das Grau 0.216 geht als 128 hinaus, und 128 kommt als 0.216 herein. Die Deckung hat keine Kurve; halb durchsichtiges Rot geht als 255 mit der Deckung 128 hinaus:

```pycon
>>> as_sent(0.216), as_sent(Color((0.5, 0.0, 0.0, 0.5)))
((128, 128, 128, 255), (255, 0, 0, 128))
>>> [round(c, 3) for c in as_received((128, 128, 128, 255)).channels], [round(c, 3) for c in as_received((255, 0, 0, 128)).channels]
([0.216, 0.216, 0.216, 1.0], [0.502, 0.0, 0.0, 0.502])
```

Was heller als 1 oder dunkler als 0 ist, schneidet er ab. Von einem Fugator zum anderen kommt so dasselbe Bild an, bis auf die Rundung hier, auf Licht, das heller ist, als es verdeckt ([[NDI-14]]), und auf das, was NDI beim Komprimieren weglässt:

```pycon
>>> as_sent(Color((2.0, -0.5, 0.002, 1.0))), as_sent(math.nan)
((255, 0, 7, 255), (0, 0, 0, 255))
>>> all(as_sent(as_received((v, 255 - v, 0, a))) == (v, 255 - v, 0, a) for v in range(256) for a in (1, 128, 255))
True
```

## Modell

```python
def as_received(four):
    """The Color a point that came over NDI is in the program."""
    covers = single(four[3] / 255)
    return Color((*(single(linear(v) * covers) for v in four[:3]), covers))
```
