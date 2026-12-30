---
type: rule
id: LAG-01
title: "Wann ein Tick fällig ist"
status: decided
decisions:
  - "[[ADR-0181]]"
implementation: "`due`, `begins` und `next_run` der `Clock` in [[60-islands]]; `next_instant` in [[61-ports]] rechnet die Ticks in dieser Folge"
---
# LAG-01 Wann ein Tick fällig ist

> Ein Tick auf dem Raster ist fällig, sobald die Show-Zeit seine Zeit erreicht, und eine Island rechnet ihre fälligen Ticks der Reihe nach.

Satz R1 ([[ADR-0181]]). Läuft alles glatt, beginnt jeder Tick, sobald er fällig ist. Steht der Rechner, warten die fälligen, und danach rechnet die Island sie nacheinander, den ältesten zuerst. Eine Island mit 120 Hz steht ab ihrem Tick 2 für 0,05 Sekunden, also bis zu ihrem Tick 8; der Körper gibt die Nummer des Ticks und wie viele sie schon gerechnet hat:

```pycon
>>> welt = """(defisland welt :tick 120 :out [(n Int :init 0)]
...   (let [n (+ (prev n 0) 1)] (send n -> n) [(round-int (* 120.0 (seconds now))) n]))
... ;; @ 2 :stands 0.05"""
>>> island_values(welt, 'welt', 5)
[(0, 1), (1, 2), (2, 3), (3, 4), (4, 5)]
>>> trees = read(welt)
>>> clock = islands_of(trees, text=welt).clock('welt')
>>> [clock.begins(k) == SHOW.time(k) for k in range(10)]
[True, True, False, False, False, False, False, False, True, True]
>>> {clock.begins(k) - SHOW.time(8) for k in range(2, 8)}
{0}
```
