---
type: rule
id: GPU-11
title: "Übergänge sind sichtbar"
status: decided
source: "W7 Regel 5"
decisions:
  - "[[ADR-0058]]"
implementation: "Ein Delegate liest die Namen, wo er steht ([[FN-04]]); readback in [[GPU-49]]."
---
# GPU-11 Übergänge sind sichtbar

> Übergänge sind immer sichtbar: zur GPU, indem ein CPU-Wert in einem GPU-Körper benutzt wird (Uniform oder Upload), zurück nur über `readback` (E10).

Der Satz aus W7 Regel 5, wörtlich ([[ADR-0058]], Z1.12). Ein Wert der CPU in einem GPU-Körper ist ein Uniform: `h` gilt in jedem Texel. Zurück geht es nur über `readback` ([[GPU-09]]):

```fuga clean value=2x1[0.125;0.375] size=2x1
(let [h 0.5]
  (generate (rel 1.0) (fn [p] (* h p.uv.x))))
```

Ebenso ein Wert auf der GPU: Im Delegate ist er sein einer Texel ([[RASTER-09]]):

```fuga clean value=2x1[0.25;0.75] size=2x1
(let [m (mean (generate (rel 1.0) (fn [p] 1.0)) :else 0.0)]
  (generate (rel 1.0) (fn [p] (* m p.uv.x))))
```

Als Bedingung im Delegate hält das Modell an einem solchen Wert an, wo es im Delegate ein Wert auf der GPU bleibt und kein Texel wird; was dort gilt, ist der Wert ([[RASTER-38]]), aber das Modell rechnet ihn nicht so (Kasten `raster-signatures` in [[67-rasters]]):

```fuga clean open=raster-signatures size=2x1
(let [m (mean (generate (rel 1.0) (fn [p] 1.0)) :else 0.0)]
  (generate (rel 1.0) (fn [p] (if (< m p.uv.x) 1.0 0.0))))
```
