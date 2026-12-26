---
type: rule
id: RASTER-94
title: "Aus einer Float eine ganze Zahl"
status: decided
decisions:
  - "[[ADR-0162]]"
---
# RASTER-94 Aus einer Float eine ganze Zahl

> Wo eine Regel aus einer `Float` eine ganze Zahl macht, etwa die Größe eines Rasters oder den Platz eines Texels, gelten [[LIB-25]] und [[LIB-26]]: außerhalb des Bereichs die nähere Grenze, bei NaN 0.

Satz N26 zu P3 ([[ADR-0162]]). `(rel NaN)` ist also 0, und [[RASTER-18]] macht daraus mindestens 1:

```fuga clean value=1x1 size=1920x1080
(rel (/ 0.0 0.0))
```

```fuga clean value=2147483647x2147483647 size=1920x1080
(rel (/ 1.0 0.0))
```

Mit `:filter :nearest` ([[RASTER-61]]) liest Unendlich den letzten Texel der Zeile, minus Unendlich und NaN den ersten; der Rand gilt danach ([[RASTER-43]]):

```fuga clean value=[gpu[2.0]|gpu[1.0]|gpu[1.0]] size=2x1
(let [a (generate (rel 1.0) (fn [p] (+ (float p.px.x) 1.0)))
      am (fn [u] (sample a (vec2 u 0.5) :filter :nearest))]
  [(am (/ 1.0 0.0)) (am (/ -1.0 0.0)) (am (/ 0.0 0.0))])
```

Eine Lage weit draußen, die endlich ist, liest wie Unendlich:

```fuga clean value=gpu[2.0] size=2x1
(let [a (generate (rel 1.0) (fn [p] (+ (float p.px.x) 1.0)))]
  (sample a (vec2 100000000000000000000.0 0.5) :filter :nearest))
```

## Modell

```python
def int_of(to, x):
    """The Float x made a whole number by to; NaN is 0, and infinity stays: the caller takes the bound on its side."""
    return 0 if x != x else to(x) if math.isfinite(x) else x


def place_of(x):
    """The whole number not above x, within the range of Int."""
    return max(INT_MIN, min(INT_MAX, int_of(math.floor, x)))
```
