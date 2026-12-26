---
type: rule
id: STATE-47
title: "Ein Event, das `gather` nicht hält"
status: decided
decisions:
  - "[[ADR-0162]]"
implementation: "`step_gather` in [[STATE-33]]"
---
# STATE-47 Ein Event, das `gather` nicht hält

> Ein Event, in dem eine Zahl nicht endlich ist, hält `gather` nicht über den Tick hinaus, in dem es kam.

Satz N38 zu P5 ([[ADR-0162]]), wie [[PORT-55]]: Ein Event hat keinen alten Wert, an dem sich ein Teil festhalten könnte, und eine 0 darin wäre ein Event, das es nie gab. Hier kommt in Tick 3 die 2.0 und wird zu Unendlich gerechnet, in Tick 4 die 3.0; `c` ist in geraden Ticks wahr:

```fuga clean value=[],[1.0],[inf],[3.0]
(defisland ohr :tick 60 :out [(beat (Events Int))] (let [n (+ (prev n 0) 1)] (send n -> beat)))
(let [t (+ (prev t 0) 1)
      werte (for-each [e (port ohr beat)] (if (= e 2) (/ 1.0 0.0) (float e)))]
  (gather (= 0 (mod t 2)) werte))
```

In einer Island mit `:nan-guard false` hält es auch dieses ([[ISLAND-43]]); dort sind es in Tick 4 zwei Events, und `main` liest ihre Zahl einen Tick später:

```fuga clean value=0,0,1,1,2
(defisland ohr :tick 60 :out [(beat (Events Int))] (let [n (+ (prev n 0) 1)] (send n -> beat)))
(defisland a :tick 60 :nan-guard false :out [(n Int :init 0)]
  (let [t (+ (prev t 0) 1)
        werte (for-each [e (port ohr beat)] (if (= e 2) (/ 1.0 0.0) (float e)))]
    (send (count (gather (= 0 (mod t 2)) werte)) -> n)))
(port a n)
```
