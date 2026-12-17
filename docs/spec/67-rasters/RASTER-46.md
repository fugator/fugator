---
type: rule
id: RASTER-46
title: ":mirror"
status: decided
decisions:
  - "[[ADR-0058]]"
  - "[[ADR-0080]]"
---
# RASTER-46 :mirror

> Außerhalb des Rasters liest `:mirror` den gespiegelten Texel, und der Randtexel kommt dabei zweimal vor.

Der Wortlaut steht so in [[ADR-0080]] (Karte 6) und sagt als ganzer Satz, was hier vorher stand: „Mit `:mirror` ist es der gespiegelte Texel, und der Randtexel kommt dabei zweimal vor.“, aus [[ADR-0058]]. Wo die Erläuterung von Quelle oder Wortlaut spricht, meint sie diesen alten Wortlaut.

Satz N27 zu P9 ([[ADR-0058]]), wie `mirror-repeat` in WebGPU. Bei −1 ist es 10, bei −2 die 20; rechts ist bei 3 die 30 doppelt, bei 4 kommt die 20 und bei 6 wieder die 10:

```fuga clean value=gpu[10]
(let [r (generate (vox 3 1 1) (fn [p] (* 10 (+ p.px.x 1))))]
  (texel r (ivec3 -1 0 0) :edge :mirror))
```

```fuga clean value=gpu[20]
(let [r (generate (vox 3 1 1) (fn [p] (* 10 (+ p.px.x 1))))]
  (texel r (ivec3 -2 0 0) :edge :mirror))
```

```fuga clean value=gpu[30]
(let [r (generate (vox 3 1 1) (fn [p] (* 10 (+ p.px.x 1))))]
  (texel r (ivec3 3 0 0) :edge :mirror))
```

```fuga clean value=gpu[20]
(let [r (generate (vox 3 1 1) (fn [p] (* 10 (+ p.px.x 1))))]
  (texel r (ivec3 4 0 0) :edge :mirror))
```

```fuga clean value=gpu[10]
(let [r (generate (vox 3 1 1) (fn [p] (* 10 (+ p.px.x 1))))]
  (texel r (ivec3 6 0 0) :edge :mirror))
```

## Modell

```python
def mirrored(i, n):
    m = i % (2 * n)
    return m if m < n else 2 * n - 1 - m


EDGES[':mirror'] = mirrored
```
