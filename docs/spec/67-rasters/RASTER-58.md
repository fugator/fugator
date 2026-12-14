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

Folgerung Z12 ([[ADR-0058]]). Lesart ist, dass „linear“ `sample` mit dem Filter aus [[RASTER-49]] heißt, dass ein Enum wie `Int` geht und dass `:clamp` gilt. Im Dokument hält eine Zelle `[0.0 1.0]` bei 2 × 1, und die Bezugsgröße wird 4 × 1. Im Modell hat ein Lauf eine Bezugsgröße; hier wechselt deshalb `k` von 0.5 auf 1.0. Die Mitten 0.125, 0.375, 0.625 und 0.875 lesen mit `sample` und `:clamp`, und der alte Wert wird `[0.0 0.25 0.75 1.0]`:

```fuga clean value=2x1[0.0;1.0],4x1[0.0;0.25;0.75;1.0] size=4x1
(let [t (+ (prev t 0) 1)
      k (if (< t 2) 0.5 1.0)
      s (+ (prev s (generate (rel k) (fn [p] (- (* 2.0 p.uv.x) 0.5)))) (generate (rel k) (fn [p] 0.0)))]
  s)
```

Ein Raster von `Int` liest mit `:filter :nearest` ([[RASTER-61]]); `[0 1]` wird `[0 0 1 1]`:

```fuga clean value=2x1[0;1],4x1[0;0;1;1] size=4x1
(let [t (+ (prev t 0) 1)
      k (if (< t 2) 0.5 1.0)
      s (+ (prev s (generate (rel k) (fn [p] p.px.x))) (generate (rel k) (fn [p] 0)))]
  s)
```

Kleiner wird es ebenso: Bei 2 × 1 liest die eine Mitte von 1 × 1 bei 0.5, genau zwischen 0.0 und 1.0:

```fuga clean value=2x1[0.0;1.0],1x1[0.5] size=2x1
(let [t (+ (prev t 0) 1)
      k (if (< t 2) 1.0 0.5)
      s (+ (prev s (generate (rel k) (fn [p] (- (* 2.0 p.uv.x) 0.5)))) (generate (rel k) (fn [p] 0.0)))]
  s)
```

Aus einem Texel wird jeder Texel der neuen Größe sein Wert:

```fuga clean value=1x1[1.0],2x1[1.0;1.0] size=2x1
(let [t (+ (prev t 0) 1)
      k (if (< t 2) 0.5 1.0)
      s (+ (prev s (generate (rel k) (fn [p] 1.0))) (generate (rel k) (fn [p] 0.0)))]
  s)
```

Treffen nur Raster aus Zellen aufeinander, die verschieden groß sind, gibt es keine neue Größe, und der Ausdruck scheitert ([[RASTER-24]]):

```fuga clean open=failure ticks=2 size=4x1
(let [t (+ (prev t 0) 1)
      k (if (< t 2) 0.5 1.0)
      s (prev s (generate (rel k) (fn [p] 1.0)))
      u (prev u (generate (rel 1.0) (fn [p] 1.0)))]
  (+ s u))
```

## Modell

```python
def resized(r, size):
    """A raster from a cell at another size: each texel of the new size reads the old value at its place p.uv, a Float
    with the filter, any other texel with :filter :nearest, both with :clamp. common_size has given the same dimensions."""
    places = [tuple(middle(i, n) for i, n in zip(px, size)) for px in positions(size)]
    if isinstance(r.texels[0], float):
        return Raster(size, tuple(sampled(r, uv, ':clamp') for uv in places))
    return Raster(size, tuple(texel_at(r, nearest_place(uv, r.size), ':clamp') for uv in places))
```
