---
type: rule
id: RASTER-36
title: "Ein if auf oberster Ebene spart den Pass ein"
status: decided
source: "E10, Grundsatz"
decisions:
  - "[[ADR-0058]]"
implementation: ""eval_if in [[IF-02]] rechnet nur den Zweig, der gilt; eval_select in [[RASTER-35]] beide Seiten.""
---
# RASTER-36 Ein if auf oberster Ebene spart den Pass ein

> Ein `if` auf oberster Ebene spart den Pass ein, `select` rechnet beide Seiten.

Der Satz aus E10, wörtlich ([[ADR-0058]], Z1.44). `b` ist das `Int`-Raster `[0 1 | 2 3]`. `select` rechnet `(/ 6 b)` ganz, auch den Texel, an dem durch null geteilt wird und der 0 nimmt; dort warnt die Runtime „Teilen durch null in 1 von 4 Texeln“ ([[GPU-67]]), was das Modell nicht zeigt (Kasten `warnings` in [[20-expressions]]):

```fuga clean value=2x2[0;6|3;2] size=2x2
(let [b (generate (rel 1.0) (fn [p] (+ p.px.x (* 2 p.px.y))))]
  (select (< 0 b) (/ 6 b) 0))
```

`(if c (/ 6 b) b)` mit `c` falsch rechnet `(/ 6 b)` nicht und warnt nicht:

```fuga clean value=2x2[0;1|2;3] size=2x2
(let [c false
      b (generate (rel 1.0) (fn [p] (+ p.px.x (* 2 p.px.y))))]
  (if c (/ 6 b) b))
```
