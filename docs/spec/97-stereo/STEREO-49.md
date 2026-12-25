---
type: rule
id: STEREO-49
title: "Zwei Kanäle zwischen zwei Boxen"
status: decided
decisions:
  - "[[ADR-0161]]"
---
# STEREO-49 Zwei Kanäle zwischen zwei Boxen

> Von einer Stimme mit zwei Kanälen bleibt mit `p` unter 0.0 die linke Seite, wo sie ist, und die rechte spielt links mal cos((p + 1)·π/2) und rechts mal sin((p + 1)·π/2); über 0.0 bleibt die rechte, und die linke spielt links mal cos(p·π/2) und rechts mal sin(p·π/2); mit 0.0 bleiben beide.

Satz N49 zu Karte 4, Antwort A ([[ADR-0161]]). Links ist 0.5, rechts 0.25. Ganz links kommt alles aus der linken Box, in der Mitte klingt es wie ohne `pan`, und nichts geht verloren:

```pycon
>>> [str(voice_played((0.5, 0.25), (p,))) for p in (-1.0, 0.0, 1.0)]
['(0.75 0.0)', '(0.5 0.25)', '(0.0 0.75)']
>>> [str(voice_played((0.5, 0.25), (p,))) for p in (-0.5, 0.5)]
['(0.6767767071723938 0.1767766922712326)', '(0.3535533845424652 0.6035534143447876)']
```

Dicht neben der Mitte klingt es fast wie in ihr:

```pycon
>>> factors(2, -0.001), factors(2, 0.001)
([(1.0, 0.0), (0.00157079566270113, 0.9999987483024597)], [(0.9999987483024597, 0.00157079566270113), (0.0, 1.0)])
```

## Modell

```python
def stereo_factors(p):
    if p == 0.0:
        return [(1.0, 0.0), (0.0, 1.0)]
    return [(1.0, 0.0), on_the_circle(p, 1, 2)] if p < 0.0 else [on_the_circle(p, 0, 2), (0.0, 1.0)]
```
