---
type: rule
id: EVERY-12
title: "Pause und gröbere Schritte"
status: decided
source: "korpus/befunde.md E14"
decisions:
  - "[[ADR-0056]]"
implementation: "kein eigener Code: `tick_dt` in [[EVERY-07]] ändert die Zeit nur im Körper eines `every-when`; in einem Zweig eines `if` gilt das `tick-dt` um das `if` herum, ebenso in dem eines `match` und eines `hold-when`, das für ein `if` steht ([[REWRITE-03]])"
---
# EVERY-12 Pause und gröbere Schritte

> `if`/`match`/`hold-when` sind Pause (Zeit steht); `every-when`/`every` sind gröbere Schritte (Zeit läuft als Summe weiter)

Wortgleich aus E14, wie [[ADR-0056]] es unter Z1 zitiert (kern 7 Nr. 10), soweit es `tick-dt` betrifft. Was nach einer Pause gilt, sagt [[EVERY-13]], was in einem `every-when` gilt, [[EVERY-07]]. `hold-when` steht für ein `let` mit einem `if` ([[REWRITE-03]]).

Das Beispiel aus Z14 in `main` mit 60 Hz: Der Zweig des `if` läuft in den Ticks 0, 1, 4 und 5 und liest dort 60.0; der Körper des `every-when` läuft in denselben Ticks und liest in Tick 4 die Summe der Ticks 2, 3 und 4:

```fuga clean value=60.0,60.0,0.0,0.0,60.0,60.0,0.0,0.0
(let [t (+ (prev t -1) 1)]
  (if (< (mod t 4) 2) tick-rate 0.0))
```

```fuga clean value=60.0,60.0,60.0,60.0,20.0,60.0,60.0,60.0
(let [t (+ (prev t -1) 1)]
  (every-when (< (mod t 4) 2) tick-rate))
```
