---
type: rule
id: MATH-50
title: "Das Korn eines Texels"
status: decided
decisions:
  - "[[ADR-0107]]"
---
# MATH-50 Das Korn eines Texels

> In jedem Texel bleibt `a`, und r, g und b werden mit `(- 1.0 (* k (* 0.5 (- 1.0 g))))` multipliziert, mit `k` auf 0 bis 1 begrenzt und g gleich `(noise2 q)`.

Satz N46 zu P16 ([[ADR-0107]]). Auf den Höhen des Rauschens (g = 1) bleibt die Farbe, in den Tälern (g = −1) wird sie um den Anteil k dunkler; `a` bleibt, damit ein durchsichtiger Grund durchsichtig bleibt. Wo q liegt, sagt [[MATH-51]]. Ein Raster aus `Color` hat Kanäle zu 16 Bit ([[RASTER-50]]); der Kanal wird in binary32 gerechnet und so gespeichert.

```pycon
>>> grained(Color((1.0, 1.0, 1.0, 1.0)), 0.5, 0.25), grained(Color((1.0, 0.5, 0.0, 0.5)), 2.0, -1.0)
(Color(channels=(0.8125, 0.8125, 0.8125, 1.0)), Color(channels=(0.0, 0.0, 0.0, 0.5)))
```

Mit k = 0.15, wie in SZ-16, ist der Faktor im tiefsten Tal 0.85000002 in binary32, gespeichert 0.85009766:

```pycon
>>> grained(Color((1.0, 1.0, 1.0, 1.0)), 0.15, -1.0)
Color(channels=(0.85009765625, 0.85009765625, 0.85009765625, 1.0))
```

## Modell

```python
def grained(c, k, g):
    factor = f_minus(1.0, f_times(f_clamp(k, 0.0, 1.0), f_times(0.5, f_minus(1.0, g))))
    return Color(tuple(half(f_times(x, factor)) for x in c.channels[:3]) + (c.channels[3],))
```
