---
type: rule
id: TIME-11
title: "Aus einer `Float` wird eine `Duration`"
status: decided
decisions:
  - "[[ADR-0088]]"
---
# TIME-11 Aus einer `Float` wird eine `Duration`

> Wird eine `Float` zur `Duration`, ist das Ergebnis die nächste ganze Zahl von Einheiten, bei Gleichstand die gerade.

Satz N68 zu P22 ([[ADR-0088]]). 0.1 ist in binary32 0.100000001490116…; das Produkt mit 254.016.000.000 wird gerundet. Außerhalb des Bereichs gilt [[LIB-25]]:

```pycon
>>> duration_of_float(0.10000000149011612)
Duration(units=25401600379)
```

```fuga clean value=0.10000000149011612
(seconds (seconds 0.1))
```

```fuga clean value=36310200.0
(seconds (seconds 100000000000.0))
```

Abgerundet, aufgerundet, bei Gleichstand zur geraden Zahl, und außerhalb des Bereichs die nähere Grenze ([[LIB-25]]):

```pycon
>>> duration_of_float(0.20000000298023224).units, duration_of_float(0.3333333432674408).units
(50803200757, 84672002523)
>>> duration_of_float(2**-13).units, duration_of_float(3 * 2**-13).units
(31007812, 93023438)
>>> duration_of_float(1e20).units == 2**63 - 1, duration_of_float(-1e20).units == -2**63
(True, True)
```

```fuga clean value=[36310200.0|-36310200.0|0.0]
[(seconds (seconds (/ 1.0 0.0))) (seconds (seconds (/ -1.0 0.0))) (seconds (seconds (/ 0.0 0.0)))]
```

## Modell

```python
def duration_of_float(x):
    """x seconds as a Duration; outside its range the nearer bound (LIB-25), NaN is 0 (LIB-26)."""
    return Duration(max(-2**63, min(2**63 - 1, int_of(units_in, x))))


def units_in(x, second=SECOND):
    """x times a span, a second where none is named, as the nearest whole number of units, at a tie the even one."""
    num, den = x.as_integer_ratio()
    units, rest = divmod(num * second, den)
    return units + (2 * rest > den or 2 * rest == den and units % 2 == 1)
```
