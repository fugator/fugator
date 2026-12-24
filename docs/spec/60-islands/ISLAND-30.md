---
type: rule
id: ISLAND-30
title: "tick-rate"
status: decided
decisions:
  - "[[ADR-0056]]"
---
# ISLAND-30 `tick-rate`

> `tick-rate` ist der Kehrwert von `tick-dt` in Sekunden.

Aus P6 ([[ADR-0056]]), Satz N32. E14 sagt es für den Körper eines `every-when`: "`tick-dt` im Körper ist die Summe der äußeren `tick-dt` seit dem letzten Lauf, `tick-rate` der Kehrwert." ([[EVERY-07]]); der Satz sagt es überall. `tick-rate` ist ein `Float` und nicht der Takt aus dem Kopf: Geht der Takt nicht im Raster auf, wechselt die Periode um eine Einheit ([[ISLAND-01]]), und mit ihr `tick-rate`.

Bei `:tick 165` ist die Periode 1.539.490.909 Einheiten und in jedem elften Tick eine mehr, vom Tick 10 zum Tick 11, vom Tick 21 zum Tick 22 und so weiter. `tick-rate` ist dann 165.00000000974347 oder 164.99999990256518, als Takt aus dem Kopf wäre es immer 165.0. `main` liest in Tick 1 und 2, was `a` in Tick 2 und 5 gesendet hat:

```fuga clean value=0.0,165.00000000974347,165.00000000974347
(defisland a :tick 165 :out [(r Float :init 0.0)]
  (send tick-rate -> r))
(port a r)
```

Mit 120 Hz geht der Takt auf, und `tick-rate` ist 120.0 ([[ISLAND-27]]).

## Modell

Den Namen `tick-rate` liest das Modell, wo ihn kein `let` und kein Parameter bindet, als Kehrwert des `tick-dt` an seinem Ort ([[EVERY-07]]).

```python
def tick_rate(node, run):
    span = tick_dt(node.path, run)
    if not span:
        not_modelled('non-finite', f'tick-rate in Zeile {node.line}, wo tick-dt null ist')
    return SECOND / span


NAMES['tick-rate'] = tick_rate
GIVEN['tick-rate'] = FLOAT
```
