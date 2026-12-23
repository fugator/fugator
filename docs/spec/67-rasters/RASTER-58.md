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

Folgerung Z12 ([[ADR-0058]]). Lesart ist, dass „linear“ `sample` mit dem Filter aus [[RASTER-49]] heißt, dass ein Enum wie `Int` geht und dass `:clamp` gilt. Wann sich die Größe eines Rasters in einer Zelle ändert und welche dann die neue ist, sagen [[RASTER-76]] und [[RASTER-77]]; ein Lauf des Modells hat eine Bezugsgröße, darum zeigt die Funktion, was die Regel rechnet. Im Dokument hält eine Zelle `[0.0 1.0]` bei 2 × 1, und die Bezugsgröße wird 4 × 1. Die Mitten 0.125, 0.375, 0.625 und 0.875 lesen mit `sample` und `:clamp`, und der alte Wert wird `[0.0 0.25 0.75 1.0]`:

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

Ein Raster aus `Color`, wie `draw` es gibt ([[DRAW-37]]), rechnet das Modell nicht um, denn einen Texel daraus zu lesen kennt es nicht ([[RASTER-50]]). Hier hat es zwei Texel aus `rgb`, und der Halt nennt den ersten:

```pycon
>>> rot = run_ticks(read('(rgb 1.0 0.0 0.0)'), 1)[0][0]
>>> blau = run_ticks(read('(rgb 0.0 0.0 1.0)'), 1)[0][0]
>>> resized(Raster((2, 1), (rot, blau)), (4, 1))
Traceback (most recent call last):
    ...
NotModelled: raster-signatures: eine Zelle, deren Größe sich ändert, liest ein Raster aus (1.0 0.0 0.0 1.0)
```

Im Modell hat ein Lauf eine Bezugsgröße; eine andere Größe entsteht hier, weil `k` von 0.5 auf 1.0 wechselt. Damit ändert sich die Größe des Rasters in der Zelle nicht ([[RASTER-76]]), und `+` scheitert an zwei Größen ([[RASTER-24]]):

```fuga clean open=failure ticks=2 size=4x1
(let [ganz 1.0
      k (prev ganz 0.5)
      s (+ (prev s (generate (rel k) (fn [p] (- (* 2.0 p.uv.x) 0.5)))) (generate (rel k) (fn [p] 0.0)))]
  s)
```

## Modell

```python
def resized(r, size):
    """A raster from a cell at another size of the same dimensions: each texel of the new size reads the old value at its
    place p.uv, a Float with the filter, any other number, Bool or enum with :filter :nearest (resized_nearest,
    RASTER-71), both with :clamp. When this happens, RASTER-76 and RASTER-77 say (held_anew)."""
    return raster(size, [by_parts(lambda mixed, near: mixed if isinstance(mixed, float) else near, sampled(r, uv, ':clamp'), near)
                         for uv, near in zip(uv_places(size), resized_nearest(r, size).texels)])


def uv_places(size):
    """The place p.uv of each texel of a size, in the order of the texels."""
    return [tuple(middle(i, n) for i, n in zip(px, size)) for px in positions(size)]
```
