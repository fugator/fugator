---
type: rule
id: RASTER-76
title: "Wann sich die Größe in einer Zelle ändert"
status: decided
decisions:
  - "[[ADR-0104]]"
implementation: "`common_size` in [[RASTER-24]] rechnet zwei verschiedene Größen nicht um, auch wo eine aus einer Zelle kommt; ein Lauf des Modells hat eine Bezugsgröße."
---
# RASTER-76 Wann sich die Größe in einer Zelle ändert

> Ohne Swap ändert sich die Größe eines Rasters in einer Zelle nur, wenn sich die Bezugsgröße ihrer Island ändert.

Satz S28 aus F11 ([[ADR-0104]], ohne Karte; beantwortet [[NR-84]]). Er lässt [[RASTER-24]] und [[RASTER-25]] für jede Größe gelten, die der Text ändert, und [[RASTER-60]] für eine neue Bezugsgröße; eine Auflösung, die unter Last wechselt, fasst keine Zelle an (E17, „Vorgaben an spätere Gruppen“). Im zweiten Tick wechselt `k` von 0.5 auf 1.0, bei einer Bezugsgröße von 4 × 1. Die Zelle behält ihre Größe 2 × 1, und `+` trifft auf ein Raster mit 4 × 1; der Ausdruck scheitert ([[RASTER-24]]):

```fuga clean value=2x1[1.0;1.0],_ size=4x1
(let [ganz 1.0
      k (prev ganz 0.5)
      s (prev s (generate (rel 0.5) (fn [p] 1.0)))]
  (+ s (generate (rel k) (fn [p] 0.0))))
```

```fuga clean value=2x1[0.25;0.75],_ size=4x1
(let [ganz 1.0
      k (prev ganz 0.5)
      s (prev s (generate (rel k) (fn [p] p.uv.x)))]
  (+ s (generate (rel k) (fn [p] 0.0))))
```

Trifft die Zelle auf nichts anderer Größe, behält sie ihre:

```fuga clean value=2x1,2x1 ticks=2 size=4x1
(let [ganz 1.0
      k (prev ganz 0.5)
      s (prev s (generate (rel k) (fn [p] p.uv.x)))]
  (size-of s))
```

Was mit einem Swap geschieht, sagt [[SWAP-64]].
