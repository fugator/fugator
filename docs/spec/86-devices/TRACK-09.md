---
type: rule
id: TRACK-09
title: "Die Reihenfolge der Leute"
status: decided
decisions:
  - "[[ADR-0169]]"
implementation: "`tracked` in [[TRACK-08]]"
---
# TRACK-09 Die Reihenfolge der Leute

> `bodies` ist nach `id` geordnet, die kleinste zuerst.

Satz N9 zu P3 ([[ADR-0169]]). Wer am längsten da ist, steht vorn und bleibt es, gleich in welcher Folge der Sensor die Leute nennt. Ein Programm, das mit `first` einem Menschen folgt, springt so nicht zu einem anderen, wenn sich zwei aneinander vorbeibewegen.

```pycon
>>> da = {'pelvis': (0, 0, 2000)}
>>> [[b.fields[0][1] for b in bodies] for bodies in tracked([[('A', da)], [('C', da), ('B', da), ('A', da)], [('B', da), ('C', da)]])]
[[1], [1, 2, 3], [2, 3]]
```
