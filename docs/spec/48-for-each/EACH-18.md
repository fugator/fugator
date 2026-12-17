---
type: rule
id: EACH-18
title: "Der Zustand endet, wenn der Schlüssel in einem Lauf fehlt"
status: decided
decisions:
  - "[[ADR-0052]]"
  - "[[ADR-0080]]"
implementation: "folgt aus `ended` in [[EACH-16]]"
---
# EACH-18 Der Zustand endet, wenn der Schlüssel in einem Lauf fehlt

> Der Zustand eines Elements endet im ersten Tick, in dem der `for-each` läuft und sein Schlüssel fehlt; kommt der Schlüssel wieder, beginnt der Zustand mit dem Startwert.

Der Wortlaut steht so in [[ADR-0080]] (Karte 6) und sagt als ganzer Satz, was hier vorher stand: „Er endet im ersten Tick, in dem der `for-each` läuft und der Schlüssel fehlt; kommt der Schlüssel wieder, beginnt er mit dem Startwert.“, aus [[ADR-0052]]. Wo die Erläuterung von Quelle oder Wortlaut spricht, meint sie diesen alten Wortlaut.

Der zweite Satz von Z1 ([[ADR-0052]]). Der Schlüssel 7 fehlt in Tick 3; sein Zähler beginnt in Tick 4 wieder bei 1:

```fuga clean value=[1|1],[2|2],[3],[4|1]
(let [t (+ (prev t -1) 1)]
  (for-each [x (if (= t 2) [5] [5 7]) :key x]
    (let [n (+ (prev n 0) 1)] n)))
```

Läuft der `for-each` in einem Tick gar nicht, endet nichts ([[EACH-17]]). Hier ist sein Zweig in Tick 3 inaktiv, und erst der Lauf in Tick 4, in dem der Schlüssel 7 fehlt, beendet dessen Zustand:

```fuga clean value=[1|1],[2|2],[0],[3],[4|1]
(let [t (+ (prev t -1) 1)]
  (if (= t 2)
      [0]
      (for-each [x (if (= t 3) [5] [5 7]) :key x]
        (let [n (+ (prev n 0) 1)] n))))
```
