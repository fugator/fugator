---
type: rule
id: TRACK-04
title: "Welcher Punkt was ist"
status: decided
decisions:
  - "[[ADR-0169]]"
---
# TRACK-04 Welcher Punkt was ist

> `pos` ist die Mitte des Beckens, `head` die Mitte des Kopfs, und `hand-left` und `hand-right` sind die Handflächen der linken und der rechten Hand der Person.

Satz N4 zu F1 und P2 ([[ADR-0169]]). Das Becken sieht ein Sensor am sichersten. Links und rechts sind die Hände der Person, auch wenn sie ihm den Rücken zudreht. Was der Sensor sonst noch meldet, etwa die Brust, zählt nicht:

```pycon
>>> person = {'pelvis': (0, 0, 2000), 'chest': (0, -250, 2000), 'head': (0, -625, 2000), 'left palm': (250, 0, 2000), 'right palm': (-500, -750, 1500)}
>>> print(tracked([[('A', person)]])[0][0])
(Body :id 1 :pos (0.0 0.0 2.0) :head (0.0 0.625 2.0) :hand-left (-0.25 0.0 2.0) :hand-right (0.5 0.75 1.5))
```

## Modell

```python
JOINTS = {'pos': 'pelvis', 'head': 'head', 'hand-left': 'left palm', 'hand-right': 'right palm'}
```
