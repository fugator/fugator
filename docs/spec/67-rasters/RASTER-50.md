---
type: rule
id: RASTER-50
title: "Formate nach Texel-Typ"
status: decided
decisions:
  - "[[ADR-0058]]"
  - "[[ADR-0080]]"
implementation: "Ein Float ist im Modell binary32 ([[NUM-11]]), ein Int 32 Bit ([[NUM-03]]); ein Raster aus Color hält seine Kanäle in binary16 (`FORMATS` in [[66-gpu]], `half` in [[76-camera]]); :format kennt das Modell nicht."
---
# RASTER-50 Formate nach Texel-Typ

> Das Format eines Rasters folgt seinem Texel-Typ: `Color` 16 Bit Float, sonstige Floats 32 Bit, `Int` und Enum 32 Bit Integer, `Bool` 8 Bit, und `:format` überschreibt es.

Der Wortlaut steht so in [[ADR-0080]] (Karte 6) und sagt als ganzer Satz, was hier vorher stand: „Formate nach Texel-Typ: `Color` 16 Bit Float, sonstige Floats 32 Bit, Int und Enum 32 Bit Integer, Bool 8 Bit; `:format` überschreibt.“, mit der Quelle E9 Regel 15. Wo die Erläuterung von Quelle oder Wortlaut spricht, meint sie diesen alten Wortlaut.

Der Satz aus E9 Regel 15, wörtlich ([[ADR-0058]], Z1.40). Ein Texel vom Typ `Float` hat 32 Bit, wie jeder `Float` im Modell:

```fuga clean value=2x1[0.10000000149011612;0.10000000149011612] size=2x1
(generate (rel 1.0) (fn [p] 0.1))
```

`:format` kennt das Modell nicht (Kasten `raster-signatures` in [[67-rasters]]):

```fuga clean open=raster-signatures size=2x1
(generate (rel 1.0) (fn [p] 0.1) :format :r16f)
```

Ein Raster aus `Color` ([[LIB-43]]) hält seine Kanäle in 16 Bit, ob es aus `generate`, aus `draw` ([[DRAW-37]]) oder aus einer Rechnung kommt (Folgerung Z1 in [[ADR-0111]]); im GPU-Körper selbst rechnet eine `Color` in 32 Bit:

```fuga clean value=2x1[0.199951171875;0.199951171875] size=2x1
(let [c (generate (rel 1.0) (fn [p] (rgb 0.1 0.2 0.3)))]
  c.g)
```

```fuga clean value=2x1[0.20000000298023224;0.20000000298023224] size=2x1
(generate (rel 1.0) (fn [p] (let [c (rgb 0.1 0.2 0.3)] c.g)))
```

Auch ein Feld eines Records und ein Raster mit null Dimensionen:

```fuga clean value=2x1[0.0999755859375;0.0999755859375] size=2x1
(defrecord Lage (farbe Color) (nr Int))
(let [t (generate (rel 1.0) (fn [p] (Lage :farbe (rgb 0.1 0.2 0.3) :nr 1)))]
  t.farbe.r)
```

```fuga clean value=gpu[0.037506103515625] size=1x1
(let [c (texel (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :fragment (fn [f i] (rgb 1.0 0.1 0.0))) (ivec2 0 0))]
  c.g)
```

Ein Aggregat ([[RASTER-84]]) über Farben liest die Kanäle in 16 Bit, und auch die Farbe, die es gibt, hält sie in 16 Bit; die Summe über einen einzigen Texel ist er selbst:

```fuga clean value=gpu[0.037506103515625] size=1x1
(let [c (sum (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :fragment (fn [f i] (rgb 1.0 0.1 0.0))))]
  c.g)
```
