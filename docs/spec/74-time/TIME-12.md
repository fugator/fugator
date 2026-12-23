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

Satz N69 zu P23 ([[ADR-0088]]): eine Form, die periodisch auf der ganzzahligen Zeit rechnet, wie ADR-0017 sie verlangt. `t` ist ein Zeitpunkt (`ShowTime`), `d` eine Dauer; `t` darf auch eine `Duration` sein ([[TIME-19]]), und rundet der Bruch auf 1.0, ist das Ergebnis die größte `Float` unter 1 ([[TIME-20]]). Im ersten Tick ist `now` null ([[TIME-03]]):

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

```fuga clean value=0.008333333767950535
(cycle tick-dt (seconds 2.0))
```

Hier ist die Periode drei Einheiten länger als ein Tick, und im zweiten Tick rundet der Bruch auf 1.0; das Ergebnis ist dann die größte `Float` unter 1 ([[TIME-20]]):

```fuga clean value=0.0,0.9999999403953552
(cycle now (+ tick-dt (seconds 0.00000000001)))
```

```fuga finding=E-AUFRUF-01@1
(cycle now (seconds 1.0) 3)
```

```fuga finding=E-TYP-09@1
(cycle now 2.0)
```

Ein Argument, das kein Typ neben einem anderen haben darf, ist falsch, was das andere auch wird; das meldet der Prüfer auch in einem `fn`, den niemand benutzt ([[FN-09]]):

```fuga finding=E-TYP-09@1
(let [f (fn [y] (cycle true y))]
  1)
```

```fuga finding=E-TYP-09@1
(let [f (fn [y] (cycle y now))]
  1)
```

```fuga clean value=1
(let [f (fn [y] (cycle now y))]
  1)
```

```fuga clean value=1
(let [f (fn [y] (cycle y (seconds 1.0)))]
  1)
```

Den Typ von `p` im Delegate von `generate` kennt der Prüfer nicht (Kasten `raster-signatures` in [[67-rasters]]), und das Modell hält beim Rechnen an:

```fuga clean open=raster-signatures
(generate (vox 2 1 1) (fn [p] (cycle p (seconds 2.0))))
```

```fuga clean open=raster-signatures
(generate (vox 2 1 1) (fn [p] (cycle (seconds 2.0) p)))
```

## Modell

```python
@typer('cycle')
def type_cycle(node, t):
    return library_typed('cycle', node, t, 2, 2, lambda args: waiting_type(node, t, args, lambda: cycle_type(args, node, t),
                                                                         lambda k, x: x in ((SHOW_TIME, DURATION), (DURATION,))[k]))


def cycle_type(args, node, t):
    if seen(args[0], t) == DURATION or t.expect(SHOW_TIME, args[0], node.line, 'die Zeit von cycle'):   # TIME-19
        t.expect(DURATION, args[1], node.line, 'die Periode von cycle')
    return FLOAT


@form('cycle')
def eval_cycle(node, env, run):
    time, period = library_values('cycle', node, env, run)
    one_kind('cycle', (time,), ('ShowTime', 'Duration'))
    one_kind('cycle', (period,), ('Duration',))
    if period.units <= -period.units:                 # not greater than zero (TIME-13)
        return no_period()
    share = rounded(time.units % period.units, period.units, False, f'cycle in Zeile {node.line}')
    return below_one(share)                           # TIME-20
```
