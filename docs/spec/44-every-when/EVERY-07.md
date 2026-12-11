---
type: rule
id: EVERY-07
title: "Die Zeit im Körper"
status: decided
source: "E14 (kern 7 Nr. 9)"
decisions:
  - "[[ADR-0056]]"
---
# EVERY-07 Die Zeit im Körper

> `tick-dt` im Körper ist die Summe der äußeren `tick-dt` seit dem letzten Lauf, `tick-rate` der Kehrwert.

Wortgleich aus E14, wie [[ADR-0056]] es unter Z1 zitiert; kern 7 Nr. 9 sagt: „`tick-dt` im Körper ist die Summe seit dem letzten Lauf.“ Was beim ersten Lauf gilt, sagt [[EVERY-08]]. `tick-rate` ist überall der Kehrwert von `tick-dt` in Sekunden ([[ISLAND-30]]). `tick-dt` als Wert kennt das Modell nicht (Kasten `time-values` in [[60-islands]]); `tick-rate` rechnet es.

Das Beispiel aus P7: `main` rechnet mit 60 Hz, und der Körper läuft in den Ticks 0, 3 und 6. In Tick 3 und 6 ist `tick-dt` im Körper die Summe dreier Perioden, 50 ms:

```fuga clean value=60.0,60.0,60.0,20.0,20.0,20.0,20.0
(let [t (+ (prev t -1) 1)]
  (every-when (= (mod t 3) 0) tick-rate))
```

```fuga clean open=time-values
(every-when true tick-dt)
```
