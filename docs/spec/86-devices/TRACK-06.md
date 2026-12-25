---
type: rule
id: TRACK-06
title: "Wer in der Liste steht"
status: decided
decisions:
  - "[[ADR-0169]]"
implementation: "`tracked` in [[TRACK-08]]"
---
# TRACK-06 Wer in der Liste steht

> In `bodies` steht jeder Mensch, dessen `pos` der Sensor in seiner letzten Messung gesehen oder vermutet hat.

Satz N6 zu W1 ([[ADR-0169]]). Von einer zweiten Person sieht er erst nur eine Hand, dann auch das Becken, und dann geht die erste:

```pycon
>>> a, nur_hand, b = {'pelvis': (0, 0, 2000)}, {'right palm': (-500, -750, 1500)}, {'pelvis': (500, 0, 2500)}
>>> [len(bodies) for bodies in tracked([[('A', a), ('B', nur_hand)], [('A', a), ('B', b)], [('B', b)], []])]
[1, 2, 1, 0]
```
