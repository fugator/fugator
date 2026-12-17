---
type: rule
id: EVERY-13
title: "Die Zeit nach einer Pause"
status: decided
decisions:
  - "[[ADR-0056]]"
implementation: "kein eigener Code: Ein Zweig, der nicht rechnet, aktiviert kein `every-when` in ihm, und `waited` in [[EVERY-07]] zählt dort nichts dazu; läuft er wieder, gibt `tick_dt` ihm das `tick-dt` um ihn herum"
---
# EVERY-13 Die Zeit nach einer Pause

> In einem Zweig, der pausiert, steht die Zeit: Läuft er wieder, ist `tick-dt` dort das äußere `tick-dt` dieses Ticks.

Aus Z14 ([[ADR-0056]]), mit kern 7 Nr. 10 („die Zeit steht“) und E14 ([[EVERY-12]]). `tick-dt` ist eine `Duration` ([[TIME-04]]), und `seconds` gibt ihre Sekunden ([[TIME-10]]).

Der Zweig läuft in Tick 4 wieder und liest dort ein Sechzigstel einer Sekunde, nicht die Summe seit Tick 1; mit `tick-rate` 60.0:

```fuga clean value=0.01666666753590107,0.01666666753590107,0.0,0.0,0.01666666753590107,0.01666666753590107,0.0,0.0
(let [t (+ (prev t -1) 1)]
  (if (< (mod t 4) 2) (seconds tick-dt) 0.0))
```

```fuga clean value=60.0,60.0,0.0,0.0,60.0,60.0,0.0,0.0
(let [t (+ (prev t -1) 1)]
  (if (< (mod t 4) 2) tick-rate 0.0))
```
