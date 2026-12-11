---
type: rule
id: EVERY-13
title: "Die Zeit nach einer Pause"
status: decided
decisions:
  - "[[ADR-0056]]"
---
# EVERY-13 Die Zeit nach einer Pause

> In einem Zweig, der pausiert, steht die Zeit: Läuft er wieder, ist `tick-dt` dort das äußere `tick-dt` dieses Ticks.

Aus Z14 ([[ADR-0056]]), mit kern 7 Nr. 10 („die Zeit steht“) und E14 ([[EVERY-12]]). `tick-dt` als Wert kennt das Modell nicht (Kasten `time-values`); `tick-rate` rechnet es. Der Kasten `tick-dt`, an dem das Modell bis dahin anhielt, gibt es nicht mehr.

Der Zweig läuft in Tick 4 wieder und liest dort 60.0, nicht die Summe seit Tick 1:

```fuga clean value=60.0,60.0,0.0,0.0,60.0,60.0,0.0,0.0
(let [t (+ (prev t -1) 1)]
  (if (< (mod t 4) 2) tick-rate 0.0))
```
