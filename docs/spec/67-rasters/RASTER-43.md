---
type: rule
id: RASTER-43
title: ":clamp"
status: decided
decisions:
  - "[[ADR-0058]]"
---
# RASTER-43 :clamp

> Außerhalb des Rasters liest `:clamp` den nächsten Texel am Rand.

Satz N24 zu P9 ([[ADR-0058]]). Bei `x` −1 ist es 10, bei 5 ist es 30:

```fuga clean value=gpu[10]
(let [r (generate (vox 3 1 1) (fn [p] (* 10 (+ p.px.x 1))))]
  (texel r (ivec3 -1 0 0) :edge :clamp))
```

```fuga clean value=gpu[30]
(let [r (generate (vox 3 1 1) (fn [p] (* 10 (+ p.px.x 1))))]
  (texel r (ivec3 5 0 0)))
```

## Modell

```python
EDGES[':clamp'] = lambda i, n: min(max(i, 0), n - 1)
```
