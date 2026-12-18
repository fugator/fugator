---
type: rule
id: RASTER-03
title: "Ein Begriff für alle Dimensionen"
status: decided
decisions:
  - "[[ADR-0058]]"
  - "[[ADR-0080]]"
implementation: "Raster in [[66-gpu]]: die Größe (), (B, H) oder (B, H, T) und die Texel."
---
# RASTER-03 Ein Begriff für alle Dimensionen

> Ein Wert auf der GPU (0 Dimensionen), eine Textur (2) und ein Volumen (3) fallen unter einen Begriff; eine Dimension folgt bei Bedarf.

Der Wortlaut steht so in [[ADR-0080]] (Karte 6) und sagt als ganzer Satz, was hier vorher stand: „Ein Begriff für alle Dimensionen: Wert auf der GPU (0), Textur (2), Volumen (3); eine Dimension folgt bei Bedarf.“, mit der Quelle E9 Regel 1. Wo die Erläuterung von Quelle oder Wortlaut spricht, meint sie diesen alten Wortlaut.

Der Satz aus E9 Regel 1, wörtlich ([[ADR-0058]], Z1.17). Ein Raster hat im Modell null, zwei oder drei Dimensionen; der Mittelwert über `a` hat null:

```fuga clean value=gpu[2.5] size=2x2
(let [a (generate (rel 1.0) (fn [p] (+ (* 2.0 p.uv.x) (- (* 4.0 p.uv.y) 0.5))))]
  (mean a :else 0.0))
```

Ein Volumen hat drei, hier mit 0.25 und 0.75 entlang `x`:

```fuga clean value=2x1x1[0.25;0.75]
(generate (vox 2 1 1) (fn [p] p.uvw.x))
```

Ein Raster mit einer Dimension gibt es noch nicht: Keine Form liefert eines.
