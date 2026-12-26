---
type: rule
id: STATES-29
title: "Nie unter null"
status: decided
decisions:
  - "[[ADR-0145]]"
implementation: "`eval_state_time` in [[94-states]]"
---
# STATES-29 Nie unter null

> `(state-time)` und `(state-time x)` sind nie kleiner als null; beginnt die Zeit des Zustands erst nach dem Tick, sind sie in ihm null.

Aus dem Bau des Pakets ([[ADR-0145]], Nachtrag 2). Eine Zeit hinter `:after` endet in dem Tick, der ihrem Ende am nächsten liegt ([[STATES-10]]), und das kann bis zu einem halben `tick-dt` davor sein. Dann beginnt die Zeit des neuen Zustands erst hinter dem Tick ([[STATES-15]]). Ein Film bekäme sonst für ein Bild eine Stelle vor seinem Anfang. 0.036 Sekunden sind 2,16 Ticks: Gewechselt wird in Tick 2, und dort ist die Zeit null und nicht minus 0,16 Ticks; in Tick 3 sind es 0,84:

```fuga clean value=0.0,0.01666666753590107,0.0,0.01400000136345625
(defenum Z (A) (B))
(let [z (states (A) ((A) (to (B) :after 0.036)))] (seconds (state-time z)))
```

In `(state-time)` ebenso. In Tick 2, dem des Wechsels, ist sie genau null:

```fuga clean effects=-,-,true->p,false->p ticks=4
(defenum Z (A) (B))
(let [z (states (A)
          ((A) (to (B) :after 0.036))
          ((B) (to (A) :when (do (send (= (state-time) (seconds 0.0)) -> p) false))))]
  1)
```
