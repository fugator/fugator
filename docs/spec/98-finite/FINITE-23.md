---
type: rule
id: FINITE-23
title: "NaN beim Mischen mit `:max`"
status: decided
decisions:
  - "[[ADR-0162]]"
implementation: "`blended` in [[DRAW-43]]"
---
# FINITE-23 NaN beim Mischen mit `:max`

> Mischt `:max` einen Kanal, der NaN ist, mit einem, der es nicht ist, kommt der andere heraus.

Satz N48 zu P9 ([[ADR-0162]]), wie [[LIB-15]] für `max`. Zwei Dreiecke liegen übereinander, eines davon mit Rot NaN; in jeder Folge gewinnt das andere:

```pycon
>>> zwei = '''(draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :instances [{}] :blend :max
...   :fragment (fn [f i] (rgb (if (= i 1.0) (/ 0.0 0.0) i) 0.0 0.0)))'''
>>> [picture(zwei.format(zahlen), 2, 2, 'r') for zahlen in ('1.0 0.5', '0.5 1.0')]
['2x2[0.5;0.1875|0.1875;0.0]', '2x2[0.5;0.1875|0.1875;0.0]']
```
