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

Wortgleich aus E13, wie [[ADR-0056]] unter Z1 ihn zitiert. Auf dem Raster ist das die Zeit zwischen zwei Ticks nach [[ISLAND-01]]; im ersten Tick gibt es keinen vorigen, dort gilt [[ISLAND-29]]. Außerhalb von `:exact` ist `tick-dt` höchstens `:max-dt` ([[ISLAND-28]]). Eine Zeit als Wert enthält das Modell nicht (Kasten `time-values`); es rechnet `tick-dt` und zeigt es als `tick-rate`, den Kehrwert in Sekunden ([[ISLAND-30]]). Bei 120 Hz liegen zwei Ticks 2.116.800.000 Einheiten auseinander, und `tick-rate` ist 120.0:

```fuga clean value=0.0,120.0,120.0
(defisland a :tick 120 :out [(r Float :init 0.0)]
  (send tick-rate -> r))
(port a r)
```

`tick-dt` selbst als Wert hält am Kasten `time-values`, auch in `main`:

```fuga clean open=time-values
tick-dt
```

## Modell

`tick-dt` misst das Modell in Einheiten der Show-Zeit ([[ISLAND-01]]). Im ersten Tick gibt es keinen vorigen; dort gilt [[ISLAND-29]].

```python
def period(clock, k):
    """The show time since the previous tick of the island; in its first tick the time until its second."""
    j = max(k, 1)
    return clock.time(j) - clock.time(j - 1)
```

Bei 13 Hz liegen die Ticks nicht gleich weit auseinander, denn 13 teilt 254.016.000.000 nicht ([[ISLAND-01]]). `tick-dt` folgt dem Raster, und im ersten Tick gilt die erste Periode ([[ISLAND-29]]):

```pycon
>>> [Clock(13).time(k) for k in range(4)]
[0, 19539692307, 39079384615, 58619076923]
>>> [period(Clock(13), k) for k in range(4)]
[19539692307, 19539692307, 19539692308, 19539692308]
```
