---
type: rule
id: EACH-17
title: "Der Zustand eines Elements bleibt, solange der for-each nicht läuft"
status: decided
decisions:
  - "[[ADR-0052]]"
implementation: "folgt aus [[PREV-03]] und `ended` in [[EACH-16]]: Nur ein Lauf des `for-each` beendet ein Element; läuft er nicht, bleiben seine Zellen, wie sie sind"
---
# EACH-17 Der Zustand eines Elements bleibt, solange der `for-each` nicht läuft

> Der Zustand eines Elements bleibt in jedem Tick, in dem der `for-each` nicht läuft, weil sein Zweig inaktiv ist oder seine Sammlung fehlt.

Der erste Satz von Z1 ([[ADR-0052]]), aus kern 4.5 Nr. 2 („bei einer Aktivierung des `for-each`“), NE 5.2b Regel 4 und E14. Hier läuft der `for-each` in Tick 2 nicht, weil sein Zweig inaktiv ist; die Zähler machen in Tick 3 weiter, wo sie waren:

```fuga clean value=[1|1],[0],[2|2],[3|3]
(let [t (+ (prev t -1) 1)]
  (if (= t 1)
      [0]
      (for-each [x [1 2]]
        (let [n (+ (prev n 0) 1)] n))))
```

Ebenso, wo in Tick 2 die Sammlung fehlt ([[EACH-36]]):

```fuga finding=W-HINWEIS-30@2 value=[1|1],_,[2|2],[3|3]
(let [t (+ (prev t -1) 1)]
  (for-each [x (if (= t 1) (raise "fehlt") [1 2]) :key x]
    (let [n (+ (prev n 0) 1)] n)))
```
