---
type: rule
id: RASTER-61
title: ":filter :nearest liest den Texel unter der Lage"
status: decided
decisions:
  - "[[ADR-0098]]"
---
# RASTER-61 :filter :nearest liest den Texel unter der Lage

> `sample` mit `:filter :nearest` liest je Richtung mit n Texeln den Texel ⌊u · n⌋, u · n in binary32 gerechnet.

Der Satz aus [[ADR-0098]]. E9 Regel 14 und Z12 ([[ADR-0058]]) nennen den nächsten Nachbarn, aber keine Formel; der Satz stand hier als Lesart, bis [[ADR-0098]] ihn entschied. Es ist der Texel, in dessen Fläche die Lage liegt, wie der Filter `nearest` in WebGPU; auf der Grenze zweier Texel der rechte. Bei 2 × 1 liest 0.75 den Texel 1, 0.5 ebenso und 0.25 den Texel 0:

```fuga clean value=gpu[1] size=2x1
(let [b (generate (rel 1.0) (fn [p] p.px.x))]
  (sample b (vec2 0.5 0.5) :filter :nearest))
```

```fuga clean value=gpu[0] size=2x1
(let [b (generate (rel 1.0) (fn [p] p.px.x))]
  (sample b (vec2 0.25 0.5) :filter :nearest))
```

Außerhalb gilt die Randregel:

```fuga clean value=gpu[1] size=2x1
(let [b (generate (rel 1.0) (fn [p] p.px.x))]
  (sample b (vec2 -0.25 0.5) :filter :nearest :edge :wrap))
```

Was ein anderer Filter ist, sagt kein Text (Kasten `raster-signatures` in [[67-rasters]]):

```fuga clean open=raster-signatures size=2x1
(let [b (generate (rel 1.0) (fn [p] 1.0))]
  (sample b (vec2 0.5 0.5) :filter :cubic))
```

## Modell

```python
def nearest_place(uv, size):
    return tuple(math.floor(float_result(u * n, 'sample')) for u, n in zip(uv, size))
```
