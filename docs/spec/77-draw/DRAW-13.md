---
type: rule
id: DRAW-13
title: "Die übrigen Felder vom Anker am Anfang"
status: decided
decisions:
  - "[[ADR-0094]]"
implementation: "`point_on` in [[DRAW-12]]."
---
# DRAW-13 Die übrigen Felder vom Anker am Anfang

> Die übrigen Felder nimmt ein Punkt vom Anker am Anfang seines Stücks.

Satz N54b ([[ADR-0094]], F16). Ein Feld `nr` aus `Int` mit 1, 2, 3 und 4 ist an jedem Punkt des Stücks 1:

```pycon
>>> stueck = [Record('Nummer', (('pos', Vector((x, 0.0))), ('nr', n))) for x, n in ((0.0, 1), (1.0, 2), (2.0, 3), (3.0, 4))]
>>> [show_value(point_on(stueck, t)) for t in (0.0, 0.5, 1.0)]
['(Nummer :pos (0.0 0.0) :nr 1)', '(Nummer :pos (1.5 0.0) :nr 1)', '(Nummer :pos (3.0 0.0) :nr 1)']
```
