---
type: rule
id: DRAW-36
title: "Die übrigen Felder vom ersten Eckpunkt"
status: decided
decisions:
  - "[[ADR-0094]]"
implementation: "`mixed_vertex` in [[DRAW-35]]."
---
# DRAW-36 Die übrigen Felder vom ersten Eckpunkt

> Die übrigen Felder in `f` sind die des ersten Eckpunkts des Dreiecks.

Satz N25c ([[ADR-0094]], P5). Ein Feld `nr` aus `Int` mit 1, 2 und 3: In `f` ist es überall 1.

```pycon
>>> picture('''(defrecord Ecke (pos Vec2) (nr Int))
... (draw (mesh [(Ecke :pos (vec2 -1.0 1.0) :nr 1) (Ecke :pos (vec2 1.0 1.0) :nr 2) (Ecke :pos (vec2 -1.0 -1.0) :nr 3)])
...   :fragment (fn [f i] (if (= f.nr 1) (rgb 1.0 0.0 0.0) (rgb 0.0 0.0 1.0))))''', 2, 2, 'r')
'2x2[1.0;0.375|0.375;0.0]'
```
