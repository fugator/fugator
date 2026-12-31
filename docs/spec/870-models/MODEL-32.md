---
type: rule
id: MODEL-32
title: "Eine Ecke ohne Gewicht"
status: decided
decisions:
  - "[[ADR-0200]]"
implementation: "`pulled` in [[MODEL-31]]"
---
# MODEL-32 Eine Ecke ohne Gewicht

> Hat eine Ecke kein Gewicht über 0, ist `j0` der Platz des Knotens, an dem ihr Teil hängt, und `w0` 1.

Satz N32 ([[ADR-0200]]). Ein Hut am Knoten 4 hat keine Haut, also hängt jede seiner Ecken ganz am Knoten 4 und bewegt sich mit ihm. Ein Gewicht von 0 zählt auch am eigenen Knoten nicht:

```pycon
>>> pulled({}, 4), pulled({2: 0.0}, 4), pulled({4: 0.0}, 4)
(([4, 0, 0, 0], [1.0, 0.0, 0.0, 0.0]), ([4, 0, 0, 0], [1.0, 0.0, 0.0, 0.0]), ([4, 0, 0, 0], [1.0, 0.0, 0.0, 0.0]))
```
