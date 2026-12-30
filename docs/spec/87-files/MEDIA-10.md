---
type: rule
id: MEDIA-10
title: "In welcher Rate eine Island einen Ton liest"
status: decided
decisions:
  - "[[ADR-0183]]"
implementation: "`sample_at` in [[FILE-07]]; umrechnen kann nur der Host"
---
# MEDIA-10 In welcher Rate eine Island einen Ton liest

> Eine Island im Sample-Takt oder mit `:tick (block n :of f)` zählt die Samples von `(audio q t)` in ihrer eigenen Rate; hat die Datei eine andere, rechnet der Host ihren Ton vorher um.

Zu #1107, Punkt 1 ([[ADR-0183]]). Ein Gong mit 44100 Samples in der Sekunde klingt damit in einer Island mit 48000 Hz genauso wie ohne sie, wo das Ausgabegerät ihn umrechnet. Zählte die Rate der Datei, läge `t` fast immer zwischen zwei Samples; einige kämen zweimal, und man hörte es als Rauheit. Nach einer Sekunde ist es bei 48000 Hz das Sample 48000 des umgerechneten Tons ([[FILE-07]]), und welche Rate die Datei hat, steht in keinem Aufruf:

```pycon
>>> gong = medium('Sound')(read('(Sound :duration 1.5)')[0])
>>> sample_at(gong, SECOND, False, 48000), sample_at(gong, SECOND, False, 44100)
(48000, 44100)
```
