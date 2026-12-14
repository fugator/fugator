---
type: rule
id: RASTER-27
title: "Umgerechnet wird nur am Ausgang"
status: decided
source: "E9 Regel 12"
decisions:
  - "[[ADR-0058]]"
implementation: ""Ausgänge kennt das Modell nicht (Kasten outputs in [[62-effects]]).""
---
# RASTER-27 Umgerechnet wird nur am Ausgang

> Umgerechnet wird nur am Ausgang, mit `:fit :stretch|:contain|:cover`.

Der Satz aus E9 Regel 12, wörtlich ([[ADR-0058]], Z1.36). Eine Island mit `:size` 640 × 360 auf einem Bildschirm mit 1920 × 1080: Ihre Raster bleiben 640 × 360, umgerechnet wird erst am Ausgang. Wo `:fit` steht, kommt mit den Ausgängen. Das Modell hält an `output`:

```fuga clean open=outputs size=640x360
(output main (generate (rel 1.0) (fn [p] 1.0)) :fit :contain)
```
