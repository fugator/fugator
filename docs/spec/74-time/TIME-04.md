---
type: rule
id: TIME-04
title: "`tick-dt` ist eine `Duration`"
status: decided
decisions:
  - "[[ADR-0088]]"
---
# TIME-04 `tick-dt` ist eine `Duration`

> `tick-dt` ist eine `Duration`.

Satz N61 zu P19 ([[ADR-0088]]). [[ISLAND-27]] nennt `tick-dt` „die Show-Zeit seit dem vorigen ausgeführten Tick“; [[ISLAND-30]] macht daraus `tick-rate`. Island `main` hat ohne Bildschirm 60 Ticks je Sekunde ([[ISLAND-23]]); 1/60 als `Float` ist nicht genau 4.233.600.000 Einheiten:

```fuga clean value=0.01666666753590107
(seconds tick-dt)
```

```fuga clean value=false
(= tick-dt (seconds (/ 1.0 60.0)))
```

## Modell

```python
NAMES['tick-dt'] = lambda node, run: time_counted(Duration, tick_dt(node.path, run))       # TIME-49
GIVEN['tick-dt'] = DURATION
```
