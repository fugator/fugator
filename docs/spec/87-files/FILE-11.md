---
type: rule
id: FILE-11
title: "Ein Ruckler im Bild ist keiner im Ton"
status: decided
decisions:
  - "[[ADR-0133]]"
implementation: "`followed` in [[FILE-10]]"
---
# FILE-11 Ein Ruckler im Bild ist keiner im Ton

> Kommt ein Tick zu spät, spielt der Ton weiter.

Satz N11 zu P9 ([[ADR-0133]]). Dauert ein Tick 60 ms, also 3,6 Ticks, rückt auch die Zeit des Programms um 60 ms vor ([[ISLAND-28]]), und nichts ist zu hören. Dauert er 300 ms, sind es 18 Ticks. Was die Sprache selbst zählt, ein `playhead` oder die `state-time`, rückt dann um alle 18 vor ([[LAG-14]]), und wieder ist nichts zu hören. Eine Stelle, die das Programm selbst aus `tick-dt` zusammenzählt, rückt nur um 100 ms vor, das sind 6 Ticks, und der Ton springt danach um knapp 0,2 s zurück:

```pycon
>>> followed([(0, 0), (1, 1), (4.5, 4.5), (5.5, 5.5)])
[('wartet', 0), ('spielt', 0), ('spielt', 3.5), ('spielt', 4.5)]
>>> followed([(0, 0), (1, 1), (19, 7), (20, 8)])
[('wartet', 0), ('spielt', 0), ('springt', 7), ('spielt', 8)]
```
