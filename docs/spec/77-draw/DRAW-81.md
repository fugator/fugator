---
type: rule
id: DRAW-81
title: "Die übrigen Felder der Griffe"
status: decided
decisions:
  - "[[ADR-0094]]"
implementation: "`handles` in [[DRAW-80]] nimmt jedes übrige Feld vom Anker am Anfang des Stücks."
---
# DRAW-81 Die übrigen Felder der Griffe

> Die übrigen Felder eines Griffs sind die des Ankers am Anfang seines Stücks.

Satz N67 aus dem Nachtrag vom 19.12.2026, 13:41 UTC ([[ADR-0094]]). Wie entlang eines Stücks ([[DRAW-13]]): Ein Feld aus `Int` hat an beiden Griffen den Wert des ersten Ankers.

```pycon
>>> k = run_ticks(read('''(defrecord Nummer (pos Vec2) (nr Int))
... (fit-curve [(Nummer :pos (vec2 0.0 0.0) :nr 1) (Nummer :pos (vec2 1.0 1.0) :nr 2) (Nummer :pos (vec2 2.0 0.0) :nr 3)] :tolerance 0.1)'''), 1, ())[0][0]
>>> [dict(v.fields)['nr'] for v in k.vertices]
[1, 1, 1, 3]
```
