---
type: rule
id: EVERY-08
title: "Die Zeit beim ersten Lauf"
status: decided
decisions:
  - "[[ADR-0056]]"
implementation: "kein eigener Code: Beim ersten Lauf ist die Zelle der Summe leer, und `waited` in [[EVERY-07]] zählt nur das äußere `tick-dt` dieses Ticks"
---
# EVERY-08 Die Zeit beim ersten Lauf

> Beim ersten Lauf eines `every-when` ist `tick-dt` im Körper das äußere `tick-dt` desselben Ticks.

Aus P7 ([[ADR-0056]]), als Satz N33. E14 sagt „die Summe der äußeren `tick-dt` seit dem letzten Lauf“ ([[EVERY-07]]); beim ersten Lauf gibt es keinen letzten. Mit dieser Lesart bleibt [[ZS-20]] wahr: `(every-when true p)` gibt dieselben Werte wie `p`, auch wenn `p` `tick-rate` liest.

Das Beispiel aus P7, in den Ticks 0 bis 6; der erste Lauf in Tick 0 liest 60.0:

```fuga clean value=60.0,60.0,60.0,20.0,20.0,20.0,20.0
(let [t (+ (prev t -1) 1)]
  (every-when (= (mod t 3) 0) tick-rate))
```

```fuga clean value=60.0,60.0,60.0
(every-when true tick-rate)
```
