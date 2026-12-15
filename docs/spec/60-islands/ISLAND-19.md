---
type: rule
id: ISLAND-19
title: "Jede Island hat ihren eigenen Zustand"
status: decided
decisions:
  - "[[ADR-0056]]"
implementation: "`run_islands` in [[61-ports]] hält für jede Island ihre eigenen Zellen"
---
# ISLAND-19 Jede Island hat ihren eigenen Zustand

> Jede Island hat ihren eigenen Zustand.

Aus Z17 ([[ADR-0056]]); folgt aus kern 7 Nr. 1 und W5 Regel 2 ([[ISLAND-18]]). Zwei Islands mit demselben Körper zählen jede für sich 0, 1, 2 und weiter; `main` liest beide und zählt zusammen:

```fuga clean value=-2,2,6
(defisland a :tick 120 :out [(n Int :init -1)]
  (let [k (+ (prev k -1) 1)]
    (send k -> n)))
(defisland b :tick 120 :out [(n Int :init -1)]
  (let [k (+ (prev k -1) 1)]
    (send k -> n)))
(+ (port a n) (port b n))
```
