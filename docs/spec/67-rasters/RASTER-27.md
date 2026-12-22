---
type: rule
id: RASTER-27
title: "Umgerechnet wird nur am Ausgang"
status: decided
source: "E9 Regel 12"
decisions:
  - "[[ADR-0058]]"
implementation: "im Lauf der Islands bleibt das Bild, wie es ist; was der Ausgang daraus macht, sagen [[DEVICE-70]] und [[DEVICE-71]] mit ihrem Code in [[86-devices]]"
---
# RASTER-27 Umgerechnet wird nur am Ausgang

> Umgerechnet wird nur am Ausgang, mit `:fit :stretch|:contain|:cover`.

Der Satz aus E9 Regel 12, wörtlich ([[ADR-0058]], Z1.36). Eine Island mit `:size` 640 × 360 auf einem Bildschirm mit 1920 × 1080: Ihre Raster bleiben 640 × 360, umgerechnet wird erst am Ausgang. `:fit` steht am `output` ([[DEVICE-71]]). Das Bild geht so hinaus, wie es ist:

```fuga clean value=() effects=2x1[1.0;1.0]->main size=2x1
(output main (generate (rel 1.0) (fn [p] 1.0)) :fit :contain)
```
