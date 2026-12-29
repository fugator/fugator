---
type: rule
id: STATE-20
title: "`time-true`"
status: decided
decisions:
  - "[[ADR-0113]]"
---
# STATE-20 `time-true`

> `(time-true c)` ist null, wenn `c` falsch ist, wenn es bei der vorigen Aktivierung falsch war und bei der ersten Aktivierung, und sonst der vorige Wert plus `tick-dt`.

Satz N20 ([[ADR-0113]]). `main` hat 60 Ticks in der Sekunde; die Werte sind Vielfache von 1/60 Sekunde, mit `seconds` in eine Zahl gerundet ([[TIME-10]]).

```fuga clean value=0.0,0.01666666753590107,0.03333333507180214,0.05000000074505806
(seconds (time-true true))
```

```fuga clean value=0.0,0.01666666753590107,0.0,0.0,0.01666666753590107
(let [t (+ (prev t 0) 1)]
  (seconds (time-true (not (= t 3)))))
```

Gezählt wird genau; nach sechs Ticks sind es genau 0.1 Sekunden:

```fuga clean value=false,false,false,false,false,false,true
(= (time-true true) (+ tick-dt (+ tick-dt (+ tick-dt (+ tick-dt (+ tick-dt tick-dt))))))
```

In einem Zweig, der pausiert, steht die Zeit ([[EVERY-13]]). Hier läuft er in den Ticks 1, 2, 5, 6 und 7:

```fuga clean value=0.0,0.01666666753590107,-1.0,-1.0,0.03333333507180214,0.05000000074505806,0.06666667014360428
(let [t (+ (prev t 0) 1)]
  (if (or (= t 3) (= t 4)) -1.0 (seconds (time-true true))))
```

Im Körper eines `every-when` ist `tick-dt` die Summe seit dem letzten Lauf ([[EVERY-07]]):

```fuga clean value=0.0,0.01666666753590107,0.01666666753590107,0.05000000074505806,0.05000000074505806,0.0833333358168602
(let [t (+ (prev t 0) 1)]
  (every-when (= 0 (mod t 2)) (seconds (time-true true))))
```

```fuga clean value=0.0,0.01666666753590107,0.0,0.01666666753590107
(let [t (+ (prev t 0) 1)]
  (reset-when (= t 3) (seconds (time-true true))))
```

```fuga finding=E-TYP-09@1
(time-true 1)
```

## Modell

```python
NO_TIME = Duration(0)


def longer(span, node, run):
    """The span plus all the time that passed at this place (LAG-14, TIME-49)."""
    return time_counted(Duration, span.units + lapse(node.path, run).whole)


@state_operator(Signature('time-true', [BOOL], {}, DURATION, {}), 'hält die Zeit, seit der die Bedingung gilt',
                choose=lambda args, fit: fit(bool(shape(args[0][1]))))      # a Bool over a raster is lifted, which STATE-07 reports
def step_time_true(before, node, run, c):
    span = longer(before, node, run) if c and before is not None else NO_TIME      # before: the time so far, None where c was false
    return span, span if c else None
```
