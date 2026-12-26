---
type: rule
id: FINITE-22
title: "NaN bei `:order`"
status: decided
decisions:
  - "[[ADR-0162]]"
implementation: "`instances_in_order` in [[DRAW-27]]"
---
# FINITE-22 NaN bei `:order`

> Für `:order` steht NaN hinter jeder anderen Zahl.

Satz N47 zu P9 ([[ADR-0162]]), wie [[DATA-22]] für `sort-by`. Mit `:blend :replace` gewinnt, was zuletzt kommt ([[DRAW-27]]); hier ist es immer das Dreieck, dessen Zahl NaN ist, auch neben Unendlich:

```pycon
>>> reihe = '''(draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :instances [{}] :blend :replace
...   :order (fn [i] (if (= i 1.0) (/ 0.0 0.0) (/ i 0.0))) :fragment (fn [f i] (rgb i 0.0 0.0)))'''
>>> [picture(reihe.format(zahlen), 1, 1, 'r') for zahlen in ('1.0 0.5', '0.5 1.0', '0.5 0.25')]
['1x1[0.375]', '1x1[0.375]', '1x1[0.09375]']
```

Mehrere NaN bleiben in der Folge der Sammlung:

```pycon
>>> reihe = '''(draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :instances [{}] :blend :replace
...   :order (fn [i] (/ 0.0 0.0)) :fragment (fn [f i] (rgb i 0.0 0.0)))'''
>>> [picture(reihe.format(zahlen), 1, 1, 'r') for zahlen in ('1.0 0.5', '0.5 1.0')]
['1x1[0.1875]', '1x1[0.375]']
```
