---
type: rule
id: STATE-46
title: "Der alte Wert eines Eintrags"
status: decided
decisions:
  - "[[ADR-0162]]"
implementation: "`step_history` in [[STATE-29]] und `step_delay` in [[NATIVE-06]]"
---
# STATE-46 Der alte Wert eines Eintrags

> Bei `history` und `delay` ist der alte Wert eines neuen Eintrags der vorige Eintrag.

Satz N37 zu P5 ([[ADR-0162]]). `x` ist 1.0, NaN, NaN, 2.0. Im Tick selbst steht das NaN vorn, danach steht an seiner Stelle die 1.0:

```fuga clean value=[1.0|1.0|1.0],[NaN|1.0|1.0],[NaN|1.0|1.0],[2.0|1.0|1.0]
(let [t (+ (prev t 0) 1)]
  (history (if (= t 1) 1.0 (if (< t 4) (/ 0.0 0.0) 2.0)) :depth 3))
```

`x` ist 1, 2, NaN, NaN, 5, 6, um drei Ticks verzögert:

```fuga clean value=1.0,1.0,1.0,1.0,2.0,2.0,2.0,5.0
(let [t (+ (prev t 0) 1)]
  (delay (if (or (= t 3) (= t 4)) (/ 0.0 0.0) (float t)) 0.05))
```

Von zwei Elementen ist nur eines kaputt:

```fuga clean value=[[1.0|1.0]|[1.0|1.0]],[[NaN|2.0]|[1.0|1.0]],[[3.0|3.0]|[1.0|2.0]]
(let [t (+ (prev t 0) 1)]
  (history [(if (= t 2) (/ 0.0 0.0) (float t)) (float t)] :depth 2))
```
