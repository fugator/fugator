---
type: rule
id: TIME-03
title: "`now`"
status: decided
decisions:
  - "[[ADR-0088]]"
---
# TIME-03 `now`

> `now` ist die `ShowTime` des Ticks auf dem Raster seiner Island.

Satz N60 zu P18 ([[ADR-0088]]): der Zeitpunkt des Ticks auf dem Raster seiner Island, nicht die Uhr, wenn er rechnet (`kern.md` 1.3, `ne-abschluss.md` 6.6 Nr. 1, [[ISLAND-27]]). Island `main` hat ohne Bildschirm 60 Ticks je Sekunde ([[ISLAND-23]]), und der erste liegt bei 0:

```fuga clean value=0.0,0.01666666753590107,0.03333333507180214
(seconds now)
```

Wo `now` definiert ist, sagt kein Satz; dort läge die Zelle eines `prev` über dem Namen ([[PREV-02]]). Daran hält das Modell an wie an einem `prev` über `tick-rate` (Kasten `time-values` in [[60-islands]]):

```fuga clean open=time-values
(< now (prev now now))
```

Rechnet ein Treiber einen Tick von `main` allein, hat der Tick keine Nummer, und das Modell kennt `now` dort nicht (Kasten `time-values`):

```pycon
>>> tick(read('now'), {})
Traceback (most recent call last):
NotModelled: time-values: now in Zeile 1: ein Tick ohne Nummer
```

## Modell

```python
def now(node, run):
    """The time of the tick on the clock of its island (ISLAND-01)."""
    if run.island.k is None:
        not_modelled('time-values', f'now in Zeile {node.line}: ein Tick ohne Nummer')
    return ShowTime(run.island.clock.time(run.island.k))


NAMES['now'] = now
GIVEN['now'] = SHOW_TIME
```
