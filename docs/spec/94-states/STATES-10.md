---
type: rule
id: STATES-10
title: "Nach einer Zeit"
status: decided
decisions:
  - "[[ADR-0145]]"
implementation: "`runs_out` ([[STEP-09]]) in `Tick.goes_on`"
---
# STATES-10 Nach einer Zeit

> `:after t` trifft ab dem ersten Tick zu, in dem ein `(wait t)` geendet hätte, das mit dem Zustand begann.

S8 des Pakets ([[ADR-0145]], P4). Ein `wait` endet in dem Tick, der seinem Ende am nächsten liegt ([[STEP-09]]). `t` wird in jedem Tick gerechnet und gilt sofort, wie dort ([[STEP-11]]):

```fuga clean value=1,1,1,1,1,1,1,1,1,1,1,1,2
(defenum Z (A) (B))
(match (states (A) ((A) (to (B) :after 0.2))) ((A) 1) ((B) 2))
```

```fuga clean value=1,1,1,2
(defenum Z (A) (B))
(let [n (+ (prev n -1) 1)]
  (match (states (A) ((A) (to (B) :after (if (< n 3) 1.0 0.0)))) ((A) 1) ((B) 2)))
```

Der Ablauf neben ihm wechselt im selben Tick:

```fuga clean value=true,true,true,true,true,true
(defenum Z (A) (B))
(= (states (A) ((A) (to (B) :after 0.04)))
   (sequence (stay (A) :for 0.04) (stay (B))))
```

Dafür liest ein `states` in jedem Tick `tick-dt` ([[ISLAND-34]]):

```pycon
>>> tick_inputs(read('(defenum Z (A) (B))\n(states (A) ((A) (to (B) :when true)))'))
{'main': ('tick-dt',)}
```
