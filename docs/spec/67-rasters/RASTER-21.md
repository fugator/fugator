---
type: rule
id: RASTER-21
title: "Zwei Größen sind gleich, wenn sie derselbe Ausdruck sind"
status: decided
source: "E9 Regel 5"
decisions:
  - "[[ADR-0058]]"
implementation: ""size_source in [[67-rasters]] und sizes_differ in [[RASTER-22]].""
---
# RASTER-21 Zwei Größen sind gleich, wenn sie derselbe Ausdruck sind

> Zwei Größen sind gleich, wenn sie derselbe Ausdruck sind.

Der Satz aus E9 Regel 5, wörtlich ([[ADR-0058]], Z1.23). Wann zwei Größen beim Übersetzen verschieden sind, sagt Karte 10 ([[RASTER-22]]); „derselbe Ausdruck“ gilt durch Namen und `size-of` hindurch. Hier sind beide Größen `(rel 1.0)`:

```fuga clean value=2x1[3.0;3.0] size=2x1
(let [a (generate (rel 1.0) (fn [p] 1.0))
      b (generate (size-of a) (fn [p] 2.0))]
  (+ a b))
```
