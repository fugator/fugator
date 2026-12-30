---
type: rule
id: NDI-15
title: "Was das Bild frei lässt"
status: decided
decisions:
  - "[[ADR-0204]]"
implementation: "`coverage` in [[NDI-13]]"
---
# NDI-15 Was das Bild frei lässt

> Was das Bild an einem `NdiOut` frei lässt, schickt er durchsichtig.

Satz N15 zu F2 ([[ADR-0204]]), eine Ausnahme von [[DEVICE-71]], wo es Schwarz ist. Ein Foto mit 3000 × 2000 auf 1920 × 1080 ist 1620 breit; links und rechts gehen je 150 Punkte ganz durchsichtig hinaus:

```pycon
>>> fitted((3000, 2000), image_size(read('(NdiOut sende)')[0]), FIT_LEFT_OUT)
(150.0, 0.0, 1620.0, 1080.0)
>>> as_sent(None)
(0, 0, 0, 0)
```
