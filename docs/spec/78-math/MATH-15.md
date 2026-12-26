---
type: rule
id: MATH-15
title: "Außerhalb des Bereichs NaN"
status: decided
decisions:
  - "[[ADR-0107]]"
---
# MATH-15 Außerhalb des Bereichs NaN

> Außerhalb ihres Bereichs ist das Ergebnis NaN: bei `asin` und `acos` außerhalb von −1 bis 1, bei `log` unter 0 und bei `pow` mit einer negativen Basis und einem Exponenten, der keine ganze Zahl ist.

Satz N14 zu P4 und W1 ([[ADR-0107]]), wie in jeder Mathematikbibliothek. Die Formen mit Ersatzwert, die `kern.md` 10.3 für `log`, `pow` und `acos` will, kommen später.

```fuga clean value=NaN
(asin 2.0)
```

```fuga clean value=NaN
(acos -1.5)
```

```fuga clean value=NaN
(log -1.0)
```

```fuga clean value=NaN
(pow -8.0 0.5)
```

Am Rand des Bereichs gibt es einen Wert:

```fuga clean value=-1.5707963705062866
(asin -1.0)
```

```fuga clean value=0.0
(acos 1.0)
```

```fuga clean value=0.015625
(pow -8.0 -2.0)
```

Eine Null mit Vorzeichen ist nicht kleiner als 0 ([[NUM-17]]):

```fuga clean value=0.0
(pow -0.0 0.5)
```

Der Bereich gilt auch für minus Unendlich; darin weicht der Satz von IEEE 754 ab, das für `(pow -inf 0.5)` Unendlich gibt. Unendlich als Exponent ist keine Zahl mit einem Bruchteil und liegt nicht außerhalb ([[MATH-52]]):

```fuga clean value=[NaN|NaN|NaN]
(let [m (/ -1.0 0.0)] [(asin m) (log m) (pow m 0.5)])
```

```fuga clean value=inf
(pow -2.0 (/ 1.0 0.0))
```

## Modell

```python
import math


def nan_outside(head, args):
    x = args[0]
    if (head in ('asin', 'acos') and (x < -1.0 or x > 1.0) or head == 'log' and x < 0.0
            or head == 'pow' and x < 0.0 and args[1] != SCALAR['floor'](args[1])):
        return math.nan
```
