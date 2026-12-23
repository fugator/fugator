---
type: rule
id: NATIVE-20
title: "Keine Events"
status: decided
diagnostic: E-ZUSTAND-01
decisions:
  - "[[ADR-0131]]"
---
# NATIVE-20 Keine Events

> Ist `x` in `(delay x t)` vom Typ `(Events T)`, meldet der Prüfer `E-ZUSTAND-01`.

Satz N20 zu P5 ([[ADR-0131]]), wie an `prev` ([[PREV-13]]) und an `history` ([[STATE-29]]). Events leben einen Tick. Bei wechselnder Bildrate gäbe der nächste Tick ein Event zweimal oder keinmal; ein Echo für Tasten schreibt man mit den Tönen, nicht mit den Events.

```fuga finding=E-ZUSTAND-01@2
(defisland ohr :tick 60 :out [(beat (Events Float))] (send 0.0 -> beat))
(count (delay (port ohr beat) 0.05))
```

Hinter einem Aufruf sieht der Prüfer des Modells sie nicht und hält an (Kasten `signatures` in [[20-expressions]]):

```fuga clean open=signatures ticks=2
(defisland ohr :tick 60 :out [(beat (Events Float))] (send 0.0 -> beat))
(let [f (fn [x] x)]
  (count (delay (f (port ohr beat)) 0.05)))
```

## Modell

```python
@rule('NATIVE-20')
def delayed_events(facts):
    for node, x in over(facts, 'delay'):
        if has_events(x, facts, island_heads(facts.top)) is True:
            yield Finding('E-ZUSTAND-01', node.line, 'delay trüge Events in einen späteren Tick; Events leben einen Tick')
```
