---
type: rule
id: DEVICE-71
title: "Ein Bild, das nicht passt"
status: decided
decisions:
  - "[[ADR-0124]]"
---
# DEVICE-71 Ein Bild, das nicht passt

> Hat ein Bild eine andere Größe als sein Ausgang, gilt ohne `:fit` `:contain`.

Satz N71 zu F7 ([[ADR-0124]]). Antwort A der Karte 7, „Das ganze Foto, mit Balken“. Was die drei Arten tun, sagt [[RASTER-27]]. Ein Foto mit 3000 × 2000 auf 1920 × 1080: links und rechts je 150 Pixel Schwarz, an einem `NdiOut` durchsichtig ([[NDI-15]]).

```pycon
>>> fitted((3000, 2000), (1920, 1080), FIT_LEFT_OUT)
(150.0, 0.0, 1620.0, 1080.0)
>>> fitted((3000, 2000), (1920, 1080), ':stretch'), fitted((3000, 2000), (1920, 1080), ':cover')
((0.0, 0.0, 1920.0, 1080.0), (0.0, -100.0, 1920.0, 1280.0))
>>> fitted((3840, 1080), (1920, 1080), FIT_LEFT_OUT)
(0.0, 270.0, 1920.0, 540.0)
```
```fuga clean value=() effects=1x1[1.0]->main size=1x1
(output main (generate (rel 1.0) (fn [p] 1.0)) :fit :contain)
```

## Modell

```python
FIT_LEFT_OUT = ':contain'       # how a picture lies on its output where no :fit stands; the host computes it with fitted (DEVICE-36)
```
