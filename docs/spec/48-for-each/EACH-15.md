---
type: rule
id: EACH-15
title: "reset-when um einen for-each"
status: decided
decisions:
  - "[[ADR-0052]]"
implementation: "folgt aus [[RESET-02]]: Die Zellen der Elemente liegen unter dem Ort des `for-each` und damit im Körper des `reset-when`"
---
# EACH-15 `reset-when` um einen `for-each`

> `reset-when` um einen `for-each` lässt den Zustand aller Elemente neu beginnen.

Der dritte Satz von Z6 ([[ADR-0052]]), aus kern 4.3: „In einem Tick mit `c` wahr beginnt aller Zustand im Körper neu, auch in aufgerufenen Operatoren, in den Instanzen eines `for-each` und in nativen Operatoren (E4).“ ([[RESET-02]]). Ist `c` in jedem Tick wahr, beginnt jeder Zähler in jedem Tick neu:

```fuga clean value=[1|2|3],[1|2|3],[1|2|3]
(reset-when true
  (for-each [p [1 2 3]]
    (let [n (+ (prev n 0) p)] n)))
```

Hier ist `c` nur in Tick 3 wahr:

```fuga clean value=[1|2],[2|4],[1|2],[2|4]
(let [t (+ (prev t -1) 1)]
  (reset-when (= t 2)
    (for-each [p [1 2]]
      (let [n (+ (prev n 0) p)] n))))
```
