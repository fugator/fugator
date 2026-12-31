---
type: rule
id: NDI-14
title: "Die Farbe neben der Durchsichtigkeit"
status: decided
decisions:
  - "[[ADR-0204]]"
implementation: "`as_sent` in [[NDI-13]]"
---
# NDI-14 Die Farbe neben der Durchsichtigkeit

> Ein `NdiOut` schickt die Farbe eines Punkts so, wie sie ohne ihre Durchsichtigkeit ist.

Satz N14 zu F2 und P7 ([[ADR-0204]]). Eine `Color` trägt ihre Farbe mit der Deckung malgenommen ([[RASTER-53]]), NDI erwartet sie daneben. Halb durchsichtiges Rot geht darum als volles Rot mit halber Deckung hinaus; sonst hätte eine weiche Schrift beim Empfänger dunkle Ränder:

```pycon
>>> as_sent(Color((0.5, 0.0, 0.0, 0.5))), as_sent(Color((1.0, 0.0, 0.0, 1.0))), as_sent(0.5)
((255, 0, 0, 128), (255, 0, 0, 255), (188, 188, 188, 255))
```

Ein Punkt kann heller sein, als er verdeckt, etwa ein Leuchten, das mit `:add` gemalt ist. Über NDI gibt es das nicht: Er kommt nur so hell an, wie er verdeckt, und Licht, das nichts verdeckt, kommt gar nicht an. An der Wand ist es zu sehen ([[DEVICE-70]]):

```pycon
>>> as_sent(Color((0.5, 0.0, 0.0, 0.25))), [round(c, 2) for c in as_received((255, 0, 0, 64)).channels]
((255, 0, 0, 64), [0.25, 0.0, 0.0, 0.25])
>>> as_sent(Color((0.5, 0.0, 0.0, 0.0)))
(0, 0, 0, 0)
```
