---
type: rule
id: RASTER-44
title: ":zero"
status: decided
decisions:
  - "[[ADR-0058]]"
  - "[[ADR-0080]]"
---
# RASTER-44 :zero

> Außerhalb des Rasters liest `:zero` den neutralen Wert des Texel-Typs: 0 bei Zahlen, Vektoren und Farben, `false` bei `Bool`, bei einem Record jedes Feld so.

Der Wortlaut steht so in [[ADR-0080]] (Karte 6) und sagt als ganzer Satz, was hier vorher stand: „Mit `:zero` ist es der neutrale Wert des Texel-Typs: 0 bei Zahlen, Vektoren und Farben, `false` bei `Bool`, bei einem Record jedes Feld so.“, aus [[ADR-0058]]. Wo die Erläuterung von Quelle oder Wortlaut spricht, meint sie diesen alten Wortlaut.

Satz N25 zu P9 ([[ADR-0058]]). Außerhalb ist es 0, innerhalb der Texel:

```fuga clean value=gpu[0]
(let [r (generate (vox 3 1 1) (fn [p] (* 10 (+ p.px.x 1))))]
  (texel r (ivec3 3 0 0) :edge :zero))
```

```fuga clean value=gpu[20]
(let [r (generate (vox 3 1 1) (fn [p] (* 10 (+ p.px.x 1))))]
  (texel r (ivec3 1 0 0) :edge :zero))
```

Bei `Float` ist es 0.0, bei `Bool` `false`; dass es bei `Bool` `false` ist, ist Lesart:

```fuga clean value=gpu[0.0]
(let [r (generate (vox 3 1 1) (fn [p] 1.5))]
  (texel r (ivec3 -1 0 0) :edge :zero))
```

```fuga clean value=gpu[false]
(let [r (generate (vox 3 1 1) (fn [p] true))]
  (texel r (ivec3 0 -1 0) :edge :zero))
```

Bei Vektoren, Farben und Records kommen die Werte mit ihren Typen; bei einem Enum ist es sein erster Fall ([[RASTER-69]]).

## Modell

```python
EDGES[':zero'] = lambda i, n: i if 0 <= i < n else None
```
