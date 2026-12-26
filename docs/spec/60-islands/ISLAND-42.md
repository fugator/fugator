---
type: rule
id: ISLAND-42
title: "Der Schutz im Sample-Takt"
status: decided
decisions:
  - "[[ADR-0162]]"
implementation: "kein eigener Code: Das Modell rechnet jedes Sample als eigenen Tick"
---
# ISLAND-42 Der Schutz im Sample-Takt

> In einer Island mit `:tick f :block n` gilt der Schutz für jedes Sample, gleich wie groß der Block ist.

Satz N16 zu W9 ([[ADR-0162]]). Jedes Sample ist dort ein Tick ([[ISLAND-22]]), und der Schutz gilt am Ende des Ticks ([[FINITE-05]]). `x` zählt um 1.0 weiter, im dritten Sample käme NaN heraus:

```fuga clean value=[],[1.0|2.0|2.0|3.0],[4.0|5.0|6.0|7.0]
(defisland klang :tick 240 :block 2 :out [(n (Events Float))]
  (let [k (+ (prev k 0) 1)
        x (+ (prev x 0.0) (if (= k 3) (/ 0.0 0.0) 1.0))]
    (send x -> n)))
(port klang n)
```

```fuga clean value=[],[1.0|2.0|2.0|3.0],[4.0|5.0|6.0|7.0]
(defisland klang :tick 240 :block 4 :out [(n (Events Float))]
  (let [k (+ (prev k 0) 1)
        x (+ (prev x 0.0) (if (= k 3) (/ 0.0 0.0) 1.0))]
    (send x -> n)))
(port klang n)
```
