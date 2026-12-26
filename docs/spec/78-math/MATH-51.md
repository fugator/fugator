---
type: rule
id: MATH-51
title: "Wo das Korn liegt"
status: decided
decisions:
  - "[[ADR-0107]]"
---
# MATH-51 Wo das Korn liegt

> q ist je Komponente (p.px + 0.5)·s/H, aus dem genauen Bruch einmal gerundet, mit H der Höhe des Rasters in Texeln und s dem Wert von `:scale`, ohne Angabe 400.

Satz N47 zu P16 ([[ADR-0107]]). In Höhen gemessen ist das Korn auf einem Bild 16:9 rund und auf jeder Auflösung gleich grob: `:scale` 400 gibt auf 1080 Zeilen Zellen von rund 2,7 Pixeln. Der Ort rundet einmal aus dem genauen Bruch, wie `p.uv` ([[RASTER-11]]). `p.px` zählt ab 0 ([[RASTER-10]]), die Texel in der Folge der Zeilen ([[RASTER-55]]). Auf 2 × 2 Texeln mit `:scale` 2.0 ist q gleich p.px + 0.5, und `(noise2 q)` ist 0.25, −0.5, 0.0 und −0.5 ([[MATH-49]]):

```pycon
>>> [grain_at(i, (2, 2), 2.0) for i in range(4)]
[0.25, -0.5, 0.0, -0.5]
>>> grain_at(3, (2, 2), 0.5) == noise_at(Vector((0.375, 0.375)), 0), grain_at(3, (2, 2), -0.5) == noise_at(Vector((-0.375, -0.375)), 0)
(True, True)
>>> grain_at(0, (1920, 1080), 400.0) == noise_at(Vector((rounded(400, 2160, False), rounded(400, 2160, False))), 0)
True
```

Ein `:scale`, das NaN oder Unendlich ist, legt jedes q ins Unendliche oder nirgendwohin, und `noise2` gibt dort seine untere Grenze ([[MATH-37]]):

```pycon
>>> grain_at(0, (2, 2), math.inf), grain_at(0, (2, 2), -math.inf), grain_at(0, (2, 2), math.nan)
(-1.0, -1.0, -1.0)
```

## Modell

```python
def grain_at(i, size, s):
    q, (width, height) = (s, s), size
    if math.isfinite(s):
        num, den = abs(s).as_integer_ratio()
        q = tuple(rounded((2 * p + 1) * num, 2 * den * height, s < 0) for p in (i % width, i // width))
    return noise_at(Vector(q), 0)
```
