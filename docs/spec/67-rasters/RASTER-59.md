---
type: rule
id: RASTER-59
title: "Wie die Größe umgerechnet wird"
status: decided
source: "E17 Regel 10"
decisions:
  - "[[ADR-0058]]"
implementation: ""resized in [[RASTER-58]]; :resize hält an [[NR-82]].""
---
# RASTER-59 Wie die Größe umgerechnet wird

> Größe eines Rasters wird umgerechnet (`Color` und Daten linear, `Int` und `Bool` nächster Nachbar; `:resize` an der Zelle ändert das, auch auf Neubeginn).

Der Satz aus E17 Regel 10, wörtlich ([[ADR-0058]], Z1.33). Die Beispiele stehen unter [[RASTER-58]]. Was `:resize` an der Zelle annehmen kann, fragt [[NR-82]].

```fuga clean value=2x1[0;1],4x1[0;0;1;1] size=4x1
(let [t (+ (prev t 0) 1)
      k (if (< t 2) 0.5 1.0)
      s (+ (prev s (generate (rel k) (fn [p] p.px.x))) (generate (rel k) (fn [p] 0)))]
  s)
```
