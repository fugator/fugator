---
type: rule
id: RASTER-45
title: ":wrap"
status: decided
decisions:
  - "[[ADR-0058]]"
---
# RASTER-45 :wrap

> Mit `:wrap` ist es der Texel beim Index modulo der Größe.

Satz N26 zu P9 ([[ADR-0058]]). Bei −1 ist es 30, bei 3 wieder 10 und bei 4 die 20, auch bei einem negativen Index ein Texel des Rasters:

```fuga clean value=gpu[30]
(let [r (generate (vox 3 1 1) (fn [p] (* 10 (+ p.px.x 1))))]
  (texel r (ivec3 -1 0 0) :edge :wrap))
```

```fuga clean value=gpu[10]
(let [r (generate (vox 3 1 1) (fn [p] (* 10 (+ p.px.x 1))))]
  (texel r (ivec3 3 0 0) :edge :wrap))
```

```fuga clean value=gpu[20]
(let [r (generate (vox 3 1 1) (fn [p] (* 10 (+ p.px.x 1))))]
  (texel r (ivec3 -5 0 0) :edge :wrap))
```

## Modell

```python
EDGES[':wrap'] = lambda i, n: i % n
```
