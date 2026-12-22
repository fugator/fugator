---
type: rule
id: MATH-15
title: "Außerhalb des Bereichs NaN"
status: decided
decisions:
  - "[[ADR-0107]]"
implementation: "`nan_outside`: Wo das Ergebnis NaN ist, hält das Modell am Kasten `non-finite` in [[20-expressions]] an."
---
# MATH-15 Außerhalb des Bereichs NaN

> Außerhalb ihres Bereichs ist das Ergebnis NaN: bei `asin` und `acos` außerhalb von −1 bis 1, bei `log` unter 0 und bei `pow` mit einer negativen Basis und einem Exponenten, der keine ganze Zahl ist.

Satz N14 zu P4 und W1 ([[ADR-0107]]), wie in jeder Mathematikbibliothek; was nur an NaN hängt, sagt jede Antwort auf [[NR-77]] gleich. Die Formen mit Ersatzwert, die `kern.md` 10.3 für `log`, `pow` und `acos` will, kommen später. Das Modell rechnet kein NaN:

```fuga clean open=non-finite
(asin 2.0)
```

```fuga clean open=non-finite
(acos -1.5)
```

```fuga clean open=non-finite
(log -1.0)
```

```fuga clean open=non-finite
(pow -8.0 0.5)
```

Am Rand des Bereichs gibt es einen Wert:

```fuga clean open=NR-77
(asin -1.0)
```

```fuga clean open=NR-77
(acos 1.0)
```

```fuga clean open=NR-77
(pow -8.0 -2.0)
```

Eine Null mit Vorzeichen ist nicht kleiner als 0 ([[NUM-17]]):

```fuga clean open=NR-77
(pow -0.0 0.5)
```

## Modell

```python
def nan_outside(head, node, args):
    x = args[0]
    if (head in ('asin', 'acos') and (x < -1.0 or x > 1.0) or head == 'log' and x < 0.0
            or head == 'pow' and x < 0.0 and args[1] != SCALAR['floor'](args[1])):
        no_real_number(head, node, 'NaN')
```
