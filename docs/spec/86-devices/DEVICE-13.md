---
type: rule
id: DEVICE-13
title: "Eine ganze Zahl für Float, 0 und 1 für Bool"
status: decided
decisions:
  - "[[ADR-0124]]"
---
# DEVICE-13 Eine ganze Zahl für Float, 0 und 1 für Bool

> Eine ganze Zahl passt an `Float`, und 0, 0.0, 1 und 1.0 passen an `Bool`.

Satz N13 zu P2 ([[ADR-0124]]). Viele Sender schicken `1` statt `1.0` und kennen keine Wahrheitswerte.

```pycon
>>> a, = read('(OscIn a :port 9000 :out [(x Float :init 0.0) (an Bool :init false)])')
>>> delivered([a], '/x', [1]), delivered([a], '/x', [True])
([('x', 1.0)], [])
>>> [delivered([a], '/an', [v]) for v in (0, 1, 0.0, 1.0, True, 2, 0.5, 'an')]
[[('an', False)], [('an', True)], [('an', False)], [('an', True)], [('an', True)], [], [], []]
```

## Modell

```python
def as_kind(arg, name):
    """An argument as a value of this type; None where it does not fit."""
    if name in CALENDAR:
        return as_time(arg, name)
    if isinstance(arg, Single):
        arg = float(arg)
    if name == 'Float' and type(arg) in (int, float):
        return finite_single(arg)
    if name == 'Bool' and type(arg) in (bool, int, float) and arg in (0, 1):
        return bool(arg)
    if name == 'Int':
        return arg if type(arg) is int and INT_MIN <= arg <= INT_MAX else None
    return arg if name == 'String' and type(arg) is str else None
```
