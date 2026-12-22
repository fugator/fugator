---
type: rule
id: DEVICE-86
title: "Eine Farbe als drei Kanäle"
status: decided
decisions:
  - "[[ADR-0124]]"
implementation: "`levels_of` in [[DEVICE-85]]"
---
# DEVICE-86 Eine Farbe als drei Kanäle

> Ein Element vom Typ `Color` setzt drei Kanäle hintereinander ebenso auf `r`, `g` und `b`.

Satz N86 zu P13 ([[ADR-0124]]). Die Zahlen sind die der `Color`, linear ([[RASTER-53]]). Kanal 1 steht auf 128, die Kanäle 4, 5 und 6 auf 255, 128 und 51:

```pycon
>>> islands = run_until('''(DmxOut licht :universe 1 :in [(front Float :at 1) (wand Color :at 4)])
... (output licht.front 0.5)
... (output licht.wand (rgb 1.0 0.5 0.2))''', 1)
>>> channels(islands, 'licht', 0)[:7]
[128, 0, 0, 255, 128, 51, 0]
```

Zwei Lampen eines Eintrags liegen dicht an dicht:

```pycon
>>> islands = run_until('''(DmxOut licht :universe 1 :in [(par Color :at 1 :count 2)])
... (output licht.par (list (rgb 1.0 0.5 0.2) (rgb 0.0 1.0 0.0)))''', 1)
>>> channels(islands, 'licht', 0)[:7]
[255, 128, 51, 0, 255, 0, 0]
```
