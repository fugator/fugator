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

Satz N13 zu F2 ([[ADR-0204]]), Antwort A der Karte 2, „Durchsichtig bleibt durchsichtig“. Eine Ausnahme von [[DEVICE-70]]: Ein Beamer hat nichts dahinter, die Regie aber legt einen Titel aus Fugator über ihre Kamera. Was für einen Punkt hinausgeht, sind vier Zahlen von 0 bis 255, wie in einer Bilddatei ([[FILE-92]]); die letzte sagt, wie viel von dem, was dahinter liegt, er verdeckt. Eine Maske aus `Float` verdeckt alles:

```pycon
>>> [as_sent(texel)[3] for texel in (Color((1.0, 1.0, 1.0, 1.0)), Color((0.5, 0.0, 0.0, 0.5)), Color((0.0, 0.0, 0.0, 0.0)), 0.5)]
[255, 128, 0, 255]
```

Links ein weißer Titel, rechts nichts:

```fuga clean value=()
(NdiOut sende :name "Titel")
(output sende
  (generate (pixels 2 1)
    (fn [p] (if (< p.uv.x 0.5) (rgb 1.0 1.0 1.0) (rgba 0.0 0.0 0.0 0.0)))))
```
```pycon
>>> titel = '(NdiOut sende)\n(output sende (generate (pixels 2 1) (fn [p] (if (< p.uv.x 0.5) (rgb 1.0 1.0 1.0) (rgba 0.0 0.0 0.0 0.0)))))'
>>> [as_sent(texel) for texel in leaves(run_until(titel, 1), 'sende', 0).texels]
[(255, 255, 255, 255), (0, 0, 0, 0)]
```

Wer Schwarz will, legt sein Bild selbst darauf, mit `(over (rgb 0.0 0.0 0.0) bild)`. Was nicht endlich ist, wird auch hier Schwarz ([[DEVICE-97]]), und zwar deckend, damit man den Fehler sieht. Über 1 und unter 0 geht die Deckung nicht:

```pycon
>>> [as_sent(Color((0.5, 0.5, 0.5, a)))[3] for a in (math.nan, math.inf, 2.0, -1.0)], as_sent(Color((math.inf, 0.0, 0.0, 0.5)))
([255, 255, 255, 0], (0, 0, 0, 255))
```

## Modell

```python
def as_sent(texel):
    """What goes out over NDI for a point: red, green, blue and how much it covers, 0 to 255; nothing where there is no
    picture (NDI-15, NDI-16)."""
    return (0, 0, 0, 0) if texel is None else in_a_picture_file(texel)
```
