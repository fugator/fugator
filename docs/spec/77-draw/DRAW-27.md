---
type: rule
id: DRAW-27
title: "Die Reihenfolge der Instanzen"
status: decided
decisions:
  - "[[ADR-0094]]"
---
# DRAW-27 Die Reihenfolge der Instanzen

> Die Instanzen kommen in der Reihenfolge ihrer Sammlung, ein Pool nach Plätzen, ein Raster Zeile für Zeile; mit `:order (fn [i] k)` nach `k` aufsteigend, Gleiche in der Reihenfolge der Sammlung.

Satz N19, aus N12 von [[ADR-0092]] ([[ADR-0094]], P4). Mit `:blend :replace` gewinnt, was zuletzt kommt: Im Texel oben rechts deckt das zweite Dreieck alle 16 Probepunkte und ersetzt das Rot 0 des ersten durch 1. Mit `:order (fn [i] (- i.x))` kommt das zweite zuerst, und das erste ersetzt 6 der 16 Punkte: Rot 10/16.

```pycon
>>> reihe = '''(draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)])
...   :instances [(vec2 0.0 0.0) (vec2 1.0 0.0)] :vertex (fn [v i] (+ v i)) :blend :replace
...   :fragment (fn [f i] (rgb i.x 0.0 0.0)) {})'''
>>> picture(reihe.format(''), 2, 2, 'r'), picture(reihe.format(':order (fn [i] (- i.x))'), 2, 2, 'r')
('2x2[0.0;1.0|0.0;0.375]', '2x2[0.0;0.625|0.0;0.375]')
```

`k` ist eine Zahl:

```fuga finding=E-TYP-09@1 size=2x2
(draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :instances [1.0 2.0] :order (fn [i] true) :fragment (fn [f i] (rgb 1.0 1.0 1.0)))
```

## Modell

```python
def instances_in_order(instances, options, run, node):
    """By k ascending, the same k in the order of the collection; without :order as they come."""
    if ':order' not in options:
        return instances
    keyed = [(slot_value(options, ':order', [i], run, node), n) for n, i in enumerate(instances)]
    numbers, others = sorted((k, n) for k, n in keyed if not is_nan(k)), [(k, n) for k, n in keyed if is_nan(k)]
    return [instances[n] for k, n in numbers + others]    # NaN last (FINITE-22)
```
