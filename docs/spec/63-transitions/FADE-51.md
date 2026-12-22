---
type: rule
id: FADE-51
title: "Kein Gewicht unter 0"
status: decided
decisions:
  - "[[ADR-0108]]"
implementation: "`eval_retain` in [[FADE-43]]"
---
# FADE-51 Kein Gewicht unter 0

> Das Gewicht eines fehlenden Elements wird nie kleiner als 0.

Aus P4 ([[ADR-0108]]); wie [[FADE-32]] es für `xfade` sagt. Mit `:for 0.1` sind sechs Schritte von `tick-dt` in binary32 etwas mehr als 1. Im sechsten Tick, in dem die 1 fehlt, ist die Zeit noch nicht um ([[FADE-50]]), und das Gewicht wäre nach dem Schritt von [[FADE-44]] allein -8.940696716308594e-08; es ist 0.0:

```fuga clean value=[1.0|1.0],[1.0|1.0],[1.0|0.8333333134651184],[1.0|0.6666666269302368],[1.0|0.4999999403953552],[1.0|0.33333325386047363],[1.0|0.16666658222675323],[1.0|0.0],[1.0]
(let [t (+ (prev t 0) 1)
      xs (if (< t 3) [1 2] [2])]
  (for-each [r (retain xs :key (fn [x] x) :for 0.1)]
    r.weight))
```
