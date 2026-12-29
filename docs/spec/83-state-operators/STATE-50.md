---
type: rule
id: STATE-50
title: "`time-scaled` mit NaN oder Unendlich"
status: proposed
decisions:
  - "[[ADR-0180]]"
implementation: "`stretched` in [[STATE-49]]"
---
# STATE-50 `time-scaled` mit NaN oder Unendlich

> Ist `f` NaN oder unendlich, steht `(time-scaled f)` in diesem Tick.

Satz N3 zu Karte 1 ([[ADR-0180]], ohne eigene Karte). Was ein Operator mit Zustand behält, ist nie NaN und nie unendlich ([[STATE-43]]), und eine Zeit kann beides nicht sein ([[TIME-02]]). In Tick 3 fällt das Tempo aus, danach geht es weiter:

```fuga clean value=0.0,0.03333333507180214,0.03333333507180214,0.06666667014360428
(let [t (+ (prev t 0) 1)]
  (seconds (time-scaled (if (= t 3) (/ 0.0 0.0) 2.0))))
```

```fuga clean value=0.0,0.03333333507180214,0.03333333507180214,0.06666667014360428
(let [t (+ (prev t 0) 1)]
  (seconds (time-scaled (if (= t 3) (/ 1.0 0.0) 2.0))))
```

```fuga clean value=0.0,0.03333333507180214
(let [t (+ (prev t 0) 1)]
  (seconds (time-scaled (if (= t 1) (/ -1.0 0.0) 2.0))))
```

Der Schritt ist dann genau null:

```pycon
>>> stretched(4233600000, float('nan')), stretched(4233600000, float('inf')), stretched(4233600000, float('-inf'))
(0, 0, 0)
```
