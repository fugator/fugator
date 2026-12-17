---
type: rule
id: TIME-12
title: "`cycle`"
status: decided
decisions:
  - "[[ADR-0088]]"
---
# TIME-12 `cycle`

> `(cycle t d)` ist der Anteil, den `t` seit dem letzten ganzzahligen Vielfachen von `d` erreicht hat, als `Float` von 0 bis unter 1, aus dem genauen Bruch einmal gerundet.

Satz N69 zu P23 ([[ADR-0088]]): eine Form, die periodisch auf der ganzzahligen Zeit rechnet, wie ADR-0017 sie verlangt. `t` ist ein Zeitpunkt (`ShowTime`), `d` eine Dauer; was mit einer `Duration` als `t` gilt und was, wenn der Bruch auf 1.0 rundet, fragt [[NR-68]]. Im ersten Tick ist `now` null ([[TIME-03]]):

```fuga clean value=0.625
(cycle (+ now (seconds 3.25)) (seconds 2.0))
```

Einen Tag später ebenso genau:

```fuga clean value=0.125
(cycle (+ now (seconds 86400.25)) (seconds 2.0))
```

```fuga finding=E-TYP-09@1
(cycle 1.0 (seconds 2.0))
```

```fuga clean open=NR-68
(cycle tick-dt (seconds 2.0))
```

Hier ist die Periode drei Einheiten länger als ein Tick, und im zweiten Tick rundet der Bruch auf 1.0:

```fuga clean open=NR-68 ticks=2
(cycle now (+ tick-dt (seconds 0.00000000001)))
```

## Modell

```python
@typer('cycle')
def type_cycle(node, t):
    return library_typed('cycle', node, t, 2, 2, lambda args: waiting_type(node, t, args, lambda: cycle_type(args, node, t)))


def cycle_type(args, node, t):
    if seen(args[0], t) == DURATION:
        leave_open(t.facts, 'NR-68', f'cycle über einer Duration in Zeile {node.line}')
    elif t.expect(SHOW_TIME, args[0], node.line, 'die Zeit von cycle'):
        t.expect(DURATION, args[1], node.line, 'die Periode von cycle')
    return FLOAT


@form('cycle')
def eval_cycle(node, env, run):
    time, period = library_values('cycle', node, env, run)
    if period.units <= 0:
        return no_period()
    share = rounded(time.units % period.units, period.units, False, f'cycle in Zeile {node.line}')
    if share == 1.0:
        open_question('NR-68', f'cycle in Zeile {node.line} rundet auf 1.0')
    return share
```
