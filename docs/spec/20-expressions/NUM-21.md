---
type: rule
id: NUM-21
title: "Das Vorzeichen einer Null aus einer Funktion"
status: proposed
decisions:
  - "[[ADR-0129]]"
implementation: "`sign_of` hier; `log`, `cos`, `acos` und `exp` geben nie −0.0."
---
# NUM-21 Das Vorzeichen einer Null aus einer Funktion

> Ist das genaue Ergebnis einer dieser Funktionen 0, trägt die Null das Vorzeichen, das IEEE 754 ihr dort gibt.

Satz N19 ([[ADR-0129]]), ohne Karte, zu [[NR-77]]: 0 hat kein Vorzeichen, −0.0 und 0.0 sind aber zwei `Float`, und [[NUM-20]] sagt nicht, welche herauskommt. Gleich sind sie einander trotzdem ([[NUM-17]]). `sin`, `tan`, `asin` und `atan` geben an −0.0 wieder −0.0, `atan2` gibt auf der positiven x-Achse die Null von `y`, und `pow` gibt bei der Basis −0.0 nur dann −0.0, wenn der Exponent eine ungerade ganze Zahl ist:

```fuga clean value=-0.0
(sin -0.0)
```

```fuga clean value=-0.0
(atan -0.0)
```

```fuga clean value=-0.0
(asin -0.0)
```

```fuga clean value=-0.0
(atan2 -0.0 2.0)
```

```fuga clean value=-0.0
(pow -0.0 3.0)
```

```fuga clean value=0.0
(pow -0.0 2.0)
```

Sonst ist es 0.0:

```fuga clean value=0.0
(sin 0.0)
```

```fuga clean value=0.0
(log 1.0)
```

```fuga clean value=0.0
(acos 1.0)
```

Im Ursprung und auf der negativen x-Achse sagen [[MATH-22]] und [[MATH-16]], was `atan2` gibt; dort zählt eine Null mit Vorzeichen wie die ohne. Ein Ergebnis unter 0, das erst das Runden zu null macht, behält sein Vorzeichen nach [[NUM-11]]:

```fuga clean value=-0.0
(atan2 -0.000000000000000000000000000000000000000000001 1000.0)
```

## Modell

```python
import math


def sign_of(x):
    """1.0 or -1.0, the latter also for -0.0."""
    return math.copysign(1.0, x)
```
