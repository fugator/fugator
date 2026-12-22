---
type: rule
id: TIME-09
title: "`seconds` einer Zahl"
status: decided
decisions:
  - "[[ADR-0088]]"
---
# TIME-09 `seconds` einer Zahl

> `(seconds x)` einer Zahl ist die `Duration` von x Sekunden.

Satz N66, die Antwort A auf Karte 1 ([[ADR-0088]]). Ein `Int` ist genau; eine `Float` rundet nach [[TIME-11]].

```fuga clean value=true
(< tick-dt (seconds 0.1))
```

```fuga clean value=true
(= (seconds 2) (+ (seconds 1) (seconds 1)))
```

Genau auch dort, wo eine `Float` nicht mehr jede ganze Zahl trägt:

```fuga clean value=true
(< (seconds 16777216) (seconds 16777217))
```

```fuga finding=E-TYP-09@1
(seconds true)
```

```fuga finding=E-AUFRUF-01@1
(seconds 1 2)
```

## Modell

```python
@typer('seconds')
def type_seconds(node, t):
    return library_typed('seconds', node, t, 1, 1, lambda args: waiting_type(node, t, args, lambda: seconds_type(args[0], node, t)))


def seconds_type(arg, node, t):
    if any_of('seconds', (arg,), node, t):
        return ANY
    a = seen(arg, t)
    if a in (SHOW_TIME, DURATION):
        return FLOAT
    if numeric(a):
        return DURATION
    return mismatched('seconds', a, node.items[1], t)


@form('seconds')
def eval_seconds(node, env, run):
    (x,) = library_values('seconds', node, env, run)
    if isinstance(x, (ShowTime, Duration)):
        return in_seconds(x)
    if is_int(x):
        return duration_of_int(x)
    return duration_of_float(a_number(x, 'seconds', node))

```
