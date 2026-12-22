---
type: rule
id: RASTER-71
title: "Mit :resize :nearest"
status: decided
decisions:
  - "[[ADR-0104]]"
implementation: "`held_anew` in [[RASTER-77]] mit `resized_nearest`; ein Lauf des Modells hat eine Bezugsgröße, darum zeigt nur die Funktion, was die Regel rechnet."
---
# RASTER-71 Mit `:resize :nearest`

> Mit `:resize :nearest` liest jeder Texel der neuen Größe den alten Wert an seiner Lage `p.uv` mit `:filter :nearest` und `:edge :clamp`.

Satz S23 aus F9 ([[ADR-0104]], ohne Karte; beantwortet [[NR-82]]). Die Zelle hält `2x1[0.25;0.75]`, und die Bezugsgröße wird 4 × 1. Die Mitten 0.125, 0.375, 0.625 und 0.875 lesen mit `:filter :nearest` die Texel ⌊u · 2⌋ = 0, 0, 1 und 1 ([[RASTER-61]]); ohne `:resize` mischt [[RASTER-58]] linear:

```pycon
>>> start = Raster((4, 1), (0.125, 0.375, 0.625, 0.875))
>>> print(held_anew(Raster((2, 1), (0.25, 0.75)), start, ':nearest'))
4x1[0.25;0.25;0.75;0.75]
>>> print(held_anew(Raster((2, 1), (0.25, 0.75)), start))
4x1[0.25;0.375;0.625;0.75]
```

Bei einem Raster aus `Int` ist es dasselbe wie ohne `:resize`, denn [[RASTER-58]] liest es schon so. Kleiner wird es ebenso: Die Mitten 0.25 und 0.75 lesen bei 4 Texeln die Texel 1 und 3:

```pycon
>>> print(held_anew(Raster((2, 1), (0, 1)), Raster((4, 1), (0, 0, 0, 0)), ':nearest'))
4x1[0;0;1;1]
>>> print(held_anew(Raster((4, 1), (0.0, 0.25, 0.5, 1.0)), Raster((2, 1), (0.0, 0.0)), ':nearest'))
2x1[0.25;1.0]
```

## Modell

```python
def resized_nearest(r, size):
    """Each texel of the new size reads the old value at its place p.uv with :filter :nearest and :clamp."""
    read_texels(r, 'eine Zelle, deren Größe sich ändert,')
    return Raster(size, tuple(texel_at(r, nearest_place(uv, r.size), ':clamp') for uv in uv_places(size)))
```
