---
type: rule
id: RASTER-11
title: "p.uv und p.uvw sind die Mitte des Texels"
status: decided
decisions:
  - "[[ADR-0058]]"
---
# RASTER-11 p.uv und p.uvw sind die Mitte des Texels

> `p.uv` in einer Textur und `p.uvw` in einem Volumen sind die Mitte des Texels, `(p.px + 0.5) / p.size`, auf die nächste Zahl in binary32 gerundet.

Satz N9 zu P1 ([[ADR-0058]]). Der Texel (3, 1) bei 4 × 2 hat `p.uv` (0.875, 0.75):

```fuga clean value=4x2[0.125;0.375;0.625;0.875|0.125;0.375;0.625;0.875] size=4x2
(generate (rel 1.0) (fn [p] p.uv.x))
```

```fuga clean value=4x2[0.25;0.25;0.25;0.25|0.75;0.75;0.75;0.75] size=4x2
(generate (rel 1.0) (fn [p] p.uv.y))
```

Wo die Mitte keine Zahl in binary32 ist, ist sie die nächste. Bei drei Texeln liegen die Mitten bei 1/6, 1/2 und 5/6:

```fuga clean value=3x1[0.1666666716337204;0.5;0.8333333134651184] size=3x1
(generate (rel 1.0) (fn [p] p.uv.x))
```

In einem Volumen heißt das Feld `p.uvw`; `p.uv` hat es nicht:

```fuga clean value=1x1x4[0.125||0.375||0.625||0.875]
(generate (vox 1 1 4) (fn [p] p.uvw.z))
```

```fuga clean open=raster-signatures
(generate (vox 1 1 4) (fn [p] p.uv.x))
```

## Modell

```python
def middle(i, n):
    """(i + 0.5) / n, rounded to the nearest number in binary32."""
    return rounded(2 * i + 1, 2 * n, False, f'die Mitte des Texels {i} von {n}')
```
