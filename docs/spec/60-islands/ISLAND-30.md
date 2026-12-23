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

Als `Float` ist `tick-rate` auf binary32 gerundet ([[NUM-02]], [[NUM-11]]). Bei `:tick 165` ist die Periode 1.539.490.909 Einheiten und in jedem elften Tick eine mehr, vom Tick 10 zum Tick 11, vom Tick 21 zum Tick 22 und so weiter. Die Kehrwerte sind 165,0000000097 und 164,9999999026; zwischen ihnen und 165.0 liegt kein `Float`, und `tick-rate` ist in jedem Tick 165.0:

```fuga clean value=0.0,165.0,165.0
(defisland a :tick 165 :out [(r Float :init 0.0)]
  (send tick-rate -> r))
(port a r)
```

```fuga clean value=false,true,true
(defisland a :tick 165 :out [(b Bool :init false)]
  (send (= tick-rate 165.0) -> b))
(port a b)
```

Bei einem schnellen Takt ist eine Einheit mehr als ein Schritt zwischen zwei `Float`, und man sieht, dass die Periode wechselt. Bei `:tick 37000` ist sie 6.865.297 oder 6.865.298 Einheiten und `tick-rate` 37000.0 oder 36999.99609375:

```fuga clean value=0.0,36999.99609375,37000.0
(defisland a :tick 37000 :out [(r Float :init 0.0)]
  (send tick-rate -> r))
(port a r)
```

Ein Takt, der schneller ist als das Raster, hat Ticks mit der Länge 0. Einen Kehrwert, den ein `Float` halten kann, gibt es dort nicht, und das Modell hält an wie bei jeder Division durch 0 (Kasten `non-finite` in [[20-expressions]]):

```fuga clean open=non-finite
(defisland a :tick 254016000001 :out [(r Float :init 0.0)]
  (send tick-rate -> r))
1
```

Mit 120 Hz geht der Takt auf, und `tick-rate` ist 120.0 ([[ISLAND-27]]).

## Modell

Den Namen `tick-rate` liest das Modell, wo ihn kein `let` und kein Parameter bindet, als Kehrwert des `tick-dt` an seinem Ort ([[EVERY-07]]).

```python
def tick_rate(node, run):
    return divide(float(SECOND), float(tick_dt(node.path, run)))    # both exact in binary64, and rounded once more as every Float (NUM-11)


NAMES['tick-rate'] = tick_rate
GIVEN['tick-rate'] = FLOAT
```
