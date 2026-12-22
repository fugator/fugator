---
type: rule
id: RASTER-50
title: "Formate nach Texel-Typ"
status: decided
decisions:
  - "[[ADR-0058]]"
  - "[[ADR-0080]]"
implementation: "Ein Float ist im Modell binary32 ([[NUM-11]]), ein Int 32 Bit ([[NUM-03]]); ein Raster aus Color, wie `draw` und `draw-strokes` es geben, hält seine Kanäle mit `half` ([[76-camera]], final_texel in [[DRAW-42]]) in binary16; ein Texel daraus zu lesen (known_texels in [[67-rasters]]) und :format kennt das Modell nicht."
---
# RASTER-50 Formate nach Texel-Typ

> Das Format eines Rasters folgt seinem Texel-Typ: `Color` 16 Bit Float, sonstige Floats 32 Bit, `Int` und Enum 32 Bit Integer, `Bool` 8 Bit, und `:format` überschreibt es.

Der Wortlaut steht so in [[ADR-0080]] (Karte 6) und sagt als ganzer Satz, was hier vorher stand: „Formate nach Texel-Typ: `Color` 16 Bit Float, sonstige Floats 32 Bit, Int und Enum 32 Bit Integer, Bool 8 Bit; `:format` überschreibt.“, mit der Quelle E9 Regel 15. Wo die Erläuterung von Quelle oder Wortlaut spricht, meint sie diesen alten Wortlaut.

Der Satz aus E9 Regel 15, wörtlich ([[ADR-0058]], Z1.40). Ein Texel vom Typ `Float` hat 32 Bit, wie jeder `Float` im Modell:

```fuga clean value=2x1[0.10000000149011612;0.10000000149011612] size=2x1
(generate (rel 1.0) (fn [p] 0.1))
```

`:format` und ein Raster aus `Color` ([[LIB-43]]) kennt das Modell nicht (Kasten `raster-signatures` in [[67-rasters]]):

```fuga clean open=raster-signatures size=2x1
(generate (rel 1.0) (fn [p] 0.1) :format :r16f)
```

```fuga clean open=raster-signatures size=2x1
(generate (rel 1.0) (fn [p] (rgb 0.1 0.1 0.1)))
```

Dort baut `generate` das Raster aus `Color`. Ein Raster aus `Color`, wie `draw` es gibt ([[DRAW-37]]), hält das Modell, zeigt es und gibt es weiter; einen Texel daraus zu lesen kennt es nicht, wie die Angabe `implementation` dieser Regel sagt, und dort hält es an: bei `texel` ([[RASTER-42]]) und einem Aggregat ([[RASTER-33]]) wie bei einem Texel-Operator ([[DRAW-37]]):

```fuga clean open=raster-signatures size=1x1
(texel (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :fragment (fn [f i] (rgb 1.0 0.1 0.0))) (ivec2 0 0))
```

```fuga clean open=raster-signatures size=1x1
(sum (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :fragment (fn [f i] (rgb 1.0 0.1 0.0))))
```
