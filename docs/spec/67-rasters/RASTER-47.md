---
type: rule
id: RASTER-47
title: "sample filtert nur mischbare Typen"
status: decided
source: "E9 Regel 14"
decisions:
  - "[[ADR-0058]]"
implementation: "sampled in [[RASTER-49]]; Mips kennt das Modell nicht."
---
# RASTER-47 sample filtert nur mischbare Typen

> `sample` filtert nur komponentenweise mischbare Typen, liest die Grundstufe; Mips nur mit `(mips a)`.

Der Satz aus E9 Regel 14, wörtlich ([[ADR-0058]], Z1.38). `[0.0 1.0]` bei 2 × 1, bei `x` 0.375 gelesen, ergibt 0.25 ([[RASTER-49]]):

```fuga clean value=gpu[0.25] size=2x1
(let [r (generate (rel 1.0) (fn [p] (- (* 2.0 p.uv.x) 0.5)))]
  (sample r (vec2 0.375 0.5)))
```

`(mips a)` kennt das Modell nicht:

```fuga clean open=library size=2x1
(let [r (generate (rel 1.0) (fn [p] 1.0))]
  (sample (mips r) (vec2 0.5 0.5)))
```

Wo der Text nicht zeigt, dass die Texel `Int` oder `Bool` sind ([[GPU-40]]), hält das Modell beim Rechnen an; was dann gilt, sagen die Typen:

```fuga clean open=raster-signatures size=2x1
(let [f (fn [r] (sample r (vec2 0.5 0.5)))]
  (f (generate (rel 1.0) (fn [p] 1))))
```
