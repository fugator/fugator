---
type: rule
id: ISLAND-18
title: "Zustand liegt in einer Island"
status: decided
source: "korpus/befunde.md W5 Regel 2"
decisions:
  - "[[ADR-0056]]"
implementation: "`run_islands` in [[61-ports]] rechnet jeden Tick einer Island mit ihren Zellen; was auf oberster Ebene steht, rechnet mit den Zellen von `main`"
---
# ISLAND-18 Zustand liegt in einer Island

> Zustand, den ein Programm führt, liegt immer in einer Island (die eingebaute Island `show` eingeschlossen).

Wortgleich aus W5 Regel 2 (kern 7 Nr. 1), wie [[ADR-0056]] unter Z1 ihn zitiert. Ein `prev` auf oberster Ebene liegt in `main` ([[TICK-01]]) und zählt deren Ticks; ein `prev` im Körper einer Island liegt in dieser Island und zählt ihre:

```fuga clean value=1,2,3
(let [n (+ (prev n 0) 1)]
  n)
```

```fuga clean value=-1,1,3
(defisland a :tick 120 :out [(n Int :init -1)]
  (let [k (+ (prev k -1) 1)]
    (send k -> n)))
(port a n)
```

`main` liest in Tick 1 (16,667 ms), was `a` in Tick 1 gesendet hat (8,333 ms), und in Tick 2 (33,333 ms), was `a` in Tick 3 gesendet hat (25 ms) ([[ISLAND-03]]).
