---
type: rule
id: TIME-06
title: "Zeiten vergleichen"
status: decided
decisions:
  - "[[ADR-0088]]"
---
# TIME-06 Zeiten vergleichen

> `<` und `=` vergleichen zwei `ShowTime` oder zwei `Duration`.

Satz N63 zu P20 ([[ADR-0088]]); was auf `<` und `=` gebaut ist, vergleicht ebenso ([[LIB-11]] bis [[LIB-16]]).

```fuga clean value=true
(< (seconds 1.0) (seconds 2.0))
```

```fuga clean value=1.0
(seconds (max (seconds 1.0) tick-dt))
```

```fuga finding=E-TYP-09@1
(< now tick-dt)
```

## Modell

```python
ORDERED.update({'ShowTime', 'Duration'})


def times_compared(test, original):
    def apply(a, b):
        if isinstance(a, (ShowTime, Duration)) and type(a) is type(b):
            return test(a.units, b.units)
        return original(a, b)
    return apply


OPERATORS['<'] = lifted('<', 2, times_compared(lambda a, b: a < b, OPERATORS['<'][1]))
OPERATORS['='] = lifted('=', 2, times_compared(lambda a, b: a == b, OPERATORS['='][1]))
```
