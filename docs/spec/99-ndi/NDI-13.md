---
type: rule
id: NDI-13
title: "Durchsichtig bleibt durchsichtig"
status: decided
decisions:
  - "[[ADR-0204]]"
---
# NDI-13 Durchsichtig bleibt durchsichtig

> Ein `NdiOut` schickt zu jedem Punkt mit, wie durchsichtig das Bild dort ist.

Satz N13 zu F2 ([[ADR-0204]]), Antwort A der Karte 2, „Durchsichtig bleibt durchsichtig“. Eine Ausnahme von [[DEVICE-70]]: Ein Beamer hat nichts dahinter, die Regie aber legt einen Titel aus Fugator über ihre Kamera. `coverage` ist, wie viel von dem, was dahinter liegt, ein Punkt verdeckt; eine Maske aus `Float` verdeckt alles:

```pycon
>>> [coverage(texel) for texel in (Color((1.0, 1.0, 1.0, 1.0)), Color((0.5, 0.0, 0.0, 0.5)), Color((0.0, 0.0, 0.0, 0.0)), 0.5)]
[1.0, 0.5, 0.0, 1.0]
```

Links ein weißer Titel, rechts nichts:

```fuga clean value=()
(NdiOut sende :name "Titel")
(output sende
  (generate (pixels 2 1)
    (fn [p] (if (< p.uv.x 0.5) (rgb 1.0 1.0 1.0) (rgba 0.0 0.0 0.0 0.0)))))
```

Wer Schwarz will, legt sein Bild selbst darauf, mit `(over (rgb 0.0 0.0 0.0) bild)`. Was nicht endlich ist, wird auch hier Schwarz ([[DEVICE-97]]), und zwar deckend, damit man den Fehler sieht. Über 1 und unter 0 geht die Deckung nicht:

```pycon
>>> [coverage(Color((0.5, 0.5, 0.5, a))) for a in (math.nan, math.inf, 2.0, -1.0)], coverage(Color((math.inf, 0.0, 0.0, 0.5)))
([1.0, 1.0, 1.0, 0.0], 1.0)
```

## Modell

```python
def coverage(texel):
    """How much of what lies behind it a point of a picture covers that goes out over NDI, 0.0 to 1.0; nothing where the
    picture has none (NDI-15, NDI-16)."""
    if texel is None:
        return 0.0
    seen = isinstance(texel, Color) and all(math.isfinite(c) for c in texel.channels)
    return min(max(texel.channels[3], 0.0), 1.0) if seen else 1.0
```
