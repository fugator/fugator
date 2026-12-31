---
type: rule
id: NDI-03
title: "Eine Quelle mit anderer Größe"
status: decided
decisions:
  - "[[ADR-0204]]"
implementation: "`fitted` in [[DEVICE-36]]"
---
# NDI-03 Eine Quelle mit anderer Größe

> Schickt die Quelle eines `NdiIn` eine andere Größe, füllt der Host `image` mit ihrem Bild, ohne es zu verzerren, und schneidet ab, was übersteht.

Satz N3 zu W1 ([[ADR-0204]]), wie an einer Kamera ([[DEVICE-36]]). Ein Laptop mit 1920 × 1200 füllt 1920 × 1080 mit seiner ganzen Breite, oben und unten fehlen je 60 Zeilen; mit `:size [1920 1200]` sieht man alles:

```pycon
>>> fitted((1920, 1200), (1920, 1080), ':cover')
(0.0, -60.0, 1920.0, 1200.0)
```

Aus welchen Texeln der Host dabei mischt, sagt kein Satz (Kasten `camera-fill` in [[86-devices]]):

```fuga clean open=camera-fill ticks=2
(NdiIn regie :size [2 2])
(port regie image)
;; @ 1 regie image (generate (pixels 1 1) (fn [p] (rgb 1.0 0.0 0.0)))
```
