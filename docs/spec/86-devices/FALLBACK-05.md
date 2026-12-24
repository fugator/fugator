---
type: rule
id: FALLBACK-05
title: "Vor dem ersten Bild und vor dem ersten Wert"
status: decided
decisions:
  - "[[ADR-0125]]"
implementation: "`on_screen` in [[DEVICE-68]] und `channels` in [[DEVICE-84]]: Ohne ein letztes Bild ist es schwarz, ohne einen letzten Wert steht der Kanal auf 0"
---
# FALLBACK-05 Vor dem ersten Bild und vor dem ersten Wert

> Gab es noch kein Bild, ist `:last-frame` schwarz, und gab es noch keinen Wert, ist `:hold` aus (0, bei `Color` schwarz).

Satz S14e zu P14 ([[ADR-0125]]). So ist es auch ohne `:fallback` ([[DEVICE-69]], [[DEVICE-88]]). Die Kette zählt dann von dem Zeitpunkt an, an dem die Show beginnt: Ein Notlicht, an das nie jemand etwas ausgibt, geht nach fünf Sekunden an, und eine Wand, auf die nie ein Bild kommt, zeigt nach zwei Sekunden ihr Standbild. [[DEVICE-88]] sagt für einen Kanal, an den noch nichts ausgegeben ist, 0; mit einer Kette gilt das nur, solange sie hält.

```pycon
>>> islands = run_until("""(DmxOut buehne :universe 0
...   :in [(notlicht Float :at 1 :fallback [:hold 5.0 (value 1.0)]) (wand Color :at 2 :fallback [:hold 5.0 (value (rgb 1.0 0.5 0.0))])])
... 1""", 1)
>>> [channels(islands, 'buehne', SECOND * s)[:4] for s in (0, 4, 5)]
[[0, 0, 0, 0], [0, 0, 0, 0], [255, 255, 128, 0]]
```
