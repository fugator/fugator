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
    return mismatched('seconds', a, node, t)


@form('seconds')
def eval_seconds(node, env, run):
    (x,) = library_values('seconds', node, env, run)
    if isinstance(x, (ShowTime, Duration)):
        return in_seconds(x)
    if is_int(x):
        return duration_of_int(x, node)
    return duration_of_float(x)


def duration_of_int(n, node):
    units = n * SECOND
    if bits(units, 64) != units:
        open_question('NR-68', f'(seconds {n}) in Zeile {node.line} liegt außerhalb des Bereichs von Duration')
    return Duration(units)
```
