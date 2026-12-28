---
type: rule
id: ISLAND-27
title: "tick-dt"
status: decided
source: "E13 (kern 7 Nr. 4)"
decisions:
  - "[[ADR-0056]]"
---
# ISLAND-27 `tick-dt`

> `tick-dt` ist die Show-Zeit seit dem vorigen ausgeführten Tick der Island.

Wortgleich aus E13, wie [[ADR-0056]] unter Z1 ihn zitiert. Auf dem Raster ist das die Zeit zwischen zwei Ticks nach [[ISLAND-01]]; im ersten Tick gibt es keinen vorigen, dort gilt [[ISLAND-29]]. Außerhalb von `:exact` ist `tick-dt` höchstens `:max-dt` ([[ISLAND-28]]). `tick-dt` ist eine `Duration` ([[TIME-04]]); `tick-rate` ist ihr Kehrwert in Sekunden ([[ISLAND-30]]). Bei 120 Hz liegen zwei Ticks 2.116.800.000 Einheiten auseinander, und `tick-rate` ist 120.0:

```fuga clean value=0.0,120.0,120.0
(defisland a :tick 120 :out [(r Float :init 0.0)]
  (send tick-rate -> r))
(port a r)
```

In `main` mit 60 Hz sind es 4.233.600.000 Einheiten, die `seconds` in Sekunden zeigt ([[TIME-10]]):

```fuga clean value=0.01666666753590107
(seconds tick-dt)
```

## Modell

`tick-dt` misst das Modell in Einheiten der Show-Zeit ([[ISLAND-01]]). Im ersten Tick gibt es keinen vorigen; dort gilt [[ISLAND-29]]. Die Zeit seit dem vorigen *gerechneten* Tick, wo welche ausfallen, zählt `lapse_of` in [[ISLAND-28]].

```python
def period(clock, k):
    """The show time since the tick before on this clock; in its first tick the period it begins with."""
    return clock.time(k) - clock.time(k - 1) if k else tick_time(clock.rate, clock.step)
```

Bei 13 Hz liegen die Ticks nicht gleich weit auseinander, denn 13 teilt 254.016.000.000 nicht ([[ISLAND-01]]). `tick-dt` folgt dem Raster, und im ersten Tick gilt die erste Periode ([[ISLAND-29]]):

```pycon
>>> [Clock(13).time(k) for k in range(4)]
[0, 19539692307, 39079384615, 58619076923]
>>> [period(Clock(13), k) for k in range(4)]
[19539692307, 19539692307, 19539692308, 19539692308]
```
