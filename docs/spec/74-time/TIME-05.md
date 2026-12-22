---
type: rule
id: TIME-05
title: "Rechnen mit Zeiten"
status: decided
decisions:
  - "[[ADR-0088]]"
---
# TIME-05 Rechnen mit Zeiten

> Zwei `ShowTime` voneinander abgezogen ergeben eine `Duration`, eine `ShowTime` und eine `Duration` mit `+` oder `-` eine `ShowTime`, zwei `Duration` eine `Duration`, und `-` mit einer `Duration` negiert sie.

Satz N62 zu P20 ([[ADR-0088]]). `ShowTime` plus `ShowTime` gibt es nicht, ebenso wenig Zeit mal Zahl (W2). Eine `Duration` vor einer `ShowTime` gibt mit `+` dasselbe wie dahinter ([[TIME-15]]); mit `-` ist sie `E-TYP-09` ([[TIME-16]]).

```fuga clean value=0.0
(seconds (- now now))
```

```fuga clean value=-0.01666666753590107
(seconds (- tick-dt))
```

```fuga finding=E-TYP-09@1
(+ now now)
```

```fuga finding=E-TYP-09@1
(+ tick-dt 1.0)
```

```fuga finding=E-TYP-09@1
(* tick-dt 2)
```

```fuga clean
(+ tick-dt now)
```

```fuga clean value=true,true
(< now (- (+ now (seconds 2.0)) (seconds 1.0)))
```

```fuga clean value=true,true
(< (- (+ now (seconds 2.0)) now) (seconds 3.0))
```

```fuga clean value=2.0,2.0166666507720947
(seconds (- (+ now (seconds 3.0)) (seconds 1.0)))
```

Neben einer Zeit kann ein Typ stehen, den nichts festlegt; er wartet, bis er bekannt ist, und legt ihn nichts fest, bleibt es in einem `fn`, den niemand benutzt, ohne Befund ([[FN-08]]):

```fuga clean value=1
(let [f (fn [y] (+ y (seconds 1.0)))]
  1)
```

Den Typ von `p` im Delegate von `generate` kennt der Prüfer nicht (Kasten `raster-signatures` in [[67-rasters]]), und das Modell hält beim Rechnen an:

```fuga clean open=raster-signatures
(generate (vox 2 1 1) (fn [p] (+ now p)))
```

## Modell

```python
def time_pair(head, a, b, node, t):
    """+ and - with times (TIME-05): ShowTime - ShowTime a Duration, ShowTime ± Duration a ShowTime, Duration ± Duration a Duration."""
    A, B = seen(a, t), seen(b, t)
    if head == '-' and (A, B) == (SHOW_TIME, SHOW_TIME):
        return DURATION
    if head in ('+', '-') and B == DURATION and A in (SHOW_TIME, DURATION):
        return A
    if head == '+' and (A, B) == (DURATION, SHOW_TIME):
        return SHOW_TIME                                   # (+ d t) is (+ t d) (TIME-15); (- d t) is none (TIME-16)
    return None


def time_value(head, a, b):
    if not all(isinstance(x, (ShowTime, Duration)) for x in (a, b)):       # else p or a value on the GPU stands beside it (one_kind)
        return None
    kind = Duration if head == '-' and type(a) is type(b) is ShowTime else ShowTime if ShowTime in (type(a), type(b)) else Duration
    units = a.units + b.units if head == '+' else a.units - b.units
    return kind(bits(units, WIDTH[kind]))


TYPE_PAIRS.append(time_pair)
PAIRS.append(time_value)
NEGATION_TYPES.append(lambda typ: typ == DURATION)
NEGATIONS.append(lambda x: Duration(bits(-x.units, 64)) if isinstance(x, Duration) else None)
```
