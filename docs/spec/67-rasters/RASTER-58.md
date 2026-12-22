---
type: rule
id: RASTER-58
title: "Ändert sich die Größe in einer Zelle, wird umgerechnet"
status: decided
decisions:
  - "[[ADR-0058]]"
---
# RASTER-58 Ändert sich die Größe in einer Zelle, wird umgerechnet

> Ändert sich die Größe eines Rasters in einer Zelle, liest jeder Texel der neuen Größe den alten Wert an seiner Lage `p.uv`: bei `Color` und den übrigen Zahlen mit `sample` und dem Filter aus N12, bei `Int`, `Bool` und Enums mit `:filter :nearest`, jeweils mit `:edge :clamp`.

Folgerung Z12 ([[ADR-0058]]). Lesart ist, dass „linear“ `sample` mit dem Filter aus [[RASTER-49]] heißt, dass ein Enum wie `Int` geht und dass `:clamp` gilt. Wann sich die Größe eines Rasters in einer Zelle ändert und welche dann die neue ist, sagt kein Text ([[NR-84]]); wo ein Raster aus einer Zelle auf eines derselben Dimension und anderer Größe trifft, hält das Modell an. Was die Regel dann rechnet, zeigt ihre Funktion. Im Dokument hält eine Zelle `[0.0 1.0]` bei 2 × 1, und die Bezugsgröße wird 4 × 1. Die Mitten 0.125, 0.375, 0.625 und 0.875 lesen mit `sample` und `:clamp`, und der alte Wert wird `[0.0 0.25 0.75 1.0]`:

```pycon
>>> print(resized(Raster((2, 1), (0.0, 1.0)), (4, 1)))
4x1[0.0;0.25;0.75;1.0]
```

Ein Raster von `Int` liest mit `:filter :nearest` ([[RASTER-61]]); `[0 1]` wird `[0 0 1 1]`:

```pycon
>>> print(resized(Raster((2, 1), (0, 1)), (4, 1)))
4x1[0;0;1;1]
```

Kleiner wird es ebenso: Die eine Mitte von 1 × 1 liest bei 0.5, genau zwischen 0.0 und 1.0. Aus einem Texel wird jeder Texel der neuen Größe sein Wert:

```pycon
>>> print(resized(Raster((2, 1), (0.0, 1.0)), (1, 1)))
1x1[0.5]
>>> print(resized(Raster((1, 1), (1.0,)), (2, 1)))
2x1[1.0;1.0]
```

Ein Raster aus `Color`, wie `draw` es gibt ([[DRAW-37]]), rechnet das Modell nicht um: Seine Texel haben 16 Bit ([[RASTER-50]]), und dort rundet es nicht (Kasten `raster-signatures` in [[67-rasters]]):

```pycon
>>> farbig = run_ticks(read('(draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :fragment (fn [f i] (rgb 1.0 0.1 0.0)))'), 1, (2, 1))[0][0]
>>> print(farbig)
2x1[(0.3125 0.03125 0.0 0.3125);(0.0625 0.00624847412109375 0.0 0.0625)]
>>> resized(farbig, (4, 1))
Traceback (most recent call last):
    ...
NotModelled: raster-signatures: eine Zelle, deren Größe sich ändert, liest ein Raster aus (0.3125 0.03125 0.0 0.3125)
```

Im Modell hat ein Lauf eine Bezugsgröße; eine andere Größe entsteht hier, weil `k` von 0.5 auf 1.0 wechselt. Ob sich damit die Größe des Rasters in der Zelle ändert, ist die offene Frage:

```fuga clean open=NR-84 ticks=2 size=4x1
(let [ganz 1.0
      k (prev ganz 0.5)
      s (+ (prev s (generate (rel k) (fn [p] (- (* 2.0 p.uv.x) 0.5)))) (generate (rel k) (fn [p] 0.0)))]
  s)
```

## Modell

```python
def resized(r, size):
    """A raster from a cell at another size of the same dimensions: each texel of the new size reads the old value at its
    place p.uv, a Float with the filter, any other texel with :filter :nearest, both with :clamp. When this happens is
    open (NR-84); the model stops there (common_size), so only this function shows the rule."""
    known_texels(r, 'eine Zelle, deren Größe sich ändert,')
    places = [tuple(middle(i, n) for i, n in zip(px, size)) for px in positions(size)]
    if isinstance(r.texels[0], float):
        return Raster(size, tuple(sampled(r, uv, ':clamp') for uv in places))
    return Raster(size, tuple(texel_at(r, nearest_place(uv, r.size), ':clamp') for uv in places))
```
